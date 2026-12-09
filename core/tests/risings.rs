//! A rising is of its town and its day (rules 8): its host goes home when the town's rising is over or the town has
//! fallen, and no one is hanged for it. Before rules 8 a rising with no seat to march on stood in the field for ever.
//!
//! A rising is led by one of its town's own, who comes with kin, and the kin remember how it ended; a rising that wins
//! is not then crushed, a crushed town keeps its day, a town an enemy holds rises against the enemy, and the commons
//! petition before they rise, heard by their crown's temper (rules 35, #75 part 7).
//!
//! A level of crown law raised is a new levy to the realm's people for a generation and then custom, and they rise over
//! the taxes only on a levy new to them (rules 46).

use _core::civics::{felt_tax, new_levies, tax_rate, LEVIES, LEVY_YEARS};
use _core::engine::seed_state;
use _core::state::State;
use _core::people::{Army, NONE};
use _core::populace::{EASED, EASED_YEARS, GRIEVANCES};
use _core::tables::PERSONALITY;

fn world() -> State {
    let (s, i) = seed_state(3);
    let mut st = State::new_world(120, 68, s, i);
    st.run_years(40);
    st
}

/// A town of a standing realm with a ruler, and a living grown man or woman of that realm who is not its ruler, to
/// lead the rising.
fn town_and_leader(st: &State) -> (usize, usize, usize) {
    for t in 0..st.towns.len() {
        let s = &st.towns[t];
        if !s.alive || s.realm == NONE { continue; }
        let k = s.realm;
        if st.realms[k].extinct || st.realms[k].ruler == NONE { continue; }
        let r = st.realms[k].ruler;
        if let Some(c) = st.chars.iter().find(|c| c.alive && c.realm == k && c.id != r) { return (k, t, c.id); }
    }
    panic!("no town of a standing realm with someone to lead a rising in it");
}

/// Raises a rising in town `t` of realm `k` led by `leader`, as `populace::rise` does, and gives back its host's id.
fn raise(st: &mut State, k: usize, t: usize, leader: usize) -> usize {
    st.towns[t].rising = Some(st.year);
    st.raise_rebels(k, t, leader, "bread");
    st.armies.iter().rev().find(|a| a.rebel && a.home == t).expect("the rising takes the field").id
}

/// Whether the crown put this person to death: a crushed rising's leader is hanged by its ruler (`war.rs`
/// `armies_year`), and a plotter or a captive is executed. A leader may still fall in a fight his host was in before
/// it went home, which is no hanging, so the tests ask how a leader died and not whether he lives.
fn put_to_death(st: &State, c: usize) -> bool {
    st.chars[c].cause.as_deref().is_some_and(|why| why.starts_with("was hanged") || why.starts_with("was executed"))
}

fn disbanded(st: &State, from: usize) -> bool { st.log[from..].iter().any(|(_, _, text)| text.contains("disbands")) }

#[test]
fn a_rising_goes_home_when_its_day_is_over_and_no_one_is_hanged() {
    let mut st = world();
    let (k, t, leader) = town_and_leader(&st);
    let id = raise(&mut st, k, t, leader);
    st.towns[t].rising = None; // thirty years on, `moods_year` ends it
    let from = st.log.len();
    st.armies_year();
    assert!(!st.armies.iter().any(|a| a.id == id), "the host of a rising that is over stays in the field");
    assert!(!put_to_death(&st, leader), "the leader of a rising that went home {}", st.chars[leader].cause.as_deref().unwrap_or(""));
    assert!(disbanded(&st, from), "the chronicle does not say the rising disbanded");
}

#[test]
fn a_rising_whose_town_has_fallen_scatters() {
    let mut st = world();
    let (k, t, leader) = town_and_leader(&st);
    let id = raise(&mut st, k, t, leader);
    st.towns[t].alive = false;
    let from = st.log.len();
    st.armies_year();
    assert!(!st.armies.iter().any(|a| a.id == id), "the host of a fallen town stays in the field");
    assert!(!put_to_death(&st, leader), "the leader of a scattered rising {}", st.chars[leader].cause.as_deref().unwrap_or(""));
    assert!(st.log[from..].iter().any(|(_, _, text)| text.contains("its town is gone")), "the chronicle does not say why it scattered");
}

