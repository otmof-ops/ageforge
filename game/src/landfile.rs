//! A land a player drew, read from a file and written to one.
//!
//! A land is a grid of terrain, one cell of the world to each pixel of a picture or each letter of a text file. In a
//! picture each kind of land has a colour (`PALETTE`), and a pixel of any other colour takes the kind whose colour is
//! nearest, so a land painted with a soft brush still reads. In a text file each kind has a letter (`LETTERS`), one
//! line to a row.
//!
//! Nothing here founds a world or touches a world's folder: the session does that (`session.rs`), and the founding
//! itself puts two cells of sea at every edge of whatever land it is given (`world::geography::rimmed`).

use std::collections::BTreeMap;
use std::io::Read;
use std::path::Path;

use world::geography::{landmasses, rimmed, CONTINENT};
use world::grid::{label, Grid};
use world::tables::OCEAN;

use crate::map::TERRAIN_WORDS;

/// The colour of each kind of land in a picture, in the order of the terrains. They are the colours the world's map
/// draws the kinds in, and they are fixed here: the lands people have drawn are in these colours, whatever the map
/// is drawn in later.
pub const PALETTE: [[u8; 3]; 7] = [[36, 70, 120], [150, 178, 92], [46, 110, 56], [150, 136, 96], [125, 120, 116], [82, 104, 74], [214, 194, 132]];

/// The name a world's own land is kept under in its folder.
pub const LAND_FILE: &str = "terrain.png";

/// The letter of each kind of land in a text file, in the order of the terrains: sea, plains, forest, hills,
/// mountain, swamp, desert.
pub const LETTERS: [char; 7] = ['~', '.', 'f', 'h', '^', 's', 'd'];

/// The fewest and the most cells a land may be along a side: the sizes a world may be.
pub const SIDE: std::ops::RangeInclusive<usize> = 16..=4096;

/// The most bytes a land file may be. A picture of the largest land, saved without any packing, is under fifty
/// million; a file past this is something else, and is not read into memory to find out.
const MOST_BYTES: u64 = 128 << 20;

/// A land as it was read: its cells, how many pixels were not exactly one of the seven colours and took the nearest
/// (none, for a text file), and the commonest of those colours.
pub struct Land {
    pub grid: Grid<i8>,
    pub off_palette: usize,
    pub strays: Vec<Stray>,
}

/// A colour in a picture that is no kind's own: how many pixels had it, and the kind they were read as.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stray {
    pub colour: [u8; 3],
    pub pixels: usize,
    pub kind: i8,
}

/// The most colours that are no kind's own that are told one by one, and the most that are counted apart at all (a
/// photograph has millions).
const STRAYS_TOLD: usize = 4;
const STRAYS_KEPT: usize = 4096;

fn sized(h: usize, w: usize) -> Result<(), String> {
    if SIDE.contains(&h) && SIDE.contains(&w) { return Ok(()); }
    Err(format!("a land is {} to {} cells a side, and this one is {w} x {h}", SIDE.start(), SIDE.end()))
}

/// The kind of land a colour stands for, and whether it is exactly that kind's colour. Of two kinds as near as each
/// other, the earlier in the order of the terrains is taken.
fn nearest(p: [u8; 3]) -> (i8, bool) {
    let mut best = (0usize, u32::MAX);
    for (t, c) in PALETTE.iter().enumerate() {
        let d: u32 = (0..3).map(|k| (p[k] as i32 - c[k] as i32).pow(2) as u32).sum();
        if d < best.1 { best = (t, d); }
    }
    (best.0 as i8, best.1 == 0)
}

/// A land from a file, by its ending: `.png` is a picture, `.txt` a grid of letters. What is wrong with a file that
/// cannot be a land is said with the file's name.
pub fn read(path: &Path) -> Result<Land, String> {
    let named = |e: String| format!("the land in {} cannot be used: {e}", path.display());
    let ending = path.extension().and_then(|e| e.to_str()).map(str::to_ascii_lowercase);
    if !matches!(ending.as_deref(), Some("png" | "txt")) {
        return Err(named("a land is a picture ending .png, or a grid of letters ending .txt".into()));
    }
    // Only a file of its own is opened: a folder is no land, and a pipe or a device says it holds nothing and then
    // never ends. What is read is judged again by what was opened, and no more of it is taken than a land could be,
    // whatever the file says of its size.
    let not_a_file = || named("it is not a file (a land is a picture or a grid of letters, saved as a file of its own)".into());
    if !std::fs::metadata(path).map_err(|e| named(e.to_string()))?.is_file() { return Err(not_a_file()); }
    let file = std::fs::File::open(path).map_err(|e| named(e.to_string()))?;
    let about = file.metadata().map_err(|e| named(e.to_string()))?;
    if !about.is_file() { return Err(not_a_file()); }
    let too_large = |n: u64| named(format!("at {n} bytes or more it is too large to be a land"));
    if about.len() > MOST_BYTES { return Err(too_large(about.len())); }
    let mut bytes = Vec::new();
    file.take(MOST_BYTES + 1).read_to_end(&mut bytes).map_err(|e| named(e.to_string()))?;
    if bytes.len() as u64 > MOST_BYTES { return Err(too_large(bytes.len() as u64)); }
    if ending.as_deref() == Some("png") { return read_png(&bytes).map_err(named); }
    let text = String::from_utf8(bytes).map_err(|_| named("it is not text (a grid of letters is saved as plain text, UTF-8)".into()))?;
    read_text(&text).map(|grid| Land { grid, off_palette: 0, strays: vec![] }).map_err(named)
}

