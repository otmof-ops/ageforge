//! Disease has a nature (rules 34): a return of the plague falls on those born since it last came, because those who
//! lived through it are immune; quarantine holds a sickness off the routes into a town; a great pestilence leaves fewer
//! hands, so wages rise and land is cheaper, and a law binding labourers to the old wages holds them down and sours
//! them; a town struck hard blames a faith not its own; the well-off flee; and each kind of sickness takes whom its
//! nature says.

use _core::disease::{children, want_of_hands, GREAT_LOAD, KINDS, PLAGUE, POX};
use _core::engine::seed_state;
use _core::people::Epidemic;
use _core::state::State;

const W: usize = 120;
const H: usize = 68;

fn world(seed: u64, years: i64) -> State {
    let (s, i) = seed_state(seed);
    let mut st = State::new_world(W, H, s, i);
    st.run_years(years);
    st
}

fn copy(st: &State) -> State { State::from_snapshot(&st.to_snapshot("")).expect("a world reads back").0 }

/// The greatest human town: where a test sets its sickness loose.
fn great_town(st: &State) -> usize {
    (0..st.towns.len()).filter(|&t| st.towns[t].alive && st.realms[st.towns[t].realm].people == 0).max_by(|&a, &b| st.towns[a].pop.total_cmp(&st.towns[b].pop))
        .expect("a world with a human town")
}

/// A great pestilence of plague breaking out in `town` next year.
fn pestilence(st: &mut State, name: &str, town: usize) {
    st.epidemics.push(Epidemic::new(name.into(), KINDS[PLAGUE].name, st.year + 1, 0.5, 0.75, true, town, GREAT_LOAD));
}

/// Runs a world until the sickness named `name` in its `wave` has burned out (or `most` years have passed).
fn until_over(st: &mut State, name: &str, wave: u32, most: i64) -> usize {
    for _ in 0..most {
        st.run_years(1);
        if let Some(e) = st.epidemics.iter().position(|e| e.name == name && e.wave == wave && e.end.is_some()) { return e; }
    }
    panic!("{name} (wave {wave}) was still abroad after {most} years");
}

/// The mean income a head of the lower class (the labourers' wage) and land value a head, over the given towns.
fn wages(st: &State, towns: &[usize]) -> (f64, f64) {
    let live: Vec<usize> = towns.iter().copied().filter(|&t| st.towns[t].alive).collect();
    let low: f64 = live.iter().map(|&t| st.towns[t].cls[0].0).sum();
    let pop: f64 = live.iter().map(|&t| st.towns[t].pop).sum();
    (live.iter().map(|&t| st.towns[t].cls[0].0 * st.towns[t].cls[0].1).sum::<f64>() / low.max(1.0),
     live.iter().map(|&t| st.towns[t].land_value).sum::<f64>() / pop.max(1.0))
}

/// A town no sickness has reached is open to it whole, its children as many as its people's births leave; once the
/// plague has passed, those who lived through it are immune and the open are those born since and the few it spared.
#[test]
fn a_town_is_open_to_a_sickness_by_who_was_born_since_it_came() {
    let mut st = world(3, 30);
    let t = great_town(&st);
    let open = st.open_to(t, PLAGUE);
    assert!((open.kids - children(0)).abs() < 1e-12 && (open.kids + open.grown - 1.0).abs() < 1e-12, "a town the plague never reached is not open to it whole");
    assert!(children(0) > 0.3 && children(0) < 0.4, "a human town's children are {:.2} of it, not about a third", children(0));
    // it passed nine years ago and left nine in ten of its survivors immune, a share that has faded since
    let fade = (-_core::disease::births(0) * 9.0).exp();
    st.towns[t].struck[0] = st.year - 9;
    st.towns[t].immune = 0.9 * fade;
    let open = st.open_to(t, PLAGUE);
    assert!((open.kids + open.grown - (1.0 - st.towns[t].immune)).abs() < 1e-9, "the open are not those the immune leave");
    assert!((open.new - 1.0).abs() < 1e-9 && (open.old - 0.1).abs() < 1e-9, "the born-since are not all open, or the rest not a tenth: {} {}", open.new, open.old);
    assert!(open.kids > open.grown, "nine years after the plague the open are not mostly children: {:.3} against {:.3}", open.kids, open.grown);
    // a sickness that leaves no immunity takes all alike
    let flux = st.open_to(t, _core::disease::FLUX);
    assert!((flux.kids + flux.grown - 1.0).abs() < 1e-12);
}

