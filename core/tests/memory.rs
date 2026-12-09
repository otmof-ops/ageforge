//! What a world forgets: anything held is kept however old, and nothing else keeps a thing alive.
use _core::engine::seed_state;
use _core::people::NONE;
use _core::state::State;
use _core::works::Work;
use std::collections::HashSet;

/// What is held anywhere in the world: by a person, a realm's market or treasury, a ruin's loot, a monster, a cycle's
/// relic or blade, or a curse.
fn held(st: &State) -> HashSet<usize> {
    let mut h: HashSet<usize> = HashSet::new();
    for c in st.chars.iter() { h.extend(c.items.iter().copied()); }
    for k in st.realms.iter() { h.extend(k.market.iter().chain(&k.treasury).copied()); }
    for r in st.ruins.iter() { h.extend(r.loot.iter().copied()); }
    for m in st.monsters.iter() { h.extend(m.items.iter().copied()); }
    for cy in st.cycles.iter() { h.insert(cy.relic); h.insert(cy.blade); }
    for cu in st.curses.iter() { h.insert(cu.item); }
    h
}

/// `Realm.made` is the metals a realm's smiths forged, by index into the metals table (0 to 6), not items. Before 0.28.1
/// the forgetting read it as item ids, so the world's first seven things were kept forever whenever a realm
/// had forged those metals. Here every realm has just forged every metal, and the world forgets with a 40-year window:
/// every thing older than the window that nothing holds is gone, the first seven among them.
#[test]
fn a_realms_forged_metals_keep_no_thing_alive() {
    let (s, i) = seed_state(1);
    let mut st = State::new_world(120, 68, s, i);
    st.memory_years = 0;
    st.run_years(200);
    assert_eq!(st.year % 25, 0, "the forgetting runs on the quarter-century");
    let first: Vec<usize> = (0..7).filter(|&i| st.items.has(i)).collect();
    assert!(!first.is_empty(), "the world kept none of its first things to test with");
    st.memory_years = 40;
    for k in st.realms.iter_mut() { k.made = (0..7).collect(); }
    st.forget_year();
    let (before, h) = (st.year - st.memory_years, held(&st));
    let stale: Vec<usize> = st.items.ids().filter(|&i| st.items[i].year < before && !h.contains(&i)).collect();
    assert!(stale.is_empty(), "things older than the window that nothing holds were kept: {stale:?}");
    assert!(first.iter().all(|&i| !st.items.has(i) || h.contains(&i)), "one of the first seven things was kept with nothing holding it");
    st.check_invariants().unwrap();
}

/// A world grows the same history whatever it forgets (`roll.rs`): the dead it forgets are those no rule reads
/// (`State::kept_dead`), and what the rules read of its ruins, beasts, works, houses and places goes on the world's own
/// clock, not on a memory shorter than it (rules 46). Two seeds grown under the shortest memory a player can set and under none agree year
/// by year: the dice, the living and who they are, every realm's ruler, treasury and towns, every town's people. Until
/// rules 46 seed 1 parted in year 251 (the dice) and seed 4 in year 217 (a fallen town's place taken under the memory of
/// 200 years only).
#[test]
fn a_world_grows_the_same_whatever_it_forgets() {
    for seed in [1, 4] {
        let (s, i) = seed_state(seed);
        let (mut short, mut all) = (State::new_world(120, 68, s, i), State::new_world(120, 68, s, i));
        short.memory_years = 200;
        all.memory_years = 0;
        for _ in 0..260 {
            short.run_years(1);
            all.run_years(1);
            let y = short.year;
            assert_eq!((short.rng.state, short.mind_rng.state), (all.rng.state, all.mind_rng.state), "seed {seed}: the dice parted in year {y}");
            assert_eq!(short.living, all.living, "seed {seed}: the living parted in year {y}");
            assert!(short.living.iter().all(|&c| short.chars[c].name == all.chars[c].name && short.chars[c].home == all.chars[c].home), "seed {seed}: someone living is another in year {y}");
            let realm = |st: &State| st.realms.iter().map(|k| (k.ruler, k.gold.to_bits(), k.treasury.clone())).collect::<Vec<_>>();
            assert_eq!(realm(&short), realm(&all), "seed {seed}: a realm parted in year {y}");
            let town = |st: &State| st.towns.iter().map(|t| (t.alive, t.realm, t.pop.to_bits(), t.name.clone())).collect::<Vec<_>>();
            assert_eq!(town(&short), town(&all), "seed {seed}: a town parted in year {y}");
        }
        assert!(short.forgotten.people > 0 && short.forgotten.entries > 0, "seed {seed}: nothing was forgotten");
        assert_eq!(all.forgotten.people, 0);
    }
}