/// A land from the bytes of a PNG, one cell to a pixel. Any PNG is read (greys, a palette, sixteen bits a sample);
/// a pixel more than half see-through is sea.
pub fn read_png(bytes: &[u8]) -> Result<Land, String> {
    let unread = |e: png::DecodingError| format!("it is not a picture that can be read ({e})");
    let mut dec = png::Decoder::new(bytes);
    dec.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = dec.read_info().map_err(unread)?;
    // the size is judged from the header, before any room is made for the pixels
    let (w, h) = reader.info().size();
    let (w, h) = (w as usize, h as usize);
    sized(h, w)?;
    // a picture that moves has many frames, and a land is one (a picture saved as moving with a single frame is still)
    let still = reader.info().animation_control.is_none_or(|a| a.num_frames <= 1);
    let mut buf = vec![0u8; reader.output_buffer_size()];
    let frame = reader.next_frame(&mut buf).map_err(unread)?;
    if !still || (frame.width as usize, frame.height as usize) != (w, h) || frame.bit_depth != png::BitDepth::Eight {
        return Err("it is not a single still picture".into());
    }
    let (step, grey, alpha) = match frame.color_type {
        png::ColorType::Grayscale => (1, true, None),
        png::ColorType::GrayscaleAlpha => (2, true, Some(1)),
        png::ColorType::Rgb => (3, false, None),
        png::ColorType::Rgba => (4, false, Some(3)),
        png::ColorType::Indexed => return Err("its palette could not be read".into()),
    };
    let mut grid = Grid::new(h, w, OCEAN);
    let mut off_palette = 0;
    let mut strays: BTreeMap<[u8; 3], (usize, i8)> = BTreeMap::new();
    // pictures are mostly runs of one colour: the last pixel's answer is kept
    let mut last: Option<([u8; 3], (i8, bool))> = None;
    for r in 0..h {
        let row = &buf[r * frame.line_size..];
        for c in 0..w {
            let px = &row[c * step..(c + 1) * step];
            if alpha.is_some_and(|a| px[a] < 128) { continue; }
            let p = if grey { [px[0]; 3] } else { [px[0], px[1], px[2]] };
            let (t, exact) = match last {
                Some((q, known)) if q == p => known,
                _ => { let known = nearest(p); last = Some((p, known)); known }
            };
            grid.v[r * w + c] = t;
            if !exact {
                off_palette += 1;
                if strays.len() < STRAYS_KEPT || strays.contains_key(&p) { strays.entry(p).or_insert((0, t)).0 += 1; }
            }
        }
    }
    // the commonest first, and of two as common the darker: an order no two builds can differ on
    let mut strays: Vec<Stray> = strays.into_iter().map(|(colour, (pixels, kind))| Stray { colour, pixels, kind }).collect();
    strays.sort_by(|a, b| b.pixels.cmp(&a.pixels).then(a.colour.cmp(&b.colour)));
    strays.truncate(STRAYS_TOLD);
    Ok(Land { grid, off_palette, strays })
}

/// A land as a PNG, one pixel to a cell, each kind in its colour. A cell that holds no kind of land is drawn as sea.
/// The picture carries the seven colours as its palette, so a paint program that keeps to a picture's palette paints
/// in exactly the colours that are read back.
pub fn write_png(terrain: &Grid<i8>) -> Result<Vec<u8>, String> {
    let unwritten = |e: png::EncodingError| format!("the land could not be made a picture ({e})");
    let mut out = Vec::new();
    let mut enc = png::Encoder::new(&mut out, terrain.w as u32, terrain.h as u32);
    enc.set_color(png::ColorType::Indexed);
    enc.set_depth(png::BitDepth::Eight);
    enc.set_palette(PALETTE.iter().flatten().copied().collect::<Vec<u8>>());
    let mut wr = enc.write_header().map_err(unwritten)?;
    let data: Vec<u8> = terrain.v.iter().map(|&t| kind(t) as u8).collect();
    wr.write_image_data(&data).map_err(unwritten)?;
    wr.finish().map_err(unwritten)?;
    Ok(out)
}

/// The place of a cell's terrain among the seven kinds: sea, for a cell that holds none of them.
fn kind(t: i8) -> usize {
    if (0..LETTERS.len() as i8).contains(&t) { t as usize } else { OCEAN as usize }
}

