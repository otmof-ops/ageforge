//! Guilds belong to towns (#76 phase 5, rules 40): a chapter of a trade in a town with hands enough of it; a trade
//! entered by apprenticeship, from among people who already live; privileges bought, held and lost; a monopoly that
//! changes prices in its town; and no specialist made from nothing (#75 part 8).

use _core::engine::seed_state;
use _core::goods::ARMS;
use _core::guilds::{BACKING, FOLK_ROUTE, GRANT_PRICE, MARKS, MONOPOLY};
use _core::people::{Chapter, NONE};
use _core::state::State;
use _core::tables::ADULT;

fn world(years: i64) -> State { world_of(3, years) }

fn world_of(seed: u64, years: i64) -> State {
    let (s, i) = seed_state(seed);
    let mut st = State::new_world(120, 68, s, i);
    st.run_years(years);
    st
}

fn copy(st: &State) -> State { State::from_snapshot(&st.to_snapshot("")).expect("a world reads back").0 }

/// A standing realm with a ruler and two towns or more, and its seat, whose craftsmen are made many enough to keep a
/// smiths' and a weavers' chapter (the economy is not run in these tests, so they stay so).
fn realm_and_seat(st: &mut State) -> (usize, usize) {
    for k in 0..st.realms.len() {
        if !st.active(k) || st.alive_towns_of(k).len() < 2 { continue; }
        let t = st.capital_of(k);
        if t == NONE { continue; }
        st.towns[t].jobs[2] = 400.0;
        // the seat's own children are sent to the realm's next town, so that the children a test sets down in the seat
        // are the only ones there of an age to be bound: one of the world's own takes a place before them, by its age or
        // its parents' trade, in whichever world happens to have one
        let (y, next) = (st.year, st.alive_towns_of(k).into_iter().find(|&o| o != t).expect("a second town"));
        for c in st.living.clone() { if st.chars[c].home == t && !st.chars[c].adult(y) { st.chars[c].home = next; } }
        return (k, t);
    }
    panic!("no standing realm of two towns");
}

/// A living child of realm `k` outside every court, made to live in town `t` at the age of binding.
fn youth(st: &mut State, k: usize, t: usize, but: &[usize]) -> usize {
    let mut court: Vec<usize> = (0..st.realms.len()).filter(|&r| st.active(r)).flat_map(|r| st.court(r)).collect();
    court.sort_unstable();
    let y = st.year;
    let c = st.living.iter().copied().find(|&c| {
        let ch = &st.chars[c];
        ch.alive && !ch.hero && !ch.undead && ch.profession.is_none() && court.binary_search(&c).is_err() && !but.contains(&c) && ch.ruled.is_none()
    }).expect("someone outside the courts");
    let age = (12.0 * ADULT[st.chars[c].people] / 16.0).ceil() as i64;
    let ch = &mut st.chars[c];
    ch.realm = k;
    ch.home = t;
    ch.born = y - age;
    c
}

fn chapter(kind: &'static str, town: usize, privileges: u8, grantor: usize, purse: f64) -> Chapter {
    Chapter { kind, town, founded: 0, warden: NONE, masters: vec![], journeymen: vec![], apprentices: vec![], purse, privileges, grantor,
              struck: 0, refused: 0, lost: 0 }
}

