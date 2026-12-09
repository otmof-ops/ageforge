//! The new-world form. It asks for a name, a seed and a size (one of the three sizes, or Custom with a width and a
//! height), a preset, a land of your own (a file, optional) and the years of history to run before play; then every
//! setting in `world::settings::FIELDS`, under its heading from `GROUPS`; then a line saying how many settings differ
//! from a plain world, and Create, Defaults and Cancel.
//!
//! What a change does to the form (`changed`, `defaults`) and what the form founds (`made`) take its controls and
//! nothing else, so they are tested without a terminal. Nothing about a setting is written here: its label, its
//! heading, what it may be and how it is read all come from core.

use std::path::PathBuf;

use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::Frame;
use serde_json::{json, Value};
use world::settings::{self, Field, Kind, WorldSettings, FIELDS, GROUPS};
use world::tables::PEOPLES;

use super::{button_row, notify, parts, scroll_form, App, FormRow, Modal};
use crate::kit::*;
use crate::session::{Founding, Session, SIZES};

/// The size choice after the three of `SIZES`: a width and a height typed in.
const CUSTOM: usize = SIZES.len();
/// The size the form opens on (Standard).
const FIRST_SIZE: usize = 1;
/// The least and the most cells a side of a world sized by hand may have. The command line takes 16 to 4096; the
/// form keeps to sizes that found in seconds and draw well. A land file may be smaller or narrower, since its size is
/// its own, but not wider than the most.
const SIDE: (usize, usize) = (64, 1600);
/// The most years of history the form runs before play.
const MOST_YEARS: i64 = 5000;
/// Above this many cells a side, the form warns that the world is slow to found and its century maps are large.
const LARGE_SIDE: usize = 1024;
/// The preset's choice for settings that are no preset's.
const CUSTOM_PRESET: &str = "custom";
/// The name of a world whose name box was left blank, as the box says.
const UNNAMED: &str = "Untitled World";
/// Where the form keeps what the land file was found to be when its box last changed. It is no control: it is never
/// in the Tab order and never has the focus.
const LAND_NOTE: &str = "note:land";
/// The most lines the note under the land box takes. A note longer than these is cut at the last, which then ends in
/// "..." (`fold`), so a cut note is never read as a whole one. What a land's maker may not expect comes first in it
/// (`landfile::report`).
const NOTE_LINES: usize = 6;
/// The most lines a label takes above its control. Side by side in a narrow window the longest labels (a setting's
/// name with what it may be) need two or three.
const LABEL_LINES: usize = 3;
/// The most characters a world's name may have. Its folder is named after it, and a folder's name has its own limit.
const NAME_MOST: usize = 80;
/// Where the form keeps the mark of the land (`landfile::cells_hash`) as it was when the note under its box was
/// written, or nothing when no land could be read then. Like the note, it is no control.
const LAND_MARK: &str = "note:land:mark";

/// A world as the form describes it: its name, its founding, the years to run before play, how many pixels of its land
/// file were not exactly a colour of the palette, and the settings a land of its own left out of the founding (their
/// keys; `WorldSettings::on_given_land`).
///
/// `land_changed` says that the land file read for the founding is not the land the note under its box describes:
/// the file was written again after the form last read it.
pub(super) struct Made { name: String, founding: Founding, years: i64, off_palette: usize, left_out: Vec<&'static str>, land_changed: bool }

/// The file a path typed into the land box names. A path is read from the folder the game was started in, and one
/// that begins `~/` from the player's home folder, as a shell would read it (`HOME`, or `USERPROFILE` where there is
/// no `HOME`, as on Windows, where `~\` is read the same way).
fn land_path(typed: &str) -> PathBuf {
    let home = ["HOME", "USERPROFILE"].into_iter().find_map(|k| std::env::var_os(k).filter(|h| !h.is_empty()));
    land_path_from(typed, home.map(PathBuf::from))
}

/// Whether the first row's four controls stand side by side in a form `width` columns wide: only where each
/// drop-down then shows the longest size and the longest preset whole. In a narrower form they stand two by two.
fn first_row_wide(width: u16) -> bool {
    let longest = SIZES.iter().map(|s| s.0).chain(settings::PRESETS.iter().map(|p| p.1)).map(|l| l.chars().count()).max().unwrap_or(0) as u16;
    // a drop-down takes six columns beside its text: its sides, the space within them and its arrow
    parts(Rect { x: 0, y: 0, width, height: 1 }, 4)[0].width >= longest + 6
}

fn land_path_from(typed: &str, home: Option<PathBuf>) -> PathBuf {
    let t = typed.trim();
    let rest = t.strip_prefix("~/").or_else(|| if cfg!(windows) { t.strip_prefix("~\\") } else { None });
    match (rest, home) {
        (Some(rest), Some(home)) => home.join(rest),
        _ => PathBuf::from(t),
    }
}

/// The control of a setting: a drop-down of its three words, or a box for its number.
fn control_id(f: &Field) -> String {
    match f.kind { Kind::Words(_) => format!("set:{}", f.key), _ => format!("in:set:{}", f.key) }
}

/// The box of one people in a setting of the four peoples.
fn seat_id(f: &Field, i: usize) -> String { format!("in:set:{}:{i}", f.key) }

/// True for the id of a setting's control.
fn is_setting(id: &str) -> bool { id.starts_with("set:") || id.starts_with("in:set:") }

/// Set a drop-down to the choice whose value is `v`, or to none when it has no such choice.
fn choose(u: &mut Ui, id: &str, v: &Value) {
    if let Some(s) = u.selects.get_mut(id) { s.sel = s.opts.iter().position(|o| o.1 == *v); }
}

/// Show `s` in the settings' controls: a word in its drop-down, a number in its box as a player reads it, the four
/// peoples one to a box.
fn put(u: &mut Ui, s: &WorldSettings) {
    for f in &FIELDS {
        match f.kind {
            Kind::Words(words) => {
                let opts = words.iter().map(|w| (w.to_string(), json!(w), String::new())).collect();
                u.selects.insert(control_id(f), Select::new(f.label, opts).with(s.get(f.key).unwrap_or(Value::Null)));
            }
            Kind::Whole { .. } => u.set_input(&control_id(f), &s.text(f.key)),
            Kind::Peoples { .. } => {
                let each = s.get(f.key).and_then(|v| v.as_array().cloned()).unwrap_or_default();
                for (i, n) in each.iter().enumerate() { u.set_input(&seat_id(f, i), &n.to_string()); }
            }
        }
    }
}

/// The presets as the preset drop-down offers them, each with what it changes, and Custom last.
fn preset_opts() -> Vec<(String, Value, String)> {
    settings::PRESETS.iter().map(|p| {
        let told = settings::preset(p.0).map(|s| s.told().join("; ")).unwrap_or_default();
        let help = if told.is_empty() { "the world as it has always been founded".to_string() } else { told };
        (p.1.to_string(), json!(p.0), help)
    }).chain(std::iter::once(("Custom".to_string(), json!(CUSTOM_PRESET), "the settings as they stand below".to_string()))).collect()
}

/// The form as it opens: an unnamed world of seed 1, the Standard size, the Standard preset, no land of its own, no
/// years of history, and every setting as a plain world has it.
fn form() -> Ui {
    let mut u = Ui::default();
    u.set_input("in:name", "");
    u.set_input("in:seed", "1");
    let sizes = SIZES.iter().enumerate().map(|(i, s)| (s.0.to_string(), json!(i), String::new()))
        .chain(std::iter::once(("Custom".to_string(), json!(CUSTOM), format!("a width and a height of your own, {} to {} a side", SIDE.0, SIDE.1))))
        .collect();
    u.selects.insert("size".into(), Select::new("Size", sizes).with(json!(FIRST_SIZE)));
    let (_, w, h) = SIZES[FIRST_SIZE];
    u.set_input("in:width", &w.to_string());
    u.set_input("in:height", &h.to_string());
    u.selects.insert("wpreset".into(), Select::new("Preset", preset_opts()).with(json!(settings::PRESETS[0].0)));
    u.set_input("in:land", "");
    u.set_input("in:years", "0");
    put(&mut u, &WorldSettings::default());
    u.focus = "in:name".into();
    u
}

/// The settings as their controls show them. Refused with the first that cannot be read: its name (its label, and for
/// one of the four peoples' boxes the people too) and, in the form's words, what it may be.
fn read_settings(u: &Ui) -> Result<WorldSettings, (String, String)> {
    let mut s = WorldSettings::default();
    for f in &FIELDS {
        let typed = match f.kind {
            Kind::Words(_) => u.sel(&control_id(f)).and_then(|v| v.as_str().map(String::from)).unwrap_or_default(),
            Kind::Whole { .. } => u.input(&control_id(f)),
            Kind::Peoples { max } => {
                // each box on its own, so the one that cannot be read is named, and a comma typed in one is refused
                let mut each = vec![];
                for (i, people) in PEOPLES.iter().enumerate() {
                    let t = u.input(&seat_id(f, i));
                    let n = t.trim().parse::<i64>().ok().filter(|n| (0..=max).contains(n))
                        .ok_or_else(|| (format!("{}, {people}", f.label), format!("a whole number from 0 to {max}, not \"{}\"", settings::given(t.trim()))))?;
                    each.push(n.to_string());
                }
                each.join(",")
            }
        };
        if s.set_text(f.key, &typed).is_err() {
            let why = match f.kind {
                Kind::Whole { min, max, zero, unit } => {
                    let or = zero.map(|z| format!(", or {z}")).unwrap_or_default();
                    format!("a whole number from {min}{unit} to {max}{unit}{or}, not \"{}\"", settings::given(typed.trim()))
                }
                Kind::Words(w) => format!("choose one of {}", w.join(", ")),
                // every box was read above, so the four together can only be refused for being all nought
                Kind::Peoples { .. } => "at least one of the four peoples must have more than 0".to_string(),
            };
            return Err((f.label.to_string(), why));
        }
    }
    Ok(s)
}

/// The settings as their controls show them, or the first that cannot be read, named, as the player is told it.
fn settings_shown(u: &Ui) -> Result<WorldSettings, String> {
    read_settings(u).map_err(|(name, why)| format!("{name}: {why}. No world was made."))
}

/// The size the size controls show: one of `SIZES`, or the width and the height typed for Custom.
fn size_shown(u: &Ui) -> Result<(usize, usize), String> {
    match u.sel("size").and_then(|v| v.as_u64()).map(|i| i as usize) {
        Some(i) if i < SIZES.len() => Ok((SIZES[i].1, SIZES[i].2)),
        Some(CUSTOM) => {
            let side = |id: &str, what: &str| {
                let t = u.input(id);
                t.trim().parse::<usize>().ok().filter(|n| (SIDE.0..=SIDE.1).contains(n))
                    .ok_or_else(|| format!("{what}: a whole number of cells from {} to {}, not \"{}\". No world was made.", SIDE.0, SIDE.1, settings::given(t.trim())))
            };
            let (w, h) = (side("in:width", "Width")?, side("in:height", "Height")?);
            if w.min(h) * 4 < w.max(h) { return Err(format!("A world of {w} x {h} is too narrow: neither side may be less than a quarter of the other. No world was made.")); }
            Ok((w, h))
        }
        _ => Err("Size: choose one of the sizes, or Custom. No world was made.".to_string()),
    }
}

/// What the land file in the box is, said under it while it is typed: its size and what that means for the world,
/// or why it is not a land yet. Empty while the box is.
fn land_note(path: &str) -> (String, String) {
    if path.trim().is_empty() { return (String::new(), String::new()); }
    match crate::landfile::read(&land_path(path)) {
        Err(e) => (format!("Not a land yet: {}.", e.trim_end_matches('.')), String::new()),
        Ok(l) => {
            let (w, h) = (l.grid.w, l.grid.h);
            let told = crate::landfile::report(&l)[1..].join(" ");
            let note = if w.max(h) > SIDE.1 {
                format!("{w} x {h} from the file: the form founds a land of at most {} cells a side, so found this one from the command line (ageforge run --map). {told}", SIDE.1)
            } else if w.max(h) > LARGE_SIDE {
                format!("{w} x {h} from the file, which sets the size of the world. A side over {LARGE_SIDE} is slow to found, and its century maps are large. {told}")
            } else {
                format!("{w} x {h} from the file, which sets the size of the world: the size above and its limits are passed over. {told}")
            };
            (note, crate::landfile::cells_hash(&l.grid))
        }
    }
}

/// The world the form describes, or why there is none, naming the first field that cannot be read. Nothing falls back
/// to a default: a field that cannot be read stops it. A blank name is the one exception, and its box says so. A land
/// file sets the size, and the size controls are not read; a land wider than the form founds is refused.
fn made(u: &Ui) -> Result<Made, String> {
    let typed = u.input("in:name");
    let name = if typed.trim().is_empty() { UNNAMED.to_string() } else { typed.trim().to_string() };
    // refused here, before a world is founded for a folder that could not be made
    let long = name.chars().count();
    if long > NAME_MOST { return Err(format!("World name: {NAME_MOST} characters at most, and this is {long}. No world was made.")); }
    let seed_text = u.input("in:seed");
    let seed: u64 = seed_text.trim().parse()
        .map_err(|_| format!("Seed: a whole number from 0 to {}, not \"{}\". No world was made.", u64::MAX, settings::given(seed_text.trim())))?;
    let path = u.input("in:land");
    let mut land_changed = false;
    let (width, height, land, off_palette) = match path.trim() {
        "" => { let (w, h) = size_shown(u)?; (w, h, None, 0) }
        p => {
            let l = crate::landfile::read(&land_path(p)).map_err(|e| format!("Land file: {}. No world was made.", e.trim_end_matches('.')))?;
            let (w, h) = (l.grid.w, l.grid.h);
            if w.max(h) > SIDE.1 {
                return Err(format!("Land file: the land is {w} x {h}, and the form founds a land of at most {} cells a side. Found it from the command line (ageforge run --map). No world was made.", SIDE.1));
            }
            land_changed = crate::landfile::cells_hash(&l.grid) != u.input(LAND_MARK);
            (w, h, Some(world::geography::rimmed(&l.grid)), l.off_palette)
        }
    };
    let years_text = u.input("in:years");
    let years = years_text.trim().parse::<i64>().ok().filter(|y| (0..=MOST_YEARS).contains(y))
        .ok_or_else(|| format!("Years of history: a whole number from 0 to {MOST_YEARS}, not \"{}\". No world was made.", settings::given(years_text.trim())))?;
    let chosen = settings_shown(u)?;
    // a land of your own stands in for the seed's, so the settings that only shape a seed's land are left out of the
    // founding, as the form says under World while a land file is given
    let (chosen, left_out) = if land.is_some() { chosen.on_given_land() } else { (chosen, vec![]) };
    let mut founding = Founding::plain(seed, width, height);
    founding.settings = chosen;
    founding.land = land;
    Ok(Made { name, founding, years, off_palette, left_out, land_changed })
}

/// What a change to the form does besides itself. A preset chosen fills the settings in (Custom changes nothing). A
/// size chosen fills in the width and the height, so Custom starts from it. A land file typed is read, and what it is
/// goes under it. A setting changed by hand shows the first preset the settings now equal, or Custom when they equal
/// none or cannot be read.
fn changed(u: &mut Ui, id: &str) {
    match id {
        "wpreset" => {
            let name = u.sel("wpreset").and_then(|v| v.as_str().map(String::from)).unwrap_or_default();
            if let Some(s) = settings::preset(&name) { put(u, &s); }
        }
        "size" => {
            let pick = u.sel("size").and_then(|v| v.as_u64()).and_then(|i| SIZES.get(i as usize)).copied();
            if let Some((_, w, h)) = pick { u.set_input("in:width", &w.to_string()); u.set_input("in:height", &h.to_string()); }
        }
        "in:land" => {
            let (note, mark) = land_note(&u.input("in:land"));
            u.set_input(LAND_NOTE, &note);
            u.set_input(LAND_MARK, &mark);
        }
        _ if is_setting(id) => {
            let shown = settings_shown(u).ok();
            let name = settings::PRESETS.iter().map(|p| p.0).find(|p| shown.is_some() && settings::preset(p) == shown).unwrap_or(CUSTOM_PRESET);
            choose(u, "wpreset", &json!(name));
        }
        _ => {}
    }
}

/// Every setting as a plain world has it, the Standard preset, and no land of its own. The name, the seed, the size
/// and the years are left as they were typed.
fn defaults(u: &mut Ui) {
    put(u, &WorldSettings::default());
    choose(u, "wpreset", &json!(settings::PRESETS[0].0));
    u.set_input("in:land", "");
    u.set_input(LAND_NOTE, "");
    u.set_input(LAND_MARK, "");
}

/// Names in a sentence: "a", "a and b", "a, b and c".
fn listed(names: &[&str]) -> String {
    match names {
        [] => String::new(),
        [one] => one.to_string(),
        [most @ .., last] => format!("{} and {last}", most.join(", ")),
    }
}

/// The settings a land of your own leaves out of the founding, by their labels: those that only shape a seed's land
/// (`WorldSettings::on_given_land`) and were changed from a plain world's. None with no land file, and none while the
/// settings cannot be read.
fn left_out(u: &Ui) -> Vec<&'static str> {
    if u.input("in:land").trim().is_empty() { return vec![]; }
    read_settings(u).map(|s| s.on_given_land().1).unwrap_or_default().into_iter().filter_map(|k| settings::field(k).map(|f| f.label)).collect()
}

