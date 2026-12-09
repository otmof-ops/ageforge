//! The limits a world is founded with that hold for its whole life (`settings::Limits`, kept in `State` and in its
//! snapshot): the most realms at once, how readily monsters and dragons appear, how often a mountain veils the sun,
//! and how hard the year's warmth and rain swing. Each is held to here, and a world held to them reopens from a
//! snapshot as itself.

use _core::climate::Climate;
use _core::engine::seed_state;
use _core::grid::Grid;
use _core::people::NONE;
use _core::rng::Pcg64;
use _core::settings::{preset, Dial, Limits, WorldSettings};
use _core::snapshot::SNAPSHOT_FORMAT;
use _core::state::State;
use serde_json::{json, Map, Value};

fn founded(seed: u64, w: usize, h: usize, set: &WorldSettings) -> State {
    let (s, i) = seed_state(seed);
    State::new_world_with(w, h, s, i, set, None)
}

fn args(v: Value) -> Map<String, Value> { v.as_object().unwrap().clone() }

/// The realms on the roll that have not ended, counted here and not by the world's own count.
fn standing(st: &State) -> usize { st.realms.iter().filter(|k| !k.extinct).count() }

#[test]
fn the_room_for_realms_is_the_cap_less_the_realms_that_stand() {
    let mut st = founded(3, 120, 68, &WorldSettings::default());
    let n = standing(&st);
    assert!(n >= 2, "a world of {n} realms cannot be capped below itself");
    assert_eq!(st.realms_standing(), n);
    // without a cap there is always room
    assert!(st.realm_room());
    assert_eq!(st.realm_room_left(), usize::MAX);
    assert_eq!(st.realm_cap_holds(), Ok(()));
    for (cap, left) in [(n + 3, 3), (n + 1, 1), (n, 0), (n - 1, 0)] {
        st.limits.max_realms = cap as u32;
        assert_eq!(st.realm_room_left(), left, "a cap of {cap} over {n} realms");
        assert_eq!(st.realm_room(), left > 0, "a cap of {cap} over {n} realms");
    }
    // a world founded with more realms than its cap keeps them
    assert_eq!(st.realm_cap_holds(), Ok(()));
    // one realm more than the cap that was not among the first is caught
    st.realms[0].founded_year = 5;
    let e = st.realm_cap_holds().unwrap_err();
    assert!(e.contains("more than the cap"), "{e}");
}

fn capped(n: u32) -> WorldSettings { WorldSettings { max_realms: n, ..Default::default() } }

/// The headlines told just before the one realm each makes: a duchy let go in peace and a horde that breaks or a realm
/// that frays (`war.rs`), and a realm whose own land frays (`titles.rs`, `resolve`).
const GOING: [&str; 3] = ["**Let go in peace.**", "**The horde breaks.**", "**The realm frays.**"];

/// Every realm the chronicle of this year says is made, is made (`State::breakaways`). A world at its cap must refuse a
/// realm before it tells of it. Each line headed by one of `GOING` comes just before the realm it makes, so there are
/// never more of them than realms made in the year. The crowns or the inheritance divided names each child who takes
/// a share, and each child named leads a realm made in the year: the chronicle never names a share that is not given.
fn told_is_made(st: &State, seed: u64) {
    let y = st.year;
    let made: Vec<usize> = st.breakaways.iter().filter(|b| b.0 == y).map(|b| b.3).collect();
    let leaders: Vec<&str> = made.iter().map(|&c| st.chars[c].name.as_str()).collect();
    let lines: Vec<&str> = st.log.iter().rev().take_while(|e| e.0 == y).map(|e| e.2.as_str()).collect();
    let going = lines.iter().filter(|l| GOING.iter().any(|&h| l.starts_with(h))).count();
    // a town that frees itself and a town that is seized each make a realm too, and are told under their own headlines
    let alone = lines.iter().filter(|l| l.starts_with("**A free commune.**") || l.starts_with("**A town is seized.**")).count();
    let mut shares = 0;
    for l in &lines {
        let named: Vec<&str> = if let Some(rest) = l.strip_prefix("**The crowns are divided.**") {
            let tail = rest.rsplit_once("their children: ").map_or("", |p| p.1).trim_end_matches('.');
            tail.split(", ").filter_map(|p| p.split_once(" takes ").map(|q| q.0)).collect()
        } else if let Some(rest) = l.strip_prefix("**The inheritance is divided.**") {
            let tail = rest.rsplit_once(": ").map_or("", |p| p.1);
            let names = tail.strip_suffix(" each take a land of their own.").or_else(|| tail.strip_suffix(" takes a land of their own.")).unwrap_or("");
            names.split(", ").filter(|n| !n.is_empty()).collect()
        } else { continue };
        assert!(!named.is_empty(), "seed {seed}, year {y}: a division names no child: {l}");
        shares += named.len();
        for n in named {
            assert!(leaders.contains(&n), "seed {seed}, year {y}: {n} is told to take a share, and leads no realm made this year: {l}");
        }
    }
    assert!(going + alone + shares <= made.len(),
            "seed {seed}, year {y}: the chronicle tells of {going} lands going their own way, {alone} towns on their own and {shares} shares of a division, and {} realms were made",
            made.len());
}