/// A child of the town is bound apprentice, serves out the term, and as a journeyman is the one who takes up the
/// realm's next smith's post: the trade is entered by apprenticeship.
#[test]
fn a_trade_is_entered_by_apprenticeship() {
    let mut st = world(40);
    let (k, t) = realm_and_seat(&mut st);
    // the chapters are founded anew, so that the seat's smiths have the place a new chapter has: a world whose history
    // had already filled it (two apprentices to its one master, in seed 3 under rules 46) binds no one more
    st.chapters.clear();
    st.chapters_year();
    let ch = st.chapter_at(t, "smiths").expect("a town of 80 metalworkers keeps a smiths' chapter");
    assert!(st.chapter_at(t, "weavers").is_some(), "a town of 100 weavers and fullers keeps the weavers' guild, as a chapter");
    let c = youth(&mut st, k, t, &[]);
    st.chapters_year();
    let ch = st.chapter_at(t, "smiths").unwrap_or(ch);
    let end = st.chapters[ch].apprentices.iter().find(|a| a.0 == c).map(|a| a.1).expect("the child of the town is bound apprentice");
    assert!(end > st.year, "an apprentice serves a term");
    let smithing = st.chars[c].skills[16];
    while st.year < end { st.year += 1; st.chapters_year(); }
    let ch = st.chapter_at(t, "smiths").expect("the chapter stands");
    assert!(st.chapters[ch].journeymen.contains(&c), "the term served, the apprentice is a journeyman");
    assert!(st.chars[c].skills[16] > smithing + 20.0, "the term taught the trade: Smithing {smithing} to {}", st.chars[c].skills[16]);
    // the realm's smiths are gone: its next smith's post is open, and no master's child is there to take it first
    let y = st.year;
    for i in st.living.clone() { if st.chars[i].realm == k && st.chars[i].profession == Some("smith") { st.chars[i].profession = None; } }
    let members: Vec<usize> = st.living.iter().copied().filter(|&i| st.chars[i].alive && st.chars[i].realm == k).collect();
    assert_eq!(st.take_up(k, &members, "smith", y), Some((c, 0, ch)), "the journeyman is found before anyone from outside the trade");
    let before = st.guild_books.entered[0];
    for _ in 0..400 { st.spawn_specialists(); if st.chars[c].profession.is_some() { break; } }
    assert_eq!(st.chars[c].profession, Some("smith"), "the journeyman takes up the post");
    assert!(st.guild_books.entered[0] > before, "counted as a master who served an apprenticeship");
    assert!(!st.chapters[ch].journeymen.contains(&c), "a master is no longer a journeyman");
}

/// Of more children of the town at the age of binding than the chapter has places for, a master's child is bound
/// first, though the youngest.
#[test]
fn a_masters_child_is_bound_first() {
    let mut st = world(40);
    let (k, t) = realm_and_seat(&mut st);
    st.chapters.clear();
    st.chapters_year();
    let mut kids: Vec<usize> = vec![];
    for _ in 0..(_core::guilds::PLACES_MOST + 2) { let c = youth(&mut st, k, t, &kids); kids.push(c); }
    let youngest = *kids.last().unwrap();
    // the others at the top of the age of binding, the master's child at its foot
    for &c in &kids {
        let a = ADULT[st.chars[c].people] / 16.0;
        let age = if c == youngest { (12.0 * a).ceil() } else { (15.0 * a).ceil() - 1.0 } as i64;
        st.chars[c].born = st.year - age;
    }
    let master = st.living.iter().copied().find(|&m| !kids.contains(&m) && st.chars[m].alive && st.chars[m].adult(st.year)).expect("a grown person");
    st.chars[master].profession = Some("smith");
    st.chars[youngest].father = master;
    st.chapters_year();
    let roll: Vec<usize> = st.chapters[st.chapter_at(t, "smiths").expect("the chapter")].apprentices.iter().map(|x| x.0).collect();
    assert!(roll.len() < kids.len(), "more children than places: {roll:?} of {kids:?}");
    assert!(roll.contains(&youngest), "the master's child is bound first, though the youngest: {roll:?} of {kids:?}");
}