/// The line under the World heading while a land file is given: what a land of your own does to the settings there,
/// naming any that were changed and so are left out.
fn own_land_line(u: &Ui) -> String {
    let rule = "These shape a seed's own land. A land of your own stands in for it, so the world is founded without them";
    match left_out(u).as_slice() {
        [] => format!("{rule}."),
        out => format!("{rule}: {} {} left out.", listed(out), if out.len() == 1 { "is" } else { "are" }),
    }
}

/// The dim line under the settings: how many differ from a plain world, or the first that cannot be read. On a land
/// of your own the count is of the settings the world is founded under, without those the land leaves out.
fn differ_line(u: &Ui) -> String {
    let own_land = !u.input("in:land").trim().is_empty();
    match read_settings(u) {
        Ok(s) => {
            let (s, out) = if own_land { s.on_given_land() } else { (s, vec![]) };
            let own = match (own_land, out.len()) {
                (false, _) => String::new(),
                (true, 0) => " It is founded on a land of your own.".to_string(),
                (true, 1) => " It is founded on a land of your own, which leaves out the 1 changed under World.".to_string(),
                (true, n) => format!(" It is founded on a land of your own, which leaves out the {n} changed under World."),
            };
            match s.differing().len() {
                0 => format!("Every setting is as a plain world has it.{own}"),
                1 => format!("1 setting differs from a plain world.{own}"),
                n => format!("{n} settings differ from a plain world.{own}"),
            }
        }
        Err((name, why)) => format!("{name} cannot be read: {why}."),
    }
}

/// The line under the limits when the most realms at once is below the realms the world may begin with: the world
/// keeps the realms it is founded with, and the cap only stops new ones. None otherwise, and while the settings
/// cannot be read.
fn cap_note(u: &Ui) -> Option<String> {
    let s = read_settings(u).ok()?;
    let first: u32 = s.seats.iter().sum();
    (s.max_realms != 0 && s.max_realms < first).then(|| format!(
        "The world may begin with up to {first} realms. It keeps them all, and no new realm rises while {} or more stand, save by an act of the gods.",
        s.max_realms))
}

/// What a setting's label says above its control: its name and, for a number, what it may be.
fn hint(f: &Field) -> String {
    match f.kind {
        Kind::Whole { min, max, zero: Some(z), unit } => format!("{}: {min}{unit} to {max}{unit}, or {z}", f.label),
        Kind::Whole { min, max, zero: None, unit } => format!("{}: {min}{unit} to {max}{unit}", f.label),
        Kind::Words(_) => f.label.to_string(),
        Kind::Peoples { max } => format!("{}: 0 to {max} each, at least one above 0", f.label),
    }
}

/// The line under the width and the height: what they may be, and a word of warning for a large world.
fn size_note(u: &Ui) -> String {
    let rule = format!("Each side from {} to {} cells, and neither less than a quarter of the other.", SIDE.0, SIDE.1);
    let large = ["in:width", "in:height"].iter().any(|id| u.input(id).trim().parse::<usize>().is_ok_and(|n| n > LARGE_SIDE));
    if large { format!("{rule} A side over {LARGE_SIDE} is slow to found, and its century maps are large.") } else { rule }
}