#[test]
fn a_rising_whose_day_is_not_over_does_not_disband() {
    let mut st = world();
    let (k, t, leader) = town_and_leader(&st);
    raise(&mut st, k, t, leader);
    let from = st.log.len();
    st.armies_year();
    // it may win, lose or still be marching; it does not simply go home while its town still rises
    assert!(!disbanded(&st, from), "a rising went home while its town still rose");
}

/// A town of a standing realm with a living ruler, of that realm's own people, of more than 200 people and not its
/// seat, whose acolyte is not yet met and has a household among its townsfolk: a town in which someone would lead a
/// rising. (realm, town)
fn rising_town(st: &State) -> (usize, usize) {
    for t in 0..st.towns.len() {
        let s = &st.towns[t];
        if !s.alive || s.capital || s.pop <= 200.0 || s.realm >= st.realms.len() { continue; }
        let k = s.realm;
        let r = st.realms[k].ruler;
        if st.realms[k].extinct || r == NONE || !st.chars[r].alive || s.culture != st.realms[k].people { continue; }
        let folk = st.folk_of(t);
        if folk.iter().any(|f| f.trade == "acolyte" && f.met.is_none() && st.household(f, &folk) != (None, None, None)) { return (k, t); }
    }
    panic!("no town with townsfolk to lead a rising");
}

/// A person's kin: parents, spouse and children.
fn kin_of(st: &State, c: usize) -> Vec<usize> {
    let ch = &st.chars[c];
    [ch.father, ch.mother, ch.spouse].into_iter().filter(|&x| x != NONE).chain(ch.children.iter().copied()).collect()
}

/// Strips a person of the traits that make them fight or flee when the crown sends for them: they submit (`fates`).
fn meek(st: &mut State, c: usize) {
    let bold: Vec<usize> = ["brave", "wrathful", "craven", "paranoid", "ambitious"].iter().map(|n| PERSONALITY.iter().position(|p| p == n).unwrap()).collect();
    st.chars[c].personality.retain(|p| !bold.contains(p));
}

#[test]
fn a_rising_is_led_by_one_of_its_own_who_comes_with_kin() {
    let mut st = world();
    let (k, t) = rising_town(&st);
    let (born, met) = (st.chars.len(), st.folk_met.len());
    st.rise(k, t);
    let &(y, town, leader, grievance, ended, how) = st.rising_leaders.last().expect("the rising is recorded");
    assert_eq!((y, town, ended, how), (st.year, t, 0, ""), "the record of the rising");
    assert!(leader != NONE, "no one led the rising of a town with townsfolk to lead it");
    assert!(GRIEVANCES.iter().any(|g| g.0 == grievance), "a leader moved by {grievance:?}");
    let c = &st.chars[leader];
    assert!(c.alive && c.home == t && c.realm == k, "{} of town {} and realm {} leads the rising of town {t} of realm {k}", c.name, c.home, c.realm);
    let kin = kin_of(&st, leader);
    assert!(!kin.is_empty(), "{} leads the rising alone, with no kin", c.name);
    // the kin are of the town and are kin both ways
    for &x in &kin {
        let o = &st.chars[x];
        assert_eq!(o.home, t, "{}, kin of the leader, lives elsewhere", o.name);
        assert!(o.spouse == leader || o.father == leader || o.mother == leader || o.children.contains(&leader), "{} is kin of the leader one way only", o.name);
    }
    // nobody was made for it: everyone it named was one of the town's townsfolk, met
    for id in born..st.chars.len() {
        assert!(st.folk_met[met..].iter().any(|m| m.3 == id && m.0 == t), "{} was made for the rising, not met in the town", st.chars[id].name);
    }
    let told = st.log.iter().rev().find(|e| e.2.starts_with("**A rising.**")).expect("the rising is told");
    assert!(told.2.contains(&st.chars[leader].name), "the chronicle does not name the leader: {}", told.2);
}