/// A land from a grid of letters, one line to a row and every row the same width. Capital letters are read as small
/// ones, and blank lines after the last row are passed over.
pub fn read_text(text: &str) -> Result<Grid<i8>, String> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    // The size first, and the rows counted before any is kept: a grid with one very long row and very many short ones,
    // or of nothing but millions of empty lines, must not be given room. The rows end at the last line that is not blank.
    let mut h = 0;
    for (n, line) in text.lines().enumerate() { if !line.trim_end().is_empty() { h = n + 1; } }
    if h == 0 { return Err("it is empty".into()); }
    let w = text.lines().next().map_or(0, |first| first.trim_end().chars().count());
    sized(h, w)?;
    let rows: Vec<&str> = text.lines().take(h).map(str::trim_end).collect();
    let mut v = Vec::with_capacity(rows.len() * w);
    for (r, line) in rows.iter().enumerate() {
        let got = line.chars().count();
        if got != w {
            return Err(format!("row {} is {got} cells wide and the first row is {w}: every row of a land is the same width", r + 1));
        }
        for (c, ch) in line.chars().enumerate() {
            let Some(t) = LETTERS.iter().position(|&l| l == ch.to_ascii_lowercase()) else {
                return Err(format!("row {}, column {}: {ch:?} is no kind of land (sea is ~, plains ., forest f, hills h, mountain ^, swamp s, desert d)", r + 1, c + 1));
            };
            v.push(t as i8);
        }
    }
    Ok(Grid { h: rows.len(), w, v })
}

/// A land as a grid of letters, one line to a row.
pub fn write_text(terrain: &Grid<i8>) -> String {
    let mut out = String::with_capacity((terrain.w + 1) * terrain.h);
    for r in 0..terrain.h {
        out.extend((0..terrain.w).map(|c| LETTERS[kind(terrain.at(r, c))]));
        out.push('\n');
    }
    out
}

/// The mark of a land in a world's record: sixteen hex digits over its height, its width and every cell. It is of
/// the cells and not of any file, so the same land saved by another program, or as letters, has the same mark.
pub fn cells_hash(terrain: &Grid<i8>) -> String {
    let mut b = Vec::with_capacity(16 + terrain.v.len());
    b.extend_from_slice(&(terrain.h as u64).to_le_bytes());
    b.extend_from_slice(&(terrain.w as u64).to_le_bytes());
    b.extend(terrain.v.iter().map(|&t| t as u8));
    format!("{:016x}", world::snapshot::checksum(&b))
}

/// `n` of a thing, in words: "1 isle", "3 isles".
fn some(n: usize, one: &str) -> String {
    if n == 1 { format!("1 {one}") } else { format!("{n} {one}s") }
}

/// Where land touches other land only at a corner and is a landmass apart from it there: how many such places, and
/// the first, as the cells across and down from the top left to the corner the four cells share. Land is joined edge
/// to edge, so a line one pixel wide drawn on the slant is a string of isles. Two lands that meet at a corner and
/// are joined somewhere else are one landmass, and that corner is not counted.
fn corners(kept: &Grid<i8>) -> (usize, Option<(usize, usize)>) {
    let land = Grid { h: kept.h, w: kept.w, v: kept.v.iter().map(|&t| t != OCEAN).collect::<Vec<bool>>() };
    let (lab, _) = label(&land);
    let (mut n, mut first) = (0, None);
    for r in 1..kept.h {
        for c in 1..kept.w {
            // the four cells about a corner: two of them of different landmasses face each other across it, and the
            // other two are sea, or they would have joined them
            let (a, b, x, y) = (lab.at(r - 1, c - 1), lab.at(r, c), lab.at(r - 1, c), lab.at(r, c - 1));
            if (a >= 0 && b >= 0 && a != b) || (x >= 0 && y >= 0 && x != y) {
                n += 1;
                first.get_or_insert((c, r));
            }
        }
    }
    (n, first)
}

/// The share of a picture's pixels past which colours that are no kind's own are taken for the work of a soft brush or
/// of smoothing, and the report says how to draw without them: more than one pixel in fifty.
const SOFT_ONE_IN: usize = 50;

