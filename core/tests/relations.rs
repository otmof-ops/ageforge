//! Who holds whom (#73): a hook keeps its strength, friendships and rivalries form among neighbours, comrades and guild
//! fellows as they do at court, and rivalries and friendships end by themselves once their reasons are gone.

use _core::engine::seed_state;
use _core::state::State;
use serde_json::{json, Map, Value};

fn world(seed: u64, years: i64) -> State {
    let (s, i) = seed_state(seed);
    let mut st = State::new_world(120, 68, s, i);
    st.run_years(years);
    st
}

/// A standing realm's ruler and a grown person of the same realm who is not them.
fn ruler_and_subject(st: &State) -> (usize, usize) {
    let y = st.year;
    for k in 0..st.realms.len() {
        if !st.active(k) { continue; }
        let r = st.realms[k].ruler;
        if let Some(&c) = st.living.iter().find(|&&c| c != r && st.chars[c].alive && st.chars[c].realm == k && st.chars[c].adult(y)) { return (r, c); }
    }
    panic!("no realm with a ruler and a grown subject");
}

fn args(v: Value) -> Map<String, Value> { v.as_object().unwrap().clone() }

/// Two townsfolk of a town where no one else grown lives, met by a played newcomer who then goes home to the realm's
/// seat, so the town's circle is the two of them alone: (the town, the innkeeper, the acolyte).
fn two_townsfolk(st: &mut State) -> (usize, usize, usize) {
    let y = st.year;
    for k in 0..st.realms.len() {
        if !st.active(k) { continue; }
        let cap = st.capital_of(k);
        let Some(t) = st.alive_towns_of(k).into_iter().find(|&t| t != cap && !st.living.iter().any(|&c| st.chars[c].alive && st.chars[c].home == t)) else { continue };
        let a = json!({"name": "Tamsin", "people": st.realms[k].people, "female": true, "age": 30, "realm": k, "cls": "Bard", "level": 12, "home": t});
        let c: usize = st.god_act("create_character", &args(a)).unwrap().parse().unwrap();
        st.order_act("take", &args(json!({"c": c, "seat": "T"}))).unwrap();
        let n = st.living.len();
        st.order_act("talk", &args(json!({"c": c, "whom": "the innkeeper"}))).unwrap();
        st.order_act("talk", &args(json!({"c": c, "whom": "the acolyte"}))).unwrap();
        assert_eq!(st.living.len(), n + 2, "the two townsfolk were not both met");
        let (a, b) = (st.living[n], st.living[n + 1]);
        assert!(st.chars[a].home == t && st.chars[b].home == t && st.chars[a].adult(y) && st.chars[b].adult(y));
        st.chars[c].home = cap;
        return (t, a, b);
    }
    panic!("no town without a named grown person in it");
}

fn tie(st: &State, a: usize, b: usize) -> Option<bool> { st.chars[a].relations.iter().find(|r| r.0 == b).map(|r| r.1) }

/// The years of the yearly rule it takes for `a` and `b` to hold the tie `want` (friends: true), up to `most`.
fn years_to(st: &mut State, a: usize, b: usize, want: Option<bool>, most: i64) -> Option<i64> {
    for n in 1..=most {
        st.opinion_year();
        if tie(st, a, b) == want && tie(st, b, a) == want { return Some(n); }
    }
    None
}

fn hook(st: &State, r: usize, c: usize) -> Option<&'static str> { st.chars[r].hooks.iter().find(|h| h.0 == c).map(|h| h.1) }

#[test]
fn a_strong_hook_survives_a_weak_one_and_the_chronicle_says_nothing() {
    let mut st = world(3, 30);
    let (r, p) = ruler_and_subject(&st);
    st.chars[r].hooks.retain(|h| h.0 != p);
    st.gain_hook(r, p, "strong", ", sparing a plotter's life in exchange for their loyalty");
    assert_eq!(hook(&st, r, p), Some("strong"));
    let told = st.log.len();
    // the plotter becomes the ruler's lover: a weak hold on top of a strong one
    st.gain_hook(r, p, "weak", ", the hold of a lover");
    assert_eq!(hook(&st, r, p), Some("strong"), "a weak hook replaced a strong one");
    assert_eq!(st.chars[r].hooks.iter().filter(|h| h.0 == p).count(), 1, "a second hook on the same person");
    assert_eq!(st.log.len(), told, "the chronicle told of a hook that did not change: {:?}", st.log.last());
    // the same hold again is no news either
    st.gain_hook(r, p, "strong", ", knowing of an affair");
    assert_eq!(st.log.len(), told, "the chronicle told of a hook already held: {:?}", st.log.last());
}

