//! The settings a world is founded under (`settings.rs`): what a record holds of them, the presets, a land that is
//! given instead of drawn, and that the plain world is untouched by there being any settings at all.

use _core::engine::seed_state;
use _core::geography::rimmed;
use _core::grid::Grid;
use _core::settings::{field, preset, Dial, Field, Homelands, Kind, Limits, WorldSettings, FIELDS, GROUPS, PRESETS};
use _core::state::State;
use _core::tables::{DESERT, FOREST, OCEAN, PLAINS};
use serde_json::{json, Value};

const W: usize = 120;
const H: usize = 68;

fn founded(seed: u64, set: &WorldSettings, land: Option<&Grid<i8>>) -> State {
    let (s, i) = seed_state(seed);
    State::new_world_with(W, H, s, i, set, land)
}

/// A value the setting may hold that is not the plain world's.
fn off_default(f: &Field) -> Value {
    let plain = WorldSettings::default().get(f.key).unwrap();
    match f.kind {
        Kind::Whole { min, max, .. } => if plain == json!(min) { json!(max) } else { json!(min) },
        Kind::Words(w) => if plain == json!(w[2]) { json!(w[0]) } else { json!(w[2]) },
        Kind::Peoples { max } => json!([1, 0, max, 3]),
    }
}

/// The values at the edges of what the setting may hold.
fn edges(f: &Field) -> Vec<Value> {
    match f.kind {
        Kind::Whole { min, max, zero, .. } => { let mut v = vec![json!(min), json!(max)]; if zero.is_some() { v.push(json!(0)); } v }
        Kind::Words(w) => vec![json!(w[0]), json!(w[1]), json!(w[2])],
        Kind::Peoples { max } => vec![json!([1, 0, 0, 0]), json!([0, 0, 0, 1]), json!([0, max, 0, 0]), json!([max, max, max, max])],
    }
}

#[test]
fn the_plain_world_has_no_settings_in_its_record() {
    let plain = WorldSettings::default();
    assert_eq!(plain.to_meta(), None);
    assert!(plain.differing().is_empty());
    assert!(plain.told().is_empty());
    assert_eq!(plain.check(), Ok(()));
    assert_eq!(WorldSettings::from_meta(&Value::Null), Ok(plain.clone()));
    assert_eq!(WorldSettings::from_meta(&json!({})), Ok(plain));
}

#[test]
fn the_list_of_settings_is_whole() {
    assert_eq!(FIELDS.len(), 18);
    for f in &FIELDS {
        assert!(GROUPS.contains(&f.group), "{} stands under a heading there is none of", f.key);
        assert!(field(f.key).is_some_and(|g| g.key == f.key));
        assert!(WorldSettings::default().get(f.key).is_some(), "{} cannot be read", f.key);
        assert_eq!(f.whole_life, f.group == GROUPS[4], "{}: the last heading is the settings that last", f.key);
    }
    let mut keys: Vec<&str> = FIELDS.iter().map(|f| f.key).collect();
    keys.sort_unstable();
    keys.dedup();
    assert_eq!(keys.len(), FIELDS.len(), "two settings share a key");
    assert!(field("sea_monsters").is_none());
    assert_eq!(WorldSettings::default().get("sea_monsters"), None);
}

