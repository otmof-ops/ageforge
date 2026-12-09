//! Dragons as their design meant (rules 30, issue #80 part 1): slain rarely and as a great event, beaten ones flee
//! with a grudge and come back for it, the young hatch and grow where the chronicle sees them, a stopped tithe is paid
//! in fire and a long one turns to worship and a pact, and a dragon guards those who pay it.

use _core::dragons::{Foe, STAGE_GUARD};
use _core::engine::seed_state;
use _core::fates::odds;
use _core::monsters::mdist;
use _core::people::{gene, NONE};
use _core::state::State;
use _core::tables::{ADULT, CLASSES, OCEAN, PERSONALITY};

fn world_of(seed: u64, w: usize, h: usize, years: i64) -> State {
    let (s, i) = seed_state(seed);
    let mut st = State::new_world(w, h, s, i);
    st.run_years(years);
    st
}

fn world() -> State { world_of(3, 120, 68, 40) }

/// A standing town of a realm with a ruler, and its realm.
fn a_town(st: &State) -> (usize, usize) {
    // a living ruler: a ruler dead this year is not yet followed (the dynasty's year crowns the heir), and the tests here
    // run the monsters' year alone (rules 35 left the first realm's ruler dead at year 40)
    (0..st.towns.len()).filter(|&t| st.towns[t].alive && st.active(st.towns[t].realm) && st.realms[st.towns[t].realm].ruler != NONE
        && st.chars[st.realms[st.towns[t].realm].ruler].alive)
        .map(|t| (t, st.towns[t].realm)).next().expect("a town of a standing realm")
}

/// The land cell on the same land as `from` whose distance from it is nearest `d`.
fn cell_near(st: &State, from: (usize, usize), d: f64) -> (usize, usize) {
    let land = st.map.landmass.at(from.0, from.1);
    let mut best = (f64::MAX, from);
    for r in 0..st.map.h { for c in 0..st.map.w {
        if st.map.terrain.at(r, c) == OCEAN || st.map.landmass.at(r, c) != land { continue; }
        let off = (mdist((r, c), from) - d).abs();
        if off < best.0 { best = (off, (r, c)); }
    } }
    best.1
}

/// A dragon as the world would hold one after its first year: grown to `power`, `age` years old, of `temper`, of size
/// 1, its lair at `pos`, long-lived, with `parents`.
fn dragon(st: &mut State, pos: (usize, usize), age: i64, power: f64, temper: &'static str, parents: &[usize]) -> usize {
    const NAMES: [&str; 8] = ["Vorgath", "Ithrax", "Selmora", "Kaldren", "Ombrith", "Tessaly", "Garovan", "Ulmira"];
    let name = format!("{} the Tested", NAMES[st.monsters.len() % NAMES.len()]);
    let m = st.new_monster("dragon", pos, power, Some(name), parents, true, false);
    let y = st.year;
    let mo = &mut st.monsters[m];
    mo.size = Some(1.0);
    mo.temper = temper;
    mo.born = y - age;
    mo.base = power;
    mo.power = power;
    mo.adult_base = 6000.0;
    mo.settled = y;
    mo.game0 = Some(1.0);
    mo.lifespan = 5000.0;
    m
}

/// A person of realm `k` living in town `home`, `age` years past coming of age among their people.
fn person(st: &mut State, k: usize, home: usize, age: i64) -> usize {
    let y = st.year;
    let grown = ADULT[st.realms[k].people] as i64;
    let c = st.make_character(k, y - grown - age, Some(false), NONE, NONE, NONE);
    st.chars[c].home = home;
    c
}

/// A hero of realm `k` from town `home`, with `xp` of experience.
fn hero(st: &mut State, k: usize, home: usize, xp: f64) -> usize {
    let c = person(st, k, home, 10);
    st.gain_xp(c, xp);
    st.start_hero(c, None);
    c
}

fn said(st: &State, from: usize, what: &str) -> bool { st.log[from..].iter().any(|e| e.2.contains(what)) }