/// The specialists' year makes no one: in a grown world none of the people made with no parents was made for a trade;
/// whoever it adds is a townsperson of the realm met with their household (`guilds::FOLK_ROUTE`); and a post that
/// finds no one stays empty, counted.
#[test]
fn no_specialist_is_made_from_nothing() {
    let mut st = world(120);
    assert!(!st.from_nothing.iter().any(|x| x.0 == "trade"), "made from nothing for a trade: {:?}", st.from_nothing);
    let came: u32 = st.guild_books.entered.iter().sum();
    assert!(came > 0, "no one took up a trade in 120 years");
    // a realm with no one free to take up a trade: every grown person of it a hero, its specialists gone
    let k = (0..st.realms.len()).find(|&k| st.active(k) && st.alive_towns_of(k).len() >= 6).or_else(|| (0..st.realms.len()).find(|&k| st.active(k) && st.alive_towns_of(k).len() >= 2)).expect("a realm");
    let y = st.year;
    for i in st.living.clone() {
        let c = &mut st.chars[i];
        if c.realm == k { c.profession = None; if c.adult(y) { c.hero = true; } }
    }
    for ch in st.chapters.iter_mut() { ch.journeymen.clear(); }
    let (people, empty) = (st.chars.len(), st.guild_books.empty);
    for _ in 0..50 { st.spawn_specialists(); }
    let met: Vec<usize> = st.folk_met.iter().map(|m| m.3).collect();
    assert!((people..st.chars.len()).all(|i| met.contains(&i)), "the specialists' year made someone who is not one of the townsfolk");
    assert!(st.guild_books.empty > empty, "an empty post is counted");
    assert!(!(0..people).any(|i| st.chars[i].alive && st.chars[i].realm == k && st.chars[i].profession.is_some()), "one of the realm's heroes took up a trade");
    assert!((people..st.chars.len()).any(|i| st.chars[i].profession.is_some_and(|p| FOLK_ROUTE.iter().any(|r| r.0 == p))), "no townsperson took up a trade their work leads to");
}

/// A guild's monopoly lays its fee on the wares of its trade brought into its town: the town's people buy and use
/// less of them, and their price there rises.
#[test]
fn a_monopoly_changes_prices_in_its_town() {
    // the towns that buy arms from other towns in the year to come (the market runs early in the year and draws
    // nothing, so a copy grown a year shows it), the dearest first. Where arms land cheap, a fee of a quarter leaves
    // them cheap enough that no one buys fewer (`trade::thrift`), as in seed 3's Halford and Marholm under rules 40
    // and in all four of its towns that buy arms under rules 46: the test reads worlds until the fee bites in a town,
    // and holds in every town it reads that the fee makes arms cheaper nowhere
    let mut seen = vec![];
    for seed in [3, 1, 2, 4, 5, 6, 7, 8] {
        let st = world_of(seed, 60);
        let mut ahead = copy(&st);
        ahead.run_years(1);
        let mut towns: Vec<(f64, usize)> = ahead.trade.markets.iter().filter(|m| m.bought.0[ARMS] > 0.0 && m.from[ARMS] != NONE && m.from[ARMS] != m.town)
            .map(|m| (m.price.0[ARMS], m.town)).collect();
        towns.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
        for (_, t) in towns {
            let (mut with, mut without) = (copy(&st), copy(&st));
            let by = with.grantor_of(t);
            // the town's own chapter of smiths, where its history founded one (a second would never be read)
            let lay = |s: &mut State, bits: u8, by: usize| match s.chapter_at(t, "smiths") {
                Some(ch) => { s.chapters[ch].privileges = bits; s.chapters[ch].grantor = by; }
                None => s.chapters.push(chapter("smiths", t, bits, by, 0.0)),
            };
            lay(&mut with, MONOPOLY, by);
            lay(&mut without, 0, NONE);
            with.run_years(1);
            without.run_years(1);
            let (a, b) = (with.market_of(t).expect("market"), without.market_of(t).expect("market"));
            assert!(a.price.0[ARMS] >= b.price.0[ARMS], "seed {seed}: arms in {} under the smiths' monopoly {} against {} without", st.towns[t].name, a.price.0[ARMS], b.price.0[ARMS]);
            if a.price.0[ARMS] > b.price.0[ARMS] {
                assert!(a.bought.0[ARMS] < b.bought.0[ARMS], "seed {seed}: the town bought arms {} under the monopoly against {} without", a.bought.0[ARMS], b.bought.0[ARMS]);
                return;
            }
            seen.push(format!("{} of seed {seed} at {:.4}", st.towns[t].name, b.price.0[ARMS]));
        }
    }
    assert!(!seen.is_empty(), "no town of eight worlds buys arms from another");
    panic!("the smiths' monopoly raised the price of arms in none of the towns that buy them: {}", seen.join(", "));
}