/// Every setting, one at a time and then all together: what is set is what the record holds, alone, and a record
/// read back is the same settings. A setting whose key led to another's field would fail here.
#[test]
fn every_setting_goes_into_a_record_and_comes_back() {
    let mut all = WorldSettings::default();
    for f in &FIELDS {
        let v = off_default(f);
        let mut s = WorldSettings::default();
        s.set(f.key, &v).unwrap_or_else(|e| panic!("{}: {e}", f.key));
        assert_eq!(s.get(f.key), Some(v.clone()), "{}", f.key);
        assert_eq!(s.differing(), vec![f.key]);
        let meta = s.to_meta().expect("a setting off its default is in the record");
        assert_eq!(meta, json!({f.key: v.clone()}), "{}: the record holds that setting and no other", f.key);
        // through the text of a record, as a saved world is read
        let read: Value = serde_json::from_str(&meta.to_string()).unwrap();
        assert_eq!(WorldSettings::from_meta(&read), Ok(s.clone()), "{}", f.key);
        // and through what a player reads and types
        let mut typed = WorldSettings::default();
        typed.set_text(f.key, &s.text(f.key)).unwrap_or_else(|e| panic!("{}: {e}", f.key));
        assert_eq!(typed, s, "{}: what is shown can be typed back", f.key);
        assert_eq!(s.told().len(), 1);
        assert_eq!(s.check(), Ok(()));
        all.set(f.key, &v).unwrap();
    }
    assert_eq!(all.differing().len(), FIELDS.len());
    let meta = all.to_meta().unwrap();
    assert_eq!(meta.as_object().unwrap().len(), FIELDS.len());
    assert_eq!(WorldSettings::from_meta(&meta), Ok(all));
}

#[test]
fn the_edges_of_every_setting_are_taken_and_a_step_past_them_refused() {
    for f in &FIELDS {
        for v in edges(f) {
            let mut s = WorldSettings::default();
            assert_eq!(s.set(f.key, &v), Ok(()), "{} {v}", f.key);
        }
        if let Kind::Whole { min, max, zero, .. } = f.kind {
            let mut s = WorldSettings::default();
            assert!(s.set(f.key, &json!(max + 1)).is_err(), "{} {}", f.key, max + 1);
            if min > 0 && !(min == 1 && zero.is_some()) { assert!(s.set(f.key, &json!(min - 1)).is_err(), "{} {}", f.key, min - 1); }
            assert!(s.set(f.key, &json!(-1)).is_err(), "{} -1", f.key);
            assert_eq!(s, WorldSettings::default(), "{}: a refused value changes nothing", f.key);
        }
    }
}

#[test]
fn a_record_that_cannot_be_this_world_is_refused() {
    let bad = [
        json!({"sea_monsters": 3}),
        json!({"land_pct": "45"}), json!({"land_pct": 45.5}), json!({"land_pct": 14}), json!({"land_pct": 61}), json!({"land_pct": null}),
        json!({"landmasses": 17}), json!({"towns": 33}), json!({"max_realms": 1}), json!({"max_realms": 501}),
        json!({"memory_years": 199}), json!({"memory_years": 10_001}), json!({"magic_pct": 24}), json!({"wildlife_pct": 151}),
        json!({"rainfall": 2}), json!({"rainfall": "wet"}), json!({"rainfall": "Lush"}), json!({"homelands": "scattered"}),
        json!({"seats": 8}), json!({"seats": [8, 8, 8]}), json!({"seats": [8, 8, 8, 8, 8]}), json!({"seats": [8, 8, 8, "x"]}),
        json!({"seats": [17, 8, 8, 8]}), json!({"seats": [-1, 8, 8, 8]}), json!({"seats": [0, 0, 0, 0]}),
        json!([1, 2]), json!("crowded"), json!(3), json!(true),
    ];
    for v in &bad { assert!(WorldSettings::from_meta(v).is_err(), "{v} was read as a world's settings"); }
    let e = WorldSettings::from_meta(&json!({"sea_monsters": 3})).unwrap_err();
    assert!(e.contains("does not know") && e.contains("sea_monsters"), "{e}");
    // one bad setting among good ones refuses the whole record
    assert!(WorldSettings::from_meta(&json!({"land_pct": 45, "towns": 99})).is_err());
    let good = WorldSettings::from_meta(&json!({"land_pct": 45, "seats": [12, 12, 0, 12], "max_realms": 30})).unwrap();
    assert_eq!((good.land_pct, good.seats, good.max_realms), (45, [12, 12, 0, 12], 30));
    assert_eq!(good.to_meta(), Some(json!({"land_pct": 45, "seats": [12, 12, 0, 12], "max_realms": 30})));
}