/// A world founded under `set` at 240 x 135 and run `years`, one year at a time. A realm is made only while the world
/// is below its cap, so a world above it only falls, and one at or below it rises no higher than its cap. After every
/// year, then, the realms that stand are no more than the greater of the cap and the fewest that stood at the founding
/// or at the end of any year before, and `State::realm_cap_holds` holds. Every realm the chronicle says is made, is made
/// (`told_is_made`). Returns the realms it was founded with and the most that stood after any year.
fn held_to_its_cap(seed: u64, set: &WorldSettings, years: i64) -> (usize, usize) {
    let cap = set.max_realms as usize;
    let mut st = founded(seed, 240, 135, set);
    let first = standing(&st);
    let mut low = first;
    let mut most = 0;
    for _ in 0..years {
        st.run_years(1);
        let (y, now) = (st.year, standing(&st));
        assert!(now <= cap.max(low), "seed {seed}, year {y}: {now} realms stand under a cap of {cap}, and the fewest that stood before were {low}");
        st.realm_cap_holds().unwrap_or_else(|e| panic!("seed {seed}: {e}"));
        told_is_made(&st, seed);
        most = most.max(now);
        low = low.min(now);
    }
    (first, most)
}

/// A world founded with more realms than ten and capped at ten: it keeps the realms it has, makes none, and once it has
/// fallen to ten it holds no more than ten. The founding reads no limit, so a seed founded with ten or fewer would
/// prove nothing of a world above its cap, and is refused here.
fn capped_at_ten(seed: u64) {
    let (first, _) = held_to_its_cap(seed, &capped(10), 500);
    assert!(first > 10, "seed {seed} is founded with {first} realms, so a cap of ten was never below the realms it holds");
}

// One test a seed, so the long runs go side by side.
#[test]
fn a_world_capped_at_ten_realms_holds_no_more_seed_3() { capped_at_ten(3); }

#[test]
fn a_world_capped_at_ten_realms_holds_no_more_seed_5() { capped_at_ten(5); }

#[test]
fn a_world_capped_at_ten_realms_holds_no_more_seed_7() { capped_at_ten(7); }

/// A world capped a little above the realms it is founded with, so that growing up to the cap is held to at this size
/// as well as falling to it.
#[test]
fn a_world_capped_at_its_founding_makes_no_realm_past_it_seed_3() {
    // the founding reads no limit, so the plain world's founding is this world's
    let n = standing(&founded(3, 240, 135, &WorldSettings::default()));
    // without a cap this world passes its founding count within twenty years, so the cap is what holds it there
    let mut plain = founded(3, 240, 135, &WorldSettings::default());
    let mut most = n;
    for _ in 0..30 { plain.run_years(1); most = most.max(standing(&plain)); }
    assert!(most > n, "the plain world of seed 3 never passes the {n} realms it is founded with, so a cap of {n} proves nothing");
    assert_eq!(held_to_its_cap(3, &capped(n as u32), 500), (n, n), "the world capped at its founding did not stand at its cap");
}

/// Four realms, one for each people, and room for twelve: the world grows to its cap and no further.
#[test]
fn a_world_of_few_great_realms_grows_to_its_cap_and_no_further() {
    let set = WorldSettings { towns: 0, ..preset("few-great-realms").unwrap() };
    assert_eq!((set.seats, set.max_realms), ([1; 4], 12));
    // the three worlds run on threads of their own, so the test takes as long as its slowest world and no longer
    let most: Vec<usize> = std::thread::scope(|s| {
        let runs: Vec<_> = [3, 5, 7].into_iter().map(|seed| { let set = &set; s.spawn(move || held_to_its_cap(seed, set, 300).1) }).collect();
        runs.into_iter().map(|h| h.join().unwrap_or_else(|e| std::panic::resume_unwind(e))).collect()
    });
    assert!(most.contains(&12), "no world of few great realms reached its cap of 12 in 300 years (the most each held: {most:?})");
}

/// The ways a world makes a realm of its own accord. Each stands behind a place of its own in the rules where the cap
/// is asked (`State::realm_room`): a demand for independence pressed (`titles.rs`, `pressure`), a duchy let go in peace
/// and a horde breaking or a realm fraying when its ruler dies (`war.rs`), a dead ruler's crowns or lands divided among
/// the children (`titles.rs`, `partition`), and a town that frees itself after a rising (`war.rs`).
const WAYS: [&str; 7] = ["a demand for independence", "a duchy let go in peace", "a horde breaking", "a realm fraying at a succession",
                         "the crowns divided", "the inheritance divided", "a free commune"];