#[test]
fn a_strong_hook_still_upgrades_a_weak_one() {
    let mut st = world(3, 30);
    let (r, p) = ruler_and_subject(&st);
    st.chars[r].hooks.retain(|h| h.0 != p);
    st.gain_hook(r, p, "weak", ", the hold of a lover");
    assert_eq!(hook(&st, r, p), Some("weak"));
    let told = st.log.len();
    st.gain_hook(r, p, "strong", ", knowing of an affair");
    assert_eq!(hook(&st, r, p), Some("strong"), "a strong hook did not upgrade a weak one");
    assert_eq!(st.log.len(), told + 1, "the upgrade went untold");
    assert!(st.log[told].2.contains("strong hook"), "{}", st.log[told].2);
    assert_eq!(st.chars[r].hooks.iter().filter(|h| h.0 == p).count(), 1, "a second hook on the same person");
}

#[test]
fn two_townsfolk_who_think_the_world_of_each_other_become_friends() {
    let mut st = world(5, 60);
    let (t, a, b) = two_townsfolk(&mut st);
    assert_eq!(tie(&st, a, b), None);
    st.remember(a, b, "did me a great service", 100.0, 0.0);
    st.remember(b, a, "did me a great service", 100.0, 0.0);
    assert!(st.opinion(a, b) + st.opinion(b, a) > 60.0);
    let from = st.log.len();
    let n = years_to(&mut st, a, b, Some(true), 80).expect("two neighbours who think the world of each other never became friends");
    let town = st.towns[t].name.clone();
    assert!(st.log[from..].iter().any(|e| e.2.contains("become friends") && e.2.contains(&town)), "the chronicle does not say where they met");
    println!("friends after {n} years");
}

#[test]
fn two_townsfolk_with_a_grudge_become_rivals() {
    let mut st = world(5, 60);
    let (_, a, b) = two_townsfolk(&mut st);
    st.remember(a, b, "slandered me", -100.0, 0.0);
    st.remember(b, a, "slandered me", -100.0, 0.0);
    years_to(&mut st, a, b, Some(false), 80).expect("two neighbours with a grudge never became rivals");
}

#[test]
fn no_one_holds_more_than_a_handful_of_bonds_from_their_circles() {
    let mut st = world(5, 60);
    let (_, a, b) = two_townsfolk(&mut st);
    st.remember(a, b, "did me a great service", 100.0, 0.0);
    st.remember(b, a, "did me a great service", 100.0, 0.0);
    // `a` already has five living friends elsewhere, who stay fond of them: their circle forms them no more
    let others: Vec<usize> = st.living.iter().copied().filter(|&o| o != a && o != b && st.chars[o].alive).take(5).collect();
    for &o in &others {
        st.chars[a].relations.push((o, true));
        st.chars[o].relations.push((a, true));
        st.remember(a, o, "did me a great service", 100.0, 0.0);
        st.remember(o, a, "did me a great service", 100.0, 0.0);
    }
    assert_eq!(years_to(&mut st, a, b, Some(true), 80), None, "a person with five friends took up a sixth");
}

#[test]
fn rivals_whose_grudges_have_faded_make_peace() {
    let mut st = world(5, 60);
    let (_, a, b) = two_townsfolk(&mut st);
    for (x, z) in [(a, b), (b, a)] {
        st.chars[x].relations.push((z, false));
        // the wrong behind the rivalry, gone in four years, and an old kindness that stays
        st.remember(x, z, "slandered me", -100.0, 25.0);
        st.remember(x, z, "did me a great service", 40.0, 0.0);
    }
    for _ in 0..3 {
        st.opinion_year();
        assert_eq!((tie(&st, a, b), tie(&st, b, a)), (Some(false), Some(false)), "rivals made peace while the wrong was remembered");
    }
    let from = st.log.len();
    let n = years_to(&mut st, a, b, None, 200).expect("rivals whose grudges had faded never made peace");
    assert!(st.log[from..].iter().any(|e| e.2.contains("rivals no more")), "the peace went untold");
    assert!(st.chars[a].memories.iter().any(|m| m.0 == b && m.1 == "made peace with me"), "the peace is not remembered");
    println!("peace {n} years after the grudges faded");
}

#[test]
fn rivals_who_still_remember_a_wrong_never_make_peace() {
    let mut st = world(5, 60);
    let (_, a, b) = two_townsfolk(&mut st);
    for (x, z) in [(a, b), (b, a)] {
        st.chars[x].relations.push((z, false));
        // fond of each other on the whole, but a small wrong is still remembered
        st.remember(x, z, "did me a great service", 100.0, 0.0);
        st.remember(x, z, "spoke rudely to me", -3.0, 0.0);
    }
    assert_eq!(years_to(&mut st, a, b, None, 200), None, "rivals made peace while a wrong was remembered");
}

