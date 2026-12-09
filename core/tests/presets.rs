//! The outsider presets (`presets/outsiders/`): every one can be made in a grown world exactly as designed.

use _core::engine::seed_state;
use _core::people::NONE;
use _core::state::State;
use _core::dragons::STAGE_GUARD;
use _core::tables::{CLASSES, PERSONALITY};

#[test]
fn every_outsider_preset_is_made_as_designed() {
    let (s, i) = seed_state(41);
    let mut st = State::new_world(120, 68, s, i);
    st.run_years(40);
    let k = (0..st.realms.len()).find(|&k| st.active(k) && st.capital_of(k) != NONE).unwrap();
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../presets/outsiders");
    let mut n = 0;
    for f in std::fs::read_dir(&dir).unwrap() {
        let p = f.unwrap().path();
        if p.extension().is_none_or(|e| e != "json") { continue; }
        let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&p).unwrap()).unwrap();
        let seat = &v["seats"][0];
        assert!(seat["prompt"].as_str().is_some_and(|t| t.len() > 80), "{p:?} has no brief");
        let mut a = seat["character"].as_object().unwrap().clone();
        a.insert("realm".into(), serde_json::json!(k));
        for t in a["personality"].as_array().unwrap() { assert!(PERSONALITY.contains(&t.as_str().unwrap()), "{p:?}: unknown trait {t}"); }
        let c: usize = st.god_act("create_character", &a).unwrap_or_else(|e| panic!("{p:?}: {e}")).parse().unwrap();
        let ch = &st.chars[c];
        let want: Vec<(String, u32)> = serde_json::from_value(a["classes"].clone()).unwrap();
        let got: Vec<(String, u32)> = ch.classes.iter().map(|x| (CLASSES[x.0].name.to_string(), x.1)).collect();
        assert_eq!(got, want, "{p:?}");
        assert_eq!(ch.level, a["level"].as_u64().unwrap() as u32, "{p:?}");
        if a.contains_key("race") { assert!(st.race_of(c).is_some(), "{p:?}: no race"); }
        assert!(ch.age(st.year) as f64 <= ch.life, "{p:?} is {} and their line lives {:.0} years", ch.age(st.year), ch.life);
        // outsiders stand far above the world's own: level 80 and more, whatever their art
        assert!(ch.level >= 80, "{p:?}: an outsider of level {}", ch.level);
        // and a caster whose training is mostly magic works in the high circles
        let magic_levels: f64 = ch.classes.iter().map(|x| x.1 as f64 * CLASSES[x.0].magic.min(1.0)).sum();
        if magic_levels >= 60.0 { assert!(st.tier(ch) >= 7, "{p:?}: a caster of the {} tier", st.tier(ch)); }
        n += 1;
    }
    assert!(n >= 10, "only {n} presets");
}