/// The way of making a realm a line of the chronicle tells of, and whether it is told as made. A demand for
/// independence is asked of the cap before it is pressed, and one that is crushed makes no realm.
fn way_told(line: &str) -> Option<(usize, bool)> {
    if line.starts_with("**An independence war.**") { return Some((0, line.ends_with("the faction wins."))); }
    if line.starts_with("**An ultimatum.**") && (line.contains(" the freedom of ") || line.contains(" independence of ")) { return Some((0, true)); }
    let heads = ["**Let go in peace.**", "**The horde breaks.**", "**The realm frays.** With the throne of", "**The crowns are divided.**",
                 "**The inheritance is divided.**", "**A free commune.**"];
    heads.iter().position(|h| line.starts_with(h)).map(|i| (i + 1, true))
}

/// A world of `seed` at 240 x 135 run without a cap for `years`, and beside it, for every year in which the chronicle
/// tells of a realm in the making, the same year run again from the year before under a cap the world is far above. In
/// that year the capped world makes no realm and tells of none in the making. Until the first place the cap is asked
/// the two years are one year, draw for draw, so where the free world's first such line tells of a realm made, the
/// capped world came to the same place in the same state and was refused there: that way is shown refused, and how
/// often each was is returned, in the order of `WAYS`.
fn ways_refused(seed: u64, years: i64) -> [usize; 7] {
    let mut free = founded(seed, 240, 135, &WorldSettings::default());
    let mut shown = [0; 7];
    for _ in 0..years {
        let before = free.to_snapshot("");
        free.run_years(1);
        let y = free.year;
        // the year's lines, the first told first
        let told: Vec<&str> = free.log.iter().rev().take_while(|e| e.0 == y).map(|e| e.2.as_str()).collect();
        let Some(first) = told.iter().rev().find_map(|l| way_told(l)) else { continue };
        let (mut capped, _) = State::from_snapshot(&before).unwrap_or_else(|e| panic!("seed {seed}, year {y}: {e}"));
        capped.limits.max_realms = 2;
        assert!(!capped.realm_room(), "seed {seed}, year {y}: a world of {} realms has room under a cap of two", standing(&capped));
        capped.run_years(1);
        assert_eq!(capped.year, y);
        assert_eq!(capped.breakaways.iter().filter(|b| b.0 == y).count(), 0, "seed {seed}, year {y}: a world far above its cap made a realm");
        for l in capped.log.iter().rev().take_while(|e| e.0 == y).map(|e| e.2.as_str()) {
            assert!(way_told(l).is_none() && !l.starts_with("**A new realm.**") && !l.starts_with("**The realm frays.**"),
                    "seed {seed}, year {y}: a world far above its cap tells of a realm in the making: {l}");
        }
        // (`State::realm_cap_holds` is not asked here: it is of a world capped from its founding, and this one was let
        // grow free before the cap was laid on it)
        if first.1 { shown[first.0] += 1; }
    }
    shown
}