fn bestiary(st: &State, key: &str) -> f64 { st.metrics().bestiary.iter().find(|x| x.0 == key).unwrap_or_else(|| panic!("no {key} in the bestiary")).1 }

#[test]
fn the_odds_follow_stage_size_wounds_and_strength() {
    let mut st = world();
    let (t, _) = a_town(&st);
    let pos = cell_near(&st, st.towns[t].pos, 8.0);
    let young = dragon(&mut st, pos, 100, 3000.0, "reclusive", &[]);
    let elder = dragon(&mut st, pos, 600, 3000.0, "reclusive", &[]);
    // the same strength is harder to bring down in an elder than in a young dragon, by their stages' guards
    let (gy, ge) = (st.dragon_guard(young), st.dragon_guard(elder));
    assert!((ge / gy - STAGE_GUARD[3] / STAGE_GUARD[1]).abs() < 1e-9, "elder {ge} against young {gy}");
    // a dragon wounded to half its strength is half as hard to bring down
    st.monsters[young].power = 1500.0;
    assert!((st.dragon_guard(young) - gy / 2.0).abs() < 1e-9);
    // and size is in its strength: a dragon of size 1.3 grows to more than one of size 1 (`target_power`)
    // a young dragon under its parent's wing is far harder to reach than one alone
    let parent = dragon(&mut st, pos, 300, 5000.0, "reclusive", &[]);
    let child = dragon(&mut st, pos, 60, 1500.0, "reclusive", &[parent]);
    assert!(st.dragon_guard(child) > 2.0 * STAGE_GUARD[1] * 1500.0, "the parent's wing does not shelter its young: {}", st.dragon_guard(child));
    // an elder of the usual strength is nearly unkillable: the greatest bands and hosts barely touch it
    st.monsters[elder].power = 9000.0;
    let g = st.dragon_guard(elder);
    assert!(odds(3000.0, g) < 0.02 && odds(2000.0, g) < 0.01 && odds(7000.0, g) < 0.07, "an elder of guard {g} is too easy");
    // while a band of middling strength has a fair chance against a young dragon
    st.monsters[young].power = 2400.0;
    let p = odds(1000.0, st.dragon_guard(young));
    assert!(p > 0.1 && p < 0.5, "a band of 1,000 against a young dragon: {p}");
}

#[test]
fn a_slaying_is_a_great_event() {
    let mut st = world();
    let (t, k) = a_town(&st);
    let pos = cell_near(&st, st.towns[t].pos, 8.0);
    // a dragon of no temper never breaks off: beaten, it dies
    let m = dragon(&mut st, pos, 100, 2400.0, "", &[]);
    st.monsters[m].hoard = 600.0;
    let h = hero(&mut st, k, t, 5000.0);
    let artist = person(&mut st, k, t, 20);
    st.chars[artist].genetic.push(gene("artistic"));
    let (bone, gold, from) = (st.realms[k].dragonbone, st.realms[k].gold, st.log.len());
    let foe = Foe { realm: k, town: t, who: h, how: "band", beast: NONE };
    assert_eq!(st.dragon_bout(m, 1e12, &foe), "slain");
    let name = st.monsters[m].name.clone();
    assert!(!st.monsters[m].alive && st.monsters[m].slain_by == h);
    // the slayer takes the dragon's name, and the Dragonslayer's calling
    let first = name.split(' ').next().unwrap();
    assert_eq!(st.chars[h].epithet.as_deref(), Some(format!("{first}bane").as_str()));
    let ds = CLASSES.iter().position(|c| c.name == "Dragonslayer").unwrap();
    assert!(st.chars[h].classes.iter().any(|x| x.0 == ds), "the slayer does not take up the Dragonslayer's calling");
    // it is told as a great event, the bone and the hoard come into the world, and a maker sings it
    assert!(st.log[from..].iter().any(|e| !e.1 && e.2.contains("**A dragon falls.**") && e.2.contains(&name)), "the slaying is not told");
    assert_eq!(st.realms[k].dragonbone, bone + 2, "a young dragon is two measures of bone");
    assert!(st.realms[k].gold > gold, "the hoard does not come back into the world");
    assert!(st.works.iter().any(|w| w.subject.contains(&format!("the slaying of {name}"))), "no one sings of it");
    let e = st.dragon_log.last().unwrap();
    assert_eq!((e.3, e.4, e.5), ("slain", "band", h));
    assert_eq!(bestiary(&st, "dragon_slain_by_bands"), 1.0);
}