#[test]
fn what_a_player_types_is_read() {
    let mut s = WorldSettings::default();
    for (key, typed, shown) in [("land_pct", "45", "45%"), ("land_pct", " 50 % ", "50%"), ("landmasses", "3", "3"), ("landmasses", "Random", "random"),
                                ("rainfall", "Lush", "lush"), ("homelands", "APART", "apart"), ("seats", "12,12,0,12", "12, 12, 0, 12"),
                                ("seats", " 1 , 2 , 3 , 4 ", "1, 2, 3, 4"), ("max_realms", "no limit", "no limit"), ("max_realms", "30", "30"),
                                ("memory_years", "everything", "everything"), ("memory_years", "0", "everything"), ("memory_years", "500", "500"),
                                ("towns", "as the land allows", "as the land allows"), ("towns", "6", "6"), ("resources_pct", "0", "0%")] {
        assert_eq!(s.set_text(key, typed), Ok(()), "{key} {typed:?}");
        assert_eq!(s.text(key), shown, "{key} {typed:?}");
    }
    let before = s.clone();
    for (key, typed) in [("land_pct", "lots"), ("land_pct", ""), ("land_pct", "4 5"), ("rainfall", "wet"), ("seats", "1,2,3"), ("seats", "a,b,c,d"),
                         ("max_realms", "1"), ("sea_monsters", "3"), ("resources_pct", "none")] {
        assert!(s.set_text(key, typed).is_err(), "{key} {typed:?} was taken");
    }
    assert_eq!(s, before, "what is refused changes nothing");
    let plain = WorldSettings::default();
    assert_eq!((plain.text("land_pct"), plain.text("landmasses"), plain.text("seats"), plain.text("max_realms"), plain.text("memory_years"), plain.text("weather")),
               ("33%".to_string(), "random".to_string(), "8, 8, 8, 8".to_string(), "no limit".to_string(), "1000".to_string(), "normal".to_string()));
    assert_eq!(plain.text("sea_monsters"), "");
}

#[test]
fn every_preset_is_a_world_that_may_be_founded() {
    for (i, &(slug, label)) in PRESETS.iter().enumerate() {
        let p = preset(slug).unwrap_or_else(|| panic!("{slug} is not a preset"));
        assert_eq!(preset(label).as_ref(), Some(&p), "{label}");
        assert_eq!(preset(&slug.to_uppercase()).as_ref(), Some(&p));
        assert_eq!(p.check(), Ok(()), "{slug}");
        assert_eq!(i == 0, p == WorldSettings::default(), "{slug}: only the first preset is the plain world");
        // a record holds a preset's values, and they read back as the same settings
        assert_eq!(WorldSettings::from_meta(&p.to_meta().unwrap_or(Value::Null)), Ok(p));
    }
    assert_eq!(preset("no such preset"), None);
    let few = preset("few-great-realms").unwrap();
    assert_eq!((few.seats, few.seat_pop_pct, few.towns, few.max_realms), ([1; 4], 300, 24, 12));
    let isles = preset("Archipelago").unwrap();
    assert_eq!((isles.land_pct, isles.landmasses, isles.island_chains, isles.homelands), (25, 14, Dial::High, Homelands::Apart));
}

/// Each preset sets these values and nothing more. They are what the README's table of presets and `ageforge
/// settings` tell players, written out here by hand: a preset changed without this list fails, and whoever changes
/// the list has the README's table to change with it.
#[test]
fn every_preset_sets_what_it_is_said_to_and_no_more() {
    let said = [
        ("standard", Value::Null),
        ("crowded", json!({"seats": [12, 12, 12, 12], "seat_pop_pct": 150, "towns": 12, "land_pct": 38})),
        ("sparse", json!({"seats": [2, 2, 2, 2], "seat_pop_pct": 60, "towns": 2, "land_pct": 28, "ruins_pct": 200, "monsters_pct": 150})),
        ("many-small-realms", json!({"seats": [16, 16, 16, 16], "seat_pop_pct": 50, "towns": 2})),
        ("few-great-realms", json!({"seats": [1, 1, 1, 1], "seat_pop_pct": 300, "towns": 24, "max_realms": 12})),
        ("archipelago", json!({"land_pct": 25, "landmasses": 14, "island_chains": "many", "homelands": "apart"})),
        ("one-great-land", json!({"land_pct": 45, "landmasses": 2, "homelands": "together"})),
        ("wild-and-magical", json!({"magic_pct": 200, "monsters_pct": 200, "dragons_pct": 200, "ruins_pct": 200})),
    ];
    assert_eq!(said.len(), PRESETS.len(), "a preset is not told of here");
    for ((slug, want), (name, _)) in said.iter().zip(PRESETS) {
        assert_eq!(*slug, name, "the presets are not in the order they are told in");
        assert_eq!(preset(slug).unwrap().to_meta().unwrap_or(Value::Null), *want, "{slug}");
    }
}