/// A town that frees itself after a rising is the rarest of the ways and is not waited for. A world of `seed` at
/// 120 x 68 is run for eighty years, and then every town of two hundred souls and more is raised in its turn from that
/// same year, by the rule's own door (`State::rise`) and with a host its lord cannot meet (ten times the town's people
/// rallied to it). Where the year that follows tells of that town a free commune, before any other realm in the
/// making, the same year is run again under a cap the world is far above: the same rising wins, and no realm is made
/// or told of in the making. Until the first place the cap is asked the two years are one year, draw for draw, so the
/// capped world came to the commune's place in the same state and was refused there. Returns the towns raised, and
/// the towns shown refused so.
fn communes_refused(seed: u64) -> (usize, usize) {
    let mut st = founded(seed, 120, 68, &WorldSettings::default());
    st.run_years(80);
    let before = st.to_snapshot("");
    let y = st.year + 1;
    let towns: Vec<(usize, usize)> = st.towns.iter().enumerate().filter(|(_, t)| t.alive && t.pop > 200.0 && st.active(t.realm)).map(|(t, s)| (t, s.realm)).collect();
    // the year after town `t` of realm `k` rises, under a cap of `cap` realms (0: none), and its lines, the last told first
    let risen = |t: usize, k: usize, cap: u32| -> State {
        let (mut w, _) = State::from_snapshot(&before).unwrap_or_else(|e| panic!("seed {seed}: {e}"));
        w.limits.max_realms = cap;
        assert!(cap == 0 || !w.realm_room(), "seed {seed}: a world of {} realms has room under a cap of {cap}", standing(&w));
        w.towns[t].rallied = w.towns[t].pop * 10.0;
        w.rise(k, t);
        w.run_years(1);
        assert_eq!(w.year, y);
        w
    };
    fn told(w: &State) -> Vec<&str> { let y = w.year; w.log.iter().rev().take_while(|e| e.0 == y).map(|e| e.2.as_str()).collect() }
    let mut shown = 0;
    for &(t, k) in &towns {
        let name = &st.towns[t].name;
        let (won, freed) = (format!("**The rising wins.** The {name} rising "), format!("**A free commune.** {name} throws off "));
        let free = risen(t, k, 0);
        // the first realm in the making the year tells of is this town's
        if !told(&free).iter().rev().find(|l| way_told(l).is_some()).is_some_and(|l| l.starts_with(&freed)) { continue; }
        assert!(free.breakaways.iter().any(|b| b.0 == y && b.2 == k), "seed {seed}, year {y}: {name} is told a free commune, and no realm was made of its lord's");
        let capped = risen(t, k, 2);
        let lines = told(&capped);
        assert!(lines.iter().any(|l| l.starts_with(&won)), "seed {seed}, year {y}: the rising that freed {name} did not win under the cap, so the cap was asked before it");
        assert_eq!(capped.breakaways.iter().filter(|b| b.0 == y).count(), 0, "seed {seed}, year {y}: a world far above its cap made a realm when {name} rose");
        for l in lines {
            assert!(way_told(l).is_none() && !l.starts_with("**A new realm.**") && !l.starts_with("**The realm frays.**"),
                    "seed {seed}, year {y}: a world far above its cap tells of a realm in the making when {name} rose: {l}");
        }
        shown += 1;
    }
    (towns.len(), shown)
}

/// A town that frees itself is refused at the cap (`communes_refused`): in each of three worlds, towns raised by hand
/// free themselves, and not one of them does under the cap. Which worlds bring a town that frees itself in the year it
/// is raised is their own history (seed 8 brings none under rules 46), so the test looks over worlds three at a time
/// until three have shown it, and rests on no one of them.
#[test]
fn a_town_that_frees_itself_is_refused_at_the_cap() {
    let mut shown: Vec<(u64, usize, usize)> = vec![];
    let enough = |shown: &[(u64, usize, usize)]| shown.iter().filter(|s| s.2 > 0).count() >= 3;
    for seeds in [[1u64, 3, 8], [2, 4, 5], [6, 7, 9]] {
        let batch: Vec<(u64, usize, usize)> = std::thread::scope(|s| {
            let runs: Vec<_> = seeds.into_iter().map(|seed| s.spawn(move || { let (raised, freed) = communes_refused(seed); (seed, raised, freed) })).collect();
            runs.into_iter().map(|h| h.join().unwrap_or_else(|e| std::panic::resume_unwind(e))).collect()
        });
        shown.extend(batch);
        if enough(&shown) { break; }
    }
    println!("free communes: of the towns raised in each world, (seed, raised, freed and refused at the cap): {shown:?}");
    assert!(enough(&shown), "fewer than three of {} worlds had a town free itself, so the commune's place was asked in too few (seed, raised, shown): {shown:?}", shown.len());
}

/// Every other way a world makes a realm of its own accord is refused at the cap, each in its own place (`WAYS`; the
/// free commune has a test of its own above, and is counted here where a world brings one). A way that no world here
/// met first in a year would pass without its place ever being asked, and is refused as proving nothing. Which world
/// brings the rare ways (a duchy let go in peace, a realm fraying at a succession) is its own history, so the test
/// looks rather than resting on four: it runs the worlds four at a time and stops at the first four that, with those
/// before them, have shown every way.
#[test]
fn every_way_a_world_makes_a_realm_is_refused_at_the_cap() {
    let waves: [[(u64, i64); 4]; 3] = [[(1, 300), (3, 300), (8, 300), (10, 150)], [(2, 300), (4, 300), (5, 300), (6, 300)], [(7, 300), (9, 300), (11, 300), (12, 300)]];
    let mut all = [0usize; 7];
    let mut ran = 0;
    for wave in waves {
        let shown: Vec<[usize; 7]> = std::thread::scope(|s| {
            let runs: Vec<_> = wave.into_iter().map(|(seed, years)| s.spawn(move || ways_refused(seed, years))).collect();
            runs.into_iter().map(|h| h.join().unwrap_or_else(|e| std::panic::resume_unwind(e))).collect()
        });
        for s in &shown { for w in 0..7 { all[w] += s[w]; } }
        ran += wave.len();
        println!("the cap, place by place: after {ran} worlds {WAYS:?} were refused as the first of a year {all:?} times");
        if all[..6].iter().all(|&n| n > 0) { return; }
    }
    for (way, n) in WAYS.iter().zip(&all).take(6) {
        assert!(*n > 0, "no world of {ran} met {way} as the first realm in the making of a year, so its place was never asked ({WAYS:?}: {all:?})");
    }
}

