//! Callings (`callings`): classes taken up by choice, their ranks and conditions, and the racial lines of beings from
//! beyond the world.

use _core::engine::seed_state;
use _core::people::NONE;
use _core::state::State;
use _core::tables::CLASSES;
use serde_json::{json, Map, Value};

fn world(seed: u64, years: i64) -> State {
    let (s, i) = seed_state(seed);
    let mut st = State::new_world(120, 68, s, i);
    st.run_years(years);
    st
}

fn args(v: Value) -> Map<String, Value> { v.as_object().unwrap().clone() }

fn a_realm(st: &State) -> usize { (0..st.realms.len()).find(|&k| st.active(k) && st.capital_of(k) != NONE).unwrap() }

fn class(n: &str) -> usize { CLASSES.iter().position(|c| c.name == n).unwrap() }

#[test]
fn a_calling_is_taken_up_when_its_conditions_are_met() {
    let mut st = world(31, 60);
    let k = a_realm(&st);
    let a = json!({"name": "Tamsin", "people": 0, "female": true, "age": 30, "realm": k, "cls": "Ranger", "level": 25, "classes": [["Ranger", 15], ["Warrior", 10]]});
    let c: usize = st.god_act("create_character", &args(a)).unwrap().parse().unwrap();
    st.order_act("take", &args(json!({"c": c, "seat": "T"}))).unwrap();
    // a Beastmaster asks training as a Ranger or a Druid: she has it
    st.order_act("train", &args(json!({"c": c, "calling": "Beastmaster"}))).unwrap();
    assert_eq!(st.chars[c].classes.last().unwrap().0, class("Beastmaster"));
    // a Templar asks a knight's or a priest's training: refused, and it says why
    let e = st.order_act("train", &args(json!({"c": c, "calling": "Templar"}))).unwrap_err();
    assert!(e.contains("Knight or Priest"), "{e}");
    // the next levels go to the calling taken up
    st.gain_xp(c, 1.0e6);
    assert!(st.chars[c].classes.iter().any(|x| x.0 == class("Beastmaster") && x.1 > 0));
    let v = st.hand_view(c);
    assert!(v["callings"]["open"].is_array() && v["callings"]["not_yet"].is_array());
}

#[test]
fn a_designed_build_keeps_its_ranks_and_sheds_what_chance_gave() {
    let mut st = world(32, 60);
    let k = a_realm(&st);
    let too_many = json!({"name": "X", "people": 0, "female": false, "age": 40, "realm": k, "cls": "Warrior", "level": 40, "classes": [["Warrior", 20], ["Starcaller", 20]]});
    assert!(st.god_act("create_character", &args(too_many)).unwrap_err().contains("at most 5"));
    let a = json!({"name": "Isolde", "people": 1, "female": true, "age": 200, "realm": k, "cls": "Wizard", "level": 70, "talent": 10,
                   "classes": [["Wizard", 30], ["Elementalist", 15], ["Pyromancer", 10], ["Chronomancer", 10], ["Starcaller", 5]]});
    let c: usize = st.god_act("create_character", &args(a)).unwrap().parse().unwrap();
    let held: Vec<usize> = st.chars[c].classes.iter().map(|x| x.0).collect();
    assert_eq!(held.len(), 5);
    assert!(st.chars[c].branch.iter().all(|b| held.contains(&b.0 .0)), "branches of classes she never held: {:?}", st.chars[c].branch);
    assert!(st.chars[c].capstones.iter().all(|k| held.contains(k)));
}

#[test]
fn a_being_from_beyond_has_its_line_and_its_immunities() {
    let mut st = world(33, 60);
    let k = a_realm(&st);
    let nope = json!({"name": "Y", "people": 0, "female": false, "age": 300, "realm": k, "cls": "Wizard", "level": 30, "classes": [["Wizard", 20], ["Barrow-Wight", 10]]});
    assert!(st.god_act("create_character", &args(nope)).is_err(), "a racial calling taken without its race");
    let a = json!({"name": "Morvane", "people": 0, "female": false, "age": 300, "realm": k, "cls": "Necromancer", "level": 60, "talent": 9, "race": "the restless dead",
                   "classes": [["Barrow-Wight", 10], ["Grave Lord", 10], ["Necromancer", 15], ["Soulbinder", 10], ["Hexer", 15]]});
    let c: usize = st.god_act("create_character", &args(a)).unwrap().parse().unwrap();
    assert!(st.chars[c].undead, "the restless dead are not undead");
    assert!(st.race_immune(c, "mind") && st.race_weak(c, "radiant"));
    st.order_act("take", &args(json!({"c": c, "seat": "T"}))).unwrap();
    // the next of his line is open once he is high enough; another line's never
    let e = st.order_act("train", &args(json!({"c": c, "calling": "Hollow King"}))).unwrap_err();
    assert!(e.contains("level 80"), "{e}");
    let e = st.order_act("train", &args(json!({"c": c, "calling": "Nightborn"}))).unwrap_err();
    assert!(e.contains("line") || e.contains("asks"), "{e}");
    // a charm breaks on a mind that is not there
    let charm = _core::spells::catalogue().iter().filter(|s| s.effect == "charm" && s.school == 0).max_by_key(|s| s.tier).unwrap().name.clone();
    let b = json!({"name": "Ennis", "people": 0, "female": false, "age": 50, "realm": k, "cls": "Wizard", "level": 90, "talent": 10, "classes": [["Wizard", 90]]});
    let m: usize = st.god_act("create_character", &args(b)).unwrap().parse().unwrap();
    st.order_act("take", &args(json!({"c": m, "seat": "U"}))).unwrap();
    let t = st.order_act("cast", &args(json!({"c": m, "spell": charm, "whom": c}))).unwrap();
    assert!(t.contains("no mind") || t.contains("dead are beyond"), "{t}");
    st.run_years(20);
    assert!(st.chars[c].alive, "the ageless dead died of years");
}