#[test]
fn the_kin_of_a_leader_hanged_remember_who_hanged_them_and_the_town_keeps_its_day() {
    let mut st = world();
    let (k, t) = rising_town(&st);
    st.rise(k, t);
    let leader = st.rising_leaders.last().unwrap().2;
    meek(&mut st, leader);
    let kin: Vec<usize> = kin_of(&st, leader).into_iter().filter(|&x| st.chars[x].alive).collect();
    let r = st.realms[k].ruler;
    let host = st.armies.iter().position(|a| a.rebel && a.home == t).expect("the rising takes the field");
    st.armies[host].men = 0.0;
    st.armies_year();
    assert!(put_to_death(&st, leader), "the leader of a rising crushed, who submitted, {}", st.chars[leader].cause.as_deref().unwrap_or("lives"));
    for x in kin {
        assert!(st.chars[x].memories.iter().any(|m| m.0 == r && m.1 == "hanged my kin" && m.2 < 0.0), "{} does not remember who hanged their kin", st.chars[x].name);
    }
    assert_eq!(st.rising_leaders.last().unwrap().5, "crushed", "the record does not say the rising was crushed");
    assert!(st.towns[t].rising.is_some(), "a crushed town may rise again at once");
}

#[test]
fn a_rising_that_wins_is_not_then_crushed() {
    let mut st = world();
    let (k, t) = rising_town(&st);
    st.rise(k, t);
    let leader = st.rising_leaders.last().unwrap().2;
    meek(&mut st, leader);
    let r = st.realms[k].ruler;
    let tyranny = st.chars[r].tyranny;
    // the seat it marches on, and its host at its walls with the siege all but done
    let land = st.towns[t].landmass;
    let seat = (0..st.towns.len()).filter(|&x| x != t && st.towns[x].alive && st.towns[x].realm == k && st.towns[x].landmass == land && (st.towns[x].capital || st.towns[x].lord != NONE))
        .min_by(|&a, &b| { let d = |x: usize| { let p = st.towns[x].pos; (p.0 as f64 - st.towns[t].pos.0 as f64).hypot(p.1 as f64 - st.towns[t].pos.1 as f64) }; d(a).total_cmp(&d(b)) })
        .expect("a seat to march on");
    let host = st.armies.iter().position(|a| a.rebel && a.home == t).unwrap();
    let a = &mut st.armies[host];
    a.pos = st.towns[seat].pos;
    a.siege = 99.99;
    a.men = 500.0;
    st.armies_year();
    assert_eq!(st.rising_leaders.last().unwrap().5, "won", "the rising did not win");
    assert!(!put_to_death(&st, leader), "the leader of a rising that won {}", st.chars[leader].cause.as_deref().unwrap_or(""));
    assert_eq!(st.chars[r].tyranny, tyranny, "the crown that yielded to a rising was made a tyrant for putting it down");
}