/// A great pestilence leaves those who lived through it immune, so when it comes back it falls on those born since: its
/// first return kills a smaller share of the people it reaches than its first coming did, and more of them children.
/// It breaks out again among the towns it last struck.
#[test]
fn a_return_of_the_plague_falls_on_the_young() {
    let mut st = world(5, 100);
    let src = great_town(&st);
    pestilence(&mut st, "the Test Death", src);
    let first = until_over(&mut st, "the Test Death", 0, 40);
    let (struck, at_first) = (st.epidemics[first].towns.clone(), st.epidemics[first].deaths / st.epidemics[first].at_risk);
    assert!(struck.len() > 5, "the pestilence reached {} towns, too few to prove anything", struck.len());
    assert!((0.3..0.6).contains(&at_first), "the first coming killed {:.0}% of the people it reached", 100.0 * at_first);
    assert!(struck.iter().any(|&t| st.towns[t].alive && st.towns[t].immune > 0.5), "no town it struck kept its survivors immune");
    // it comes back next year
    let again = st.year + 1;
    st.epidemics[first].again = again;
    let back = until_over(&mut st, "the Test Death", 1, 40);
    let (e0, e1) = (&st.epidemics[first], &st.epidemics[back]);
    assert!(e1.start == again && e1.first == e0.start && e1.fatality == e0.fatality, "the return is not the same sickness");
    let src1 = st.log.iter().rev().find(|x| x.2.contains("comes again")).map(|x| x.2.clone()).expect("the return was told");
    assert!(struck.iter().any(|&t| src1.contains(&st.towns[t].name)), "the return broke out outside the towns it last struck: {src1}");
    let (share0, share1) = (e0.young / e0.deaths, e1.young / e1.deaths.max(1.0));
    assert!(share1 > share0 + 0.15, "the return's dead were {:.0}% children against {:.0}% in its first coming", 100.0 * share1, 100.0 * share0);
    assert!(e1.deaths / e1.at_risk < at_first, "the return killed {:.0}% of those it reached, no fewer than the first coming's {:.0}%", 100.0 * e1.deaths / e1.at_risk, 100.0 * at_first);
    // the well-off fled and lived in stone: fewer of the dead were theirs than their share of the towns
    let towns: Vec<usize> = e0.towns.iter().copied().filter(|&t| st.towns[t].alive).collect();
    let well = towns.iter().map(|&t| st.towns[t].cls[2].0).sum::<f64>() / towns.iter().map(|&t| st.towns[t].pop).sum::<f64>();
    assert!(e0.rich / e0.deaths < 0.8 * well, "the well-off were {:.2}% of the dead and {:.2}% of the people", 100.0 * e0.rich / e0.deaths, 100.0 * well);
}

/// Quarantine slows a sickness along its routes: the same sickness, from the same towns in the same world, reaches
/// fewer towns where every town holds those from sick places apart, and the record counts the passages it held off.
#[test]
fn quarantine_slows_a_sickness_along_its_routes() {
    let base = world(7, 120);
    let srcs: Vec<usize> = {
        let w = &base.scratch.ways;
        w.towns.iter().copied().filter(|&t| w.of(t).len() >= 2).step_by(5).take(6).collect()
    };
    assert!(srcs.len() >= 3, "seed 7 has too few towns on the roads");
    let (mut open, mut shut) = (copy(&base), copy(&base));
    for t in shut.towns.iter_mut() { t.quarantine = 1; }
    for st in [&mut open, &mut shut] {
        for (i, &t) in srcs.iter().enumerate() {
            st.epidemics.push(Epidemic::new(format!("the Route Flux {i}"), KINDS[_core::disease::FLUX].name, st.year + 1, 0.01, 1.0, false, t, 0.3));
        }
        st.run_years(25);
    }
    let reached = |st: &State| st.epidemics.iter().filter(|e| e.name.starts_with("the Route Flux")).map(|e| e.towns.len()).sum::<usize>();
    let held: u32 = shut.epidemics.iter().filter(|e| e.name.starts_with("the Route Flux")).map(|e| e.held).sum();
    assert!(reached(&open) > srcs.len() + 3, "the sickness hardly travelled, so this proves nothing");
    assert!(held > 0, "no town's quarantine held a sickness off");
    assert!(reached(&shut) < reached(&open), "with quarantine everywhere the sickness reached {} towns, and {} without", reached(&shut), reached(&open));
}