/// A chapter with the gold buys a privilege of its lord or crown, who is paid for it; under a new lord it must pay to
/// have it confirmed, and with an empty purse it loses it.
#[test]
fn privileges_are_bought_and_lapse_unconfirmed() {
    let mut st = world(40);
    let (_, t) = realm_and_seat(&mut st);
    st.chapters.clear();
    st.chapters_year();
    let ch = st.chapter_at(t, "smiths").expect("a smiths' chapter");
    st.chapters[ch].purse = 10.0 * GRANT_PRICE;
    let by = st.grantor_of(t);
    let k = st.towns[t].realm;
    let crown = st.realms[k].ruler == by;
    let gold = if crown { st.realms[k].gold } else { st.chars[by].gold };
    for _ in 0..60 { st.year += 1; st.chapters_year(); if st.chapters[st.chapter_at(t, "smiths").unwrap()].privileges & MARKS != 0 { break; } }
    let ch = st.chapter_at(t, "smiths").unwrap();
    assert!(st.chapters[ch].privileges & MARKS != 0, "the searchers' mark is the first privilege bought");
    // a crown is paid into its treasury (on the treasury's scale), a town's lord into their own purse
    if crown { assert!(st.realms[k].gold > gold, "the crown that granted it was paid"); }
    else { assert!(st.chars[by].gold >= gold + GRANT_PRICE, "the lord who granted it was paid"); }
    let (revoked, held) = (st.guild_books.revoked, st.chapters[ch].privileges);
    assert!(held != 0);
    st.chapters[ch].grantor = usize::MAX - 1; // granted by someone who is no longer the town's lord or its crown
    st.chapters[ch].purse = 0.0;
    st.towns[t].charter = (0, NONE);
    st.chapters_year();
    let ch = st.chapter_at(t, "smiths").unwrap();
    assert_eq!(st.chapters[ch].privileges, 0, "unconfirmed, its privileges lapse");
    assert!(st.guild_books.revoked > revoked);
}

/// A town whose chapters hold two privileges refuses its crown's surtax, now and then, and is marked for it.
#[test]
fn guild_towns_refuse_a_surtax() {
    let mut st = world(40);
    let (k, t) = realm_and_seat(&mut st);
    let by = st.grantor_of(t);
    st.chapters.clear();
    st.chapters.push(chapter("smiths", t, MARKS | MONOPOLY, by, 0.0));
    assert!(st.refusals(k).is_empty(), "no surtax, nothing to refuse");
    st.realms[k].surtax = 0.2;
    let mut refused = false;
    for _ in 0..60 { if st.refusals(k).contains(&t) { refused = true; break; } }
    assert!(refused, "the guild town never refused the surtax");
    assert_eq!(st.chapters.iter().find(|c| c.town == t).unwrap().refused, st.year);
}

/// In a war for a throne the guilds back whoever granted their privileges; the winner confirms them, and those who
/// backed the loser lose theirs.
#[test]
fn guilds_back_whoever_granted_their_privileges() {
    let mut st = world(40);
    let (k, t) = realm_and_seat(&mut st);
    let mut grown = st.living.iter().copied().filter(|&c| st.chars[c].alive && st.chars[c].adult(st.year));
    let (a, b) = (grown.next().expect("a claimant"), grown.next().expect("another"));
    st.towns[t].lord = NONE;
    st.chapters.clear();
    st.chapters.push(chapter("smiths", t, MARKS, a, 0.0));
    assert_eq!(st.guild_backing(k, a, b), (BACKING, 0.0));
    assert_eq!(st.guild_backing(k, b, a), (0.0, BACKING));
    st.guilds_after_war(k, b, a);
    assert_eq!(st.chapters[0].privileges, 0, "the guild backed the loser, and loses its privileges");
    st.chapters[0].privileges = MARKS;
    st.guilds_after_war(k, a, b);
    assert_eq!((st.chapters[0].privileges, st.chapters[0].grantor), (MARKS, a), "the guild backed the winner, who confirms its privileges");
    // granted by one who is gone: the guild backs the claimant of the house that granted it
    let g = st.living.iter().copied().find(|&c| c != a && c != b && st.chars[c].house != NONE).expect("someone of a house");
    let h = st.chars[g].house;
    st.chapters[0].grantor = g;
    st.chars[a].house = NONE;
    st.chars[b].house = h;
    assert_eq!(st.guild_backing(k, a, b), (0.0, BACKING), "the guild backs the claimant of the house that granted its privileges");
}