#[test]
fn a_beaten_dragon_flees_with_a_grudge_and_comes_back_for_it() {
    let mut st = world();
    let (t, k) = a_town(&st);
    let pos = cell_near(&st, st.towns[t].pos, 8.0);
    let m = dragon(&mut st, pos, 250, 4500.0, "reclusive", &[]);
    let h = hero(&mut st, k, t, 3000.0);
    let foe = Foe { realm: k, town: t, who: h, how: "band", beast: NONE };
    let from = st.log.len();
    // an even fight, again and again with the dragon made whole, until one ends with it taking wing
    let mut fled = false;
    for _ in 0..200 {
        let mo = &mut st.monsters[m];
        mo.alive = true; mo.power = mo.base; mo.fled = None; mo.fled_told = None; mo.grudges.clear(); mo.wrath.clear(); mo.pos = pos;
        let g = st.dragon_guard(m);
        if st.dragon_bout(m, g, &foe) == "fled" { fled = true; break; }
    }
    assert!(fled, "a reclusive dragon in an even fight never took wing");
    let y = st.year;
    let g = st.monsters[m].grudges.last().expect("it keeps no grudge").clone();
    assert_eq!((g.realm, g.town, g.who, g.year, g.why), (k, t, h, y, "band"));
    assert!(g.due >= y + 15 && g.due < y + 61, "a grudge due in {}", g.due);
    assert!(st.dragon_hidden(m), "a dragon that fled is not hiding in the far peaks to heal");
    let tname = st.towns[t].name.clone();
    assert!(said(&st, from, "takes wing") && said(&st, from, "the band of") && said(&st, from, &format!("will remember {tname}")), "the flight is not told with who drove it off");
    // healed, and its grudge due: it comes back to the town that wounded it
    let mo = &mut st.monsters[m];
    mo.fled = Some(y - 20); mo.power = 1e9; mo.settled = y; mo.pos = pos;
    mo.grudges.last_mut().unwrap().due = y;
    let from = st.log.len();
    st.monster_year();
    assert!(!st.monsters[m].grudges.iter().any(|g| g.why == "band"), "the grudge is still held");
    assert!(st.dragon_log.iter().any(|e| e.3 == "returned" && e.4 == "band" && e.5 == h));
    assert!(said(&st, from, &format!("returns to {tname}, which wounded it")), "the return is not told with the wound it avenges");
    assert_eq!(st.towns[t].raided_by, m, "it did not come back to the town");
}

#[test]
fn the_young_hatch_and_grow_in_the_chronicle() {
    let mut st = world();
    let (t, _) = a_town(&st);
    let pos = cell_near(&st, st.towns[t].pos, 8.0);
    let mother = dragon(&mut st, pos, 300, 5000.0, "reclusive", &[]);
    let young = dragon(&mut st, pos, 20, 600.0, "aggressive", &[mother]);
    assert!(st.dragon_hidden(young), "a wyrmling is not hidden in the lair");
    let name = st.monsters[young].name.clone();
    for (age, what) in [(20, vec!["takes its first flight"]), (50, vec!["makes its first lair", "finds no lair of its own"]), (150, vec!["is grown: an adult wyrm"])] {
        st.monsters[young].born = st.year - age;
        let from = st.log.len();
        st.monster_year();
        assert!(st.log[from..].iter().any(|e| e.2.contains(&name) && what.iter().any(|w| e.2.contains(w))), "nothing told of {name} at {age} ({what:?})");
    }
    // its first town burnt is told
    st.monsters[young].power = 1e9;
    let from = st.log.len();
    st.assault(young, t, 0.15);
    assert_eq!(st.towns[t].raided, Some("lost"));
    assert!(said(&st, from, "burns its first town"));
    assert_eq!(st.monsters[young].burnt, 1);
}

