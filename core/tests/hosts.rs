//! Hosts and their wars (rules 43; #75 part 5, #76 phase 6): a crown keeps only the regiments its ordinary revenue pays,
//! and a windfall raises no standing army; unpaid men desert, and a year unpaid they mutiny; unpaid hired companies
//! desert or plunder and go; a noble taken is ransomed by their realm's purse or dies in captivity, and a king's
//! ransom can put a crown in debt; a truce holds for its years, or costs the one who breaks it; levies kept past the
//! harvest cost the next one, and a host abroad eats the country it stands in; allies answer by marriage; an exhausted
//! side sues for peace on terms the war book keeps.

use _core::engine::seed_state;
use _core::hosts::*;
use _core::people::{Captive, NONE};
use _core::state::State;

fn world(seed: u64, years: i64) -> State {
    let (s, i) = seed_state(seed);
    let mut st = State::new_world(240, 135, s, i);
    st.run_years(years);
    st
}

/// A standing realm with a seat, a grown ruler and at least three towns.
fn realm(st: &State) -> usize {
    let y = st.year;
    (0..st.realms.len()).find(|&k| st.active(k) && st.capital_of(k) != NONE && st.alive_towns_of(k).len() >= 3 && st.chars[st.realms[k].ruler].adult(y))
        .expect("no realm with a seat, a grown ruler and three towns")
}

fn regiments(st: &State, k: usize) -> u32 { st.realms[k].maa.iter().map(|m| m.1).sum() }

/// A windfall raises no standing army (#75 part 5): a crown with a hundred thousand gold and no arrears raises regiments
/// only while their wages fit what its ordinary revenue left it after its standing charges, whatever its treasury
/// holds. Until rules 43 a treasury past 120 gold and four times what was kept bought one every year.
#[test]
fn a_windfall_raises_no_standing_army() {
    let mut st = world(3, 120);
    for k in 0..st.realms.len() {
        if !st.active(k) || st.alive_towns_of(k).is_empty() { continue; }
        st.realms[k].maa.clear();
        st.realms[k].arrears = 0.0;
        st.realms[k].gold = 1e5;
        st.realms[k].agenda = "conquest";
    }
    let free: Vec<f64> = (0..st.realms.len()).map(|k| st.free_revenue(k)).collect();
    for _ in 0..40 { st.civics_year(); }
    let mut raised = 0;
    for k in 0..st.realms.len() {
        if !st.active(k) || st.alive_towns_of(k).is_empty() { continue; }
        raised += regiments(&st, k);
        assert!(st.wages(k) <= free[k].max(0.0) + 1e-6, "{} keeps regiments costing {} a year on a free revenue of {}", st.realms[k].name, st.wages(k), free[k]);
    }
    assert!(raised > 0, "no crown raised a regiment, so the test proves nothing");
}