/// A control of the form: a box to type in (its id, and what it shows while empty) or a drop-down.
enum Control { Input(String, String), Choice(String) }

impl Control {
    fn input(id: &str, empty: &str) -> Control { Control::Input(id.to_string(), empty.to_string()) }
    fn id(&self) -> &str { match self { Control::Input(id, _) | Control::Choice(id) => id } }
}

/// A labelled control: the control in the last three lines of `r`, and its label in the lines above them, lit while
/// the control has the focus. The label is folded to the width and never cut short without saying so (`fold`), and it
/// ends on the line above its control, so labels of different lengths side by side each sit on their own box.
fn cell(f: &mut Frame, r: Rect, u: &mut Ui, label: &str, c: &Control) {
    let st = if u.focused(c.id()) { Style::default().fg(ACCENT) } else { Style::default().fg(MUTED) };
    let room = r.height.saturating_sub(3).max(1);
    let lines = fold(label, r.width, room as usize);
    let top = r.y + room - (lines.len() as u16).min(room);
    for (n, l) in lines.iter().enumerate() { f.buffer_mut().set_stringn(r.x, top + n as u16, l, r.width as usize, st.bg(SURFACE)); }
    let r = Rect { y: r.y + room, height: 3, ..r };
    match c { Control::Input(id, empty) => u.text_input(f, r, id, empty), Control::Choice(id) => u.select(f, r, id) }
}

/// How many lines the labels of `cells` take, side by side in `n` equal parts of `width`: as many as the longest
/// needs, and `LABEL_LINES` at most.
fn label_lines(cells: &[(String, Control)], n: usize, width: u16) -> u16 {
    let w = parts(Rect { x: 0, y: 0, width, height: 1 }, n.max(1)).first().map_or(width, |p| p.width);
    cells.iter().map(|c| fold(&c.0, w, LABEL_LINES).len()).max().unwrap_or(1).max(1) as u16
}

/// A form's rows as they are laid out in `width` columns, each with its controls in Tab order, which is what
/// `scroll_form` takes. A row and its controls are always added together, so the two lists cannot fall out of step.
#[derive(Default)]
struct Rows { rows: Vec<FormRow<'static>>, ids: Vec<Vec<String>>, width: u16 }

impl Rows {
    fn push(&mut self, height: u16, draw: impl FnMut(&mut Frame, Rect, &mut Ui) + 'static, ids: Vec<String>) {
        self.rows.push((height, Box::new(draw)));
        self.ids.push(ids);
    }

    /// A line of text, cut at the width: for a title or a heading. A sentence goes through `wrapped`.
    fn line(&mut self, text: String, st: Style) {
        self.push(1, move |f, r, _| { f.buffer_mut().set_stringn(r.x, r.y, &text, r.width as usize, st.bg(SURFACE)); }, vec![]);
    }

    /// Text folded to `width` on as many lines as it needs, at most `most`.
    fn wrapped(&mut self, text: &str, st: Style, width: u16, most: usize) {
        let lines = fold(text, width, most);
        let height = lines.len().max(1) as u16;
        self.push(height, move |f, r, _| {
            for (n, l) in lines.iter().enumerate() { f.buffer_mut().set_stringn(r.x, r.y + n as u16, l, r.width as usize, st.bg(SURFACE)); }
        }, vec![]);
    }

    /// Labelled controls side by side in `n` equal parts, with `note` folded under them in the same row (at most `most`
    /// lines of it). The note is then in view whenever one of the controls has the focus, since a form keeps the
    /// whole row of the focused control in view.
    fn cells_noted(&mut self, cells: Vec<(String, Control)>, n: usize, note: &str, st: Style, width: u16, most: usize) {
        let ids = cells.iter().map(|c| c.1.id().to_string()).collect();
        let lines = fold(note, width, most);
        let tall = 3 + label_lines(&cells, n, self.width);
        self.push(tall + lines.len() as u16, move |f, r, u| {
            let p = parts(Rect { height: tall, ..r }, n.max(1));
            for ((label, c), at) in cells.iter().zip(p) { cell(f, at, u, label, c); }
            for (i, l) in lines.iter().enumerate() { f.buffer_mut().set_stringn(r.x, r.y + tall + i as u16, l, r.width as usize, st.bg(SURFACE)); }
        }, ids);
    }

    /// Labelled controls side by side in `n` equal parts, under a heading of their own when `head` is given (folded
    /// like a label, and for the same reason).
    fn cells(&mut self, head: Option<String>, cells: Vec<(String, Control)>, n: usize) {
        let ids = cells.iter().map(|c| c.1.id().to_string()).collect();
        let head: Vec<String> = head.map(|h| fold(&h, self.width, LABEL_LINES)).unwrap_or_default();
        let top = head.len() as u16;
        let tall = 3 + label_lines(&cells, n, self.width);
        self.push(tall + top, move |f, r, u| {
            for (i, h) in head.iter().enumerate() { f.buffer_mut().set_stringn(r.x, r.y + i as u16, h, r.width as usize, Style::default().fg(MUTED).bg(SURFACE)); }
            let p = parts(Rect { y: r.y + top, height: tall, ..r }, n.max(1));
            for ((label, c), at) in cells.iter().zip(p) { cell(f, at, u, label, c); }
        }, ids);
    }
}

/// After the view of a form was moved to `scroll` by PageUp, PageDown or the wheel: the control to give the focus, so
/// that `scroll_form`, which keeps the focused control in view, does not scroll straight back. That is the first
/// control of the first row wholly in a view `view` lines high, when the focused control's row is not; None leaves the
/// focus where it is. `scroll` is first brought within the form, and rows are laid out as `scroll_form` lays them out:
/// each its height and one line more.
fn focus_in_view(heights: &[u16], ids: &[Vec<String>], focus: &str, scroll: &mut u16, view: u16) -> Option<String> {
    let total: i32 = heights.iter().map(|&h| h as i32 + 1).sum();
    let max = (total - view as i32).max(0);
    *scroll = (*scroll as i32).min(max) as u16;
    let (s, view) = (*scroll as i32, view as i32);
    let mut top = 0;
    let mut first = None;
    for (&h, row) in heights.iter().zip(ids) {
        let h = h as i32;
        let seen = top >= s && top + h <= s + view;
        if seen && row.iter().any(|x| x == focus) { return None; }
        if seen && first.is_none() { first = row.first().cloned(); }
        top += h + 1;
    }
    first
}

impl App {
    /// Open the new-world form: as it first stands, or, when it was closed without founding a world, as it was left.
    /// It is long, and a stray Esc should not cost the player every field of it.
    pub(super) fn open_new_world(&mut self) {
        let kept = self.kept_form.take();
        let again = kept.is_some();
        let (ui, scroll) = kept.unwrap_or_else(|| (form(), 0));
        self.mui = ui;
        self.form_scroll = scroll;
        self.form_seen = (self.mui.focus.clone(), scroll);
        self.modal = Modal::NewWorld;
        if again {
            // the land file may have changed since: what it is now is read again
            changed(&mut self.mui, "in:land");
            notify(&mut self.toasts, "The form is as you left it. Defaults puts a plain world back.", false);
        }
    }

    /// Close the new-world form with its fields kept, for the next time it is opened.
    pub(super) fn keep_new_world(&mut self) {
        self.kept_form = Some((std::mem::take(&mut self.mui), self.form_scroll));
        self.modal = Modal::None;
    }

    pub(super) fn new_world_act(&mut self, act: Act) {
        match act {
            Act::Changed(id) if id == "wpreset" => {
                // a preset fills in every setting: when it takes the place of settings made by hand, that is said,
                // since most of them are out of view below the preset's box
                let before = read_settings(&self.mui).ok();
                let by_hand = before.as_ref().is_none_or(|b| !settings::PRESETS.iter().any(|p| settings::preset(p.0).as_ref() == Some(b)));
                changed(&mut self.mui, &id);
                let name = self.mui.sel("wpreset").and_then(|v| v.as_str().map(String::from)).unwrap_or_default();
                let label = settings::PRESETS.iter().find(|p| p.0 == name).map(|p| p.1);
                if let (true, Some(label), Ok(now)) = (by_hand, label, read_settings(&self.mui)) {
                    let n = before.map(|b| FIELDS.iter().filter(|f| b.get(f.key) != now.get(f.key)).count());
                    let what = match n { Some(1) => "1 setting made by hand".to_string(), Some(n) => format!("{n} settings made by hand"), None => "the settings made by hand".to_string() };
                    if n != Some(0) { notify(&mut self.toasts, format!("{label} took the place of {what}."), false); }
                }
            }
            Act::Changed(id) => changed(&mut self.mui, &id),
            Act::Pressed(id) => match id.as_str() {
                "ok" => self.create_world(),
                "defaults" => {
                    defaults(&mut self.mui);
                    notify(&mut self.toasts, "Every setting is back to a plain world's, and the land file is cleared. The name, the seed, the size and the years are as they were.", false);
                }
                "cancel" => self.keep_new_world(),
                // Enter in a box goes on to the next field: a form this long is not founded by a stray Enter.
                _ if id.starts_with("in:") => self.mui.move_focus(1),
                _ => {}
            },
            _ => {}
        }
    }

    /// Create, pressed: the world the form describes is read, and waits to be founded (`wake_world`). A field that
    /// cannot be read founds nothing and says which it was.
    ///
    /// The founding itself is left to the next turn of the game's loop, after a frame that says the world is waking:
    /// a large world takes a while to found, and the screen would otherwise freeze on the form without a word.
    fn create_world(&mut self) {
        let m = match made(&self.mui) { Ok(m) => m, Err(e) => { notify(&mut self.toasts, e, true); return } };
        notify(&mut self.toasts, "The world wakes... A large one takes a while, and keys pressed before it has are passed over.", false);
        self.waking = Some(m);
    }