/// A great pestilence leaves fewer hands for the same land: the houses stand empty, rents fall and wages rise. The same
/// world grown on without it pays its labourers less and its land is dearer.
#[test]
fn wages_rise_after_a_great_pestilence() {
    let base = world(11, 110);
    let (mut sick, mut well) = (copy(&base), copy(&base));
    let src = great_town(&sick);
    pestilence(&mut sick, "the Wage Death", src);
    let e = until_over(&mut sick, "the Wage Death", 0, 40);
    let years = sick.year - base.year;
    well.run_years(years);
    // the towns it reached, a few years on (no return: it is told not to come back)
    sick.epidemics[e].again = 0;
    let towns: Vec<usize> = sick.epidemics[e].towns.iter().copied().collect();
    let (mut ws, mut ww, mut ls, mut lw, mut want) = (0.0, 0.0, 0.0, 0.0, 0.0);
    for _ in 0..5 {
        sick.run_years(1);
        well.run_years(1);
        let (a, b) = (wages(&sick, &towns), wages(&well, &towns));
        ws += a.0; ww += b.0; ls += a.1; lw += b.1;
        want += towns.iter().filter(|&&t| sick.towns[t].alive).map(|&t| want_of_hands(&sick.towns[t])).sum::<f64>();
    }
    assert!(want > 0.0, "no town it struck wants for hands");
    assert!(ws > 1.01 * ww, "labourers earn {:.5} a head after the pestilence against {:.5} without it", ws / 5.0, ww / 5.0);
    assert!(ls < lw, "land is worth {:.5} a head after the pestilence against {:.5} without it", ls / 5.0, lw / 5.0);
}

/// A crown that binds its labourers to the old wages pays them less where the work wants hands, and its hands resent it.
#[test]
fn a_labour_law_holds_wages_down() {
    let mut base = world(11, 110);
    let src = great_town(&base);
    pestilence(&mut base, "the Law Death", src);
    let e = until_over(&mut base, "the Law Death", 0, 40);
    base.epidemics[e].again = 0;
    let (mut bound, mut free) = (copy(&base), copy(&base));
    let y = base.year;
    for k in bound.realms.iter_mut() { k.labour_law = y; }
    for k in free.realms.iter_mut() { k.labour_law = 0; }
    bound.run_years(1);
    free.run_years(1);
    let wanting: Vec<usize> = (0..base.towns.len()).filter(|&t| free.towns[t].alive && bound.towns[t].alive && want_of_hands(&free.towns[t]) > 0.05).collect();
    assert!(wanting.len() > 3, "too few towns want for hands to prove anything");
    let (wb, wf) = (wages(&bound, &wanting).0, wages(&free, &wanting).0);
    assert!(wb < wf, "labourers under the law earn {wb:.5} a head, and {wf:.5} without it");
    let mood = |st: &State| wanting.iter().map(|&t| st.towns[t].mood_p.unwrap_or(0.0)).sum::<f64>() / wanting.len() as f64;
    assert!(mood(&bound) < mood(&free), "the hands under the law are no angrier: {:.1} against {:.1}", mood(&bound), mood(&free));
}