/// A refusal says back what was given, which may come from a file someone else wrote and is printed to a terminal: a
/// control character is shown as its escape and never sent, and a long value is cut short. A list of seats and a text
/// of any length are refused by their size, and what is refused changes nothing.
#[test]
fn a_refusal_says_back_what_was_given_safely_and_briefly() {
    let clean = |e: String| {
        assert!(!e.chars().any(|c| c.is_control()), "a refusal carries a control character: {e:?}");
        assert!(e.chars().count() < 260, "a refusal of {} characters: {}...", e.chars().count(), e.chars().take(120).collect::<String>());
    };
    let esc = "\u{1b}[2J\u{7}";
    let long = "9".repeat(100_000);
    let mut s = WorldSettings::default();
    for (key, typed) in [("land_pct", esc), (esc, "3"), ("rainfall", esc), ("seats", esc), ("land_pct", long.as_str()), ("seats", long.as_str()),
                         (long.as_str(), "3"), ("rainfall", long.as_str())] {
        clean(s.set_text(key, typed).unwrap_err());
    }
    let e = s.set_text("land_pct", esc).unwrap_err();
    assert!(e.ends_with("not \\u{1b}[2J\\u{7}"), "{e}");
    assert_eq!(s.set_text("land_pct", " ").unwrap_err(), "land_pct was given no value");
    let many = vec![8; 200_000];
    for v in [json!({esc: 3}), json!({"rainfall": esc}), json!({"land_pct": esc}), json!({"seats": many}), json!({"seats": [esc, 1, 2, 3]}),
              json!({long.as_str(): 1}), json!({"land_pct": long.as_str()}), json!(esc), json!([long.as_str()])] {
        clean(WorldSettings::from_meta(&v).unwrap_err());
    }
    assert_eq!(s, WorldSettings::default(), "what is refused changes nothing");
}

#[test]
fn settings_made_in_code_are_checked_too() {
    assert!(WorldSettings { land_pct: 90, ..Default::default() }.check().is_err());
    assert!(WorldSettings { seats: [0; 4], ..Default::default() }.check().is_err());
    assert!(WorldSettings { max_realms: 1, ..Default::default() }.check().is_err());
    assert!(WorldSettings { memory_years: -5, ..Default::default() }.check().is_err());
    assert_eq!(WorldSettings { seats: [0, 0, 3, 0], max_realms: 2, memory_years: 0, ..Default::default() }.check(), Ok(()));
}

/// The two doors to a founding stay one door. `new_world` is `new_world_with` under the defaults, so this cannot
/// tell the plain world from the one before there were settings: the stored fingerprints do that (`GOLDEN` in
/// `tests/world.rs`, and the hashes on record in the game's `tests/cli.rs`). What it guards is the two doors parting,
/// in any field a snapshot carries, at the founding and forty years on, and the plain world's limits and memory.
#[test]
fn the_plain_world_is_founded_the_same_through_either_door() {
    let (s, i) = seed_state(3);
    let mut a = State::new_world(W, H, s, i);
    let mut b = founded(3, &WorldSettings::default(), None);
    assert!(a.to_snapshot("") == b.to_snapshot(""), "the two foundings differ at year 0");
    assert_eq!((a.limits, a.memory_years), (Limits::default(), _core::memory::HORIZON));
    a.run_years(40);
    b.run_years(40);
    assert!(a.to_snapshot("") == b.to_snapshot(""), "the two worlds differ by year 40");
}