/// A realm that stands, with a ruler and at least two towns.
fn a_realm(st: &State) -> usize {
    (0..st.realms.len()).find(|&k| st.active(k) && st.capital_of(k) != NONE && st.alive_towns_of(k).len() >= 2
        && st.realms[k].ruler != NONE && st.chars[st.realms[k].ruler].alive).unwrap()
}

/// A sorceress of the eighth circle and more, made by hand in realm `k`, at home in town `home`, and played.
fn strong_person(st: &mut State, k: usize, home: usize) -> usize {
    let a = json!({"name": "Vaelith", "people": 1, "female": true, "age": 140, "realm": k, "cls": "Wizard", "level": 90, "talent": 9,
                   "classes": [["Wizard", 60], ["Archmage", 30]], "attrs": {"dip": 12, "mar": 6, "ste": 8, "intr": 18, "lrn": 22, "lore": 22},
                   "genetic": ["genius", "artistic"], "personality": ["ambitious", "diligent", "deceitful"], "home": home});
    let c: usize = st.god_act("create_character", &args(a)).unwrap().parse().unwrap();
    st.order_act("take", &args(json!({"c": c, "seat": "Tester"}))).unwrap();
    st.chars[c].gold = 2000.0;
    c
}

fn act(st: &mut State, c: usize, what: &str, mut a: Value) -> Result<String, String> {
    a["c"] = json!(c);
    st.order_act(what, &args(a))
}

/// The world of `tests/hands.rs`'s `the_strong_seize_a_town_and_rule_it`, held at its cap: the act is refused before
/// anything is drawn or spent, and with room for one more the same person takes the same town.
#[test]
fn a_town_is_not_seized_in_a_world_at_its_cap_and_nothing_is_spent() {
    let mut st = founded(9, 120, 68, &WorldSettings::default());
    st.run_years(60);
    let k = a_realm(&st);
    let cap = st.capital_of(k);
    let t = st.alive_towns_of(k).into_iter().find(|&t| t != cap).unwrap();
    let c = strong_person(&mut st, k, t);
    let full = standing(&st);
    st.limits.max_realms = full as u32;
    let (realms, draws, acts) = (st.realms.len(), st.rng.state, st.acts_left(c));
    let e = act(&mut st, c, "seize", json!({"as": "Thornmarch"})).unwrap_err();
    assert!(e.contains("as many realms as it may") && e.contains(&format!("{full} stand, and the most it may hold is {full}")) && e.contains("nothing was done"), "{e}");
    assert_eq!((st.realms.len(), st.towns[t].realm, st.rng.state, st.acts_left(c)), (realms, k, draws, acts), "a refused seizing changed the world");
    st.limits.max_realms += 1;
    let said = act(&mut st, c, "seize", json!({"as": "Thornmarch"})).unwrap();
    assert!(said.contains("takes"), "{said}");
    assert_ne!(st.towns[t].realm, k);
    assert!(!st.realm_room(), "the town taken filled the last room");
}

/// The gods are not held to the cap: a realm broken by them stands past it, and the world then makes no realm of its
/// own until it is below its cap again.
#[test]
fn the_gods_may_break_a_realm_past_the_cap() {
    let mut st = founded(9, 120, 68, &WorldSettings::default());
    st.run_years(60);
    let found = (0..st.realms.len()).find_map(|k| {
        if !st.active(k) { return None; }
        let seat = st.capital_of(k);
        if seat == NONE { return None; }
        let seat_duchy = st.towns[seat].duchy;
        st.alive_towns_of(k).into_iter().find(|&t| st.towns[t].duchy.is_some() && st.towns[t].duchy != seat_duchy).map(|t| (k, st.towns[t].landmass))
    });
    let (k, lid) = found.expect("no realm holds a duchy beyond its seat's");
    let full = standing(&st);
    st.limits.max_realms = full as u32;
    assert!(!st.realm_room());
    let said = st.god_act("break_realm", &args(json!({"kid": k, "lid": lid}))).unwrap();
    assert!(said.contains("The gods tear"), "{said}");
    assert_eq!(standing(&st), full + 1, "the gods were held to the cap");
    st.check_invariants().unwrap();
    // above its cap the world may only fall: the fewest that have stood since is the most that may stand now
    let mut low = full + 1;
    for _ in 0..20 {
        st.run_years(1);
        let now = standing(&st);
        assert!(now <= full.max(low), "year {}: {now} realms stand under a cap of {full}, and the fewest since the gods broke one were {low}", st.year);
        low = low.min(now);
    }
}