/// A town a sickness strikes hard blames a faith not its own and not its crown's, and its followers there are killed or
/// driven out.
#[test]
fn a_town_struck_hard_blames_a_faith_not_its_own() {
    let mut st = world(5, 100);
    // a faith of another people lives in every town, a tenth of it
    let others: Vec<usize> = st.towns.iter().map(|t| (st.realms[t.realm].people + 1) % 4).collect();
    for t in 0..st.towns.len() {
        if !st.towns[t].alive { continue; }
        let f = st.religions.iter().position(|r| r.people == others[t] && r.founder == _core::people::NONE).unwrap_or(0);
        st.shift(t, f, 0.12);
    }
    let src = great_town(&st);
    pestilence(&mut st, "the Blame Death", src);
    // each blaming read in the year it falls: the faith blamed holds less of its town than it did the year before (its
    // followers killed or driven out; a faith that spread there in the years between may still hold a tenth of it)
    let share = |st: &State, t: usize, f: usize| st.towns[t].faith.iter().find(|x| x.0 == f).map_or(0.0, |x| x.1);
    let (mut seen, mut over) = (0usize, None);
    for _ in 0..40 {
        let before: Vec<Vec<(usize, f64)>> = st.towns.iter().map(|t| t.faith.clone()).collect();
        st.run_years(1);
        let Some(e) = st.epidemics.iter().position(|e| e.name == "the Blame Death" && e.wave == 0) else { continue };
        for &(t, f, killed) in &st.epidemics[e].blamed[seen..] {
            assert!(killed > 0.0, "a town set on a faith and killed no one");
            assert_ne!(f, st.faith_of_town(t), "town {t} blamed its own faith");
            let was = before[t].iter().find(|x| x.0 == f).map_or(0.0, |x| x.1);
            assert!(share(&st, t, f) < was, "the faith blamed in town {t} holds {:.2} of it, against {was:.2} the year before", share(&st, t, f));
        }
        seen = st.epidemics[e].blamed.len();
        if st.epidemics[e].end.is_some() { over = Some(e); break; }
    }
    let e = over.expect("the Blame Death was still abroad after 40 years");
    assert!(!st.epidemics[e].blamed.is_empty(), "no town blamed anyone for a great pestilence");
}

/// Each kind takes whom its nature says: the flux and the pox fall on children more than the sweating sickness, which
/// takes grown men most and burns out in the summer it came; the plague and the pox leave their survivors immune, and the
/// flux and the sweat do not.
#[test]
fn each_kind_of_sickness_takes_whom_its_nature_says() {
    let base = world(9, 90);
    let src = great_town(&base);
    let mut rec = vec![];
    for (k, kind) in KINDS.iter().enumerate() {
        let mut st = copy(&base);
        st.epidemics.push(Epidemic::new(format!("the Test {}", kind.name), kind.name, st.year + 1, 0.3, 0.8, false, src, 0.3));
        let start = st.year + 1;
        let (plague0, pox0) = (st.towns[src].immune, st.towns[src].pox_immune);
        // the year it breaks out in its town: a lasting kind leaves its survivors immune, the others leave no one so
        st.run_years(1);
        let (plague1, pox1) = (st.towns[src].immune, st.towns[src].pox_immune);
        let struck = st.towns[src].struck;
        match k {
            PLAGUE => assert!(plague1 > plague0 && struck[0] == start, "the plague left no one immune"),
            POX => assert!(pox1 > pox0 && struck[1] == start, "the pox left no one immune"),
            _ => assert!(plague1 <= plague0 && pox1 <= pox0, "the {} left its survivors immune", kind.name),
        }
        st.run_years(14);
        let e = st.epidemics.iter().find(|e| e.name == format!("the Test {}", kind.name)).expect("the sickness is in the record");
        assert!(e.deaths > 0.0, "the {} killed no one", kind.name);
        if kind.season { assert_eq!(e.end, Some(start), "the {} did not burn out in the summer it came", kind.name); }
        rec.push((e.young / e.deaths, e.men / (e.deaths - e.young).max(1.0)));
    }
    let (flux, pox, sweat) = (rec[_core::disease::FLUX], rec[POX], rec[_core::disease::SWEAT]);
    assert!(flux.0 > sweat.0 && pox.0 > sweat.0, "children were {:.0}% of the flux's dead, {:.0}% of the pox's and {:.0}% of the sweat's", 100.0 * flux.0, 100.0 * pox.0, 100.0 * sweat.0);
    assert!(sweat.1 > 0.55 && (rec[PLAGUE].1 - 0.5).abs() < 0.01, "grown men were {:.0}% of the sweat's grown dead and {:.0}% of the plague's", 100.0 * sweat.1, 100.0 * rec[PLAGUE].1);
}