/// A land written out and given back as it was founds the world it was written from: the seed's own land is still
/// drawn before the given one takes its place, so no draw after it falls differently.
#[test]
fn a_land_given_back_unedited_founds_the_same_world() {
    for seed in [3, 8] {
        let set = WorldSettings::default();
        let mut a = founded(seed, &set, None);
        let land = a.map.terrain.clone();
        let mut b = founded(seed, &set, Some(&land));
        assert!(a.to_snapshot("") == b.to_snapshot(""), "seed {seed}: the given land founds another world");
        a.run_years(25);
        b.run_years(25);
        assert!(a.to_snapshot("") == b.to_snapshot(""), "seed {seed}: the worlds part by year 25");
    }
}

#[test]
fn a_given_land_is_rimmed_with_sea_and_settled() {
    // one great plain to the very edge, with a cell no terrain has a number for
    let mut drawn = Grid::new(H, W, PLAINS);
    drawn.set(H / 2, W / 2, 9);
    drawn.set(10, 10, DESERT);
    let rim = rimmed(&drawn);
    for r in 0..H {
        for c in 0..W {
            let edge = !(2..H - 2).contains(&r) || !(2..W - 2).contains(&c);
            let want = if edge || (r, c) == (H / 2, W / 2) { OCEAN } else if (r, c) == (10, 10) { DESERT } else { PLAINS };
            assert_eq!(rim.at(r, c), want, "cell {r}, {c}");
        }
    }
    let mut st = founded(3, &WorldSettings::default(), Some(&drawn));
    assert!(st.map.terrain.v == rim.v, "the world stands on the land it was given");
    assert_eq!(st.map.lands.len(), 1);
    assert_eq!(st.map.lands[0].kind, "continent");
    assert!(!st.realms.is_empty(), "nobody settled the given land");
    assert!(st.towns.iter().all(|t| st.map.terrain.at(t.pos.0, t.pos.1) != OCEAN));
    st.run_years(5);
    st.check_invariants().unwrap();
    // an edited land founds another world than the seed's own
    let plain = founded(3, &WorldSettings::default(), None);
    assert!(plain.map.terrain.v != st.map.terrain.v);
}

/// A player may draw anything, and no land brings the founding down. Where nobody could settle (all sea, or a speck
/// too small for a seat) the world is founded with no realm in it, and the game refuses such a world by name before
/// a year of it is run; where somebody could, the world runs and holds together.
#[test]
fn no_land_a_player_draws_brings_the_founding_down() {
    let set = WorldSettings::default();
    // a world nobody settled is not run: the game refuses it, as it does the seed's own lands with no room for a seat
    let runs = |what: &str, st: &mut State| {
        if st.realms.is_empty() { return false; }
        st.check_invariants().unwrap_or_else(|e| panic!("{what}, at the founding: {e}"));
        st.run_years(3);
        st.check_invariants().unwrap_or_else(|e| panic!("{what}: {e}"));
        true
    };
    let sea = Grid::new(H, W, OCEAN);
    let mut st = founded(3, &set, Some(&sea));
    assert!(st.towns.is_empty() && st.map.lands.is_empty() && st.living.is_empty(), "somebody lives in the sea");
    assert!(!runs("all sea", &mut st));
    // a single cell of land, an islet of nine, and an island with room for a seat
    let mut speck = sea.clone();
    speck.set(H / 2, W / 2, PLAINS);
    let mut islet = sea.clone();
    for r in 30..33 { for c in 60..63 { islet.set(r, c, PLAINS); } }
    let mut island = sea.clone();
    for r in 20..48 { for c in 40..80 { island.set(r, c, if (r + c) % 5 == 0 { FOREST } else { PLAINS }); } }
    for (what, land, settled) in [("one cell", &speck, None), ("an islet", &islet, None), ("an island", &island, Some(true))] {
        let mut st = founded(3, &set, Some(land));
        assert_eq!(st.map.lands.len(), 1, "{what}");
        let ran = runs(what, &mut st);
        if let Some(want) = settled { assert_eq!(ran, want, "{what}"); }
    }
    // a thousand specks of land, none touching another
    let mut specks = sea.clone();
    for r in (4..H - 4).step_by(2) { for c in (4..W - 4).step_by(2) { specks.set(r, c, PLAINS); } }
    let mut st = founded(3, &set, Some(&specks));
    assert!(st.map.lands.len() > 1000, "{} lands", st.map.lands.len());
    runs("a thousand specks", &mut st);
    // one kind of ground from edge to edge, each kind in turn
    for kind in PLAINS..=DESERT {
        let mut st = founded(3, &set, Some(&Grid::new(H, W, kind)));
        assert_eq!(st.map.lands.len(), 1, "terrain {kind}");
        runs(&format!("all of terrain {kind}"), &mut st);
    }
    // and under every preset, on a land that is not the seed's
    for &(slug, _) in &PRESETS {
        let mut st = founded(3, &preset(slug).unwrap(), Some(&Grid::new(H, W, PLAINS)));
        assert!(runs(slug, &mut st), "{slug}: nobody settled a world of plains");
    }
}