#[test]
fn a_town_an_enemy_holds_rises_against_the_enemy() {
    let mut st = world();
    let (k, t) = rising_town(&st);
    let o = (0..st.realms.len()).find(|&o| o != k && st.active(o) && st.chars[st.realms[o].ruler].alive).expect("another realm");
    st.towns[t].occupied_by = o;
    // no host of the occupiers near: they are driven out
    st.armies.retain(|a| a.realm != o);
    st.rise_against(k, o, t);
    assert_eq!(st.risings.last(), Some(&(st.year, t, o, "the occupiers")), "the rising is not against the occupiers");
    assert_eq!(st.towns[t].occupied_by, NONE, "the occupiers were not driven out");
    assert_eq!(st.rising_leaders.last().unwrap().5, "won");
    assert!(!st.armies.iter().any(|a| a.rebel && a.home == t), "a rising against the occupiers marched on its own crown");
    // with a host of the occupiers at hand, they are put down, and a leader who submits is hanged by the occupiers' crown
    let mut st = world();
    let (k, t) = rising_town(&st);
    st.towns[t].occupied_by = o;
    let pos = st.towns[t].pos;
    st.armies.push(Army { id: 9999, realm: o, pos, men: 100.0, quality: 1.0, commander: NONE, morale: 1.0, siege: 0.0, rebel: false, rebel_of: NONE,
                          home: NONE, name: "the host of the occupiers".into(), why: "", done: false,
                          levies: 0.0, hired: 0.0, paid0: 0.0, nobles: vec![], train: 0.0, supply: 0.0, owed: 0.0 });
    let folk_before = st.folk_met.len();
    st.rise_against(k, o, t);
    let leader = st.rising_leaders.last().unwrap().2;
    assert!(leader != NONE && st.folk_met.len() > folk_before, "the rising against the occupiers was not led by one of the town's own");
    assert_eq!(st.towns[t].occupied_by, o, "a host at hand did not hold the town");
    assert_eq!(st.rising_leaders.last().unwrap().5, "crushed");
}

#[test]
fn a_crown_hears_petitions_by_its_temper_and_a_tyrant_hears_none() {
    let mut st = world();
    let (k, t) = rising_town(&st);
    st.towns[t].lord = NONE;
    let r = st.realms[k].ruler;
    let ix = |n: &str| PERSONALITY.iter().position(|p| *p == n).unwrap();
    let tempers: Vec<usize> = ["compassionate", "just", "generous", "kind", "cruel", "greedy", "callous", "arbitrary"].iter().map(|n| ix(n)).collect();
    st.chars[r].personality.retain(|p| !tempers.contains(p));
    st.chars[r].tyranny = 0.0;
    let (plain, ask) = st.petition_chance(k, t);
    assert_eq!(ask, "relief", "a town of the crown's own people asks for relief");
    assert!(plain > 0.0 && plain < 0.9, "a ruler of no temper hears one petition in {plain}");
    st.chars[r].personality.extend([ix("compassionate"), ix("just")]);
    let (kind, _) = st.petition_chance(k, t);
    assert!(kind > plain, "a compassionate and just ruler hears no more petitions ({kind} against {plain})");
    st.chars[r].personality.retain(|p| !tempers.contains(p));
    st.chars[r].personality.extend([ix("cruel"), ix("greedy")]);
    let (hard, _) = st.petition_chance(k, t);
    assert!(hard < plain, "a cruel and greedy ruler hears as many petitions ({hard} against {plain})");
    st.chars[r].tyranny = 60.0;
    assert_eq!(st.petition_chance(k, t).0, 0.0, "a tyrant hears petitions");
}

#[test]
fn a_town_of_another_people_asks_for_its_customs_and_an_intolerant_crown_refuses() {
    let mut st = world();
    let (k, t) = rising_town(&st);
    let r = st.realms[k].ruler;
    st.chars[r].tyranny = 0.0;
    st.towns[t].culture = (st.realms[k].people + 1) % 4;
    st.realms[k].tolerant = false;
    assert_eq!(st.petition_chance(k, t), (0.0, "customs"), "a crown that tolerates no other faith confirms another people's customs");
    st.realms[k].tolerant = true;
    let (g, ask) = st.petition_chance(k, t);
    assert!(ask == "customs" && g > 0.0, "a tolerant crown never confirms another people's customs ({g}, {ask})");
    // confirmed, the town asks for relief like any other, and its strangers' rule grieves it the less
    let mut a = State::from_snapshot(&st.to_snapshot("")).unwrap().0;
    let mut b = State::from_snapshot(&st.to_snapshot("")).unwrap().0;
    a.towns[t].customs = k;
    assert_eq!(a.petition_chance(k, t).1, "relief");
    a.moods_year();
    b.moods_year();
    // (at the least, rule by strangers grieves it by half as much: three tenths of the way there in a year)
    assert!(a.towns[t].mood_p.unwrap() > b.towns[t].mood_p.unwrap() + 0.3 * 6.0 - 1e-9, "confirmed customs did not lift the mood ({:?} against {:?})", a.towns[t].mood_p, b.towns[t].mood_p);
}