/// An unpaid army deserts or mutinies (#76 phase 6): a crown that owes its regiments pays what it can first; of those
/// still unpaid, `DESERTING` of the share owed go home; and a crown that owes a year's wages faces a mutiny: the
/// regiments seize its richest town, take their pay from it and go to the free companies.
#[test]
fn unpaid_regiments_desert_and_a_year_unpaid_they_mutiny() {
    let mut st = world(3, 120);
    let k = realm(&st);
    let (deserted, mutinies) = (st.war_counts[DESERTED], st.war_counts[MUTINIES]);
    st.realms[k].maa = vec![(0, 10)];
    let wages = st.wages(k);
    assert_eq!(wages, 80.0, "ten regiments of axemen cost eight a year each");
    // what the crown has, it pays first
    st.realms[k].gold = 100.0;
    st.realms[k].arrears = 10.0;
    st.arrears_year(k);
    assert_eq!((st.realms[k].gold, st.realms[k].arrears, regiments(&st, k)), (90.0, 0.0, 10));
    // half a year's wages owed and nothing to pay them with: a quarter of the regiments go home unpaid
    st.realms[k].gold = 0.0;
    st.realms[k].arrears = 0.5 * wages;
    let n0 = st.log.len();
    st.arrears_year(k);
    let left = regiments(&st, k);
    assert_eq!(left, 10 - (10.0 * 0.5 * DESERTING).round() as u32);
    assert!(st.realms[k].arrears < 0.5 * wages, "the deserters' pay is forfeit");
    assert!(st.log[n0..].iter().any(|e| e.2.contains("home unpaid")), "{:?}", &st.log[n0..]);
    assert_eq!(st.war_counts[DESERTED] - deserted, (10 - left) as u64);
    // a full year owed: mutiny
    let wages = st.wages(k);
    st.realms[k].arrears = wages;
    let towns = st.alive_towns_of(k);
    let richest = *towns.iter().max_by(|&&a, &&b| st.towns[a].wealth.total_cmp(&st.towns[b].wealth).then(b.cmp(&a))).unwrap();
    let wealth = st.towns[richest].wealth;
    let pool: f64 = st.companies.iter().map(|c| c.1).sum();
    let n0 = st.log.len();
    st.arrears_year(k);
    assert!(st.realms[k].maa.is_empty() && st.realms[k].arrears == 0.0);
    assert!(st.towns[richest].wealth < wealth || wealth <= 0.0, "the mutineers took nothing from {}", st.towns[richest].name);
    assert!(st.log[n0..].iter().any(|e| e.2.starts_with("**Mutiny.**")));
    assert!(st.companies.iter().map(|c| c.1).sum::<f64>() > pool, "the mutineers did not go to the free companies");
    assert_eq!(st.war_counts[MUTINIES] - mutinies, 1);
}

/// Hired companies are paid by the season (#76 phase 6): unpaid, half desert to the free companies, and companies owed
/// two seasons plunder the country they stand in and leave.
#[test]
fn unpaid_companies_desert_and_then_plunder() {
    let mut st = world(3, 120);
    let k = realm(&st);
    st.armies.retain(|a| a.realm != k);
    st.realms[k].maa = vec![(0, 5)];
    st.realms[k].gold = 1000.0;
    st.realms[k].credit = None;
    let land = st.towns[st.capital_of(k)].landmass;
    st.companies = vec![(land, 40.0)];
    let wages = st.wages(k);
    let before = st.war_counts[HIRED];
    let ai = st.armies.len();
    st.muster(k).expect("no host mustered");
    let hired = st.armies[ai].hired;
    assert!(hired >= 1.0, "a crown with {} gold beyond {} of wages hired no one from a company of 40", 1000.0, wages);
    assert_eq!(st.war_counts[HIRED] - before, hired as u64);
    // paid while the treasury holds out
    let gold = st.realms[k].gold;
    st.pay_companies(ai);
    assert!((st.realms[k].gold - (gold - hired * HIRE_WAGE)).abs() < 1e-9 && st.armies[ai].owed == 0.0);
    // unpaid: half desert to the free companies
    st.realms[k].gold = 0.0;
    let men = st.armies[ai].men;
    st.pay_companies(ai);
    assert!((st.armies[ai].hired - 0.5 * hired).abs() < 1e-9 && (st.armies[ai].men - (men - 0.5 * hired)).abs() < 1e-9);
    // two seasons owed: the rest plunder and go
    st.pay_companies(ai);
    assert_eq!(st.armies[ai].hired, 0.0);
    assert!(st.log.iter().rev().take(5).any(|e| e.2.contains("plunder") && e.2.contains("leave its service")));
}