#[test]
fn a_land_with_room_breeds_young_however_many_dragons_the_world_holds() {
    let mut st = world_of(5, 480, 270, 30);
    // the largest land, its dragons gone, and a brood-mother and her mate at its edge
    let land = (0..st.map.lands.len()).max_by_key(|&l| st.map.lands[l].size).unwrap() as i32;
    for m in st.monsters.ids().collect::<Vec<_>>() { if st.monsters[m].kind == "dragon" { st.monsters[m].alive = false; } }
    let cells: Vec<(usize, usize)> = (0..st.map.h).flat_map(|r| (0..st.map.w).map(move |c| (r, c))).filter(|&(r, c)| st.map.terrain.at(r, c) != OCEAN && st.map.landmass.at(r, c) == land).collect();
    let mid = (cells.iter().map(|p| p.0).sum::<usize>() / cells.len(), cells.iter().map(|p| p.1).sum::<usize>() / cells.len());
    let pos = *cells.iter().max_by(|&&a, &&b| mdist(a, mid).total_cmp(&mdist(b, mid))).unwrap();
    let a = dragon(&mut st, pos, 300, 6000.0, "reclusive", &[]);
    st.monsters[a].size = Some(1.3);
    st.monsters[a].traits = vec!["brood-mother"];
    let _mate = dragon(&mut st, pos, 320, 6000.0, "reclusive", &[]);
    // seven more out at sea, where they hold no land: the world holds nine, past the old cap of seven
    let sea: Vec<(usize, usize)> = (0..st.map.h).flat_map(|r| (0..st.map.w).map(move |c| (r, c))).filter(|&(r, c)| st.map.terrain.at(r, c) == OCEAN).take(7).collect();
    for p in sea { dragon(&mut st, p, 10, 400.0, "reclusive", &[]); }
    assert!(st.monsters.iter().filter(|m| m.alive && m.kind == "dragon").count() >= 9);
    assert!(st.dragon_room(a), "the land has no far place free");
    let mut hatched = false;
    for _ in 0..400 {
        let from = st.log.len();
        st.monster_year();
        if said(&st, from, "A clutch hatches") { hatched = true; break; }
    }
    assert!(hatched, "a brood-mother with a mate and room on her land laid nothing in four hundred tries");
    // a land with no far place free holds no more: dragons every five cells over it leave no room
    let cells: Vec<(usize, usize)> = (0..st.map.h).step_by(5).flat_map(|r| (0..st.map.w).step_by(5).map(move |c| (r, c)))
        .filter(|&(r, c)| st.map.terrain.at(r, c) != OCEAN && st.map.landmass.at(r, c) == land).collect();
    for p in cells { dragon(&mut st, p, 300, 5000.0, "reclusive", &[]); }
    assert!(!st.dragon_room(a), "a land full of dragons still has room");
}

#[test]
fn a_tithe_stopped_for_famine_is_paid_in_fire() {
    let mut st = world();
    let (t, k) = a_town(&st);
    let pos = cell_near(&st, st.towns[t].pos, 6.0);
    let m = dragon(&mut st, pos, 300, 5000.0, "aggressive", &[]);
    let r = st.realms[k].ruler;
    let y = st.year;
    st.monsters[m].tributaries.push((k, y - 10, r));
    for s in 0..st.towns.len() { if st.towns[s].alive && st.towns[s].realm == k { st.towns[s].famine = 0.5; } }
    st.realms[k].gold = 1e6;
    let from = st.log.len();
    st.monster_year();
    assert!(!st.monsters[m].tributaries.iter().any(|x| x.0 == k), "the tithe goes on in a famine");
    assert!(st.monsters[m].grudges.iter().any(|g| g.why == "tithe" && g.realm == k));
    assert!(said(&st, from, "stops paying") && said(&st, from, "Famine in"), "the famine is not told as why");
    assert!(st.dragon_log.iter().any(|e| e.3 == "lapsed" && e.4 == "famine"));
    // the next burning of one of its towns says what it was for
    st.monsters[m].power = 1e9;
    let from = st.log.len();
    st.assault(m, t, 0.15);
    assert!(said(&st, from, "is paid in fire"));
    assert!(!st.monsters[m].grudges.iter().any(|g| g.why == "tithe"));
}