/// Every kind of monster a world of seed 3 founded at 240 x 135 under `set` has made in its first 300 years, living or
/// dead (none is forgotten in its first thousand years).
fn kinds_made_in_300_years(set: &WorldSettings) -> Vec<&'static str> {
    let mut st = founded(3, 240, 135, set);
    st.run_years(300);
    let mut kinds: Vec<&'static str> = st.monsters.iter().map(|m| m.kind).collect();
    kinds.sort_unstable();
    kinds.dedup();
    kinds
}

/// The kinds the monsters' share holds back: the three the wilds breed, and the calamity that strikes a land.
const OF_THE_SHARE: [&str; 4] = ["troll", "wraith", "demon", "calamity"];

// The three worlds below are one test each, so they run side by side. The first proves the other two are not empty:
// the plain world makes every kind the other two are said to go without, the calamity apart. A land is struck in four
// years of a thousand and in none before its two hundredth, so a plain world of 300 years is spared about one time in
// three (seed 3 was struck under rules 45, and is spared under rules 46). That a share of nought spares the land a
// share would strike is shown year by year in `a_calamity_strikes_as_often_as_the_monsters_share_allows`.
#[test]
fn the_plain_world_makes_every_kind_the_shares_hold_back() {
    let plain = kinds_made_in_300_years(&WorldSettings::default());
    for kind in ["troll", "wraith", "demon", "dragon"] {
        assert!(plain.contains(&kind), "the plain world made no {kind} in 300 years, so the tests of 0% prove nothing of it: {plain:?}");
    }
}

#[test]
fn no_troll_wraith_demon_or_calamity_appears_without_monsters() {
    let tame = kinds_made_in_300_years(&WorldSettings { monsters_pct: 0, ..Default::default() });
    for kind in OF_THE_SHARE { assert!(!tame.contains(&kind), "a {kind} appeared with monsters at 0%: {tame:?}"); }
    // the dragons have a share of their own, which the monsters' does not reach
    assert!(tame.contains(&"dragon"), "no dragon appeared with monsters at 0% and dragons as they were: {tame:?}");
}

#[test]
fn no_dragon_appears_without_dragons() {
    let wyrmless = kinds_made_in_300_years(&WorldSettings { dragons_pct: 0, ..Default::default() });
    assert!(!wyrmless.contains(&"dragon"), "a dragon appeared with dragons at 0%: {wyrmless:?}");
    // and the monsters' share is not the dragons'
    assert!(wyrmless.contains(&"troll"), "no troll appeared with dragons at 0% and monsters as they were: {wyrmless:?}");
}

/// The calamities a world has made of its own accord, living or dead: not a legend's villain come again (`cycle`),
/// which no share holds back.
fn calamities(st: &State) -> usize { st.monsters.iter().filter(|m| m.kind == "calamity" && m.cycle == NONE).count() }

/// How often a calamity strikes goes by the monsters' share (`Limits::calamity_pct`). A world of `seed` at 120 x 68
/// is run for `years`, and every year past the 200th (no land is struck sooner) is run again from the year before with
/// the share at three times. At three times a calamity comes in every year the plain world has one. A year in which
/// either was struck is run a third time with the share at nought, and none comes (a year in which neither was struck
/// is, at nought, the plain year over again). Until the first draw for a calamity the three years are one year, draw
/// for draw, so a year in which only the tripled world is struck is a draw the share decided. Returns the years the
/// plain world was struck, and the years only the tripled world was.
fn calamities_by_share(seed: u64, years: i64) -> (usize, usize) {
    let mut plain = founded(seed, 120, 68, &WorldSettings::default());
    let (mut struck, mut more) = (0, 0);
    for _ in 0..years {
        if plain.year < 200 { plain.run_years(1); continue; }
        let before = plain.to_snapshot("");
        let had = calamities(&plain);
        plain.run_years(1);
        let y = plain.year;
        let came = calamities(&plain) > had;
        let comes_at = |share: u32| -> bool {
            let (mut st, _) = State::from_snapshot(&before).unwrap_or_else(|e| panic!("seed {seed}, year {y}: {e}"));
            st.limits.calamity_pct = share;
            st.run_years(1);
            calamities(&st) > had
        };
        let tripled = comes_at(300);
        assert!(tripled || !came, "seed {seed}, year {y}: the plain world was struck, and the same year at three times the share was not");
        if !tripled { continue; }
        assert!(!comes_at(0), "seed {seed}, year {y}: a calamity came with its share at nought");
        if came { struck += 1; } else { more += 1; }
    }
    (struck, more)
}

