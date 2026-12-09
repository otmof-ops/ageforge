//! The spellbook (`spells`): who knows what, what casting costs, and what each kind of working does to the world.

use _core::engine::seed_state;
use _core::people::NONE;
use _core::spells::{catalogue, spell_named, BEYOND};
use _core::state::State;
use serde_json::{json, Map, Value};

fn world(seed: u64, years: i64) -> State {
    let (s, i) = seed_state(seed);
    let mut st = State::new_world(120, 68, s, i);
    st.run_years(years);
    st
}

fn args(v: Value) -> Map<String, Value> { v.as_object().unwrap().clone() }

fn a_realm(st: &State) -> usize {
    (0..st.realms.len()).find(|&k| st.active(k) && st.capital_of(k) != NONE && st.alive_towns_of(k).len() >= 2 && st.realms[k].ruler != NONE).unwrap()
}

/// A sorceress of the tenth circle, made by hand and played.
fn mage(st: &mut State, k: usize) -> usize {
    let a = json!({"name": "Orlaith", "people": 1, "female": true, "age": 200, "realm": k, "cls": "Wizard", "level": 100, "talent": 10,
                   "classes": [["Wizard", 60], ["Archmage", 40]], "attrs": {"lrn": 24, "lore": 24, "intr": 16}, "genetic": ["genius"]});
    let c: usize = st.god_act("create_character", &args(a)).unwrap().parse().unwrap();
    st.order_act("take", &args(json!({"c": c, "seat": "Tester"}))).unwrap();
    c
}

fn cast(st: &mut State, c: usize, mut a: Value) -> Result<String, String> {
    a["c"] = json!(c);
    st.order_act("cast", &args(a))
}

/// The arcane spell of `effect` at the highest tier the mage can cast.
fn arcane(effect: &str, max: u8) -> String {
    catalogue().iter().filter(|s| s.effect == effect && s.school == 0 && s.tier <= max).max_by_key(|s| (s.tier, s.id)).unwrap().name.clone()
}

#[test]
fn a_great_caster_knows_hundreds_and_a_lesser_one_fewer() {
    let mut st = world(21, 60);
    let k = a_realm(&st);
    let c = mage(&mut st, k);
    let known = st.known_spells(c);
    assert!(known.len() >= 300, "the tenth circle knows only {}", known.len());
    assert!(known.len() <= st.known_cap(c));
    // the strongest of each kind first: every arcane effect's summit is known
    let tier = st.tier(&st.chars[c]) as u8;
    assert!(known.iter().any(|&i| catalogue()[i].tier == tier), "nothing of their own circle known");
    let book = st.hand_view(c)["spellbook"].clone();
    assert!(book["best"].as_array().unwrap().len() >= 30, "{book}");
    // a ninth-level village hedge-mage knows a handful
    let a = json!({"name": "Bren", "people": 0, "female": false, "age": 40, "realm": k, "cls": "Wizard", "level": 9, "talent": 3});
    let h: usize = st.god_act("create_character", &args(a)).unwrap().parse().unwrap();
    assert!(st.known_spells(h).len() < 60);
}

#[test]
fn mana_pays_for_casting_and_runs_out() {
    let mut st = world(22, 60);
    let k = a_realm(&st);
    let c = mage(&mut st, k);
    let ward = arcane("ward", 10);
    let t = st.capital_of(k);
    let tn = st.towns[t].name.clone();
    let max = st.mana_max(c);
    let before = st.mana_left(c);
    cast(&mut st, c, json!({"spell": ward, "town": tn, "boost": ["quicken"]})).unwrap();
    assert!(st.mana_left(c) < before, "the working cost nothing");
    // quickened spells take no time from the year, so mana runs out first
    let mut refused = None;
    for _ in 0..40 { if let Err(e) = cast(&mut st, c, json!({"spell": ward, "town": tn, "boost": ["quicken", "amplify"]})) { refused = Some(e); break; } }
    let e = refused.expect("mana never ran out");
    assert!(e.contains("mana"), "{e}");
    st.run_years(1);
    assert_eq!(st.mana_left(c), st.mana_max(c));
    assert!(max > 300.0);
}