    /// Found the world that waits to be (`create_world`) and enter it, then run its years of history as any run of
    /// years is run. True when a world was waiting, whether or not it could be founded: the caller then throws away
    /// the keys pressed while it was, which were not meant for the new world (an Esc held over would stop its history
    /// at the first year).
    pub(super) fn wake_world(&mut self) -> bool {
        let Some(m) = self.waking.take() else { return false };
        match Session::new_with(&m.name, &m.founding) {
            Ok(s) => {
                self.modal = Modal::None;
                self.enter_world(s);
                if let (true, Some(g)) = (m.land_changed, &m.founding.land) {
                    notify(&mut self.toasts, format!("The land file was written again after the form read it. The world stands on the land as it is now, {} x {} cells.", g.w, g.h), false);
                }
                match m.off_palette {
                    0 => {}
                    1 => notify(&mut self.toasts, "1 pixel of the land file was not exactly a colour of the palette, and took the nearest.", false),
                    n => notify(&mut self.toasts, format!("{n} pixels of the land file were not exactly a colour of the palette, and took the nearest."), false),
                }
                if !m.left_out.is_empty() {
                    let labels: Vec<&str> = m.left_out.iter().filter_map(|k| settings::field(k).map(|f| f.label)).collect();
                    notify(&mut self.toasts, format!("Left out, since the world stands on a land of your own: {}.", listed(&labels)), false);
                }
                if m.years > 0 { self.press(&format!("fwd{}", m.years)); }
            }
            Err(e) => notify(&mut self.toasts, format!("The world was not made: {e}"), true),
        }
        true
    }

    pub(super) fn draw_new_world(&mut self, f: &mut Frame, area: Rect) {
        // in u32: a window 690 or more columns wide overflows a u16 at `* 95`
        let (aw, ah) = (area.width as u32, area.height as u32);
        let outer = Rect { x: area.x + area.width / 40, y: area.y + area.height / 20, width: (aw * 95 / 100) as u16, height: (ah * 9 / 10) as u16 };
        let inner = modal(f, outer, ACCENT);
        let inner = Rect { width: inner.width.saturating_sub(2), ..inner };
        let dim = Style::default().fg(MUTED);
        let bold = Style::default().fg(TEXT).add_modifier(Modifier::BOLD);
        let u = &self.mui;
        let custom = u.sel("size").and_then(|v| v.as_u64()) == Some(CUSTOM as u64);
        let own_land = !u.input("in:land").trim().is_empty();
        let per = (inner.width as usize / 30).clamp(2, 5);
        let plain = WorldSettings::default();
        let mut page = Rows { width: inner.width, ..Rows::default() };
        page.line("A NEW WORLD".into(), Style::default().fg(ACCENT).add_modifier(Modifier::BOLD));
        page.wrapped("Tab moves between the fields, and Enter in a box goes to the next. PageUp and PageDown scroll. Esc closes the form and keeps what is in it.", dim, inner.width, 3);
        let mut first = vec![("World name".to_string(), Control::input("in:name", "blank: Untitled World")),
                             ("Seed (a whole number)".to_string(), Control::input("in:seed", "e.g. 1")),
                             ("Size".to_string(), Control::Choice("size".into())),
                             ("Preset".to_string(), Control::Choice("wpreset".into()))];
        if first_row_wide(inner.width) { page.cells(None, first, 4); } else {
            let rest = first.split_off(2);
            page.cells(None, first, 2);
            page.cells(None, rest, 2);
        }
        if custom {
            page.cells(None, vec![("Width".into(), Control::input("in:width", "cells across")), ("Height".into(), Control::input("in:height", "cells down"))], 4);
            page.wrapped(&size_note(u), dim, inner.width, 3);
        }
        let land_row = vec![("A land of your own (optional): the path of a .png or .txt file".into(), Control::input("in:land", "e.g. ~/lands/mine.png")),
                            (format!("Years of history before play: 0 to {MOST_YEARS}"), Control::input("in:years", "0"))];
        if own_land {
            // what the file is, in the row of its box: it is read as it is typed, and is in view while it is
            let note = u.input(LAND_NOTE);
            let note = if note.is_empty() { "The land file sets the size of the world: the size above is passed over.".to_string() } else { note };
            page.cells_noted(land_row, 2, &note, dim, inner.width, NOTE_LINES);
        } else {
            page.cells(None, land_row, 2);
        }
        for group in GROUPS {
            let fields: Vec<&Field> = FIELDS.iter().filter(|fd| fd.group == group).collect();
            let lasting = !fields.is_empty() && fields.iter().all(|fd| fd.whole_life);
            page.line(group.to_string(), if lasting { bold.fg(WARNING) } else { bold });
            if lasting { page.wrapped("These go on holding after the world is founded, for as long as it lasts.", dim, inner.width, 2); }
            if own_land && group == GROUPS[0] { page.wrapped(&own_land_line(u), dim, inner.width, 4); }
            let mut row: Vec<(String, Control)> = vec![];
            for fd in fields {
                if let Kind::Peoples { .. } = fd.kind {
                    if !row.is_empty() { page.cells(None, std::mem::take(&mut row), per); }
                    let each = plain.get(fd.key).and_then(|v| v.as_array().cloned()).unwrap_or_default();
                    let boxes = PEOPLES.iter().enumerate()
                        .map(|(i, p)| (p.to_string(), Control::input(&seat_id(fd, i), &format!("as a plain world: {}", each.get(i).map(|v| v.to_string()).unwrap_or_default()))))
                        .collect();
                    page.cells(Some(hint(fd)), boxes, PEOPLES.len());
                    continue;
                }
                let c = match fd.kind {
                    Kind::Words(_) => Control::Choice(control_id(fd)),
                    _ => Control::input(&control_id(fd), &format!("as a plain world: {}", plain.text(fd.key))),
                };
                row.push((hint(fd), c));
                if row.len() == per { page.cells(None, std::mem::take(&mut row), per); }
            }
            if !row.is_empty() { page.cells(None, row, per); }
            if let Some(n) = cap_note(u).filter(|_| lasting) { page.wrapped(&n, dim, inner.width, 3); }
        }
        page.wrapped(&differ_line(u), dim, inner.width, 3);
        page.push(3, |f, r, u| {
            let rr = button_row(r, &["Create", "Defaults", "Cancel"]);
            u.button(f, rr[0], "ok", "Create", Variant::Success);
            u.button(f, rr[1], "defaults", "Defaults", Variant::Default);
            u.button(f, rr[2], "cancel", "Cancel", Variant::Default);
        }, vec!["ok".into(), "defaults".into(), "cancel".into()]);
        let Rows { rows, ids, .. } = page;
        // A scroll that changed while the focus did not was PageUp, PageDown or the wheel: the focus moves into the new
        // view. A change of focus (Tab, a click) is followed by `scroll_form` as before.
        let paged = self.form_seen.0 == self.mui.focus && self.form_seen.1 != self.form_scroll;
        let moved = if paged {
            let heights: Vec<u16> = rows.iter().map(|r| r.0).collect();
            focus_in_view(&heights, &ids, &self.mui.focus, &mut self.form_scroll, inner.height)
        } else { None };
        if let Some(id) = moved { self.mui.focus = id; }
        let id_strs: Vec<Vec<&str>> = ids.iter().map(|v| v.iter().map(String::as_str).collect()).collect();
        let id_rows: Vec<&[&str]> = id_strs.iter().map(Vec::as_slice).collect();
        scroll_form(f, outer, inner, rows, &id_rows, &mut self.form_scroll, &mut self.mui, ACCENT);
        self.form_seen = (self.mui.focus.clone(), self.form_scroll);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use crate::session::lk;
    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseEvent, MouseEventKind};
    use ratatui::backend::TestBackend;
    use ratatui::Terminal;
    use world::settings::Dial;

    /// From no window at all to a very wide one, by way of the smallest the screens are laid out for. At 690 columns
    /// and more, `width * 95` no longer fits a u16.
    const SCREENS: [(u16, u16); 8] = [(0, 0), (20, 5), (72, 20), (80, 24), (100, 30), (160, 48), (240, 70), (700, 200)];

    fn draw(app: &mut App, w: u16, h: u16) {
        let mut t = Terminal::new(TestBackend::new(w, h)).unwrap();
        t.draw(|f| app.draw(f)).unwrap();
    }

    /// The rows of the screen with the form drawn in a window of `w` x `h`.
    fn screen(app: &mut App, w: u16, h: u16) -> Vec<String> {
        let mut t = Terminal::new(TestBackend::new(w, h)).unwrap();
        t.draw(|f| app.draw(f)).unwrap();
        let b = t.backend().buffer().clone();
        (0..b.area.height).map(|y| (0..b.area.width).map(|x| b[(x, y)].symbol()).collect::<String>()).collect()
    }

    fn press(app: &mut App, code: KeyCode) { app.key(KeyEvent::new(code, KeyModifiers::NONE)); }

    /// The control of the setting called `key`.
    fn id(key: &str) -> String { control_id(settings::field(key).unwrap()) }

    /// The box of people `i` in the seats setting.
    fn seat(i: usize) -> String { seat_id(settings::field("seats").unwrap(), i) }

    /// Why the form founds nothing as it stands.
    fn refused(u: &Ui) -> String { made(u).err().expect("the form was read") }

    /// A land file of text, `w` x `h`: plains, with `sea` cells of sea at every edge (none at all for 0). Its folder is
    /// the caller's to remove.
    fn a_land_file(tag: &str, w: usize, h: usize, sea: usize) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("ageforge-land-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let text: String = (0..h).map(|r| (0..w).map(|c| if r < sea || c < sea || r + sea >= h || c + sea >= w { '~' } else { '.' }).collect::<String>() + "\n").collect();
        let path = dir.join("land.txt");
        std::fs::write(&path, text).unwrap();
        path
    }