#[test]
fn the_limits_follow_the_settings_and_a_snapshot_keeps_them() {
    let set = WorldSettings { max_realms: 30, monsters_pct: 0, dragons_pct: 250, weather: Dial::High, memory_years: 0, ..Default::default() };
    let st = founded(3, &set, None);
    assert_eq!(st.limits, Limits { max_realms: 30, monsters_pct: 0, dragons_pct: 250, calamity_pct: 0, eruption_pct: 200, weather_pct: 140 });
    assert_eq!(st.memory_years, 0);
    let (back, _) = State::from_snapshot(&st.to_snapshot("kept")).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!((back.limits, back.memory_years), (st.limits, 0));
    assert_eq!(WorldSettings { weather: Dial::Low, ..Default::default() }.limits(), Limits { eruption_pct: 50, weather_pct: 70, ..Default::default() });
    assert_eq!(WorldSettings::default().limits(), Limits::default());
}

/// Every setting at each edge of what it may be founds a world without a fault, and where anyone settled it the
/// world runs and holds together. (On so small a map an edge can leave no people a home; the game refuses such a
/// world before a year of it is run.)
#[test]
fn every_setting_at_its_edges_founds_a_world() {
    let mut settled = 0;
    for f in &FIELDS {
        for v in edges(f) {
            let mut set = WorldSettings::default();
            set.set(f.key, &v).unwrap();
            let mut st = founded(3, &set, None);
            if st.realms.is_empty() { continue; }
            settled += 1;
            st.run_years(3);
            st.check_invariants().unwrap_or_else(|e| panic!("{} {v}: {e}", f.key));
        }
    }
    assert!(settled >= 40, "only {settled} of the edge worlds were settled");
}

/// The founding settings act: each one, moved, founds another world than the plain one, and the same settings found
/// the same world twice. (What each does is held to in `tests/settings_founding.rs`.)
#[test]
fn a_founding_setting_founds_another_world_and_the_same_one_twice() {
    let plain = founded(3, &WorldSettings::default(), None).to_snapshot("");
    for key in ["land_pct", "landmasses", "island_chains", "rainfall", "mountains", "seats", "homelands", "seat_pop_pct", "towns", "resources_pct", "ruins_pct", "magic_pct", "wildlife_pct"] {
        let f = field(key).unwrap();
        let mut set = WorldSettings::default();
        set.set(key, &off_default(f)).unwrap();
        let a = founded(3, &set, None).to_snapshot("");
        assert!(a != plain, "{key} changes nothing at the founding");
        assert!(a == founded(3, &set, None).to_snapshot(""), "{key}: the same settings found two worlds");
    }
}

