//! The outsider presets (`presets/outsiders/`): every one can be made in a grown world exactly as designed.

use _core::engine::seed_state;
use _core::people::NONE;
use _core::state::State;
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
        // outsiders stand far above the world's own: level 80 and more, whatever their art
        assert!(ch.level >= 80, "{p:?}: an outsider of level {}", ch.level);
        // and a caster whose training is mostly magic works in the high circles
        let magic_levels: f64 = ch.classes.iter().map(|x| x.1 as f64 * CLASSES[x.0].magic.min(1.0)).sum();
        if magic_levels >= 60.0 { assert!(st.tier(ch) >= 7, "{p:?}: a caster of the {} tier", st.tier(ch)); }
        n += 1;
    }
    assert!(n >= 10, "only {n} presets");
}