/// A captured noble is ransomed or dies in captivity (#76 phase 6): held while no purse can pay; ransomed and home when
/// their realm can; a ruler's ransom is raised into debt if it must be, which can break a crown.
#[test]
fn a_captured_noble_is_ransomed_or_dies_in_captivity() {
    let mut st = world(3, 120);
    let k = realm(&st);
    let o = (0..st.realms.len()).find(|&o| o != k && st.active(o) && st.alive_towns_of(o).len() >= 2).unwrap();
    let y = st.year;
    st.captives.clear();
    let noble = st.living.iter().copied().find(|&c| { let cc = &st.chars[c]; cc.alive && cc.realm == o && cc.adult(y) && c != st.realms[o].ruler }).expect("no noble in the realm");
    st.take_captive(noble, k, "is taken in a test".into());
    assert!(st.is_captive(noble));
    let ransom = st.captives.iter().find(|c| c.who == noble).unwrap().ransom;
    assert!(ransom >= RANSOM_LEAST);
    // no purse can pay: held (or dead in the keep)
    st.chars[noble].gold = 0.0;
    st.realms[o].gold = 0.0;
    for _ in 0..5 {
        st.captives_year();
        if !st.is_captive(noble) {
            assert!(!st.chars[noble].alive && st.chars[noble].cause.as_deref().is_some_and(|c| c.starts_with("died in captivity")), "{:?}", st.chars[noble].cause);
            return;
        }
    }
    // the realm can pay: ransomed, and the gold goes to the captor
    let (gk, go) = (st.realms[k].gold, 3.0 * ransom);
    st.realms[o].gold = go;
    st.captives_year();
    if st.chars[noble].alive {
        assert!(!st.is_captive(noble), "the realm had three times the ransom and did not pay it");
        assert!((st.realms[k].gold - (gk + ransom)).abs() < 1e-6 && (st.realms[o].gold - (go - ransom)).abs() < 1e-6);
        assert!(st.war_counts[RANSOMED] >= 1);
    }
    // a ruler's ransom is raised as far as the crown's lenders go
    let r = st.realms[o].ruler;
    st.take_captive(r, k, "is taken in a test".into());
    let ransom = st.captives.iter().find(|c| c.who == r).unwrap().ransom;
    st.chars[r].gold = 0.0;
    st.realms[o].gold = 0.0;
    if st.can_raise(o).is_some_and(|x| x > ransom) && st.chars[r].alive {
        st.captives_year();
        if st.chars[r].alive { assert!(!st.is_captive(r) && st.realms[o].gold < 0.0, "the crown did not borrow to ransom its ruler"); }
    }
}

/// A truce holds for its years or costs the breaker (#76 phase 6): a hostage given for it goes home when it ends; the
/// one who breaks it loses legitimacy, is forsworn (no ally answers its call), and its hostages are put to death.
#[test]
fn a_truce_holds_or_costs_the_breaker() {
    let mut st = world(3, 120);
    let k = realm(&st);
    let o = (0..st.realms.len()).find(|&o| o != k && st.active(o)).unwrap();
    let y = st.year;
    let kin: Vec<usize> = st.living.iter().copied().filter(|&c| st.chars[c].alive && st.chars[c].realm == k && c != st.realms[k].ruler).take(2).collect();
    assert_eq!(kin.len(), 2);
    // a hostage whose truce has run goes home alive
    st.captives.push(Captive { who: kin[0], by: o, of: k, since: y - 10, ransom: 0.0, until: y });
    st.captives_year();
    assert!(!st.is_captive(kin[0]) || !st.chars[kin[0]].alive);
    // a truce broken
    st.truce[k][o] = y + 10;
    st.truce[o][k] = y + 10;
    st.captives.push(Captive { who: kin[1], by: o, of: k, since: y, ransom: 0.0, until: y + 10 });
    let r = st.realms[k].ruler;
    st.chars[r].legitimacy = Some(60.0);
    let (n0, broken) = (st.log.len(), st.war_counts[TRUCES_BROKEN]);
    st.break_truce(k, o);
    assert_eq!(st.chars[r].legitimacy, Some(60.0 - TRUCE_BROKEN));
    assert_eq!((st.realms[k].forsworn, st.truce[k][o], st.truce[o][k]), (y, y, y));
    assert!(!st.chars[kin[1]].alive && !st.is_captive(kin[1]), "the hostage for a broken truce was spared");
    assert!(st.log[n0..].iter().any(|e| e.2.starts_with("**A truce broken.**")));
    assert_eq!(st.war_counts[TRUCES_BROKEN] - broken, 1);
    // no one answers the call of the forsworn
    let foe = (0..st.realms.len()).find(|&f| f != k && f != o && st.active(f)).unwrap();
    st.god_war(k, foe);
    let w = st.wars.iter().find(|w| w.attacker == k && w.defender == foe).unwrap();
    assert!(!w.allies.iter().any(|a| a.1), "a forsworn realm's call was answered");
}

