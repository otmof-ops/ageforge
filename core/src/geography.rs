//! The map: continents and island chains, terrain, mana, landmasses and seas (after geography.make_world).

use crate::grid::{dilate, edt, label, quantile, value_noise, Grid};
use crate::rng::Pcg64;
use crate::settings::{share, Dial, WorldSettings};
use crate::tables::*;

pub struct Land {
    pub id: usize,
    pub name: String,
    pub size: usize,
    pub kind: &'static str, // "continent", "great isle", "isle"
    pub center: (usize, usize),
    pub found_by: Vec<(i64, i64)>,   // (realm or -1 for pirates, year)
}

pub struct Map {
    pub h: usize,
    pub w: usize,
    pub terrain: Grid<i8>,
    pub mana: Grid<f64>,
    pub landmass: Grid<i32>,
    pub lands: Vec<Land>,
    pub coast: Grid<bool>,
    pub sea_dist: Grid<f64>,
    pub sea_of: Grid<i32>,
    pub sea_names: Vec<(usize, String)>,
}

/// The land of a new world: `shape` draws it from the seed, and `finish` reads everything else off it. With `given`,
/// a land a player drew stands in for the one the seed shaped. The seed's own land is still drawn first and set aside,
/// so the world's luck falls as it would have: a land written out and given back unedited founds the very world it was
/// written from, and an edited one differs only where it was edited and in what follows from that.
pub fn make_world(h: usize, w: usize, rng: &mut Pcg64, set: &WorldSettings, given: Option<&Grid<i8>>) -> Map {
    let (shaped, n) = shape(h, w, rng, set);
    let terrain = match given {
        Some(g) => {
            assert!(g.h == h && g.w == w, "a given land must be the size of its world: it is {} x {}, the world {w} x {h}", g.w, g.h);
            rimmed(g)
        }
        None => shaped,
    };
    finish(terrain, n, rng, set)
}

/// A landmass of this many cells is a continent, and of this many a great isle. Anything smaller is an isle.
pub const CONTINENT: usize = 1500;
pub const GREAT_ISLE: usize = 300;

/// The landmasses of a land by kind, as the founding will count them: continents, great isles and isles. Cells
/// joined edge to edge are one landmass; cells that touch only at a corner are apart.
pub fn landmasses(terrain: &Grid<i8>) -> [usize; 3] {
    let land = Grid { h: terrain.h, w: terrain.w, v: terrain.v.iter().map(|&t| t != OCEAN).collect::<Vec<bool>>() };
    let (lab, count) = label(&land);
    let mut sizes = vec![0usize; count];
    for &l in &lab.v { if l >= 0 { sizes[l as usize] += 1; } }
    let mut kinds = [0; 3];
    for size in sizes { kinds[if size >= CONTINENT { 0 } else if size >= GREAT_ISLE { 1 } else { 2 }] += 1; }
    kinds
}

/// A given land as the founding needs it: every cell one of the seven terrains (anything else is sea), and the two
/// cells at every edge sea. The seed's own lands keep that rim, and the founding counts on it.
pub fn rimmed(g: &Grid<i8>) -> Grid<i8> {
    let (h, w) = (g.h, g.w);
    let mut t = g.clone();
    for r in 0..h {
        for c in 0..w {
            let edge = r < 2 || r + 2 >= h || c < 2 || c + 2 >= w;
            if edge || !(OCEAN..=DESERT).contains(&t.v[r * w + c]) { t.v[r * w + c] = OCEAN; }
        }
    }
    t
}