/// The place of a fallen town is given up on the world's own clock (`State::horizon`): a thousand years under every
/// memory up to that, and the memory itself where that is longer (rules 46). A town is set down as fallen long ago, with
/// one of its dead 1,200 years gone and no one else to name it. Under a memory of 200 years and of 1,000 the dead one is
/// forgotten and the place is free, alike. Under a memory of 5,000 the world remembers them still and holds the place: its
/// remembered dead and its records name a town by its place on the roll, and a new town set there would be given them.
/// It holds the place of a town fallen longer ago than it remembers too, while someone it remembers names it.
#[test]
fn a_fallen_towns_place_is_held_while_the_world_remembers_its_dead() {
    // (is the place free, is the dead one remembered) under a memory, for a town fallen so many years ago
    let place = |memory: i64, fell: i64| -> (bool, bool) {
        let (s, i) = seed_state(1);
        let mut st = State::new_world(120, 68, s, i);
        st.memory_years = memory;
        st.run_years(25);
        let y = st.year;
        let (k, pos) = st.towns.iter().find(|t| t.alive).map(|t| (t.realm, t.pos)).expect("a standing town");
        let t = st.add_town(k, pos, 100.0, false);
        (st.towns[t].alive, st.towns[t].fell) = (false, y - fell);
        let c = st.make_character(k, y - 1260, None, NONE, NONE, NONE);
        let who = &mut st.chars[c];
        (who.alive, who.died, who.home, who.birthplace) = (false, Some(y - 1200), t, t);
        st.living.retain(|&x| x != c);
        assert_eq!(st.year % 25, 0, "the forgetting runs on the quarter-century");
        st.forget_year();
        (st.free_town() == Some(t), st.chars.has(c))
    };
    assert_eq!(place(200, 1500), (true, false), "a memory of 200 years did not give up the place of a town 1,500 years fallen");
    assert_eq!(place(1000, 1500), (true, false), "a memory of 1,000 years did not give it up as a memory of 200 does");
    assert_eq!(place(5000, 1500), (false, true), "a memory of 5,000 years gave up a place it still remembers the dead of");
    assert_eq!(place(5000, 6000), (false, true), "a place was given up while someone remembered still named it");
}

/// One three centuries dead, of no kin, no house, no town and no realm: no one the world keeps but for what names them.
fn long_dead(st: &mut State, k: usize) -> usize {
    let y = st.year;
    let c = st.make_character(k, y - 360, None, NONE, NONE, NONE);
    let who = &mut st.chars[c];
    (who.alive, who.died, who.home, who.birthplace, who.realm) = (false, Some(y - 300), NONE, NONE, NONE);
    st.living.retain(|&x| x != c);
    c
}