/// People made with no parents after year 0 are counted by why, from where they were made.
#[test]
fn the_parentless_are_counted_by_why() {
    use _core::state::parentless_why;
    assert_eq!(parentless_why("core/src/crafts.rs", None), "trade");
    assert_eq!(parentless_why("core\\src\\dynasty.rs", Some(true)), "spouse");
    assert_eq!(parentless_why("core/src/dynasty.rs", None), "ruler");
    assert_eq!(parentless_why("core/src/folk.rs", Some(false)), "townsperson met");
    let mut st = world(5);
    let before = st.from_nothing.iter().map(|x| x.1).sum::<u32>();
    st.make_character(0, st.year - 20, None, NONE, NONE, NONE);
    assert_eq!(st.from_nothing.iter().find(|x| x.0 == "other").map(|x| x.1), Some(1), "made here, in a test: {:?}", st.from_nothing);
    let kid = st.make_character(0, st.year, None, 0, NONE, NONE);
    assert!(st.chars[kid].father == 0);
    assert_eq!(st.from_nothing.iter().map(|x| x.1).sum::<u32>(), before + 1, "a child of a parent is not counted");
}

/// A chapter with a grievance and the purse to pay its hands strikes now and then; a harsh lord breaks the strike,
/// fines the purse and jails the warden; and the strike costs the town half its making of the trade's good the next
/// year (`guild_market`).
#[test]
fn a_strike_is_broken_by_a_harsh_lord_and_costs_the_making() {
    let mut st = world(40);
    let (_, t) = realm_and_seat(&mut st);
    st.chapters.clear();
    st.chapters_year();
    assert!(st.chapter_at(t, "smiths").is_some(), "a smiths' chapter");
    let by = st.grantor_of(t);
    let cruel = _core::tables::PERSONALITY.iter().position(|p| *p == "cruel").unwrap();
    if !st.chars[by].personality.contains(&cruel) { st.chars[by].personality.push(cruel); }
    let warden = st.living.iter().copied().find(|&c| st.chars[c].alive && st.chars[c].adult(st.year) && c != by).expect("someone to be warden");
    let mut struck = false;
    for _ in 0..400 {
        st.year += 1;
        let ch = st.chapter_at(t, "smiths").expect("the chapter stands");
        // its privileges were lately taken: a grievance, and gold enough to pay its hands
        (st.chapters[ch].lost, st.chapters[ch].purse, st.chapters[ch].struck) = (st.year, 1000.0, 0);
        st.chars[warden].profession = Some("smith");
        st.chars[warden].home = t;
        st.chars[warden].skills[16] = 100.0; // the most skilled smith of the town, so its warden
        st.chars[warden].jailed_until = 0;
        st.chapters_year();
        let ch = st.chapter_at(t, "smiths").expect("the chapter stands");
        if st.chapters[ch].struck == st.year { struck = true; break; }
    }
    assert!(struck, "a chapter with a grievance never struck");
    let ch = st.chapter_at(t, "smiths").unwrap();
    assert!(st.chapters[ch].purse < 1000.0 * 0.5 + 1.0, "the strike pay and the fine came out of the purse: {}", st.chapters[ch].purse);
    assert_eq!(st.chapters[ch].warden, warden);
    assert!(st.chars[warden].jailed_until > st.year, "the warden of a strike broken is jailed");
    st.year += 1;
    let (rows, _) = st.guild_market();
    assert!(rows.iter().any(|r| r.0 == t && r.1 == ARMS && r.4 == _core::guilds::STRUCK), "the year after the strike, the town's smiths make less: {rows:?}");
}

/// A grown member of realm `k` outside every court, with no trade, no house and no ambition, made to live in town `t`.
fn grown(st: &mut State, k: usize, t: usize, but: &[usize]) -> usize {
    let mut court: Vec<usize> = (0..st.realms.len()).filter(|&r| st.active(r)).flat_map(|r| st.court(r)).collect();
    court.sort_unstable();
    let y = st.year;
    let c = st.living.iter().copied().find(|&c| {
        let ch = &st.chars[c];
        ch.alive && ch.adult(y) && !ch.hero && !ch.undead && ch.profession.is_none() && ch.ruled.is_none() && court.binary_search(&c).is_err() && !but.contains(&c)
    }).expect("a grown commoner");
    let ch = &mut st.chars[c];
    (ch.realm, ch.home, ch.house, ch.ambition) = (k, t, NONE, "");
    c
}