/// The shape of the land, drawn from the seed: its terrain, and the number of landmasses it was shaped from. The
/// settings stand beside the draws they bear on and take none of them away.
fn shape(h: usize, w: usize, rng: &mut Pcg64, set: &WorldSettings) -> (Grid<i8>, usize) {
    let n = rng.integers(6, 9) as usize;
    let n = if set.landmasses > 0 { set.landmasses as usize } else { n };
    let scale = h.min(w) as f64;
    let wy = value_noise(h, w, rng, 5, 2);
    let wx = value_noise(h, w, rng, 5, 2);
    let mut blobs: Vec<(f64, f64, f64, f64, f64)> = Vec::new();
    for i in 0..n {
        let cy = rng.uniform(0.15, 0.85) * h as f64;
        let cx = rng.uniform(0.08, 0.92) * w as f64;
        let ry = rng.uniform(0.13, 0.26) * scale * if i < 2 { 1.4 } else { 1.0 };
        let rx = ry * rng.uniform(0.9, 1.9);
        let ang = rng.uniform(0.0, std::f64::consts::PI);
        blobs.push((cy, cx, ry, rx, ang));
    }
    // the nearest and second-nearest blob distance at every cell
    let mut d0 = Grid::new(h, w, f64::MAX);
    let mut d1 = Grid::new(h, w, f64::MAX);
    for r in 0..h {
        for c in 0..w {
            let i = r * w + c;
            let (dy0, dx0) = (r as f64 + (wy.v[i] - 0.5) * scale * 0.35, c as f64 + (wx.v[i] - 0.5) * scale * 0.35);
            for &(cy, cx, ry, rx, ang) in &blobs {
                let (dy, dx) = (dy0 - cy, dx0 - cx);
                let u = (dx * ang.cos() + dy * ang.sin()) / rx;
                let v = (-dx * ang.sin() + dy * ang.cos()) / ry;
                let d = u.hypot(v);
                if d < d0.v[i] {
                    d1.v[i] = d0.v[i];
                    d0.v[i] = d;
                } else if d < d1.v[i] {
                    d1.v[i] = d;
                }
            }
        }
    }
    let mut bump = Grid::new(h, w, 0.0f64);
    for i in 0..h * w {
        bump.v[i] = (1.0 - d0.v[i]).clamp(0.0, 1.0) * ((d1.v[i] - d0.v[i]) / 0.25).clamp(0.0, 1.0);
    }
    // the seed draws how many chains of isles there are; the setting keeps that number, none of it, or twice it
    let chains = rng.integers(5, 10);
    let chains = match set.island_chains { Dial::Low => 0, Dial::Normal => chains, Dial::High => chains * 2 };
    for _ in 0..chains {
        let (mut y0, mut x0) = (rng.uniform(0.0, h as f64), rng.uniform(0.0, w as f64));
        let mut ang = rng.uniform(0.0, 2.0 * std::f64::consts::PI);
        for _ in 0..rng.integers(4, 12) {
            ang += rng.normal(0.0, 0.4);
            y0 += ang.sin() * scale * 0.04;
            x0 += ang.cos() * scale * 0.04;
            let rr = rng.uniform(0.008, 0.025) * scale;
            let (r_lo, r_hi) = (((y0 - rr).floor().max(0.0)) as usize, ((y0 + rr).ceil().min(h as f64 - 1.0)).max(0.0) as usize);
            let (c_lo, c_hi) = (((x0 - rr).floor().max(0.0)) as usize, ((x0 + rr).ceil().min(w as f64 - 1.0)).max(0.0) as usize);
            for r in r_lo..=r_hi.min(h - 1) {
                for c in c_lo..=c_hi.min(w - 1) {
                    let v = (1.0 - (r as f64 - y0).hypot(c as f64 - x0) / rr).clamp(0.0, 1.0) * 0.9;
                    let i = r * w + c;
                    if v > bump.v[i] {
                        bump.v[i] = v;
                    }
                }
            }
        }
    }
    let ns = value_noise(h, w, rng, 5, 3);
    let elev: Vec<f64> = (0..h * w).map(|i| bump.v[i] * 0.8 + ns.v[i] * 0.25).collect();
    let cut = quantile(&elev, 1.0 - share(set.land_pct));
    let mut land = Grid::new(h, w, false);
    for r in 0..h {
        for c in 0..w {
            let i = r * w + c;
            let edge = r < 2 || r >= h - 2 || c < 2 || c >= w - 2;
            land.v[i] = !edge && elev[i] >= cut && (d1.v[i] - d0.v[i]) > 0.06;
        }
    }
    let moist = value_noise(h, w, rng, 5, 3);
    let land_idx: Vec<usize> = (0..h * w).filter(|&i| land.v[i]).collect();
    let lm: Vec<f64> = land_idx.iter().map(|&i| moist.v[i]).collect();
    let le: Vec<f64> = land_idx.iter().map(|&i| elev[i]).collect();
    // how dry a cell must be for desert, how wet for forest and for swamp; how high for hills and for mountains
    let wet = match set.rainfall { Dial::Low => (0.40, 0.78, 0.96), Dial::Normal => (0.18, 0.55, 0.86), Dial::High => (0.06, 0.32, 0.70) };
    let high = match set.mountains { Dial::Low => (0.90, 0.975), Dial::Normal => (0.80, 0.93), Dial::High => (0.62, 0.82) };
    let (mq0, mq1, mq2) = (quantile(&lm, wet.0), quantile(&lm, wet.1), quantile(&lm, wet.2));
    let (e45, e80, e93) = (quantile(&le, 0.45), quantile(&le, high.0), quantile(&le, high.1));
    let mut terrain = Grid::new(h, w, OCEAN);
    for r in 0..h {
        let lat = ((r as f64 / h as f64) - 0.5).abs() * 2.0;
        for c in 0..w {
            let i = r * w + c;
            if !land.v[i] {
                continue;
            }
            let (m, e) = (moist.v[i], elev[i]);
            let mut t = PLAINS;
            if m > mq1 { t = FOREST; }
            if m < mq0 && lat < 0.6 { t = DESERT; }
            if m > mq2 && e < e45 { t = SWAMP; }
            if e >= e80 { t = HILLS; }
            if e >= e93 { t = MOUNTAIN; }
            terrain.v[i] = t;
        }
    }
    (terrain, n)
}