#[test]
fn a_ward_guards_a_town_and_ends() {
    let mut st = world(23, 60);
    let k = a_realm(&st);
    let c = mage(&mut st, k);
    let t = st.capital_of(k);
    let tn = st.towns[t].name.clone();
    cast(&mut st, c, json!({"spell": arcane("ward", 6), "town": tn})).unwrap();
    assert!(st.spell_marks.iter().any(|m| m.town == t && m.kind == "ward"));
    st.run_years(1);
    assert!(st.towns[t].guard >= 400.0, "the warded town's guard is {}", st.towns[t].guard);
    st.run_years(20);
    assert!(!st.spell_marks.iter().any(|m| m.town == t && m.kind == "ward"), "the ward never ended");
}

#[test]
fn harm_kills_the_weak_and_breaks_on_the_strong() {
    let mut st = world(24, 60);
    let k = a_realm(&st);
    let mut c = mage(&mut st, k);
    st.order_act("stance", &args(json!({"c": c, "stance": "fight"}))).unwrap();
    let y = st.year;
    // more of the weak than are cast at: a year passes before the third casting, and one who does not live it out is
    // passed over for the next
    let weak: Vec<usize> = st.living.iter().copied().filter(|&o| o != c && st.chars[o].alive && st.chars[o].adult(y) && st.cr(&st.chars[o], true) < 40.0 && st.realm_ruled_by(o).is_none()).take(6).collect();
    let death = arcane("death", 10);
    let (mut dead, mut cast_at) = (0, 0);
    for o in weak {
        if cast_at == 3 { break; }
        if cast_at == 2 && st.year == y {
            st.run_years(1);
            // the caster may have died of an ordinary illness in the year (rules 39, seed 24): another of her circle casts on
            if !st.chars[c].alive { c = mage(&mut st, k); st.order_act("stance", &args(json!({"c": c, "stance": "fight"}))).unwrap(); }
        }
        if !st.chars[o].alive { continue; }
        let t = cast(&mut st, c, json!({"spell": death, "whom": o, "boost": ["silent"]})).unwrap();
        cast_at += 1;
        if !st.chars[o].alive { dead += 1; } else { eprintln!("{t}"); }
    }
    assert!(cast_at == 3 && dead >= 2, "a death of the tenth circle slew {dead} of {cast_at} of the weak");
    // a death of the fifth circle breaks on a mage of the tenth
    let other = mage(&mut st, k);
    let low = arcane("death", 5);
    st.chars[c].level = 100;
    let a = json!({"name": "Keth", "people": 0, "female": false, "age": 50, "realm": k, "cls": "Wizard", "level": 60, "talent": 6, "classes": [["Wizard", 60]]});
    let caster: usize = st.god_act("create_character", &args(a)).unwrap().parse().unwrap();
    st.order_act("take", &args(json!({"c": caster, "seat": "Two"}))).unwrap();
    // a great caster knows the summit of each working, not its every lesser form: this one is learnt
    st.hands.get_mut(&caster).unwrap().learned.push(spell_named(&low).unwrap().id as u32);
    let t = cast(&mut st, caster, json!({"spell": low, "whom": other})).unwrap();
    assert!(st.chars[other].alive && t.contains("beyond"), "{t}");
}