    #[test]
    fn the_form_makes_the_founding_it_shows() {
        let mut u = form();
        let m = made(&u).unwrap();
        let (_, w, h) = SIZES[FIRST_SIZE];
        assert_eq!((m.name.as_str(), m.founding.seed, m.founding.width, m.founding.height, m.founding.nudge, m.years), ("Untitled World", 1, w, h, 0, 0));
        assert_eq!(m.founding.settings, WorldSettings::default());
        assert!(m.founding.settings.to_meta().is_none(), "the form as it opens founds a plain world");
        assert!(m.founding.land.is_none());
        u.set_input("in:name", "  The Vale  ");
        u.set_input("in:seed", " 42 ");
        choose(&mut u, "size", &json!(CUSTOM));
        u.set_input("in:width", "320");
        u.set_input("in:height", "180");
        u.set_input("in:years", "50");
        u.set_input(&id("land_pct"), "45%");
        for (i, n) in ["12", "12", "0", "12"].iter().enumerate() { u.set_input(&seat(i), n); }
        choose(&mut u, &id("rainfall"), &json!("lush"));
        u.set_input(&id("max_realms"), "30");
        u.set_input(&id("landmasses"), "random");
        let m = made(&u).unwrap();
        assert_eq!((m.name.as_str(), m.founding.seed, m.founding.width, m.founding.height, m.founding.nudge, m.years), ("The Vale", 42, 320, 180, 0, 50));
        let want = WorldSettings { land_pct: 45, seats: [12, 12, 0, 12], rainfall: Dial::High, max_realms: 30, ..WorldSettings::default() };
        assert_eq!(m.founding.settings, want);
        assert_eq!(m.founding.settings.differing(), vec!["land_pct", "rainfall", "seats", "max_realms"]);
    }

    #[test]
    fn every_preset_shown_in_the_form_reads_back_as_itself() {
        for (name, shown) in settings::PRESETS {
            let mut u = form();
            choose(&mut u, "wpreset", &json!(name));
            changed(&mut u, "wpreset");
            let want = settings::preset(name).unwrap();
            assert_eq!(settings_shown(&u).unwrap(), want, "{shown}");
            assert_eq!(made(&u).unwrap().founding.settings, want, "{shown}");
            assert_eq!(u.sel("wpreset"), Some(json!(name)), "{shown}");
        }
    }

    #[test]
    fn a_preset_fills_the_settings_and_a_change_marks_custom() {
        let mut u = form();
        choose(&mut u, "wpreset", &json!("crowded"));
        changed(&mut u, "wpreset");
        let crowded = settings::preset("crowded").unwrap();
        assert_eq!(settings_shown(&u).unwrap(), crowded);
        assert_eq!(u.input(&id("land_pct")), "38%");
        assert_eq!(u.input(&seat(0)), "12");
        // a box changed by hand
        u.set_input(&id("ruins_pct"), "150");
        changed(&mut u, &id("ruins_pct"));
        assert_eq!(u.sel("wpreset"), Some(json!("custom")));
        assert_eq!(settings_shown(&u).unwrap(), WorldSettings { ruins_pct: 150, ..crowded });
        // a word chosen by hand
        choose(&mut u, "wpreset", &json!("standard"));
        changed(&mut u, "wpreset");
        assert_eq!(settings_shown(&u).unwrap(), WorldSettings::default());
        choose(&mut u, &id("weather"), &json!("harsh"));
        changed(&mut u, &id("weather"));
        assert_eq!(u.sel("wpreset"), Some(json!("custom")));
        // one of the four peoples' boxes
        choose(&mut u, "wpreset", &json!("sparse"));
        changed(&mut u, "wpreset");
        u.set_input(&seat(3), "0");
        changed(&mut u, &seat(3));
        assert_eq!(u.sel("wpreset"), Some(json!("custom")));
        // the name, the seed, the size, the land and the years are no setting: the preset stays
        choose(&mut u, "wpreset", &json!("sparse"));
        changed(&mut u, "wpreset");
        for c in ["in:name", "in:seed", "size", "in:land", "in:years", "in:width"] { changed(&mut u, c); }
        assert_eq!(u.sel("wpreset"), Some(json!("sparse")));
        // Custom chosen from the list changes nothing below it
        choose(&mut u, "wpreset", &json!("custom"));
        changed(&mut u, "wpreset");
        assert_eq!(settings_shown(&u).unwrap(), settings::preset("sparse").unwrap());
    }

    #[test]
    fn a_setting_left_as_it_was_keeps_the_preset_and_settings_made_into_one_show_it() {
        let mut u = form();
        choose(&mut u, "wpreset", &json!("crowded"));
        changed(&mut u, "wpreset");
        // the same word chosen again
        changed(&mut u, &id("rainfall"));
        assert_eq!(u.sel("wpreset"), Some(json!("crowded")));
        // a box changed, then changed back
        u.set_input(&id("towns"), "125");
        changed(&mut u, &id("towns"));
        assert_eq!(u.sel("wpreset"), Some(json!("custom")));
        u.set_input(&id("towns"), "12");
        changed(&mut u, &id("towns"));
        assert_eq!(u.sel("wpreset"), Some(json!("crowded")));
        // the four settings of a preset set by hand, one by one, show that preset
        choose(&mut u, "wpreset", &json!("standard"));
        changed(&mut u, "wpreset");
        for key in ["magic_pct", "monsters_pct", "dragons_pct", "ruins_pct"] {
            assert_ne!(u.sel("wpreset"), Some(json!("wild-and-magical")), "{key}");
            u.set_input(&id(key), "200");
            changed(&mut u, &id(key));
        }
        assert_eq!(u.sel("wpreset"), Some(json!("wild-and-magical")));
    }

    #[test]
    fn each_field_that_cannot_be_read_is_named_and_nothing_is_made() {
        let named = |e: &str, name: &str| e.starts_with(name) && e.ends_with("No world was made.");
        for (c, typed, name) in [("in:seed", "twelve", "Seed:"), ("in:seed", "", "Seed:"), ("in:seed", "-1", "Seed:"),
                                 ("in:years", "lots", "Years of history:"), ("in:years", "5001", "Years of history:"), ("in:years", "-1", "Years of history:")] {
            let mut u = form();
            u.set_input(c, typed);
            let e = refused(&u);
            assert!(named(&e, name), "{c} = {typed:?}: {e}");
        }
        // the width and the height are read only when the size is Custom
        for (c, typed, name) in [("in:width", "wide", "Width:"), ("in:width", "63", "Width:"), ("in:height", "1601", "Height:"), ("in:height", "", "Height:")] {
            let mut u = form();
            u.set_input(c, typed);
            assert!(made(&u).is_ok(), "{c} was read with a size chosen from the list");
            choose(&mut u, "size", &json!(CUSTOM));
            let e = refused(&u);
            assert!(named(&e, name), "{c} = {typed:?}: {e}");
        }
        let mut u = form();
        choose(&mut u, "size", &json!(CUSTOM));
        u.set_input("in:width", "1600");
        u.set_input("in:height", "300");
        let e = refused(&u);
        assert!(e.contains("1600 x 300") && e.contains("too narrow") && e.ends_with("No world was made."), "{e}");
        let mut u = form();
        u.selects.get_mut("size").unwrap().sel = None;
        let e = refused(&u);
        assert!(named(&e, "Size:"), "{e}");
        let mut u = form();
        u.set_input("in:land", std::env::temp_dir().join(format!("ageforge-no-such-land-{}.png", std::process::id())).to_str().unwrap());
        let e = refused(&u);
        assert!(named(&e, "Land file:"), "{e}");
        // every setting, by its label and in the form's words: never by the key a record or the command line uses
        for f in &FIELDS {
            let label = format!("{}:", f.label);
            let unkeyed = |e: &str| !e[f.label.len()..].contains(f.key);
            match f.kind {
                Kind::Whole { max, .. } => for typed in ["lots".to_string(), (max + 1).to_string()] {
                    let mut u = form();
                    u.set_input(&control_id(f), &typed);
                    let e = refused(&u);
                    assert!(named(&e, &label) && unkeyed(&e), "{} = {typed:?}: {e}", f.key);
                },
                Kind::Words(_) => {
                    let mut u = form();
                    u.selects.get_mut(&control_id(f)).unwrap().sel = None;
                    let e = refused(&u);
                    assert!(named(&e, &label) && unkeyed(&e), "{}: {e}", f.key);
                }
                Kind::Peoples { max } => {
                    // each box is read on its own, and the people whose box it is are named
                    for (i, typed) in [(1, "x".to_string()), (2, "1,2".to_string()), (3, (max + 1).to_string())] {
                        let mut u = form();
                        u.set_input(&seat_id(f, i), &typed);
                        let e = refused(&u);
                        let who = format!("{}, {}:", f.label, PEOPLES[i]);
                        assert!(named(&e, &who) && unkeyed(&e), "{} box {i} = {typed:?}: {e}", f.key);
                    }
                    let mut u = form();
                    for i in 0..PEOPLES.len() { u.set_input(&seat_id(f, i), "0"); }
                    let e = refused(&u);
                    assert!(named(&e, &label) && unkeyed(&e), "{} all nought: {e}", f.key);
                }
            }
        }
    }

