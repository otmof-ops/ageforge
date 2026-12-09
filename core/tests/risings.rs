//! A rising is of its town and its day (rules 8): its host goes home when the town's rising is over or the town has
//! fallen, and no one is hanged for it. Before rules 8 a rising with no seat to march on stood in the field for ever.
//!
//! A rising is led by one of its town's own, who comes with kin, and the kin remember how it ended; a rising that wins
//! is not then crushed, a crushed town keeps its day, a town an enemy holds rises against the enemy, and the commons
//! petition before they rise, heard by their crown's temper (rules 35, #75 part 7).

use _core::engine::seed_state;
use _core::state::State;
use _core::people::{Army, NONE};
use _core::populace::{EASED_YEARS, GRIEVANCES};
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