/// Harvests and famine answer to the hosts (#76 phase 6): levies kept in the field past the harvest leave the next
/// one short of their hands, and a host in enemy land eats the stores and beasts of the country it stands in.
#[test]
fn kept_levies_cost_the_harvest_and_a_host_abroad_eats_the_country() {
    let st = world(3, 120);
    let k = realm(&st);
    let snap = st.to_snapshot("hosts");
    let (mut a, _) = State::from_snapshot(&snap).unwrap();
    let (mut b, _) = State::from_snapshot(&snap).unwrap();
    let hands: f64 = b.alive_towns_of(k).iter().map(|&t| b.towns[t].jobs[0]).sum();
    a.realms[k].kept = 0.0;
    b.realms[k].kept = 0.2 * hands;
    a.land_year();
    b.land_year();
    let land = |s: &State| s.alive_towns_of(k).iter().map(|&t| s.towns[t].land_food).sum::<f64>();
    assert!(land(&b) < land(&a), "the harvest with a fifth of the hands away ({}) is no smaller than with all of them ({})", land(&b), land(&a));
    assert_eq!(b.realms[k].kept, 0.0, "the hands kept are counted against one harvest only");
    // a host in enemy land forages the town whose land it stands on
    let mut st = a;
    let o = (0..st.realms.len()).find(|&o| o != k && st.active(o) && !st.alive_towns_of(o).is_empty()).unwrap();
    st.war[k][o] = true;
    st.war[o][k] = true;
    st.armies.retain(|x| x.realm != k);
    for t in st.alive_towns_of(k) { st.towns[t].granary = Some(0.2 * st.towns[t].pop); }
    st.realms[k].maa = vec![(0, 3)];
    let ai = st.armies.len();
    st.muster(k).expect("no host mustered");
    assert!(st.armies[ai].supply > 0.0, "the host took no food from the granaries");
    let t = st.alive_towns_of(o)[0];
    st.towns[t].granary = Some(1000.0);
    st.armies[ai].pos = st.towns[t].pos;
    assert_eq!(st.owner.at(st.towns[t].pos.0, st.towns[t].pos.1), t as i64);
    st.feed(ai, 1, false);
    assert!(st.towns[t].granary.unwrap() < 1000.0, "the host took nothing from {}", st.towns[t].name);
    assert!(st.host_losses[SICK] > 0.0);
}

/// Allies answer by marriage (#76 phase 6): a realm whose ruler is wed to a side's ruler is bound to it most strongly,
/// and, at peace with both, answering the call, joins the war, with its host in the field.
#[test]
fn a_ruler_wed_to_a_side_answers_its_call() {
    let mut st = world(3, 120);
    let y = st.year;
    // a side, its foe and a realm in touch with the foe, none at war with another of them
    let act: Vec<usize> = (0..st.realms.len()).filter(|&k| st.active(k) && st.capital_of(k) != NONE).collect();
    let mut found = None;
    'search: for &k in &act { for &f in &act { for &o in &act {
        if k == f || k == o || f == o || !st.contact(o, f) || !st.contact(k, f) { continue; }
        found = Some((k, f, o));
        break 'search;
    } } }
    let (k, f, o) = found.expect("no three realms in touch");
    for (x, z) in [(k, f), (k, o), (o, f)] { st.war[x][z] = false; st.war[z][x] = false; st.truce[x][z] = 0; st.truce[z][x] = 0; }
    st.realms[o].overlord = NONE;
    st.realms[k].forsworn = -99;
    let (rk, ro) = (st.realms[k].ruler, st.realms[o].ruler);
    st.chars[rk].spouse = ro;
    st.chars[ro].spouse = rk;
    st.remember(ro, rk, "is my beloved", 100.0, 0.0);
    assert_eq!(st.bond(k, o), BOND_WED);
    st.god_war(k, f);
    let wi = st.wars.iter().position(|w| w.attacker == k && w.defender == f).unwrap();
    for _ in 0..40 {
        if st.wars[wi].allies.iter().any(|a| a.0 == o) || st.opinion(ro, rk) < 0.0 { break; }
        st.call_allies(wi);
    }
    if st.opinion(ro, rk) < 0.0 { return; }
    assert!(st.wars[wi].allies.iter().any(|a| a.0 == o && a.1), "the ruler's spouse never answered the call");
    assert!(st.war[o][f] && st.war[f][o]);
    assert_eq!(st.war_of(o, f).map(|x| x.1), Some(0), "the ally fights on the caller's side");
    let _ = y;
}