#[test]
fn kin_a_common_foe_a_guild_and_a_shared_faith_bring_peace_sooner() {
    let mut st = world(5, 60);
    let (_, a, b) = two_townsfolk(&mut st);
    for (x, z) in [(a, b), (b, a)] { st.chars[x].relations.push((z, false)); }
    let own = st.chars[a].religion;
    st.chars[b].religion = (own + 1) % 4;
    let strangers = st.peace_chance(a, b);
    assert!(strangers.0 > 0.0 && strangers.1.is_empty(), "{strangers:?}");
    st.chars[b].religion = own;
    let faith = st.peace_chance(a, b);
    assert!(faith.0 > strangers.0 && faith.1 == "faith", "{faith:?}");
    let g = st.guilds_soc.len() - 1;
    st.chars[a].guilds.push(g);
    st.chars[b].guilds.push(g);
    let guild = st.peace_chance(a, b);
    assert!(guild.0 > faith.0 && guild.1 == "guild" && guild.2 == g, "{guild:?}");
    let f = st.living.iter().copied().find(|&f| f != a && f != b && st.chars[f].alive).unwrap();
    st.chars[a].relations.push((f, false));
    st.chars[b].vendettas.push((f, st.year, "a friend".into()));
    let foe = st.peace_chance(a, b);
    assert!(foe.0 > guild.0 && foe.1 == "foe" && foe.2 == f, "{foe:?}");
    st.chars[b].father = a;
    let kin = st.peace_chance(a, b);
    assert!(kin.0 > foe.0 && kin.1 == "kin", "{kin:?}");
    // while either remembers a wrong of the other, or has sworn vengeance on them, there is no peace
    st.remember(a, b, "spoke rudely to me", -3.0, 0.0);
    assert_eq!(st.peace_chance(a, b).0, 0.0);
    st.chars[a].memories.retain(|m| m.0 != b);
    st.chars[b].vendettas.push((a, st.year, "a friend".into()));
    assert_eq!(st.peace_chance(a, b).0, 0.0);
}

#[test]
fn friends_who_betray_each_other_fall_out_as_rivals() {
    let mut st = world(5, 60);
    let (_, a, b) = two_townsfolk(&mut st);
    for (x, z) in [(a, b), (b, a)] {
        st.chars[x].relations.push((z, true));
        st.remember(x, z, "murdered my kin", -150.0, 0.0);
    }
    let from = st.log.len();
    years_to(&mut st, a, b, Some(false), 60).expect("friends who betrayed each other stayed friends");
    assert!(st.log[from..].iter().any(|e| e.2.contains("fall out")), "the falling-out went untold");
}

#[test]
fn friends_whose_opinion_sours_drift_apart() {
    let mut st = world(5, 60);
    let (_, a, b) = two_townsfolk(&mut st);
    for (x, z) in [(a, b), (b, a)] { st.chars[x].relations.push((z, true)); }
    // the friendship set aside, their opinions of each other come to about -20: soured, short of rivalry
    let u = st.opinion(a, b) + st.opinion(b, a) - 120.0;
    let d = ((-20.0 - u) / 2.0).round();
    let why = if d < 0.0 { "lied to my face" } else { "did me a great service" };
    st.remember(a, b, why, d, 0.0);
    st.remember(b, a, why, d, 0.0);
    let u = st.opinion(a, b) + st.opinion(b, a) - 120.0;
    assert!(u < 0.0 && u > -40.0, "{u}");
    let from = st.log.len();
    years_to(&mut st, a, b, None, 60).expect("friends whose opinion of each other soured stayed friends");
    assert!(st.log[from..].iter().any(|e| e.2.contains("drift apart")), "the parting went untold");
}

#[test]
fn rivals_whose_dislike_stands_without_a_grudge_stay_rivals() {
    let mut st = world(5, 60);
    let (_, a, b) = two_townsfolk(&mut st);
    for (x, z) in [(a, b), (b, a)] { st.chars[x].relations.push((z, false)); }
    // two faiths, and an old enmity that is no remembered wrong: their opinions, the rivalry set aside, stay below -40
    st.chars[b].religion = (st.chars[a].religion + 1) % 4;
    let left = |st: &State| st.opinion(a, b) + st.opinion(b, a) + 120.0;
    if left(&st) >= -40.0 { st.chars[a].rival_ruler = b; st.chars[b].rival_ruler = a; }
    assert!(left(&st) < -40.0, "{}", left(&st));
    assert!(st.peace_chance(a, b).0 > 0.0, "no grudge is remembered, so only the opinion stands in the way");
    assert_eq!(years_to(&mut st, a, b, None, 200), None, "rivals made peace while their dislike stood");
}