#[test]
fn long_tribute_becomes_worship_and_a_pact() {
    let mut st = world();
    let (t, k) = a_town(&st);
    let pos = cell_near(&st, st.towns[t].pos, 6.0);
    let m = dragon(&mut st, pos, 400, 7000.0, "territorial", &[]);
    let priest = person(&mut st, k, t, 20);
    st.chars[priest].profession = Some("priest");
    // the realm pays on, as long as it takes
    let pay = |st: &mut State| {
        let r = st.realms[k].ruler;
        let y = st.year;
        st.realms[k].gold = 1e6; st.realms[k].income = 100.0; st.realms[k].tax_now = 0.2;
        for s in 0..st.towns.len() { if st.towns[s].realm == k { st.towns[s].famine = 0.0; } }
        st.monsters[m].tributaries.retain(|x| x.0 != k);
        st.monsters[m].tributaries.push((k, y - 60, r));
        st.monsters[m].wrath.clear();
        st.monsters[m].grudges.clear();
    };
    for _ in 0..400 { pay(&mut st); st.monster_year(); if st.monsters[m].cult != NONE { break; } }
    let f = st.monsters[m].cult;
    assert!(f != NONE, "sixty years of tithe and four hundred chances, and no one worships it");
    assert!(st.religions[f].has("dragon veneration") && st.venerates(f));
    assert_eq!(st.towns[st.religions[f].holy_site].realm, k, "its holy site is not under the lair");
    assert!(st.dragon_log.iter().any(|e| e.3 == "cult"));
    // its faithful do not hunt it: a band of the faith does not dare it, however strong
    let band: Vec<usize> = (0..3).map(|_| { let h = hero(&mut st, k, t, 200000.0); st.chars[h].religion = f; h }).collect();
    assert!(!st.band_dares(&band, m), "a band that holds the dragons gods goes to hunt one");
    // and its ruler makes a pact at the lair: dragon blood in the line
    let g = gene("dragonblood");
    let r = st.realms[k].ruler;
    st.chars[r].genetic.retain(|&x| x != g);
    for _ in 0..400 { pay(&mut st); st.monster_year(); if st.chars[st.realms[k].ruler].has(g) { break; } }
    assert!(st.chars[st.realms[k].ruler].has(g), "no pact in four hundred chances");
    assert!(st.dragon_log.iter().any(|e| e.3 == "pact"));
}

#[test]
fn a_dragon_guards_the_towns_that_pay_it_tithe() {
    let mut st = world();
    let (t, k) = a_town(&st);
    let pos = cell_near(&st, st.towns[t].pos, 6.0);
    let d = dragon(&mut st, pos, 300, 6000.0, "territorial", &[]);
    let r = st.realms[k].ruler;
    let y = st.year;
    st.monsters[d].tributaries.push((k, y - 5, r));
    let troll = st.new_monster("troll", pos, 200.0, None, &[], true, false);
    let from = st.log.len();
    st.assault(troll, t, 0.1);
    assert_eq!(st.towns[t].raided, Some("repelled"), "the troll's raid was not turned back");
    assert!(said(&st, from, "which pays it tithe"));
    assert!(!st.monsters[troll].alive || st.monsters[troll].power < 200.0);
}