/// Only a living journeyman still without a trade is made a master (`take_up`): the roll is cleaned in the chapters' year,
/// after the specialists' year, so one who died since, took up another trade earlier in the same pass, became a hero or
/// came to rule is still on it when the next post is filled. Until the review of rules 40 the first adult on the roll
/// was taken whatever had become of them: a dead journeyman was made a master, and a new master's trade was overwritten.
#[test]
fn only_a_living_journeyman_without_a_trade_is_made_a_master() {
    let mut st = world(40);
    let (k, t) = realm_and_seat(&mut st);
    let y = st.year;
    let dead = grown(&mut st, k, t, &[]);
    let traded = grown(&mut st, k, t, &[dead]);
    let hero = grown(&mut st, k, t, &[dead, traded]);
    let free = grown(&mut st, k, t, &[dead, traded, hero]);
    st.kill(dead, "died of a fever".into());
    st.chars[traded].profession = Some("smith");
    st.chars[hero].hero = true;
    st.chapters.clear();
    let mut ch = chapter("merchants", t, 0, NONE, 0.0);
    ch.journeymen = vec![dead, traded, hero, free];
    st.chapters.push(ch);
    assert_eq!(st.take_up(k, &[], "merchant", y), Some((free, 0, 0)), "the dead, the master of another trade or the hero was made a merchant");
    st.chars[free].alive = false;
    assert_eq!(st.take_up(k, &[], "merchant", y), None, "a roll of no one fit filled the post");
}

/// The ambition route passes over whoever is bound to a chapter and finds the next whose ambition points at the trade
/// (`take_up`): until the review of rules 40 it found the first such member and then dropped them if bound, and the
/// post fell through to the townsfolk though a free member wanted it.
#[test]
fn the_ambition_route_passes_over_the_bound_to_the_free() {
    let mut st = world(40);
    let (k, t) = realm_and_seat(&mut st);
    let y = st.year;
    let mut both = vec![grown(&mut st, k, t, &[])];
    both.push(grown(&mut st, k, t, &both));
    both.sort_unstable();
    let (bound, free) = (both[0], both[1]);
    for &c in &both { st.chars[c].ambition = "wealth"; st.chars[c].father = NONE; }
    st.chapters.clear();
    let mut ch = chapter("smiths", t, 0, NONE, 0.0);
    ch.journeymen = vec![bound];
    st.chapters.push(ch);
    assert_eq!(st.take_up(k, &[bound, free], "merchant", y), Some((free, 2, NONE)), "the free member who wanted the trade was passed over");
}

/// An apprentice who takes up a trade before their term is out (a master's child come of age, taken by the kin route of
/// `take_up`) leaves the chapter's roll: until the review of rules 40 they stayed on it, were taught, and were later
/// "made a journeyman" while a master.
#[test]
fn an_apprentice_who_takes_up_a_trade_leaves_the_roll() {
    let mut st = world(40);
    let (k, t) = realm_and_seat(&mut st);
    let y = st.year;
    let a = grown(&mut st, k, t, &[]);
    let b = grown(&mut st, k, t, &[a]);
    st.chars[a].profession = Some("smith");
    st.chapters.clear();
    let mut ch = chapter("smiths", t, 0, NONE, 0.0);
    ch.apprentices = vec![(a, y + 5), (b, y + 5)];
    st.chapters.push(ch);
    st.chapters_year();
    let ch = st.chapter_at(t, "smiths").expect("the chapter stands");
    let roll: Vec<usize> = st.chapters[ch].apprentices.iter().map(|x| x.0).collect();
    assert!(!roll.contains(&a), "a master is still an apprentice: {roll:?}");
    assert!(roll.contains(&b), "an apprentice without a trade left the roll: {roll:?}");
}