/// The monsters' share is the calamities' too: none at nought, and more often at three times. A land is struck in
/// four years of a thousand, and which world is struck in its first 320 years is its own history, so the test looks
/// rather than resting on two: it runs the worlds two at a time and stops at the first two that, with those before
/// them, have a year the plain world was struck and a year only the tripled world was. Worlds never struck, or never
/// struck at three times where the plain world was spared, would prove nothing and are refused.
#[test]
fn a_calamity_strikes_as_often_as_the_monsters_share_allows() {
    for pct in [0, 25, 100, 300] { assert_eq!(WorldSettings { monsters_pct: pct, ..Default::default() }.limits().calamity_pct, pct); }
    let mut counts: Vec<(u64, usize, usize)> = vec![];
    for wave in [[1u64, 8], [3, 5], [2, 4], [6, 7]] {
        let ran: Vec<(usize, usize)> = std::thread::scope(|s| {
            let runs: Vec<_> = wave.into_iter().map(|seed| s.spawn(move || calamities_by_share(seed, 320))).collect();
            runs.into_iter().map(|h| h.join().unwrap_or_else(|e| std::panic::resume_unwind(e))).collect()
        });
        counts.extend(wave.iter().zip(ran).map(|(&seed, c)| (seed, c.0, c.1)));
        let (struck, more): (usize, usize) = (counts.iter().map(|c| c.1).sum(), counts.iter().map(|c| c.2).sum());
        println!("calamities: after {} worlds the plain were struck in {struck} years, the tripled alone in {more}", counts.len());
        if struck >= 1 && more >= 1 { return; }
    }
    let (struck, more): (usize, usize) = (counts.iter().map(|c| c.1).sum(), counts.iter().map(|c| c.2).sum());
    assert!(struck >= 1, "the plain worlds were never struck, so nothing shows a share of nought spares them or three times strikes them too (seed, struck, tripled alone): {counts:?}");
    assert!(more >= 1, "no year was struck at three times the share alone, so nothing shows the share makes a calamity likelier (seed, struck, tripled alone): {counts:?}");
}

/// The trolls, wraiths and demons alive.
fn monsters_alive(st: &State) -> usize { st.monsters.iter().filter(|m| m.alive && matches!(m.kind, "troll" | "wraith" | "demon")).count() }

#[test]
fn more_monsters_live_at_three_hundred_percent_than_at_a_hundred() {
    let (mut plain, mut more) = (0, 0);
    for seed in 1..=5 {
        let mut a = founded(seed, 120, 68, &WorldSettings::default());
        let mut b = founded(seed, 120, 68, &WorldSettings { monsters_pct: 300, ..Default::default() });
        a.run_years(200);
        b.run_years(200);
        plain += monsters_alive(&a);
        more += monsters_alive(&b);
    }
    assert!(more > plain, "monsters at 300% left {more} alive at year 200 over five seeds, against {plain} at 100%");
}

/// The eruptions of `years` of a world's weather alone: the climate of the land given, driven year after year by a
/// stream of draws of its own, under `limits`.
fn eruptions(terrain: &Grid<i8>, seed: u64, limits: &Limits, years: i64) -> usize {
    let (s, i) = seed_state(seed);
    let mut rng = Pcg64::from_state(s, i);
    let mut climate = Climate::setup(terrain, &mut rng);
    for y in 1..=years { climate.year(y, &mut rng, &[], false, limits); }
    climate.eruptions.len()
}

#[test]
fn harsh_weather_veils_the_sun_more_often_than_mild() {
    let mild = WorldSettings { weather: Dial::Low, ..Default::default() }.limits();
    let harsh = WorldSettings { weather: Dial::High, ..Default::default() }.limits();
    let (mut a, mut plain, mut b) = (0, 0, 0);
    for seed in 1..=5 {
        let terrain = founded(seed, 120, 68, &WorldSettings::default()).map.terrain.clone();
        a += eruptions(&terrain, seed, &mild, 2000);
        plain += eruptions(&terrain, seed, &Limits::default(), 2000);
        b += eruptions(&terrain, seed, &harsh, 2000);
    }
    assert!(a < plain && plain < b, "eruptions over five seeds of 2,000 years: {a} in mild weather, {plain} in normal, {b} in harsh");
}

