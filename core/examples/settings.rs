//! What a world's settings found, and what the world has become some years on, for judging a setting or a preset
//! against the plain world (`settings.rs`). For each preset, or for the one named, and for each seed from 1 it prints
//! one line of JSON: the land (its share of the map, and its continents, great isles and isles), the realms (by people),
//! towns and people the world is founded with, and after the years the realms that stand and the most that ever stood
//! at once, the towns, the people, and the monsters and dragons alive.
//!
//!     cargo run --release -p ageforge_core --example settings -- [--preset NAME] [--set KEY=VALUE]... [--seeds 3] [--years 300] [--size 240x135]

use _core::engine::seed_state;
use _core::geography::landmasses;
use _core::settings::{preset, PRESETS};
use _core::state::State;
use _core::tables::OCEAN;
use serde_json::json;

fn arg(args: &[String], key: &str) -> Option<String> { args.iter().position(|a| a == key).and_then(|i| args.get(i + 1).cloned()) }

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let seeds: u64 = arg(&args, "--seeds").map_or(3, |s| s.parse().expect("--seeds N"));
    let years: i64 = arg(&args, "--years").map_or(300, |s| s.parse().expect("--years N"));
    let (w, h): (usize, usize) = arg(&args, "--size").map_or((240, 135), |s| {
        let (w, h) = s.split_once('x').expect("--size WxH");
        (w.parse().expect("--size WxH"), h.parse().expect("--size WxH"))
    });
    let sets: Vec<(&str, &str)> = args.windows(2).filter(|p| p[0] == "--set").map(|p| p[1].split_once('=').expect("--set KEY=VALUE")).collect();
    let named = arg(&args, "--preset");
    let names: Vec<&str> = match &named { Some(n) => vec![n.as_str()], None => PRESETS.iter().map(|p| p.0).collect() };
    for name in names {
        let mut set = preset(name).unwrap_or_else(|| panic!("no preset is called {name}"));
        for (key, text) in &sets { set.set_text(key, text).unwrap_or_else(|e| panic!("{e}")); }
        set.check().unwrap_or_else(|e| panic!("{e}"));
        for seed in 1..=seeds {
            let (s, i) = seed_state(seed);
            let mut st = State::new_world_with(w, h, s, i, &set, None);
            let towns = |st: &State| st.towns.iter().filter(|t| t.alive).count();
            let people = |st: &State| st.towns.iter().filter(|t| t.alive).map(|t| t.pop).sum::<f64>().round();
            let land = st.map.terrain.v.iter().filter(|&&t| t != OCEAN).count();
            let by_people: Vec<usize> = (0..4).map(|f| st.realms.iter().filter(|k| !k.extinct && k.people == f).count()).collect();
            let founded = json!({ "realms": st.realms_standing(), "by_people": by_people, "towns": towns(&st), "people": people(&st) });
            let mut most = st.realms_standing();
            for _ in 0..years {
                st.run_years(1);
                most = most.max(st.realms_standing());
            }
            let dragons = st.alive_beasts().filter(|m| m.alive && m.kind == "dragon").count();
            println!("{}", json!({
                "preset": name, "seed": seed, "size": [w, h], "changed": set.differing(),
                "land_pct": (1000.0 * land as f64 / (w * h) as f64).round() / 10.0, "landmasses": landmasses(&st.map.terrain),
                "founded": founded,
                "after": { "years": years, "realms": st.realms_standing(), "most_realms": most, "towns": towns(&st), "people": people(&st),
                           "monsters": st.alive_beasts().filter(|m| m.alive).count() - dragons, "dragons": dragons },
            }));
        }
    }
}