#[test]
fn a_doom_falls_unless_turned_and_a_deathward_turns_it() {
    let mut st = world(25, 60);
    let k = a_realm(&st);
    let c = mage(&mut st, k);
    // a doom may be traced to its caster however silently laid, and then the realm comes for her: she fights, as a
    // sorceress of the tenth circle can (`fates`), so the test does not rest on whether this world's dice trace it
    st.order_act("stance", &args(json!({"c": c, "stance": "fight"}))).unwrap();
    let y = st.year;
    // two of the weak who are not rulers, the youngest grown for their people: the doom, not age or illness, should be
    // what takes them in the years the test waits (the first two on the roll were old enough to die of illness first)
    let mut victims: Vec<usize> = st.living.iter().copied().filter(|&o| o != c && st.chars[o].alive && st.chars[o].adult(y) && st.cr(&st.chars[o], true) < 40.0 && st.realm_ruled_by(o).is_none()).collect();
    let span = |o: usize| st.chars[o].age(y) as f64 / _core::tables::LIFESPAN[st.chars[o].people.min(3)];
    victims.sort_by(|&p, &q| span(p).total_cmp(&span(q)).then(p.cmp(&q)));
    let (a, b) = (victims[0], victims[1]);
    let doom = catalogue().iter().find(|s| s.effect == "doom" && s.school == 4 && s.tier == 10).unwrap().name.clone();
    st.chars[c].classes.push((_core::tables::CLASSES.iter().position(|x| x.school == 4 && !x.prestige).unwrap(), 30));
    st.hands.get_mut(&c).unwrap().learned.push(spell_named(&doom).unwrap().id as u32);
    for o in [a, b] { cast(&mut st, c, json!({"spell": doom, "whom": o, "boost": ["silent"]})).unwrap(); }
    let marked: Vec<usize> = [a, b].into_iter().filter(|&o| st.spell_on(o, "doom").is_some()).collect();
    assert!(!marked.is_empty(), "no doom took hold");
    let ward = catalogue().iter().find(|s| s.effect == "deathward" && s.tier == 10).unwrap().name.clone();
    st.hands.get_mut(&c).unwrap().learned.push(spell_named(&ward).unwrap().id as u32);
    // the year's mana is spent on the dooms: the ward is laid the next year, before they fall
    st.run_years(1);
    cast(&mut st, c, json!({"spell": ward, "whom": marked[0]})).unwrap();
    st.run_years(5);
    assert!(st.chars[marked[0]].alive || st.chars[marked[0]].cause.as_deref().is_some_and(|x| !x.contains("doom")), "the ward did not turn the doom");
    if marked.len() > 1 { assert!(!st.chars[marked[1]].alive, "the doom never fell"); }
}

#[test]
fn the_lately_dead_are_called_back() {
    let mut st = world(26, 60);
    let k = a_realm(&st);
    let c = mage(&mut st, k);
    let divine = _core::tables::CLASSES.iter().position(|x| x.school == 1 && !x.prestige).unwrap();
    st.chars[c].classes.push((divine, 40));
    let y = st.year;
    let d = st.living.iter().copied().find(|&o| o != c && st.chars[o].alive && st.chars[o].adult(y) && st.chars[o].level >= 10 && st.realm_ruled_by(o).is_none()).unwrap();
    let lv = st.chars[d].level;
    st.kill(d, "was slain in a brawl".into());
    let name = st.chars[d].name.clone();
    let revive = catalogue().iter().find(|s| s.effect == "revive" && s.school == 1 && s.tier == 9).unwrap().name.clone();
    st.hands.get_mut(&c).unwrap().learned.push(spell_named(&revive).unwrap().id as u32);
    let t = cast(&mut st, c, json!({"spell": revive, "whom": name})).unwrap();
    assert!(st.chars[d].alive, "{t}");
    assert!(st.chars[d].level < lv, "a return that cost nothing");
    st.run_years(3);
}