#[test]
fn a_realm_burnt_by_a_dragon_sends_its_host_with_a_dragonslayer() {
    let mut st = world();
    let (t, k) = a_town(&st);
    let pos = cell_near(&st, st.towns[t].pos, 6.0);
    // a young dragon: a realm's first host goes after one it can hope to bring down
    let m = dragon(&mut st, pos, 120, 2000.0, "aggressive", &[]);
    let ds = hero(&mut st, k, t, 200000.0);
    let cls = CLASSES.iter().position(|c| c.name == "Dragonslayer").unwrap();
    st.chars[ds].classes.push((cls, 0));
    let r = st.realms[k].ruler;
    // a realm whose faith holds the dragons gods sends no host: this one's does not
    let f = st.realms[k].faith;
    st.religions[f].tenets.retain(|t| *t != "dragon veneration");
    let craven = PERSONALITY.iter().position(|p| *p == "craven").unwrap();
    st.chars[r].personality.retain(|&p| p != craven);
    let mut rode = false;
    for _ in 0..200 {
        if !st.chars[ds].alive { break; }
        let mo = &mut st.monsters[m];
        mo.alive = true; mo.power = 1e9; mo.fled = None; mo.wrath.clear(); mo.grudges.clear(); mo.tributaries.clear(); mo.pos = pos;
        st.towns[t].raided_by = m;
        st.towns[t].raided = Some("lost");
        st.realms[k].gold = 1e6;
        st.chars[ds].hp = 100.0;
        let from = st.log.len();
        st.monster_year();
        if said(&st, from, "rides against") { rode = true; break; }
    }
    let champion = st.cr(&st.chars[ds], true) * st.mods(&st.chars[ds])[5];
    assert!(rode, "a realm with a Dragonslayer ({champion:.0}), its town burnt, never sent its host (realm force {:.0}, guard {:.0})", st.crown_force(k), st.dragon_guard(m));
}

#[test]
fn a_thief_may_carry_off_a_hatchling_at_peril_of_the_fire() {
    let mut st = world();
    let (t, k) = a_town(&st);
    let pos = cell_near(&st, st.towns[t].pos, 6.0);
    let mother = dragon(&mut st, pos, 300, 5000.0, "reclusive", &[]);
    let egg = dragon(&mut st, pos, 1, 300.0, "reclusive", &[mother]);
    let mut thief = NONE;
    let mut tried = false;
    for _ in 0..400 {
        if thief == NONE || !st.chars[thief].alive { thief = person(&mut st, k, t, 10); st.chars[thief].profession = Some("thief"); }
        st.monsters[egg].born = st.year - 1;
        st.monsters[mother].grudges.clear();
        let from = st.log.len();
        st.monster_year();
        if said(&st, from, "An egg is stolen") || said(&st, from, "reaching for its clutch") { tried = true; break; }
    }
    assert!(tried, "no thief near a lair with a hatchling in it ever tried for one");
    assert!(st.monsters[mother].grudges.iter().any(|g| g.why == "egg"), "the parent keeps no grudge against the thief's town");
}

#[test]
fn the_bestiary_counts_the_dragons() {
    let st = world_of(1, 240, 135, 150);
    let n = |k: &str| bestiary(&st, k);
    let ever = st.monsters.iter().filter(|m| m.kind == "dragon").count() as f64;
    assert_eq!(n("dragon_ever"), ever);
    assert_eq!(n("dragon_ever"), n("dragon_alive") + n("dragon_dead"));
    assert_eq!(n("dragon_alive"), n("dragon_wyrmlings") + n("dragon_young") + n("dragon_adults") + n("dragon_elders") + n("dragon_ancients"));
    assert_eq!(n("dragon_slain"), n("dragon_slain_by_bands") + n("dragon_slain_by_hosts") + n("dragon_slain_by_calamities") + n("dragon_slain_by_defenders")
                                  + n("dragon_slain_by_shinobi") + n("dragon_slain_otherwise"));
    assert!(n("dragon_slain_elder_or_older") <= n("dragon_slain"));
    assert!(st.metrics().bestiary.iter().all(|x| x.0.starts_with("dragon_") && x.1 >= 0.0 && x.1.is_finite()));
}