/// A land grown under a setting that shapes it, written out and given back as it was, is always the same land. It
/// founds the world it was grown in unless the setting is one that also moves the seed's draws (`SHAPING_DRAWS`):
/// a world on a land of its own is founded without the shaping settings, so under those two the draws after the land
/// fall differently and the world is another one on the same land. `ageforge map export` says so of such a land.
#[test]
fn a_land_grown_under_settings_given_back_is_the_same_land_and_not_always_the_same_world() {
    use _core::settings::{SHAPING, SHAPING_DRAWS};
    for k in SHAPING_DRAWS { assert!(SHAPING.contains(&k), "{k} moves the draws of a shaping it is no part of"); }
    for key in SHAPING {
        let f = field(key).unwrap();
        // both ends of what the setting may be, whichever is not the plain world's
        for v in edges(f).into_iter().filter(|v| Some(v) != WorldSettings::default().get(key).as_ref()) {
            let mut grown_under = WorldSettings::default();
            grown_under.set(key, &v).unwrap();
            for seed in [3, 8] {
                let grown = founded(seed, &grown_under, None);
                let (kept, dropped) = grown_under.on_given_land();
                assert_eq!((kept.clone(), dropped), (WorldSettings::default(), vec![key]));
                let back = founded(seed, &kept, Some(&grown.map.terrain));
                assert!(grown.map.terrain.v == back.map.terrain.v, "{key} {v}, seed {seed}: the land given back is not the land that was grown");
                assert_eq!(grown.to_snapshot("") == back.to_snapshot(""), !SHAPING_DRAWS.contains(&key),
                           "{key} {v}, seed {seed}: whether the land given back founds the world it was grown in");
            }
        }
    }
}

/// A record written under rules 45, key for key and value for value as `meta.json` holds it: every setting by the
/// name and in the form a world's record was first given. A setting renamed, or a value kept another way, would lock
/// those worlds out, and this fails first. A later build that renames one reads the old name too.
#[test]
fn a_record_written_under_rules_45_is_still_read() {
    let record = json!({
        "land_pct": 45, "landmasses": 3, "island_chains": "many", "rainfall": "arid", "mountains": "few",
        "seats": [12, 0, 4, 16], "homelands": "apart", "seat_pop_pct": 250, "towns": 6,
        "resources_pct": 50, "ruins_pct": 200, "wildlife_pct": 150, "magic_pct": 25, "memory_years": 500,
        "max_realms": 30, "monsters_pct": 0, "dragons_pct": 300, "weather": "harsh",
    });
    assert_eq!(record.as_object().unwrap().len(), FIELDS.len(), "the record here does not hold every setting");
    for f in &FIELDS { assert!(record.get(f.key).is_some(), "{} is not in the record here", f.key); }
    let read = WorldSettings::from_meta(&record).expect("a record of rules 45 is no longer read");
    assert_eq!((read.land_pct, read.landmasses, read.island_chains, read.rainfall, read.mountains), (45, 3, Dial::High, Dial::Low, Dial::Low));
    assert_eq!((read.seats, read.homelands, read.seat_pop_pct, read.towns), ([12, 0, 4, 16], Homelands::Apart, 250, 6));
    assert_eq!((read.resources_pct, read.ruins_pct, read.wildlife_pct, read.magic_pct, read.memory_years), (50, 200, 150, 25, 500));
    assert_eq!((read.max_realms, read.monsters_pct, read.dragons_pct, read.weather), (30, 0, 300, Dial::High));
    assert_eq!(read.to_meta(), Some(record), "a record read and written again is not the record it was");
}

/// On a land of its own a world takes none of the settings that shape a seed's land, and keeps every other.
#[test]
fn a_given_land_takes_none_of_the_settings_that_shape_land() {
    use _core::settings::SHAPING;
    let plain = WorldSettings::default();
    for k in SHAPING { assert!(FIELDS.iter().any(|f| f.key == k), "{k} is no setting"); }
    assert_eq!(plain.on_given_land(), (plain.clone(), vec![]));
    for (name, _) in PRESETS {
        let set = preset(name).unwrap();
        let (kept, dropped) = set.on_given_land();
        for f in FIELDS.iter() {
            let shapes = SHAPING.contains(&f.key);
            assert_eq!(kept.get(f.key), if shapes { plain.get(f.key) } else { set.get(f.key) }, "{name}: {}", f.key);
            assert_eq!(dropped.contains(&f.key), shapes && set.get(f.key) != plain.get(f.key), "{name}: {}", f.key);
        }
        assert_eq!(kept.on_given_land(), (kept.clone(), vec![]), "{name}: done twice it is done once");
    }
}