#[test]
fn a_working_beyond_the_circles_costs_years_and_waits() {
    let mut st = world(27, 60);
    let k = a_realm(&st);
    let c = mage(&mut st, k);
    let gate = catalogue().iter().find(|s| s.effect == "gate" && s.tier == BEYOND).unwrap();
    assert!(st.knows(c, gate.id), "a made caster of the tenth circle does not know the workings beyond it");
    let renew = catalogue().iter().find(|s| s.effect == "world_aegis").unwrap().name.clone();
    st.hands.get_mut(&c).unwrap().learned.push(spell_named(&renew).unwrap().id as u32);
    let life = st.chars[c].life;
    cast(&mut st, c, json!({"spell": renew})).unwrap();
    assert!(st.chars[c].life < life, "a working beyond the circles cost no years");
    assert!(st.alive_towns_of(k).iter().all(|&t| st.spell_marks.iter().any(|m| m.town == t)));
    let e = cast(&mut st, c, json!({"spell": renew})).unwrap_err();
    assert!(e.contains("cannot be done again"), "{e}");
}

#[test]
fn a_gate_crosses_the_sea_and_a_teleport_does_not() {
    let mut st = world(28, 80);
    let k = a_realm(&st);
    let c = mage(&mut st, k);
    let land = st.towns[st.chars[c].home].landmass;
    let Some(far) = st.towns.iter().find(|t| t.alive && t.landmass != land).map(|t| t.name.clone()) else { return };
    let tele = arcane("teleport", 9);
    let e = cast(&mut st, c, json!({"spell": tele, "town": far})).unwrap_err();
    assert!(e.contains("over the sea"), "{e}");
    let gate = arcane("gate", 10);
    cast(&mut st, c, json!({"spell": gate, "town": far})).unwrap();
    assert_eq!(st.towns[st.chars[c].home].name, far);
}

#[test]
fn a_spell_can_be_learnt_and_the_same_castings_leave_the_same_world() {
    let run = || {
        let mut st = world(29, 50);
        let k = a_realm(&st);
        let c = mage(&mut st, k);
        let other = catalogue().iter().find(|s| s.school == 2 && s.tier == 5 && s.effect == "fertility").unwrap().name.clone();
        for _ in 0..6 { if st.order_act("learn", &args(json!({"c": c, "spell": other}))).is_ok() && st.knows(c, spell_named(&other).unwrap().id) { break; } st.run_years(1); }
        let t = st.capital_of(k);
        let tn = st.towns[t].name.clone();
        let _ = cast(&mut st, c, json!({"spell": other, "town": tn}));
        let r = st.realms[k].ruler;
        let _ = cast(&mut st, c, json!({"spell": arcane("strike", 10), "whom": r, "boost": "silent"}));
        st.run_years(5);
        st.to_snapshot("t")
    };
    assert!(run() == run());
}

/// One dead a year or two, called back, is entered on the list of the living in its place: the list stays in id order
/// and holds no one twice, and the years after go on as before (`bring_back`).
#[test]
fn the_dead_of_last_year_called_back_keep_the_living_in_order() {
    let mut st = world(26, 60);
    let k = a_realm(&st);
    let c = mage(&mut st, k);
    let divine = _core::tables::CLASSES.iter().position(|x| x.school == 1 && !x.prestige).unwrap();
    st.chars[c].classes.push((divine, 40));
    let y = st.year;
    let d = st.living.iter().copied().find(|&o| o != c && st.chars[o].alive && st.chars[o].adult(y) && st.chars[o].level >= 10 && st.realm_ruled_by(o).is_none()).unwrap();
    st.kill(d, "was slain in a brawl".into());
    st.run_years(1);
    assert!(!st.living.contains(&d), "the dead are still on the list of the living a year on");
    let revive = catalogue().iter().find(|s| s.effect == "revive" && s.school == 1 && s.tier == 9).unwrap().name.clone();
    st.hands.get_mut(&c).unwrap().learned.push(spell_named(&revive).unwrap().id as u32);
    let t = cast(&mut st, c, json!({"spell": revive, "whom": d})).unwrap();
    assert!(st.chars[d].alive, "{t}");
    let order = |st: &State| st.living.windows(2).all(|w| w[0] < w[1]);
    assert!(order(&st), "the risen were not entered on the list of the living in id order");
    st.run_years(1);
    assert!(order(&st), "the list of the living is out of order or holds someone twice a year after the return");
    st.check_invariants().unwrap();
}