/// One year from the same climate and the same draws, at a swing of 70 and of 140: every region's warmth and rain move
/// twice as far at 140, and the draws are the same because the eruptions' share is the same.
#[test]
fn the_weather_swings_in_proportion_to_its_share() {
    let (s, i) = seed_state(3);
    let terrain = founded(3, 120, 68, &WorldSettings::default()).map.terrain.clone();
    let year = |pct: u32| {
        let mut rng = Pcg64::from_state(s, i);
        let mut c = Climate::setup(&terrain, &mut rng);
        let (t0, p0) = (c.tn.v.clone(), c.pn.v.clone());
        c.year(1, &mut rng, &[], false, &Limits { weather_pct: pct, ..Default::default() });
        let dt: Vec<f64> = c.tn.v.iter().zip(&t0).map(|(t, o)| t - 0.3 * o).collect();
        let dp: Vec<f64> = c.pn.v.iter().zip(&p0).map(|(p, o)| p - 0.35 * o).collect();
        (dt, dp)
    };
    let ((t70, p70), (t140, p140)) = (year(70), year(140));
    assert!(t70.iter().any(|x| x.abs() > 1e-3) && p70.iter().any(|x| x.abs() > 1e-3), "the year brought no swing to measure");
    for (a, b) in t70.iter().zip(&t140).chain(p70.iter().zip(&p140)) {
        assert!((b - 2.0 * a).abs() <= 1e-9 * (1.0 + b.abs()), "a swing of {b} at 140% against {a} at 70%");
    }
}

/// A world held to its limits is saved, read back and run on, and is the world that was never saved, byte for byte:
/// held in every world tried. The world that proves the cap was read back is one where it acted on both sides of the
/// save. The cap is two below the realms the world is founded with (the founding reads no limit): the world without it
/// makes realms before year 35, which this one must refuse, so the cap has acted before the world is saved; read back,
/// the world is still full for some years, with the cap holding, and makes realms of its own once it has room. Which
/// world does all of that is its own history (seed 3 did under rules 45, and makes no realm between its 35th year and
/// its 60th under rules 46), so the test looks over worlds and rests on no one of them.
#[test]
fn a_world_held_to_its_limits_reopens_and_runs_on_bit_for_bit() {
    let mut tried = vec![];
    for seed in [3, 1, 2, 4, 5, 6, 7, 8] {
        let mut set = WorldSettings { monsters_pct: 0, dragons_pct: 300, weather: Dial::High, ..Default::default() };
        let mut free = founded(seed, 120, 68, &set);
        if standing(&free) < 3 { tried.push(format!("seed {seed}: founded with {} realms", standing(&free))); continue; }
        set.max_realms = standing(&free) as u32 - 2;
        let mut straight = founded(seed, 120, 68, &set);
        let mut saved = founded(seed, 120, 68, &set);
        free.run_years(35);
        straight.run_years(60);
        saved.run_years(35);
        let refused = free.breakaways.len() > saved.breakaways.len();
        let (mut back, _) = State::from_snapshot(&saved.to_snapshot("year 35")).unwrap_or_else(|e| panic!("seed {seed}: {e}"));
        assert_eq!(back.limits, set.limits(), "seed {seed}: the limits were not read back");
        let (mut full_after, made) = (0, back.breakaways.len());
        for _ in 0..25 {
            back.run_years(1);
            if !back.realm_room() { full_after += 1; }
            back.realm_cap_holds().unwrap_or_else(|e| panic!("seed {seed}: {e}"));
        }
        assert!(back.to_snapshot("") == straight.to_snapshot(""), "seed {seed}: the world read back at year 35 parts from the straight one by year 60");
        let made = back.breakaways.len() - made;
        if refused && full_after > 0 && made > 0 {
            println!("held to its limits: seed {seed} refused a realm before the save, was full for {full_after} years after it, and made realms once it had room: {made}; tried before it: {tried:?}");
            return;
        }
        tried.push(format!("seed {seed}: the cap refused a realm before the save: {refused}; {full_after} years full after it; {made} realms made after it"));
    }
    panic!("no world here had its cap asked on both sides of the save, so the cap read back was never shown to hold and to let through: {}", tried.join("; "));
}

/// A world saved by the build before there were limits (snapshot layout 35, rules 44: seed 3 at 48 x 27, year 5) opens
/// with the plain world's, which hold nothing back, and runs on. Limits set on it are held by a snapshot of this
/// build's layout.
#[test]
fn a_world_saved_before_there_were_limits_opens_with_the_plain_worlds() {
    let bytes = include_bytes!("data/before-limits.snap");
    let (mut st, head) = State::from_snapshot(bytes).unwrap_or_else(|e| panic!("the old snapshot does not open: {e}"));
    assert_eq!((head.format, head.year), (35, 5));
    assert_eq!(st.limits, Limits::default());
    assert_eq!(st.realm_room_left(), usize::MAX);
    st.run_years(10);
    st.check_invariants().unwrap();
    st.limits = Limits { max_realms: 30, monsters_pct: 0, dragons_pct: 50, calamity_pct: 0, eruption_pct: 50, weather_pct: 70 };
    let again = st.to_snapshot("");
    let (back, head) = State::from_snapshot(&again).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(head.format, SNAPSHOT_FORMAT);
    assert_eq!(back.limits, st.limits, "the limits were not read back");
    assert!(back.to_snapshot("") == again);
}