#[test]
fn a_dragons_grudges_faith_and_burnings_are_saved() {
    let mut st = world();
    let (t, k) = a_town(&st);
    let pos = cell_near(&st, st.towns[t].pos, 6.0);
    let m = dragon(&mut st, pos, 300, 5000.0, "territorial", &[]);
    let y = st.year;
    st.monsters[m].grudges.push(_core::people::Grudge { realm: k, town: t, who: NONE, year: y, due: y + 30, why: "defenders" });
    st.monsters[m].cult = 0;
    st.monsters[m].burnt = 3;
    st.dragon_log.push((y, st.monsters[m].name.clone(), "adult", "fled", "defenders", NONE));
    let (back, _) = State::from_snapshot(&st.to_snapshot("dragons")).expect("the snapshot opens");
    assert_eq!(back.monsters[m].grudges, st.monsters[m].grudges);
    assert_eq!((back.monsters[m].cult, back.monsters[m].burnt), (0, 3));
    assert_eq!(back.dragon_log, st.dragon_log);
    assert!(back.check_invariants().is_ok());
}


/// A dragon does not seek out one stronger than itself (rules 44). Its grudge against a hero who would outmatch it
/// waits ten years at a time, and it does not come back while they live and outmatch it; against one it can beat it
/// comes back as before. In the first New World run (`presets/scenarios/`) an elder frost-wyrm, driven off by a band
/// with the Platinum Dragon Lord in it in year 6, came back for him alone in year 50 and hunted him down.
#[test]
fn a_dragon_does_not_hunt_one_stronger_than_itself() {
    let mut st = world();
    let (t, k) = a_town(&st);
    let pos = cell_near(&st, st.towns[t].pos, 8.0);
    let m = dragon(&mut st, pos, 300, 6000.0, "reclusive", &[]);
    // a fighter of the hundredth level, set down by the gods' hand in the town the dragon holds to blame
    let a = serde_json::json!({"name": "Ser Tested", "people": 0, "female": false, "age": 40, "realm": k, "level": 100, "classes": [["Warrior", 100]]});
    let h: usize = st.god_act("create_character", a.as_object().unwrap()).unwrap().parse().unwrap();
    st.chars[h].home = t;
    let y = st.year;
    // healed, its grudge due, and the one it holds to blame far stronger than it
    let mo = &mut st.monsters[m];
    mo.fled = Some(y - 20); mo.settled = y; mo.pos = pos;
    mo.grudges.push(_core::people::Grudge { realm: k, town: t, who: h, year: y - 20, due: y, why: "band" });
    assert!(st.cr(&st.chars[h], true) > st.dragon_guard(m), "the hero does not outmatch the dragon");
    st.monster_year();
    let g = st.monsters[m].grudges.iter().find(|g| g.why == "band" && g.who == h).expect("the grudge was let go");
    assert_eq!(g.due, y + 10, "the grudge does not wait ten years");
    assert!(!st.dragon_log.iter().any(|e| e.3 == "returned" && e.5 == h), "it came back for one stronger than itself");
    assert!(st.chars[h].alive);
    // an ancient of the largest size (as strong as a dragon grows), its grudge due again: it comes back for them
    let mo = &mut st.monsters[m];
    mo.born = y - 1500; mo.size = Some(1.35); mo.base = 6000.0 * 1.35 * 4.0; mo.power = mo.base;
    mo.fled = Some(y - 20); mo.settled = y; mo.pos = pos;
    mo.grudges.iter_mut().find(|g| g.why == "band" && g.who == h).unwrap().due = y;
    assert!(st.cr(&st.chars[h], true) < st.dragon_guard(m), "the hero still outmatches the ancient dragon");
    st.monster_year();
    assert!(st.dragon_log.iter().any(|e| e.3 == "returned" && e.4 == "band" && e.5 == h), "it did not come back for one it can beat");
}