/// Every seat design the presets hold beyond the outsiders (`presets/scenarios/`, `new-world/`, `six-great-gods/`,
/// `eight-greed-kings/`, `yggdrasil/`) can be made in a grown world exactly as designed: its race a line the world
/// knows, its callings within their ranks and its racial ones of its own line. Until this was checked, the staged New
/// World scenario could seat no one: rare callings held twice their levels, and races were named that the world has no
/// line for.
#[test]
fn every_seat_preset_is_made_as_designed() {
    let (s, i) = seed_state(41);
    let mut st = State::new_world(120, 68, s, i);
    st.run_years(40);
    let k = (0..st.realms.len()).find(|&k| st.active(k) && st.capital_of(k) != NONE).unwrap();
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../presets");
    let mut n = 0;
    for sub in ["scenarios", "new-world", "six-great-gods", "eight-greed-kings", "yggdrasil"] {
        let mut files: Vec<std::path::PathBuf> = std::fs::read_dir(root.join(sub)).unwrap().map(|f| f.unwrap().path())
            .filter(|p| p.extension().is_some_and(|e| e == "json")).collect();
        files.sort();
        for p in files {
            let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&p).unwrap()).unwrap();
            let Some(seats) = v["seats"].as_array() else { continue };
            for seat in seats {
                let Some(design) = seat["character"].as_object() else { continue };
                let mut a = design.clone();
                a.insert("realm".into(), serde_json::json!(k));
                let name = a["name"].as_str().unwrap_or("?").to_string();
                let c: usize = st.god_act("create_character", &a).unwrap_or_else(|e| panic!("{p:?} {name}: {e}")).parse().unwrap();
                let ch = &st.chars[c];
                if let Some(want) = a.get("classes") {
                    let want: Vec<(String, u32)> = serde_json::from_value(want.clone()).unwrap();
                    let got: Vec<(String, u32)> = ch.classes.iter().map(|x| (CLASSES[x.0].name.to_string(), x.1)).collect();
                    assert_eq!(got, want, "{p:?} {name}");
                }
                if let Some(l) = a.get("level").and_then(|l| l.as_u64()) { assert_eq!(ch.level, l as u32, "{p:?} {name}"); }
                if a.contains_key("race") { assert!(st.race_of(c).is_some(), "{p:?} {name}: no race"); }
                // and lives to play: a design older than its line lives would die of its years the first one it is seated
                assert!(ch.age(st.year) as f64 <= ch.life, "{p:?} {name} is {} and their line lives {:.0} years", ch.age(st.year), ch.life);
                n += 1;
            }
        }
    }
    assert!(n >= 40, "only {n} seat designs");
}

/// A fighter of the hundredth level stands with a caster of the hundredth level, and above the strongest elder an
/// ordinary dragon can grow to be (rules 44). Until then a fighter's strength grew only a little faster than their
/// level while a caster's grew 1.9 times a tier: in this world Albedo rated about a hundred and fortieth of the strongest
/// caster (a fifty-sixth in the first New World run's, 7,092 against Ainz Ooal Gown's 395,757), as Fluder Paradyne,
/// a caster of the fortieth level, rated; and the Platinum Dragon Lord rated under any elder dragon, one of which
/// hunted him down.
#[test]
fn fighters_of_the_hundredth_level_stand_with_its_casters() {
    let (s, i) = seed_state(41);
    let mut st = State::new_world(120, 68, s, i);
    st.run_years(40);
    let k = (0..st.realms.len()).find(|&k| st.active(k) && st.capital_of(k) != NONE).unwrap();
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../presets/scenarios/overlord-new-world.json");
    let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&p).unwrap()).unwrap();
    let mut made = std::collections::HashMap::new();
    for seat in v["seats"].as_array().unwrap() {
        let mut a = seat["character"].as_object().unwrap().clone();
        a.insert("realm".into(), serde_json::json!(k));
        let c: usize = st.god_act("create_character", &a).unwrap().parse().unwrap();
        made.insert(a["name"].as_str().unwrap().to_string(), c);
    }
    let cr = |n: &str| st.cr(&st.chars[made[n]], true);
    // the strongest caster of the hundredth level (their gear is rolled when they are made, so it differs by world)
    let caster = ["Ainz Ooal Gown", "Surshana", "Alah Alaf", "the Witch", "Demiurge"].iter().map(|n| cr(n)).fold(0.0, f64::max);
    // the strongest elder an ordinary dragon can be: an adult's 6,000, at the largest size (1.35), grown twice over by
    // its 799th year, of the elder blood (1.3), and as hard to bring down as an elder is (`STAGE_GUARD`)
    let elder = 6000.0 * 1.35 * 2.0 * 1.3 * STAGE_GUARD[3];
    for n in ["Albedo", "Shalltear Bloodfallen", "the Conqueror", "the Platinum Dragon Lord"] {
        assert_eq!(st.martial_tier(&st.chars[made[n]]), 10, "{n} has not reached the tenth rank of arms");
        assert!(cr(n) >= caster / 20.0, "{n} rates {:.0} against the strongest caster of the hundredth level's {caster:.0}", cr(n));
        assert!(cr(n) > elder, "{n} rates {:.0}, under the strongest elder dragon's {elder:.0}", cr(n));
    }
    // and a caster of the fortieth level no longer outrates them
    assert!(cr("Fluder Paradyne") < cr("Albedo") / 5.0);
}