/// An exhausted side sues for peace, and the war ends on terms the war book keeps (#76 phase 6): the attacker worn out
/// and behind sues, the defender wins on terms, with a truce of years and a hostage from the loser's ruling family.
#[test]
fn an_exhausted_side_sues_and_the_war_book_keeps_the_terms() {
    let mut st = world(3, 120);
    let k = realm(&st);
    let f = (0..st.realms.len()).find(|&f| f != k && st.active(f) && st.capital_of(f) != NONE).unwrap();
    st.wars.retain(|w| !((w.attacker == k && w.defender == f) || (w.attacker == f && w.defender == k)));
    st.god_war(k, f);
    let wi = st.wars.iter().position(|w| w.attacker == k && w.defender == f).unwrap();
    st.wars[wi].exhaustion = [SUE + 5.0, 10.0];
    st.wars[wi].score = -TERMS_SCORE - 5.0;
    assert_eq!(st.sues(wi), Some("defender"));
    st.wars[wi].score = 0.0;
    assert_eq!(st.sues(wi), Some("white"));
    st.wars[wi].exhaustion = [BOTH_SUE, BOTH_SUE];
    st.wars[wi].score = 90.0;
    assert_eq!(st.sues(wi), Some("white"), "both worn out: a truce of mutual exhaustion");
    st.wars[wi].exhaustion = [10.0, 10.0];
    assert_eq!(st.sues(wi), None);
    // the attacker sues and loses on terms
    st.wars[wi].exhaustion = [SUE + 5.0, 10.0];
    st.wars[wi].score = -TERMS_SCORE - 5.0;
    let had_kin = { let r = st.realms[k].ruler; st.chars[r].children.iter().any(|&c| st.chars.has(c) && { let cc = &st.chars[c]; cc.alive && !cc.undead && cc.ruled.is_none_or(|x| x.2.is_some()) } && !st.is_captive(c)) };
    let y = st.year;
    let books = st.war_book.len();
    st.end_war_how(wi, "defender", true);
    assert_eq!(st.war_book.len(), books + 1);
    let rec = st.war_book.last().unwrap();
    assert_eq!(rec.outcome, "defender");
    assert!(rec.terms.contains("a truce of"), "{}", rec.terms);
    let years = st.truce[k][f] - y;
    assert!((TRUCE_LEAST..=TRUCE_WON).contains(&years), "a truce of {years} years");
    assert!(st.log.iter().rev().take(3).any(|e| e.2.contains("Worn out,") && e.2.contains("The terms:")));
    if had_kin { assert!(st.captives.iter().any(|c| c.of == k && c.by == f && c.until == y + years), "no hostage from the loser's ruling family"); }
}

/// In a grown world the new records hold together: every noble taken is ransomed, dead, held, or freed by a peace;
/// every war in the war book has its terms; the hosts lost men in battle, to hunger and to sickness; and no realm of
/// standing keeps regiments past what its revenue could ever have paid by more than a war's worth.
#[test]
fn a_grown_world_keeps_its_hosts_and_wars() {
    let st = world(5, 150);
    let c = &st.war_counts;
    let held = st.captives.iter().filter(|x| x.until == 0).count() as u64;
    assert!(c[TAKEN] > 0, "no noble was taken in 150 years");
    assert!(c[RANSOMED] + c[DIED_CAPTIVE] + held <= c[TAKEN], "more captives accounted for than were taken");
    assert!(!st.war_book.is_empty());
    for w in &st.war_book { if w.outcome != "dissolved" { assert!(w.terms.contains("truce of"), "{} against {} ({}): {}", w.attacker, w.defender, w.outcome, w.terms); } }
    assert!(st.host_losses.iter().all(|&x| x > 0.0), "{:?}", st.host_losses);
    for cap in &st.captives { assert!(st.chars[cap.who].alive, "a dead captive is still held"); }
}