#[test]
fn an_eased_town_is_relieved_and_a_new_crown_is_not_bound_by_the_old_ones_word() {
    let st = world();
    let (k, t) = rising_town(&st);
    let mut a = State::from_snapshot(&st.to_snapshot("")).unwrap().0;
    let mut b = State::from_snapshot(&st.to_snapshot("")).unwrap().0;
    a.towns[t].eased = a.year + EASED_YEARS;
    a.moods_year();
    b.moods_year();
    assert!(a.towns[t].mood_p.unwrap() > b.towns[t].mood_p.unwrap() + 4.0, "eased taxes did not relieve the town ({:?} against {:?})", a.towns[t].mood_p, b.towns[t].mood_p);
    let o = (0..a.realms.len()).find(|&o| o != k && a.active(o)).expect("another realm");
    a.towns[t].customs = k;
    a.set_town_realm(t, o);
    assert_eq!((a.towns[t].eased, a.towns[t].customs), (0, NONE), "a new crown is bound by the old one's word");
}

/// A levy new to the people grieves them, and one settled for a generation is custom (rules 46): the year's moods are set
/// twice from one state, a realm's crown law at its third level in both, once with both its levels new and once with both
/// settled. The realm takes the same tax either way, and every town of it is happier with them settled by the two levels'
/// weight in its mood, three tenths of the way in a year (`populace::moods_year`). A level is new until `LEVY_YEARS` after
/// it was raised and not a year longer. Until rules 46 every level grieved for ever.
#[test]
fn a_new_levy_grieves_the_people_and_a_settled_one_is_custom() {
    let st = world();
    let k = (0..st.realms.len()).find(|&k| st.active(k) && st.alive_towns_of(k).len() >= 2).expect("a standing realm of two towns");
    let at = st.to_snapshot("");
    let levied = |new: bool| -> State {
        let (mut s, _) = State::from_snapshot(&at).unwrap_or_else(|e| panic!("{e}"));
        let y = s.year;
        let realm = &mut s.realms[k];
        (realm.crown_law, realm.surtax, realm.tax_relief) = (3, 0.0, 0);
        for &kind in &LEVIES[..2] { realm.set_cooldown(kind, if new { y + 1 } else { y }); }
        s
    };
    let (mut new, mut old) = (levied(true), levied(false));
    let y = new.year;
    assert_eq!((new_levies(&new.realms[k], y), new_levies(&old.realms[k], y)), (2, 0));
    let gov = new.realms[k].gov;
    assert_eq!((felt_tax(&new.realms[k], y), felt_tax(&old.realms[k], y)), (tax_rate(gov, 3), tax_rate(gov, 1)));
    new.moods_year();
    old.moods_year();
    let weight = 0.3 * 60.0 * (tax_rate(gov, 3) - tax_rate(gov, 1));
    for t in st.alive_towns_of(k) {
        // (a town whose petition was heard pays its eased taxes, and feels the levies eased with them)
        let weight = weight * if st.towns[t].eased > y { EASED } else { 1.0 };
        let (a, b) = (new.towns[t].mood_p.unwrap(), old.towns[t].mood_p.unwrap());
        assert!((b - a - weight).abs() <= 1e-9, "{}: mood {a} under new levies and {b} under settled ones, {weight} apart by the rule", st.towns[t].name);
    }
    // a level is new for `LEVY_YEARS` from the year it was raised
    let mut realm = levied(false).realms.swap_remove(k);
    realm.crown_law = 2;
    realm.set_cooldown(LEVIES[0], y + LEVY_YEARS);
    assert_eq!((new_levies(&realm, y + LEVY_YEARS - 1), new_levies(&realm, y + LEVY_YEARS)), (1, 0));
}