    #[test]
    fn defaults_restore_the_plain_world_and_keep_the_name_seed_size_and_years() {
        let path = a_land_file("defaults", 96, 54, 4);
        let mut u = form();
        choose(&mut u, "wpreset", &json!("archipelago"));
        changed(&mut u, "wpreset");
        u.set_input(&id("monsters_pct"), "0");
        u.set_input("in:land", path.to_str().unwrap());
        changed(&mut u, "in:land");
        u.set_input("in:name", "Keep");
        u.set_input("in:seed", "7");
        choose(&mut u, "size", &json!(0));
        u.set_input("in:years", "20");
        assert_ne!(settings_shown(&u).unwrap(), WorldSettings::default());
        assert_ne!(u.input(LAND_NOTE), "");
        defaults(&mut u);
        assert_eq!(settings_shown(&u).unwrap(), WorldSettings::default());
        assert_eq!(u.sel("wpreset"), Some(json!("standard")));
        assert_eq!(u.input("in:land"), "");
        assert_eq!(u.input(LAND_NOTE), "");
        let m = made(&u).unwrap();
        let (_, w, h) = SIZES[0];
        assert_eq!((m.name.as_str(), m.founding.seed, m.founding.width, m.founding.height, m.years), ("Keep", 7, w, h, 20));
        assert!(m.founding.land.is_none());
        assert!(m.founding.settings.to_meta().is_none());
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn a_land_file_sets_the_size_and_the_size_controls_are_passed_over() {
        // 200 x 40 breaks both of the form's rules for a size typed in (40 is under 64, and 40 is less than a quarter
        // of 200): a land's size is its own. Its plains run to every edge, so the rim of sea the founding needs is not
        // there yet, and only rimming it puts it there.
        let path = a_land_file("size", 200, 40, 0);
        let mut u = form();
        choose(&mut u, "size", &json!(CUSTOM));
        u.set_input("in:width", "not read");
        u.set_input("in:land", path.to_str().unwrap());
        changed(&mut u, "in:land");
        assert!(u.input(LAND_NOTE).starts_with("200 x 40 from the file"), "{}", u.input(LAND_NOTE));
        assert!(u.input(LAND_NOTE).contains("% of it is land"), "{}", u.input(LAND_NOTE));
        // the note is folded onto lines of its own under the box, not cut short at the first
        let note = u.input(LAND_NOTE);
        let folded = fold(&note, 72, NOTE_LINES);
        assert!(folded.len() > 1 && folded.iter().all(|l| l.chars().count() <= 72) && folded.concat() == note, "{folded:?}");
        // a text that does not fit its lines ends in "..." at the last of them, within the width
        let cut = fold(&"word ".repeat(100), 40, NOTE_LINES);
        assert!(cut.len() == NOTE_LINES && cut.iter().all(|l| l.chars().count() <= 40) && cut[NOTE_LINES - 1].ends_with("...") && !cut[0].ends_with("..."), "{cut:?}");
        // and on the screen: in a window of 80 x 24 every line of the note is under its box while the box has the focus
        let mut app = App::new();
        app.open_new_world();
        app.mui.set_input("in:land", path.to_str().unwrap());
        app.new_world_act(Act::Changed("in:land".into()));
        app.mui.focus = "in:land".into();
        let rows = screen(&mut app, 80, 24);
        let shown = fold(&app.mui.input(LAND_NOTE), 68, NOTE_LINES);
        assert!(shown.len() > 1, "{shown:?}");
        for l in &shown { assert!(rows.iter().any(|r| r.contains(l.trim())), "the line {l:?} of the note is not on the screen:\n{}", rows.join("\n")); }
        let m = made(&u).unwrap();
        assert!(m.left_out.is_empty(), "{:?}", m.left_out);
        assert_eq!((m.founding.width, m.founding.height), (200, 40));
        let land = m.founding.land.as_ref().expect("the land was not carried");
        assert_eq!((land.w, land.h), (200, 40));
        assert_eq!(m.off_palette, 0);
        // carried as the founding needs it: rimmed, and so not as the file has it
        let read = crate::landfile::read(&path).unwrap().grid;
        assert_eq!(land.v, world::geography::rimmed(&read).v);
        assert_ne!(land.v, read.v, "the land was carried as the file has it");
        assert_eq!(differ_line(&u), "Every setting is as a plain world has it. It is founded on a land of your own.");
        assert_eq!(left_out(&u), Vec::<&str>::new());
        assert!(own_land_line(&u).ends_with("so the world is founded without them."), "{}", own_land_line(&u));
        // settings that shape a seed's own land are left out of a founding on a land of your own, and the form says which
        u.set_input(&id("land_pct"), "45");
        choose(&mut u, &id("rainfall"), &json!("lush"));
        u.set_input(&id("towns"), "3");
        assert_eq!(left_out(&u), vec!["Land (share of the map)", "Rainfall"]);
        assert!(own_land_line(&u).ends_with("without them: Land (share of the map) and Rainfall are left out."), "{}", own_land_line(&u));
        assert_eq!(differ_line(&u), "1 setting differs from a plain world. It is founded on a land of your own, which leaves out the 2 changed under World.");
        let m = made(&u).unwrap();
        assert_eq!(m.left_out, vec!["land_pct", "rainfall"]);
        assert_eq!(m.founding.settings, WorldSettings { towns: 3, ..WorldSettings::default() });
        // with no land file the same settings found the world as they stand
        u.set_input("in:land", "");
        choose(&mut u, "size", &json!(FIRST_SIZE));
        assert_eq!(left_out(&u), Vec::<&str>::new());
        assert_eq!(differ_line(&u), "3 settings differ from a plain world.");
        let m = made(&u).unwrap();
        assert!(m.left_out.is_empty() && m.founding.settings.land_pct == 45 && m.founding.settings.rainfall == Dial::High, "{:?}", m.founding.settings.differing());
        assert_eq!((listed(&[]), listed(&["a"]), listed(&["a", "b"]), listed(&["a", "b", "c"])), (String::new(), "a".to_string(), "a and b".to_string(), "a, b and c".to_string()));
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn a_land_wider_than_the_form_founds_is_refused_and_a_large_one_is_warned_of() {
        let wide = a_land_file("wide", SIDE.1 + 1, 16, 0);
        let size = format!("{} x 16", SIDE.1 + 1);
        let mut u = form();
        u.set_input("in:land", wide.to_str().unwrap());
        changed(&mut u, "in:land");
        let note = u.input(LAND_NOTE);
        assert!(note.contains(&size) && note.contains("ageforge run --map"), "{note}");
        let e = refused(&u);
        assert!(e.starts_with("Land file:") && e.contains(&size) && e.contains("ageforge run --map") && e.ends_with("No world was made."), "{e}");
        let large = a_land_file("large", LARGE_SIDE + 1, 300, 4);
        u.set_input("in:land", large.to_str().unwrap());
        changed(&mut u, "in:land");
        assert!(u.input(LAND_NOTE).contains("slow to found"), "{}", u.input(LAND_NOTE));
        assert_eq!(made(&u).unwrap().founding.width, LARGE_SIDE + 1);
        // a path that is no land says why while it is typed
        u.set_input("in:land", "no-such-land.png");
        changed(&mut u, "in:land");
        assert!(u.input(LAND_NOTE).starts_with("Not a land yet:"), "{}", u.input(LAND_NOTE));
        for p in [wide, large] { let _ = std::fs::remove_dir_all(p.parent().unwrap()); }
    }

    #[test]
    fn choosing_a_size_fills_in_the_width_and_height_that_custom_starts_from() {
        let mut u = form();
        let (_, w, h) = SIZES[2];
        choose(&mut u, "size", &json!(2));
        changed(&mut u, "size");
        assert_eq!((u.input("in:width"), u.input("in:height")), (w.to_string(), h.to_string()));
        choose(&mut u, "size", &json!(CUSTOM));
        changed(&mut u, "size");
        assert_eq!((u.input("in:width"), u.input("in:height")), (w.to_string(), h.to_string()));
        let m = made(&u).unwrap();
        assert_eq!((m.founding.width, m.founding.height), (w, h));
    }

    #[test]
    fn the_dim_line_counts_the_settings_that_differ() {
        let mut u = form();
        assert_eq!(differ_line(&u), "Every setting is as a plain world has it.");
        u.set_input(&id("towns"), "3");
        assert_eq!(differ_line(&u), "1 setting differs from a plain world.");
        choose(&mut u, "wpreset", &json!("crowded"));
        changed(&mut u, "wpreset");
        assert_eq!(differ_line(&u), "4 settings differ from a plain world.");
        u.set_input(&id("land_pct"), "lots");
        assert!(differ_line(&u).starts_with("Land (share of the map) cannot be read: "), "{}", differ_line(&u));
    }

    #[test]
    fn a_cap_below_the_first_realms_is_explained() {
        let mut u = form();
        assert_eq!(cap_note(&u), None);
        u.set_input(&id("max_realms"), "2");
        let n = cap_note(&u).expect("a cap of 2 under 32 first realms was not explained");
        assert!(n.contains("up to 32 realms") && n.contains("while 2 or more stand"), "{n}");
        u.set_input(&id("max_realms"), "32");
        assert_eq!(cap_note(&u), None);
        u.set_input(&id("max_realms"), "no limit");
        assert_eq!(cap_note(&u), None);
        for (i, n) in ["1", "0", "0", "0"].iter().enumerate() { u.set_input(&seat(i), n); }
        u.set_input(&id("max_realms"), "2");
        assert_eq!(cap_note(&u), None);
    }

    #[test]
    fn the_new_world_form_draws_at_any_size() {
        let mut app = App::new();
        for (w, h) in SCREENS {
            app.open_new_world();
            draw(&mut app, w, h);
            if !app.small {
                // the form takes most of the window, at every width
                let name = app.mui.hits.iter().find(|(_, x)| x == "in:name").map(|(r, _)| *r).expect("the name box is not drawn");
                assert!(name.width >= w / 8, "the name box is {} wide in a window {w} wide", name.width);
            }
            choose(&mut app.mui, "size", &json!(CUSTOM));
            app.mui.set_input("in:width", "1500");
            app.mui.set_input("in:land", &"a/long/way/down/".repeat(20));
            app.mui.set_input(&id("land_pct"), "not a number");
            app.mui.set_input(&id("max_realms"), "2");
            draw(&mut app, w, h);
            app.mui.focus = "cancel".into();
            draw(&mut app, w, h);
            app.mui.focus = "wpreset".into();
            app.mui.open = Some("wpreset".into());
            draw(&mut app, w, h);
            app.mui.open = None;
        }
    }

    #[test]
    fn every_control_of_the_form_is_in_its_order_once_and_can_be_scrolled_to() {
        for (w, h) in [(72, 20), (80, 24), (160, 48)] {
            let mut app = App::new();
            app.open_new_world();
            choose(&mut app.mui, "size", &json!(CUSTOM));
            draw(&mut app, w, h);
            let order = app.mui.order.clone();
            let mut want: Vec<String> = ["in:name", "in:seed", "size", "wpreset", "in:width", "in:height", "in:land", "in:years"].iter().map(|x| x.to_string()).collect();
            for f in &FIELDS {
                match f.kind { Kind::Peoples { .. } => want.extend((0..PEOPLES.len()).map(|i| seat_id(f, i))), _ => want.push(control_id(f)) }
            }
            want.extend(["ok", "defaults", "cancel"].iter().map(|x| x.to_string()));
            assert_eq!(order, want, "at {w} x {h}");
            for c in &order {
                app.mui.focus = c.clone();
                draw(&mut app, w, h);
                assert!(app.mui.hits.iter().any(|(_, x)| x == c), "{c} is not drawn at {w} x {h}");
            }
        }
    }

    /// Tab goes to every control in the order they stand in, each scrolled into view, and round to the first again;
    /// Shift+Tab goes the other way, from the first to the last.
    #[test]
    fn tab_and_shift_tab_walk_every_control_and_come_round() {
        let mut app = App::new();
        app.open_new_world();
        draw(&mut app, 80, 24);
        let order = app.mui.order.clone();
        assert!(order.len() > 20 && app.mui.focus == order[0]);
        let shown = |app: &App| app.mui.hits.iter().any(|(_, x)| *x == app.mui.focus);
        for want in order.iter().skip(1).chain(std::iter::once(&order[0])) {
            press(&mut app, KeyCode::Tab);
            draw(&mut app, 80, 24);
            assert_eq!(&app.mui.focus, want, "Tab did not go on to {want}");
            assert!(shown(&app), "{want} has the focus and is out of view");
        }
        for want in order.iter().rev() {
            app.key(KeyEvent::new(KeyCode::BackTab, KeyModifiers::SHIFT));
            draw(&mut app, 80, 24);
            assert_eq!(&app.mui.focus, want, "Shift+Tab did not go back to {want}");
            assert!(shown(&app), "{want} has the focus and is out of view");
        }
        assert!(app.s.is_none() && matches!(app.modal, Modal::NewWorld));
    }

    /// Every label is read whole in a window of any width the form is laid out for: a setting's label says what the
    /// setting may be, and one cut at the width of its box said "15% to 6" for "15% to 60%". Each is folded onto as
    /// many lines as it needs.
    #[test]
    fn every_label_is_shown_whole_at_any_width() {
        for (w, h) in [(72u16, 20u16), (80, 24), (100, 30), (160, 48), (240, 70)] {
            let mut app = App::new();
            app.open_new_world();
            draw(&mut app, w, h);
            for f in &FIELDS {
                app.mui.focus = match f.kind { Kind::Peoples { .. } => seat_id(f, 0), _ => control_id(f) };
                let text: String = screen(&mut app, w, h).join(" ").split_whitespace().collect::<Vec<_>>().join(" ");
                for word in hint(f).split_whitespace() {
                    assert!(text.contains(word), "at {w} x {h} the label of {} is not shown whole: {word:?} is missing from it", f.key);
                }
            }
        }
        // the first row at every width: the seed's label whole, and every size and every preset whole in its box
        let mut app = App::new();
        app.open_new_world();
        for w in super::super::MIN_COLS..=260 {
            for (i, size) in SIZES.iter().enumerate() {
                choose(&mut app.mui, "size", &json!(i));
                let preset = settings::PRESETS[i % settings::PRESETS.len()];
                choose(&mut app.mui, "wpreset", &json!(preset.0));
                let text = screen(&mut app, w, 30).join("\n");
                for whole in ["Seed (a whole number)", size.0, preset.1] {
                    assert!(text.contains(whole), "at {w} columns the first row does not show {whole:?} whole");
                }
            }
            for preset in settings::PRESETS {
                choose(&mut app.mui, "wpreset", &json!(preset.0));
                assert!(screen(&mut app, w, 30).join("\n").contains(preset.1), "at {w} columns the preset {:?} is not shown whole", preset.1);
            }
        }
    }

    /// What a preset changes is read whole under the open list of presets, in the smallest window and the default
    /// one: it was one line, cut at the width of the list.
    #[test]
    fn what_a_preset_changes_is_read_whole_in_its_list() {
        for (w, h) in [(72u16, 20u16), (80, 24), (160, 48)] {
            let mut app = App::new();
            app.open_new_world();
            app.mui.focus = "wpreset".into();
            draw(&mut app, w, h);
            press(&mut app, KeyCode::Enter);
            assert_eq!(app.mui.open.as_deref(), Some("wpreset"), "Enter did not open the list of presets");
            for (i, p) in settings::PRESETS.iter().enumerate() {
                app.mui.selects.get_mut("wpreset").unwrap().hl = i;
                let text: String = screen(&mut app, w, h).join(" ").split_whitespace().collect::<Vec<_>>().join(" ");
                let help = &preset_opts()[i].2;
                for word in help.split_whitespace() {
                    assert!(text.contains(word), "at {w} x {h} what {} changes is not shown whole: {word:?} is missing of {help:?}", p.1);
                }
            }
        }
    }

    /// A land file written again between the form reading it and Create is the land the world stands on, and the
    /// player is told: the note under the box described the file as it was.
    #[test]
    fn a_land_file_written_again_before_create_is_told() {
        let path = a_land_file("rewritten", 64, 40, 3);
        let mut app = App::new();
        app.open_new_world();
        app.mui.set_input("in:name", &format!("land rewritten test {}", std::process::id()));
        app.mui.set_input("in:land", path.to_str().unwrap());
        app.new_world_act(Act::Changed("in:land".into()));
        assert!(app.mui.input(LAND_NOTE).starts_with("64 x 40 from the file"));
        assert!(!made(&app.mui).unwrap().land_changed, "a land file left alone was taken for a changed one");
        // the same land with a lake in it, written over the first
        let text = std::fs::read_to_string(&path).unwrap();
        let lake: String = text.lines().enumerate().map(|(r, l)| if r == 20 { l.replacen("....", "~~~~", 1) + "\n" } else { l.to_string() + "\n" }).collect();
        assert_ne!(lake, text);
        std::fs::write(&path, &lake).unwrap();
        assert!(made(&app.mui).unwrap().land_changed);
        app.new_world_act(Act::Pressed("ok".into()));
        assert!(app.wake_world());
        let s = app.s.clone().expect("no world was made on the land");
        assert!(app.toasts.iter().any(|t| !t.error && t.text.starts_with("The land file was written again after the form read it.") && t.text.contains("64 x 40 cells")),
                "nothing said the land had changed: {:?}", app.toasts.iter().map(|t| &t.text).collect::<Vec<_>>());
        // and it is the land as it was written last
        let now = world::geography::rimmed(&crate::landfile::read(&path).unwrap().grid);
        assert_eq!(lk(&s.meta)["map"]["cells"].as_str(), Some(crate::landfile::cells_hash(&now).as_str()));
        let dir = s.dir.clone();
        drop(app);
        drop(s);
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    /// A founding that the file system refuses says which folder would not be written, and the form says no world was
    /// made: what the system says alone ("File name too long") names nothing a player can act on.
    #[test]
    fn a_folder_that_cannot_be_written_is_named() {
        let name = "n".repeat(300);
        let Err(e) = Session::new_with(&name, &Founding::plain(3, 64, 36)) else { panic!("a folder with a name of 300 letters was made") };
        let said = e.to_string();
        assert!(said.starts_with("its folder ") && said.contains(&name) && said.contains("could not be written: "), "{said}");
        assert!(e.raw_os_error().is_none() && said.contains("os error"), "what the system said was lost: {said}");
        // a founding refused for its own reasons is said as it was
        let Err(e) = Session::new_with("barren", &Founding::plain(24, 16, 16)) else { panic!("seed 24 at 16 x 16 was founded") };
        assert!(!e.to_string().contains("its folder"), "{e}");
    }

    /// The form closed without founding a world opens again as it was left, and says so, and Defaults puts the plain
    /// world back; a form never closed opens as it first stands. (That a world founded from the form leaves nothing
    /// kept is in `create_founds_the_world_the_form_shows_and_runs_its_years`.)
    #[test]
    fn the_form_closed_without_a_world_opens_again_as_it_was_left() {
        for close in ["esc", "cancel"] {
            let mut app = App::new();
            app.open_new_world();
            app.mui.set_input("in:name", "Kept");
            app.mui.set_input(&id("land_pct"), "45");
            app.new_world_act(Act::Changed(id("land_pct")));
            draw(&mut app, 80, 24);
            if close == "esc" { press(&mut app, KeyCode::Esc); } else { app.new_world_act(Act::Pressed("cancel".into())); }
            assert!(matches!(app.modal, Modal::None), "{close} did not close the form");
            app.open_new_world();
            assert_eq!((app.mui.input("in:name").as_str(), app.mui.input(&id("land_pct")).as_str()), ("Kept", "45"), "{close}");
            assert_eq!(app.mui.sel("wpreset"), Some(json!("custom")));
            assert!(app.toasts.last().is_some_and(|t| t.text.starts_with("The form is as you left it")), "{close}");
            // Defaults puts the plain world back, as the form says
            app.new_world_act(Act::Pressed("defaults".into()));
            assert_eq!(app.mui.input(&id("land_pct")), "33%");
        }
        // a fresh app, a form never closed: it opens as it first stands
        let mut app = App::new();
        app.open_new_world();
        assert_eq!((app.mui.input("in:name").as_str(), app.mui.input("in:seed").as_str()), ("", "1"));
    }

    /// A preset chosen over settings made by hand says how many it took the place of; chosen over another preset, or
    /// over the plain world, it has nothing to say.
    #[test]
    fn a_preset_chosen_over_settings_made_by_hand_says_so() {
        let mut app = App::new();
        app.open_new_world();
        let pick = |app: &mut App, name: &str| { choose(&mut app.mui, "wpreset", &json!(name)); app.new_world_act(Act::Changed("wpreset".into())); };
        pick(&mut app, "crowded");
        pick(&mut app, "sparse");
        assert!(app.toasts.is_empty(), "a preset chosen over a preset was remarked on: {:?}", app.toasts.iter().map(|t| &t.text).collect::<Vec<_>>());
        app.mui.set_input(&id("ruins_pct"), "400");
        app.new_world_act(Act::Changed(id("ruins_pct")));
        app.mui.set_input(&id("magic_pct"), "250");
        app.new_world_act(Act::Changed(id("magic_pct")));
        assert_eq!(app.mui.sel("wpreset"), Some(json!("custom")));
        pick(&mut app, "sparse");
        let said = app.toasts.last().map(|t| t.text.clone()).unwrap_or_default();
        assert_eq!(said, "Sparse took the place of 2 settings made by hand.");
        // a box that cannot be read was made by hand too, though what it held cannot be counted
        app.mui.set_input(&id("towns"), "many");
        pick(&mut app, "standard");
        assert_eq!(app.toasts.last().map(|t| t.text.as_str()), Some("Standard took the place of the settings made by hand."));
        assert_eq!(read_settings(&app.mui), Ok(WorldSettings::default()));
    }

    /// A path typed into the land box that begins `~/` is read from the home folder; any other is as it was typed.
    #[test]
    fn a_land_path_from_the_home_folder_is_read_from_there() {
        let home = Some(PathBuf::from("/home/someone"));
        assert_eq!(land_path_from(" ~/lands/mine.png ", home.clone()), PathBuf::from("/home/someone/lands/mine.png"));
        assert_eq!(land_path_from("~/lands/mine.png", None), PathBuf::from("~/lands/mine.png"));
        assert_eq!(land_path_from("lands/mine.png", home.clone()), PathBuf::from("lands/mine.png"));
        assert_eq!(land_path_from("/abs/mine.png", home.clone()), PathBuf::from("/abs/mine.png"));
        assert_eq!(land_path_from("~other/mine.png", home), PathBuf::from("~other/mine.png"));
    }

    /// What was typed is said back briefly and safely: a value of any length names its field in a refusal short
    /// enough to be shown, and a world's name too long for a folder is refused before anything is founded.
    #[test]
    fn a_refusal_is_short_whatever_was_typed() {
        let long = "7".repeat(5000);
        for box_id in ["in:seed".to_string(), "in:years".to_string(), id("land_pct"), seat(2), "in:width".to_string()] {
            let mut u = form();
            choose(&mut u, "size", &json!(CUSTOM));
            u.set_input(&box_id, &long);
            let e = refused(&u);
            assert!(e.chars().count() < 300 && e.ends_with("No world was made."), "{box_id}: a refusal of {} characters", e.chars().count());
        }
        let mut u = form();
        u.set_input("in:name", &"n".repeat(NAME_MOST + 1));
        assert_eq!(refused(&u), format!("World name: {NAME_MOST} characters at most, and this is {}. No world was made.", NAME_MOST + 1));
        u.set_input("in:name", &"n".repeat(NAME_MOST));
        assert!(made(&u).is_ok());
    }

    #[test]
    fn enter_in_a_box_goes_to_the_next_field_and_founds_nothing() {
        let mut app = App::new();
        app.open_new_world();
        draw(&mut app, 80, 24);
        assert_eq!(app.mui.focus, "in:name");
        press(&mut app, KeyCode::Enter);
        assert_eq!(app.mui.focus, "in:seed");
        assert!(app.s.is_none() && matches!(app.modal, Modal::NewWorld), "a stray Enter founded a world");
    }

    #[test]
    fn page_down_and_the_wheel_scroll_the_form_and_take_the_focus_along() {
        for wheel in [false, true] {
            let mut app = App::new();
            app.open_new_world();
            draw(&mut app, 80, 24);
            assert_eq!(app.mui.focus, "in:name");
            let step = |app: &mut App, down: bool| {
                if wheel {
                    let kind = if down { MouseEventKind::ScrollDown } else { MouseEventKind::ScrollUp };
                    app.mouse(MouseEvent { kind, column: 40, row: 12, modifiers: KeyModifiers::NONE });
                } else {
                    press(app, if down { KeyCode::PageDown } else { KeyCode::PageUp });
                }
            };
            let shows = |app: &App, id: &str| app.mui.hits.iter().any(|(_, x)| x == id);
            // down to the foot of the form, drawing after each step as the game does: the view never goes back
            let mut last = 0;
            for _ in 0..80 {
                if shows(&app, "ok") { break; }
                step(&mut app, true);
                draw(&mut app, 80, 24);
                assert!(app.form_scroll > last, "the view went back to {} from {last} (wheel: {wheel})", app.form_scroll);
                last = app.form_scroll;
            }
            assert!(shows(&app, "ok"), "the foot of the form was never reached (wheel: {wheel})");
            assert!(!shows(&app, "in:name"));
            let focus = app.mui.focus.clone();
            assert!(shows(&app, &focus), "the focus {focus} was left out of view (wheel: {wheel})");
            let held = app.form_scroll;
            draw(&mut app, 80, 24);
            assert_eq!(app.form_scroll, held, "a frame scrolled the form back (wheel: {wheel})");
            // and back to the top
            for _ in 0..80 {
                if app.form_scroll == 0 { break; }
                step(&mut app, false);
                draw(&mut app, 80, 24);
            }
            assert_eq!(app.form_scroll, 0, "wheel: {wheel}");
            assert!(shows(&app, "in:name"), "wheel: {wheel}");
        }
    }

    #[test]
    fn create_refuses_a_seed_that_is_not_a_number_and_makes_nothing() {
        let mut app = App::new();
        app.open_new_world();
        app.mui.set_input("in:seed", "twelve");
        app.new_world_act(Act::Pressed("ok".into()));
        assert!(!app.wake_world(), "a form that could not be read left a world waiting to be founded");
        assert!(app.s.is_none());
        assert!(matches!(app.modal, Modal::NewWorld));
        let t = app.toasts.last().expect("nothing was said");
        assert!(t.error && t.text.starts_with("Seed:") && t.text.ends_with("No world was made."), "{}", t.text);
    }

    #[test]
    fn create_founds_the_world_the_form_shows_and_runs_its_years() {
        let mut app = App::new();
        app.open_new_world();
        app.mui.set_input("in:name", &format!("form test {}", std::process::id()));
        app.mui.set_input("in:seed", "3");
        choose(&mut app.mui, "size", &json!(0));
        app.new_world_act(Act::Changed("size".into()));
        app.mui.set_input(&id("land_pct"), "45");
        app.new_world_act(Act::Changed(id("land_pct")));
        assert_eq!(app.mui.sel("wpreset"), Some(json!("custom")));
        app.mui.set_input("in:years", "5");
        app.new_world_act(Act::Pressed("ok".into()));
        // Create reads the form and says the world is waking; it is founded on the loop's next turn, after that frame
        assert!(app.s.is_none() && matches!(app.modal, Modal::NewWorld), "the world was founded before a frame could say so");
        assert!(app.toasts.last().is_some_and(|t| !t.error && t.text.starts_with("The world wakes")), "nothing said the world was waking");
        assert!(app.wake_world());
        assert!(!app.wake_world(), "the world was founded twice");
        let s = app.s.clone().expect("no world was made");
        assert!(matches!(app.modal, Modal::None));
        // a world founded from the form leaves nothing kept: opened again, the form is as it first stands
        app.open_new_world();
        assert_eq!((app.mui.input("in:name").as_str(), app.mui.input("in:seed").as_str(), app.mui.input(&id("land_pct")).as_str()), ("", "1", "33%"));
        assert!(!app.toasts.last().is_some_and(|t| t.text.starts_with("The form is as you left it")), "a founded world left its form kept");
        crate::session::wait_for_years(&s);
        let meta = lk(&s.meta).clone();
        let (_, w, h) = SIZES[0];
        assert_eq!((meta["seed"].as_u64(), meta["width"].as_u64(), meta["height"].as_u64()), (Some(3), Some(w as u64), Some(h as u64)));
        assert_eq!(meta["settings"], json!({"land_pct": 45}));
        assert!(meta["map"].is_null());
        assert_eq!(lk(&s.world).year, 5);
        let dir = s.dir.clone();
        drop(app);
        drop(s);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn create_founds_a_world_on_a_land_of_your_own_that_reopens_the_same() {
        // The land of the plain seed 3 world at 120 x 68, with its rim of sea painted over with plains, saved as a
        // picture with one pixel a shade off its colour.
        let (_, st) = Session::founding("land", &Founding::plain(3, 120, 68)).unwrap();
        let mut drawn = st.map.terrain.clone();
        let (h, w) = (drawn.h, drawn.w);
        for r in 0..h { for c in 0..w { if r < 2 || c < 2 || r + 2 >= h || c + 2 >= w { drawn.v[r * w + c] = 1; } } }
        let mut data: Vec<u8> = drawn.v.iter().flat_map(|&t| crate::landfile::PALETTE[t as usize]).collect();
        let mid = (h / 2 * w + w / 2) * 3;
        data[mid] += 1;
        let mut bytes = Vec::new();
        let mut enc = png::Encoder::new(&mut bytes, w as u32, h as u32);
        enc.set_color(png::ColorType::Rgb);
        enc.set_depth(png::BitDepth::Eight);
        let mut wr = enc.write_header().unwrap();
        wr.write_image_data(&data).unwrap();
        wr.finish().unwrap();
        let folder = std::env::temp_dir().join(format!("ageforge-land-create-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        let path = folder.join("drawn.png");
        std::fs::write(&path, &bytes).unwrap();

        let mut app = App::new();
        app.open_new_world();
        app.mui.set_input("in:name", &format!("land form test {}", std::process::id()));
        app.mui.set_input("in:seed", "3");
        app.mui.set_input("in:land", path.to_str().unwrap());
        app.new_world_act(Act::Changed("in:land".into()));
        app.mui.set_input("in:years", "3");
        app.new_world_act(Act::Pressed("ok".into()));
        assert!(app.wake_world());
        let s = app.s.clone().expect("no world was made on the land");
        assert!(!app.toasts.iter().any(|t| t.text.contains("written again")), "a land file that had not changed was said to have");
        assert!(app.toasts.iter().any(|t| !t.error && t.text.starts_with("1 pixel of the land file")), "the stray pixel was not told");
        crate::session::wait_for_years(&s);
        let read = crate::landfile::read(&path).unwrap().grid;
        let rimmed = world::geography::rimmed(&read);
        let meta = lk(&s.meta).clone();
        assert_eq!((meta["width"].as_u64(), meta["height"].as_u64()), (Some(120), Some(68)));
        assert_eq!(meta["map"]["cells"].as_str(), Some(crate::landfile::cells_hash(&rimmed).as_str()), "the record does not name the land, rimmed");
        assert_ne!(crate::landfile::cells_hash(&rimmed), crate::landfile::cells_hash(&read), "the drawn land had its rim already");
        assert!(meta["settings"].is_null());
        assert!(s.dir.join(crate::landfile::LAND_FILE).exists(), "the land was not kept in the world's folder");
        assert_eq!(lk(&s.world).year, 3);
        let before = lk(&s.world).to_snapshot("");
        let dir = s.dir.clone();
        drop(app);
        drop(s);
        let r = Session::load(&dir).expect("the world on a land of its own did not reopen");
        let (year, after) = { let w = lk(&r.world); (w.year, w.to_snapshot("")) };
        drop(r);
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::remove_dir_all(&folder);
        assert_eq!(year, 3);
        assert!(before == after, "the world reopened as another");
    }
}