/// Everything a world reads off its land: the mana in it (ley lines and pools, drawn from the seed), its landmasses
/// and their names, its coasts and its seas.
fn finish(terrain: Grid<i8>, n: usize, rng: &mut Pcg64, set: &WorldSettings) -> Map {
    let (h, w) = (terrain.h, terrain.w);
    let land = Grid { h, w, v: terrain.v.iter().map(|&t| t != OCEAN).collect::<Vec<bool>>() };
    let magic = share(set.magic_pct);
    let ley = value_noise(h, w, rng, 3, 3);
    let mut mana = Grid::new(h, w, 0.0f64);
    for i in 0..h * w {
        mana.v[i] = (-((ley.v[i] - 0.5) / 0.025).powi(2)).exp();
    }
    for _ in 0..4 * n {
        let (pr, pc) = (rng.integers(0, h as i64) as f64, rng.integers(0, w as i64) as f64);
        let (r_lo, r_hi) = ((pr - 16.0).max(0.0) as usize, ((pr + 16.0) as usize).min(h - 1));
        let (c_lo, c_hi) = ((pc - 16.0).max(0.0) as usize, ((pc + 16.0) as usize).min(w - 1));
        for r in r_lo..=r_hi {
            for c in c_lo..=c_hi {
                mana.v[r * w + c] += 0.9 * (-((r as f64 - pr).powi(2) + (c as f64 - pc).powi(2)) / 32.0).exp();
            }
        }
    }
    for i in 0..h * w {
        mana.v[i] = if land.v[i] { (mana.v[i] * magic).clamp(0.0, 1.0) } else { 0.0 };
    }
    // landmasses, named by size
    let (lab, count) = label(&land);
    let mut sizes = vec![0usize; count];
    let mut sy = vec![0.0f64; count];
    let mut sx = vec![0.0f64; count];
    for r in 0..h {
        for c in 0..w {
            let l = lab.at(r, c);
            if l >= 0 {
                sizes[l as usize] += 1;
                sy[l as usize] += r as f64;
                sx[l as usize] += c as f64;
            }
        }
    }
    let mut order: Vec<usize> = (0..count).collect();
    order.sort_by_key(|&i| std::cmp::Reverse(sizes[i]));
    let mut used = std::collections::HashSet::new();
    let mut lands: Vec<Land> = Vec::new();
    for &i in &order {
        let size = sizes[i];
        let kind = if size >= CONTINENT { "continent" } else if size >= GREAT_ISLE { "great isle" } else { "isle" };
        let mut nm = String::new();
        for _ in 0..100 {
            nm = match kind {
                "continent" => format!("{}{}", rng.choose(&LAND_A), rng.choose(&LAND_B)),
                "great isle" => format!("{}{} Isle", rng.choose(&LAND_A), rng.choose(&LAND_B)),
                _ => format!("{} Isle", rng.choose(&ISLE_A)),
            };
            if used.insert(nm.clone()) {
                break;
            }
        }
        lands.push(Land { id: i, name: nm, size, kind,
                          center: ((sy[i] / size as f64) as usize, (sx[i] / size as f64) as usize), found_by: vec![] });
    }
    lands.sort_by_key(|l| l.id);
    let coast = {
        let sea = Grid { h, w, v: land.v.iter().map(|&x| !x).collect() };
        let near_sea = dilate(&sea);
        Grid { h, w, v: (0..h * w).map(|i| land.v[i] && near_sea.v[i]).collect() }
    };
    let (sea_dist, _) = edt(&land);
    // each sea cell takes the name of the nearest landmass that is not a small isle
    let big: Vec<bool> = lands.iter().map(|l| l.kind != "isle").collect();
    let feature = Grid { h, w, v: (0..h * w).map(|i| lab.v[i] >= 0 && big[lab.v[i] as usize]).collect() };
    let (_, idx) = edt(&feature);
    let mut sea_of = Grid::new(h, w, -1i32);
    for i in 0..h * w {
        if !land.v[i] {
            let (r, c) = idx.v[i];
            sea_of.v[i] = lab.at(r, c);
        }
    }
    let sea_names = lands.iter().filter(|l| l.kind != "isle")
        .map(|l| (l.id, format!("{} {}", rng.choose(&SEA_A), l.name))).collect();
    Map { h, w, terrain, mana, landmass: lab, lands, coast, sea_dist, sea_of, sea_names }
}