/// The dead a thing or a work names are kept wherever it lies (rules 46): the maker, the enchanter and the last bearer of
/// a thing in a living hand, a market, a treasury, a ruin or a hoard, and the maker of a work the world still has, lost
/// or not. They are read when the thing is in a market or a treasury and when the work is found, and until rules 46
/// they were kept only then: a world of a short memory forgot the enchanter of a thing a hero carried for two
/// centuries, a world of a long one had them still when it came back to a treasury, and the two grew apart (seed 1 at
/// 240 x 135: memories of 200 and 1,000 years, in year 1240). An earlier bearer is not kept, nor anyone once the thing
/// is in no one's keeping and the work is gone.
#[test]
fn the_dead_a_thing_or_a_work_names_are_kept_wherever_it_lies() {
    let (s, i) = seed_state(1);
    let mut st = State::new_world(120, 68, s, i);
    st.memory_years = 200;
    st.run_years(25);
    let y = st.year;
    assert_eq!(y % 25, 0, "the forgetting runs on the quarter-century");
    let k = (0..st.realms.len()).find(|&k| st.active(k) && !st.realms[k].market.is_empty()).expect("a realm with a thing in its market");
    let it = st.realms[k].market.pop().unwrap();
    let [maker, enchanter, earlier, bearer, author, no_one] = [(); 6].map(|_| long_dead(&mut st, k));
    (st.items[it].maker, st.items[it].enchanter, st.items[it].bearers) = (maker, enchanter, vec![earlier, bearer]);
    let w = st.works.len();
    st.works.push(Work { id: w, kind: "treatise", title: "On the Keeping of Things".into(), maker: author, year: y - 320, subject: String::new(), quality: 50.0,
                         realm: NONE, town: NONE, house: NONE, holder: NONE, hero: NONE, sector: usize::MAX, faith: NONE, field: "", copies: vec![],
                         lost: Some(y - 100), ruin: NONE, history: vec![], content: String::new() });
    let named = [maker, enchanter, bearer, author];
    let hand = *st.living.first().expect("someone living");
    // wherever the thing lies in the world's keeping, a forgetting keeps the four and no one else
    st.chars[hand].items.push(it);
    st.forget_year();
    assert!(named.iter().all(|&c| st.chars.has(c)), "the thing in a living hand and the work lost: one of those they name was forgotten");
    assert!(!st.chars.has(earlier) && !st.chars.has(no_one), "an earlier bearer, or one whom nothing names, was kept");
    st.chars[hand].items.retain(|&x| x != it);
    st.realms[k].treasury.push(it);
    st.forget_year();
    assert!(named.iter().all(|&c| st.chars.has(c)), "the thing in a treasury: one of those it names was forgotten");
    st.realms[k].treasury.retain(|&x| x != it);
    st.realms[k].market.push(it);
    st.forget_year();
    assert!(named.iter().all(|&c| st.chars.has(c)), "the thing in a market: one of those it names was forgotten");
    st.realms[k].market.retain(|&x| x != it);
    if let Some(r) = st.ruins.all().first().copied() {
        st.ruins[r].loot.push(it);
        st.forget_year();
        assert!(named.iter().all(|&c| st.chars.has(c)), "the thing in a ruin: one of those it names was forgotten");
        st.ruins[r].loot.retain(|&x| x != it);
    }
    if let Some(m) = st.monsters.all().first().copied() {
        st.monsters[m].items.push(it);
        st.forget_year();
        assert!(named.iter().all(|&c| st.chars.has(c)), "the thing in a hoard: one of those it names was forgotten");
        st.monsters[m].items.retain(|&x| x != it);
    }
    // the thing in no one's keeping: those it names go, and the work's maker stays while the world has the work
    st.forget_year();
    assert!([maker, enchanter, bearer].iter().all(|&c| !st.chars.has(c)), "a thing no one holds kept one of those it names");
    assert!(st.chars.has(author), "the maker of a lost work was forgotten while the world still had the work");
    // the work lost longer than the world's clock: it is forgotten in one forgetting, and its maker in the next
    st.works[w].lost = Some(y - 1001);
    st.forget_year();
    assert!(!st.works.has(w), "a work lost longer than the world's clock was kept");
    st.forget_year();
    assert!(!st.chars.has(author), "the maker of a work the world no longer has was kept");
}


/// A calamity's record is kept by the year it ended (rules 46). It went by the year the calamity rose, so the fall of
/// one that had troubled the world longer than the world remembers was forgotten within a quarter-century of it, and
/// a maker of the realm had it no longer to tell of: memories of 200 years and of 1,000 chose different subjects and
/// grew apart (seed 6 at 240 x 135, in year 494, over a calamity that sank in 456).
#[test]
fn a_calamitys_record_is_kept_by_the_year_it_ended() {
    let (s, i) = seed_state(1);
    let mut st = State::new_world(120, 68, s, i);
    st.memory_years = 200;
    st.run_years(25);
    let y = st.year;
    assert_eq!(y % 25, 0, "the forgetting runs on the quarter-century");
    let fell = |rose: i64, ended: i64| ("the Sleeper".to_string(), rose, ended, "sank back into slumber, unbeaten".to_string());
    st.calamity_log = vec![fell(y - 900, y - 201), fell(y - 700, y - 38), fell(y - 20, y - 5)];
    st.forget_year();
    let ends: Vec<i64> = st.calamity_log.iter().map(|c| c.2).collect();
    assert_eq!(ends, [y - 38, y - 5], "of calamities ended 201, 38 and 5 years ago, a memory of 200 years keeps the last two, however long ago they rose");
}