/// What a land is, told before a world is founded on it, a sentence to a line: its size first, then what about it
/// will shape the world in a way its maker may not expect (no land at all, or no continent), how much of it is land
/// and in how many landmasses, where land meets land only at a corner, what the rim of sea took, and which colours
/// were read as the nearest kind. The new-world form says the size in its own words and shows as many of the lines
/// after the first as it has room for, which is why the warnings come before the counts.
pub fn report(land: &Land) -> Vec<String> {
    let kept = rimmed(&land.grid);
    let cells = kept.v.len().max(1);
    let ground = kept.v.iter().filter(|&&t| t != OCEAN).count();
    let [continents, great, isles] = landmasses(&kept);
    let mut out = vec![format!("The land is {} x {} cells.", kept.w, kept.h)];
    if ground == 0 {
        out.push("There is no land in it, so nobody can live there.".into());
    } else if continents == 0 {
        out.push(format!("None of its land is a continent ({CONTINENT} cells joined edge to edge), so the peoples begin on its largest lands instead."));
    }
    out.push(format!("{}% of it is land: {}, {} and {}.", (ground * 100 + cells / 2) / cells,
                     some(continents, "continent"), some(great, "great isle"), some(isles, "isle")));
    if let (n, Some((across, down))) = corners(&kept) {
        out.push(format!("At {} land touches other land only at a corner, and the two are lands apart there: join them along an edge to make them one ({}{across} cells across and {down} down from the top left).",
                         some(n, "place"), if n == 1 { "" } else { "the first is " }));
    }
    let drowned = land.grid.v.iter().zip(&kept.v).filter(|&(&was, &is)| was != is && kind(was) != OCEAN as usize).count();
    if drowned > 0 {
        out.push(format!("{} of land within two of the edge {} made sea: every world is rimmed with sea.", some(drowned, "cell"), if drowned == 1 { "was" } else { "were" }));
    }
    if land.off_palette > 0 {
        let told: Vec<String> = land.strays.iter().map(|s| format!("#{:02x}{:02x}{:02x} as {} ({})", s.colour[0], s.colour[1], s.colour[2], TERRAIN_WORDS[kind(s.kind)], s.pixels)).collect();
        let rest = land.off_palette - land.strays.iter().map(|s| s.pixels).sum::<usize>();
        out.push(format!("{} {} not exactly a land's colour and took the nearest: {}{}.", some(land.off_palette, "pixel"), if land.off_palette == 1 { "was" } else { "were" },
                         told.join(", "), if rest > 0 { format!(", and {rest} of other colours") } else { String::new() }));
        if land.off_palette * SOFT_ONE_IN > land.grid.v.len() {
            out.push(format!("That is more than one pixel in {SOFT_ONE_IN}, as a soft brush or smoothing (anti-aliasing) leaves: a hard-edged pencil keeps every edge where it was drawn."));
        }
    }
    if isles > 200 {
        out.push(format!("Each of its {isles} isles is a land of its own, with a name."));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::TERRAIN_COLORS;
    use world::tables::{DESERT, FOREST, HILLS, MOUNTAIN, PLAINS, SWAMP};

    /// A land with every kind in it, each many times over.
    fn patchwork(h: usize, w: usize) -> Grid<i8> {
        let mut g = Grid::new(h, w, OCEAN);
        for r in 0..h { for c in 0..w { g.set(r, c, ((r * 3 + c * 5 + (r * c) % 4) % 7) as i8); } }
        g
    }

    /// A PNG of the given kind, for reading back.
    fn picture(color: png::ColorType, depth: png::BitDepth, w: u32, h: u32, data: &[u8], palette: Option<&[u8]>) -> Vec<u8> {
        let mut out = Vec::new();
        let mut enc = png::Encoder::new(&mut out, w, h);
        enc.set_color(color);
        enc.set_depth(depth);
        if let Some(p) = palette { enc.set_palette(p.to_vec()); }
        let mut wr = enc.write_header().unwrap();
        wr.write_image_data(data).unwrap();
        wr.finish().unwrap();
        out
    }

    /// What was said in refusing a file. (A land has no `Debug`, so `unwrap_err` will not do.)
    fn refusal<T>(r: Result<T, String>) -> String {
        match r { Err(e) => e, Ok(_) => panic!("what should have been refused was taken") }
    }

    fn scratch(tag: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("ageforge-land-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn the_seven_kinds_have_seven_colours_and_seven_letters() {
        for a in 0..7 {
            for b in a + 1..7 {
                assert_ne!(PALETTE[a], PALETTE[b], "kinds {a} and {b} are drawn alike");
                assert_ne!(LETTERS[a], LETTERS[b]);
            }
            assert_eq!(nearest(PALETTE[a]), (a as i8, true));
            assert_eq!(LETTERS[a], LETTERS[a].to_ascii_lowercase(), "a capital letter would never be read back");
        }
        assert_eq!((OCEAN, PLAINS, FOREST, HILLS, MOUNTAIN, SWAMP, DESERT), (0, 1, 2, 3, 4, 5, 6), "the letters and colours are in this order");
        // A land exported from a world looks like that world's map. If the map's colours are changed, leave `PALETTE`
        // as it is (the lands people have drawn are in its colours) and take this line away.
        assert_eq!(PALETTE, TERRAIN_COLORS, "the map is no longer drawn in the colours lands are drawn in");
    }

    #[test]
    fn a_land_goes_to_a_picture_and_back() {
        let g = patchwork(21, 34);
        for t in 0..7 { assert!(g.v.contains(&t), "the patchwork has no {t}"); }
        let land = read_png(&write_png(&g).unwrap()).unwrap();
        assert_eq!((land.grid.h, land.grid.w, land.off_palette), (21, 34, 0));
        assert!(land.grid.v == g.v, "the picture reads back as another land");
        // a cell that holds no kind of land is drawn as sea
        let mut odd = g.clone();
        odd.set(3, 3, 9);
        odd.set(4, 4, -2);
        let back = read_png(&write_png(&odd).unwrap()).unwrap().grid;
        assert_eq!((back.at(3, 3), back.at(4, 4), back.at(5, 5)), (OCEAN, OCEAN, g.at(5, 5)));
    }

    #[test]
    fn a_land_goes_to_letters_and_back() {
        let g = patchwork(18, 40);
        let text = write_text(&g);
        assert_eq!(text.lines().count(), 18);
        assert!(text.lines().all(|l| l.chars().count() == 40));
        assert!(read_text(&text).unwrap().v == g.v);
        // as a Windows editor saves it, with capitals and blank lines after
        let windows = format!("\u{feff}{}\r\n\r\n", text.to_uppercase().replace('\n', "\r\n"));
        let back = read_text(&windows).unwrap();
        assert_eq!((back.h, back.w), (18, 40));
        assert!(back.v == g.v);
        let first = text.lines().next().unwrap();
        assert!(first.chars().all(|ch| LETTERS.contains(&ch)));
    }

    #[test]
    fn a_colour_that_is_no_kinds_own_takes_the_nearest_and_is_counted() {
        let (w, h) = (16u32, 16u32);
        let mut data: Vec<u8> = (0..w * h).flat_map(|_| PALETTE[PLAINS as usize]).collect();
        // one pixel a shade off the forest's green, one a shade off the desert's sand, one of the mountain's own grey
        let near = |t: i8| PALETTE[t as usize].map(|x| x + 3);
        data[0..3].copy_from_slice(&near(FOREST));
        data[3..6].copy_from_slice(&near(DESERT));
        data[6..9].copy_from_slice(&PALETTE[MOUNTAIN as usize]);
        let land = read_png(&picture(png::ColorType::Rgb, png::BitDepth::Eight, w, h, &data, None)).unwrap();
        assert_eq!((land.grid.at(0, 0), land.grid.at(0, 1), land.grid.at(0, 2), land.grid.at(0, 3)), (FOREST, DESERT, MOUNTAIN, PLAINS));
        assert_eq!(land.off_palette, 2);
        // each such colour is told with its count and what it was read as, the darker first of two as common
        assert_eq!(land.strays, vec![Stray { colour: near(FOREST), pixels: 1, kind: FOREST }, Stray { colour: near(DESERT), pixels: 1, kind: DESERT }]);
        // only the commonest are told one by one, and the count is still of all of them
        let noisy: Vec<u8> = (0..w * h).flat_map(|i| [(i % 7) as u8 * 30 + 1, 3, if i < 100 { 250 } else { (i % 11) as u8 }]).collect();
        let land = read_png(&picture(png::ColorType::Rgb, png::BitDepth::Eight, w, h, &noisy, None)).unwrap();
        assert_eq!((land.off_palette, land.strays.len()), ((w * h) as usize, STRAYS_TOLD));
        assert!(land.strays.windows(2).all(|p| p[0].pixels >= p[1].pixels));
        let lines = report(&land);
        assert!(lines.iter().any(|l| l.starts_with("256 pixels were not exactly a land's colour") && l.contains(" of other colours.")), "{lines:?}");
    }

    #[test]
    fn a_land_is_told_before_a_world_is_founded_on_it() {
        // a continent of 60 x 30, an isle of nine cells, and a strip of land along the top edge
        let mut g = Grid::new(68, 120, OCEAN);
        for r in 20..50 { for c in 30..90 { g.set(r, c, PLAINS); } }
        for r in 5..8 { for c in 5..8 { g.set(r, c, FOREST); } }
        for c in 40..50 { g.set(0, c, HILLS); }
        let lines = report(&Land { grid: g.clone(), off_palette: 0, strays: vec![] });
        assert_eq!(lines, vec!["The land is 120 x 68 cells.".to_string(), "22% of it is land: 1 continent, 0 great isles and 1 isle.".to_string(),
                               "10 cells of land within two of the edge were made sea: every world is rimmed with sea.".to_string()]);
        // one stray pixel, one cell drowned
        let mut one = Grid::new(16, 16, OCEAN);
        one.set(8, 8, PLAINS);
        one.set(1, 8, PLAINS);
        let lines = report(&Land { grid: one, off_palette: 1, strays: vec![Stray { colour: [1, 2, 255], pixels: 1, kind: OCEAN }] });
        // what its maker may not expect comes straight after the size, where a note with little room still has it
        assert_eq!(lines[0], "The land is 16 x 16 cells.");
        assert!(lines[1].starts_with("None of its land is a continent (1500 cells"), "{}", lines[1]);
        assert_eq!(lines[2], "0% of it is land: 0 continents, 0 great isles and 1 isle.");
        assert_eq!(lines[3], "1 cell of land within two of the edge was made sea: every world is rimmed with sea.");
        assert_eq!(lines[4], "1 pixel was not exactly a land's colour and took the nearest: #0102ff as sea (1).");
        // nothing but sea, and a land of specks
        let lines = report(&Land { grid: Grid::new(16, 16, OCEAN), off_palette: 0, strays: vec![] });
        assert_eq!(lines[1], "There is no land in it, so nobody can live there.");
        let mut specks = Grid::new(68, 120, OCEAN);
        for r in (4..64).step_by(2) { for c in (4..116).step_by(2) { specks.set(r, c, PLAINS); } }
        let lines = report(&Land { grid: specks, off_palette: 0, strays: vec![] });
        assert!(lines.iter().any(|l| l.starts_with("Each of its 1680 isles is a land of its own")), "{lines:?}");
        assert!(!lines.iter().any(|l| l.contains("only at a corner")), "specks two cells apart touch nowhere: {lines:?}");
    }

    /// Land joined only at a corner is two lands, which a hand drawing a coast on the slant does not expect: the
    /// report counts the places and says where the first is. A corner between lands that are joined somewhere else
    /// parts nothing and is not counted, and nor is one the rim of sea has drowned.
    #[test]
    fn land_that_meets_land_only_at_a_corner_is_told() {
        let told = |g: &Grid<i8>| report(&Land { grid: g.clone(), off_palette: 0, strays: vec![] }).into_iter().find(|l| l.contains("only at a corner"));
        // a line one cell wide on the slant: five cells, five isles, four corners
        let mut slant = Grid::new(16, 16, OCEAN);
        for i in 0..5 { slant.set(4 + i, 6 + i, PLAINS); }
        assert_eq!(corners(&slant), (4, Some((7, 5))));
        assert_eq!(told(&slant).as_deref(), Some("At 4 places land touches other land only at a corner, and the two are lands apart there: join them along an edge to make them one (the first is 7 cells across and 5 down from the top left)."));
        assert!(report(&Land { grid: slant.clone(), off_palette: 0, strays: vec![] }).iter().any(|l| l.ends_with("0 continents, 0 great isles and 5 isles.")));
        // the slant the other way, and one corner alone
        let mut other = Grid::new(16, 16, OCEAN);
        other.set(5, 9, FOREST);
        other.set(6, 8, HILLS);
        assert_eq!(corners(&other), (1, Some((9, 6))));
        assert_eq!(told(&other).as_deref(), Some("At 1 place land touches other land only at a corner, and the two are lands apart there: join them along an edge to make them one (9 cells across and 6 down from the top left)."));
        // a ring of land round a lake of one cell: its corners face each other across sea and are one land all the same
        let mut ring = Grid::new(16, 16, OCEAN);
        for (r, c) in [(5, 6), (6, 5), (6, 7), (7, 6)] { ring.set(r, c, PLAINS); }
        assert_eq!(corners(&ring).0, 4, "four cells about a lake, joined nowhere, are four lands");
        for (r, c) in [(5, 5), (5, 7), (7, 5), (7, 7)] { ring.set(r, c, PLAINS); }
        assert_eq!(corners(&ring), (0, None), "a ring joined edge to edge is one land");
        assert_eq!(told(&ring), None);
        // joined along an edge the two are one, and a corner within the rim of sea is of no land at all
        other.set(5, 8, PLAINS);
        assert_eq!(corners(&other), (0, None));
        let mut edge = Grid::new(16, 16, OCEAN);
        edge.set(0, 0, PLAINS);
        edge.set(1, 1, PLAINS);
        assert_eq!(told(&edge), None, "land the rim of sea took was counted");
        // and a land with nothing at a corner says nothing of corners
        let mut block = Grid::new(16, 16, OCEAN);
        for r in 4..9 { for c in 4..9 { block.set(r, c, PLAINS); } }
        assert_eq!(told(&block), None);
    }

    /// Past one pixel in fifty that is no kind's own colour, the report says what leaves them and how to draw without
    /// them; a stray pixel or two is only counted.
    #[test]
    fn a_picture_drawn_with_a_soft_brush_is_told_how_to_draw_without_one() {
        let soft = |pixels: usize| report(&Land { grid: Grid::new(20, 50, OCEAN), off_palette: pixels, strays: vec![] }).into_iter().any(|l| l.contains("a soft brush or smoothing"));
        // a thousand pixels: twenty is one in fifty, and twenty-one is past it
        assert!(!soft(0) && !soft(1) && !soft(20), "a few stray pixels were taken for a soft brush");
        assert!(soft(21) && soft(1000));
    }

    #[test]
    fn pictures_of_every_sort_are_read() {
        let (w, h) = (16u32, 16u32);
        let n = (w * h) as usize;
        // a palette of the seven colours, a pixel an index
        let palette: Vec<u8> = PALETTE.iter().flatten().copied().collect();
        let idx: Vec<u8> = (0..n).map(|i| (i % 7) as u8).collect();
        let land = read_png(&picture(png::ColorType::Indexed, png::BitDepth::Eight, w, h, &idx, Some(&palette))).unwrap();
        assert!(land.grid.v.iter().enumerate().all(|(i, &t)| t == (i % 7) as i8));
        assert_eq!(land.off_palette, 0);
        // greys: no kind is a grey, so each takes the nearest and every pixel is counted
        let greys: Vec<u8> = (0..n).map(|i| if i % 2 == 0 { 20 } else { 235 }).collect();
        let land = read_png(&picture(png::ColorType::Grayscale, png::BitDepth::Eight, w, h, &greys, None)).unwrap();
        assert_eq!((land.grid.at(0, 0), land.grid.at(0, 1)), (nearest([20; 3]).0, nearest([235; 3]).0));
        assert_eq!(land.off_palette, n);
        // see-through pixels are sea, whatever colour lies under them, and are not counted
        let mut rgba: Vec<u8> = (0..n).flat_map(|_| { let c = PALETTE[HILLS as usize]; [c[0], c[1], c[2], 255] }).collect();
        rgba[3] = 0;
        rgba[7] = 127;
        rgba[11] = 128;
        let land = read_png(&picture(png::ColorType::Rgba, png::BitDepth::Eight, w, h, &rgba, None)).unwrap();
        assert_eq!((land.grid.at(0, 0), land.grid.at(0, 1), land.grid.at(0, 2), land.grid.at(0, 3)), (OCEAN, OCEAN, HILLS, HILLS));
        assert_eq!(land.off_palette, 0);
        // sixteen bits a sample: the high byte is the colour
        let deep: Vec<u8> = (0..n).flat_map(|_| PALETTE[SWAMP as usize].into_iter().flat_map(|x| [x, x])).collect();
        let land = read_png(&picture(png::ColorType::Rgb, png::BitDepth::Sixteen, w, h, &deep, None)).unwrap();
        assert!(land.grid.v.iter().all(|&t| t == SWAMP));
        assert_eq!(land.off_palette, 0);
    }

    #[test]
    fn a_land_too_small_or_too_large_is_refused() {
        let plains = |w: u32, h: u32| picture(png::ColorType::Grayscale, png::BitDepth::Eight, w, h, &vec![0; (w * h) as usize], None);
        for (w, h) in [(15, 16), (16, 15), (4097, 16), (16, 4097), (1, 1)] {
            let e = read_png(&plains(w, h)).err().unwrap_or_else(|| panic!("a land of {w} x {h} was taken"));
            assert!(e.contains(&format!("{w} x {h}")) && e.contains("16 to 4096"), "{e}");
        }
        assert!(read_png(&plains(16, 16)).is_ok());
        assert!(read_png(&plains(4096, 16)).is_ok());
        let row = "~".repeat(16);
        let text = |rows: usize| format!("{row}\n").repeat(rows);
        assert!(read_text(&text(16)).is_ok());
        assert!(refusal(read_text(&text(15))).contains("16 x 15"));
        assert!(refusal(read_text(&"~~~\n".repeat(16))).contains("3 x 16"));
    }

    #[test]
    fn what_is_no_land_is_refused_and_the_reason_given() {
        assert!(refusal(read_png(b"not a picture at all")).contains("not a picture"));
        assert!(read_png(&[]).is_err());
        let whole = write_png(&patchwork(16, 16)).unwrap();
        assert!(refusal(read_png(&whole[..whole.len() / 2])).contains("not a picture"));
        assert!(refusal(read_text("")).contains("empty"));
        assert!(refusal(read_text("\n\n\n")).contains("empty"));
        let row = "~".repeat(16);
        let mut rows = vec![row.clone(); 16];
        rows[4] = "~".repeat(15);
        let e = refusal(read_text(&rows.join("\n")));
        assert!(e.contains("row 5 is 15 cells wide") && e.contains("16"), "{e}");
        rows[4] = format!("{}x{}", "~".repeat(6), "~".repeat(9));
        let e = refusal(read_text(&rows.join("\n")));
        assert!(e.contains("row 5, column 7") && e.contains("'x'"), "{e}");
    }

    #[test]
    fn a_land_is_read_from_a_file_by_its_ending() {
        let dir = scratch("read");
        let g = patchwork(16, 24);
        std::fs::write(dir.join("land.png"), write_png(&g).unwrap()).unwrap();
        std::fs::write(dir.join("LAND.PNG"), write_png(&g).unwrap()).unwrap();
        std::fs::write(dir.join("land.txt"), write_text(&g)).unwrap();
        std::fs::write(dir.join("land.jpg"), b"x").unwrap();
        std::fs::write(dir.join("bad.png"), write_text(&g)).unwrap();
        for name in ["land.png", "LAND.PNG", "land.txt"] {
            let land = read(&dir.join(name)).unwrap_or_else(|e| panic!("{name}: {e}"));
            assert!(land.grid.v == g.v && land.off_palette == 0, "{name}");
        }
        for name in ["land.jpg", "land", "bad.png", "missing.png", "missing.txt"] {
            let path = dir.join(name);
            let e = read(&path).err().unwrap_or_else(|| panic!("{name} was read as a land"));
            assert!(e.contains(&path.display().to_string()), "the refusal does not name the file: {e}");
        }
        assert!(refusal(read(&dir.join("land.jpg"))).contains(".png"));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// Only a file of its own is read as a land. A folder is refused for what it is, and so is a pipe, which says it
    /// holds nothing and then never ends: the form reads the land in its box as the path is typed, and would wait on
    /// one for ever. Bytes that are not text are no grid of letters.
    #[test]
    fn what_is_not_a_file_is_refused_without_being_read() {
        let dir = scratch("notfile");
        std::fs::create_dir_all(dir.join("folder.png")).unwrap();
        assert!(refusal(read(&dir.join("folder.png"))).contains("is not a file"));
        #[cfg(unix)]
        {
            let pipe = dir.join("pipe.txt");
            // where there is no mkfifo there is no pipe to be given, and nothing to try
            if std::process::Command::new("mkfifo").arg(&pipe).status().is_ok_and(|s| s.success()) {
                assert!(refusal(read(&pipe)).contains("is not a file"));
            }
        }
        std::fs::write(dir.join("bytes.txt"), [0xffu8, 0xfe, 0x00, 0x41]).unwrap();
        assert!(refusal(read(&dir.join("bytes.txt"))).contains("is not text"));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// A picture that moves is not a land: it is refused, never read as its first frame without a word.
    #[test]
    fn a_picture_that_moves_is_refused() {
        let (w, h) = (16u32, 16u32);
        let frame: Vec<u8> = (0..w * h).flat_map(|_| PALETTE[PLAINS as usize]).collect();
        let mut out = Vec::new();
        let mut enc = png::Encoder::new(&mut out, w, h);
        enc.set_color(png::ColorType::Rgb);
        enc.set_depth(png::BitDepth::Eight);
        enc.set_animated(2, 0).unwrap();
        let mut wr = enc.write_header().unwrap();
        wr.write_image_data(&frame).unwrap();
        wr.write_image_data(&frame).unwrap();
        wr.finish().unwrap();
        assert!(refusal(read_png(&out)).contains("not a single still picture"));
        // the same pixels as one still picture are a land
        assert!(read_png(&picture(png::ColorType::Rgb, png::BitDepth::Eight, w, h, &frame, None)).is_ok());
        // and so is a picture saved as a moving one with a single frame, as some programs save every picture
        let mut one = Vec::new();
        let mut enc = png::Encoder::new(&mut one, w, h);
        enc.set_color(png::ColorType::Rgb);
        enc.set_depth(png::BitDepth::Eight);
        enc.set_animated(1, 0).unwrap();
        let mut wr = enc.write_header().unwrap();
        wr.write_image_data(&frame).unwrap();
        wr.finish().unwrap();
        assert!(read_png(&one).is_ok(), "a moving picture of one frame is a still picture");
    }

    /// The rows of a grid end at its last line that is not blank, and a blank line among them is a row: millions of
    /// empty lines are no land, and a grid with any number of them after it is still read. This pins what is read,
    /// not the room the reading takes.
    #[test]
    fn the_rows_of_a_grid_end_at_its_last_line_that_is_not_blank() {
        assert!(refusal(read_text(&"\n".repeat(3_000_000))).contains("empty"));
        let e = refusal(read_text(&format!("~\n{}", "\n".repeat(3_000_000))));
        assert!(e.contains("cells a side") && e.contains("1 x 1"), "{e}");
        let row = "~".repeat(16);
        let grid = format!("{row}\n").repeat(16);
        // blank lines after the last row are passed over, however many
        assert!(read_text(&format!("{grid}{}", "\n".repeat(1000))).is_ok());
        assert!(read_text(&format!("{grid}   \n\t\n")).is_ok());
        // one among the rows is a row of no cells
        let e = refusal(read_text(&format!("{row}\n\n{}", format!("{row}\n").repeat(15))));
        assert!(e.contains("row 2 is 0 cells wide"), "{e}");
    }

    #[test]
    fn the_mark_of_a_land_is_of_its_cells_and_its_shape() {
        let g = patchwork(16, 32);
        let mark = cells_hash(&g);
        assert_eq!(mark.len(), 16);
        assert!(mark.chars().all(|ch| ch.is_ascii_hexdigit() && !ch.is_ascii_uppercase()));
        assert_eq!(mark, cells_hash(&g.clone()));
        // the same land through a picture and through letters
        assert_eq!(mark, cells_hash(&read_png(&write_png(&g).unwrap()).unwrap().grid));
        assert_eq!(mark, cells_hash(&read_text(&write_text(&g)).unwrap()));
        // one cell changed, and the same cells in another shape
        let mut other = g.clone();
        other.set(7, 7, (g.at(7, 7) + 1) % 7);
        assert_ne!(mark, cells_hash(&other));
        assert_ne!(mark, cells_hash(&Grid { h: 32, w: 16, v: g.v.clone() }));
    }

    /// A grid whose first row is far too long is refused for its size before any room is made for it.
    #[test]
    fn a_grid_too_wide_is_refused_before_it_is_read() {
        let Err(e) = read_text(&format!("{}\n{}", "~".repeat(5000), "~\n".repeat(5000))) else { panic!("a grid 5000 wide was read") };
        assert!(e.contains("cells a side") && e.contains("5000 x 5001"), "{e}");
    }
}