/// Over three centuries of a world, every level of crown law a crown raises is a new levy until `LEVY_YEARS` on (its
/// kind among the realm's waits, `civics::LEVIES`), and every town that rises over the taxes rises under a levy new to it
/// or a crisis surtax (rules 46). Until then they rose over the taxes wherever the tax passed 0.3, however long it had
/// stood, and a world's risings grew with its crowns' age.
#[test]
fn a_crown_law_raised_is_a_new_levy_and_the_taxes_are_risen_over_only_when_new() {
    // (a world of 120 x 68 raises no crown's law in three centuries: its realms stay tribes. At 240 x 135 some worlds do
    // and some do not, so the test looks over worlds until a crown has raised its law, and rests on no one of them)
    let (mut raised, mut taxes, mut worlds) = (0, 0, 0);
    for seed in 1..=8 {
        let (s, i) = seed_state(seed);
        let mut st = State::new_world(240, 135, s, i);
        for _ in 0..300 {
            let before: Vec<u32> = st.realms.iter().map(|k| k.crown_law).collect();
            st.run_years(1);
            let y = st.year;
            for (k, &law) in before.iter().enumerate() {
                if st.realms[k].crown_law != law + 1 { continue; }
                assert_eq!(st.realms[k].cooldown(LEVIES[law as usize - 1]), y + LEVY_YEARS, "seed {seed}, year {y}: {} raised its crown law to {} and laid no new levy", st.realms[k].name, law + 1);
                raised += 1;
            }
            for &(_, t, k, _) in st.risings.iter().filter(|r| r.0 == y && r.3 == "the taxes") {
                assert!(new_levies(&st.realms[k], y) > 0 || st.realms[k].surtax > 0.0, "seed {seed}, year {y}: {} rose over the taxes of {}, which laid no new levy", st.towns[t].name, st.realms[k].name);
                taxes += 1;
            }
        }
        worlds += 1;
        eprintln!("seed {seed}: {raised} levels of crown law raised so far, {taxes} risings over the taxes");
        if raised > 0 { break; }
    }
    assert!(raised > 0, "no crown raised its law in three centuries of {worlds} worlds: the test proved nothing");
}

/// A town that rises under a levy new to it, or under a crisis surtax, rises over the taxes, and under levels long
/// settled over something else, however much the crown takes (rules 46). One fed and healthy town is raised by hand
/// from one state, its realm a republic at the fifth level of its crown's law each time: it takes four tenths, past the
/// three tenths over which a town rose until rules 46, whenever the levels had been raised.
#[test]
fn a_town_rises_over_the_taxes_under_a_new_levy_and_not_under_a_settled_one() {
    let st = world();
    let (k, t) = (0..st.towns.len()).filter(|&t| st.towns[t].alive && st.towns[t].realm != NONE && st.towns[t].famine <= 0.05 && st.towns[t].sick_now <= 0.05)
        .map(|t| (st.towns[t].realm, t)).find(|&(k, _)| st.active(k) && st.realms[k].ruler != NONE).expect("a fed and healthy town of a standing realm");
    let at = st.to_snapshot("");
    let cause = |new: bool, surtax: f64| -> &'static str {
        let (mut s, _) = State::from_snapshot(&at).unwrap_or_else(|e| panic!("{e}"));
        let y = s.year;
        let realm = &mut s.realms[k];
        (realm.gov, realm.crown_law, realm.surtax, realm.tax_relief) = ("republic", 5, surtax, 0);
        assert!(tax_rate(realm.gov, realm.crown_law) > 0.3);
        for &kind in &LEVIES { realm.set_cooldown(kind, if new { y + 1 } else { y }); }
        s.rise(k, t);
        let r = *s.risings.last().expect("a rising");
        assert_eq!((r.0, r.1, r.2), (y, t, k), "the rising raised by hand is not the last on the roll");
        r.3
    };
    assert_eq!(cause(true, 0.0), "the taxes", "under a levy new to the town");
    assert_eq!(cause(false, 0.1), "the taxes", "under a crisis surtax");
    assert_ne!(cause(false, 0.0), "the taxes", "under levels long settled and no surtax");
}
