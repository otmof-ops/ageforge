//! Claims as data (rules 42, #74 step 3): made by blood, marriage, holding, grant and forgery, fading after three
//! generations, kept only by the living and at most eight a person, and saved with the world.

use _core::claims::*;
use _core::engine::seed_state;
use _core::people::*;
use _core::state::State;
use _core::titles::{G_GRANTED, E_DIED, PRESCRIPTION};

fn world(seed: u64, years: i64) -> State {
    let (s, i) = seed_state(seed);
    let mut st = State::new_world(120, 68, s, i);
    st.run_years(years);
    st
}

/// An active realm with a grown ruler, and a duchy it holds that its ruler does not: (realm, duchy).
fn realm_and_duchy(st: &State) -> (usize, DKey) {
    (0..st.realms.len()).filter(|&k| st.active(k) && st.chars[st.realms[k].ruler].adult(st.year)).find_map(|k| {
        let r = st.realms[k].ruler;
        st.duchies.iter().find(|(_, d)| d.ctrl == k && d.holder != r).map(|(dk, _)| (k, *dk))
    }).expect("a realm with a duchy its ruler does not hold")
}

/// A grown person of realm `k`, of no house and holding nothing, made now.
fn person(st: &mut State, k: usize, age: i64, female: bool) -> usize {
    let y = st.year;
    let c = st.make_character(k, y - age, Some(female), NONE, NONE, NONE);
    st.chars[c].realm = k;
    c
}

/// A child of `father` and `mother` (either may be NONE), born now.
fn child(st: &mut State, k: usize, father: usize, mother: usize, female: bool) -> usize {
    let y = st.year;
    let c = st.make_character(k, y, Some(female), father, mother, NONE);
    st.chars[c].realm = k;
    c
}

fn claim_on(st: &State, c: usize, t: Title) -> Option<Claim> { st.claims_of(c).iter().copied().find(|x| x.title == t && x.how == BLOOD) }

/// A child of a duchy's holder has a strong claim on it through a father always; through a mother only where women
/// inherit, and a weak one where they do not (the French ruling of 1328).
#[test]
fn claims_pass_by_blood_as_the_duchys_law_says() {
    let mut st = world(1, 40);
    let (k, dk) = realm_and_duchy(&st);
    let t = Title::Duchy(dk);
    let mum = person(&mut st, k, 30, true);
    st.hold_duchy(dk, mum, G_GRANTED, E_DIED);
    for (women, strong) in [(false, false), (true, true)] {
        st.duchies.get_mut(&dk).unwrap().women = women;
        let kid = child(&mut st, k, NONE, mum, false);
        let cl = claim_on(&st, kid, t).expect("a child of the duchess has no claim");
        assert_eq!((cl.strong, cl.via, cl.gen), (strong, MOTHER, 1), "women inherit: {women}");
    }
    // a duke's child, under the agnatic law, through their father: strong
    st.duchies.get_mut(&dk).unwrap().women = false;
    let dad = person(&mut st, k, 30, false);
    st.hold_duchy(dk, dad, G_GRANTED, E_DIED);
    let kid = child(&mut st, k, dad, NONE, true);
    let cl = claim_on(&st, kid, t).unwrap();
    assert_eq!((cl.strong, cl.via, cl.gen), (true, FATHER, 1));
    // and the children of a holder born before the grant have their claim from the claims' year
    let late = person(&mut st, k, 40, false);
    let older = child(&mut st, k, late, NONE, false);
    st.chars[older].born -= 15;
    assert!(claim_on(&st, older, t).is_none());
    st.hold_duchy(dk, late, G_GRANTED, E_DIED);
    st.claims_year();
    assert!(claim_on(&st, older, t).is_some_and(|c| c.strong && c.gen == 1));
    // the holder has no claim on what they hold
    assert!(st.claims_of(late).iter().all(|c| c.title != t));
}

/// A claim by blood is strong to the holder's grandchildren and weak below; the holder's great-grandchildren have it
/// and theirs do not, unless a marriage renews it.
#[test]
fn claims_fade_after_three_generations_unless_renewed() {
    let mut st = world(2, 40);
    let (k, dk) = realm_and_duchy(&st);
    let t = Title::Duchy(dk);
    st.duchies.get_mut(&dk).unwrap().women = true;
    let h = person(&mut st, k, 60, false);
    st.hold_duchy(dk, h, G_GRANTED, E_DIED);
    let mut line = vec![h];
    for _ in 0..4 { let up = *line.last().unwrap(); line.push(child(&mut st, k, up, NONE, false)); }
    let got: Vec<Option<(bool, u8)>> = line[1..].iter().map(|&c| claim_on(&st, c, t).map(|x| (x.strong, x.gen))).collect();
    assert_eq!(got, vec![Some((true, 1)), Some((true, 2)), Some((false, 3)), None]);
    const { assert!(STRONG_DEPTH == 2 && FADE == 3) };
    // the great-grandchild weds the duchess's daughter, who has a strong claim: theirs is renewed, and their child
    // (a grandchild of the duchess) has it again
    let g3 = line[3];
    let d = child(&mut st, k, h, NONE, true);
    st.wed(g3, d);
    st.claims_year();
    let renewed = claim_on(&st, g3, t).unwrap();
    assert_eq!((renewed.strong, renewed.gen, renewed.since), (false, 1, st.year));
    let next = child(&mut st, k, g3, NONE, false);
    assert!(claim_on(&st, next, t).is_some_and(|c| c.gen == 2), "the renewed line lost its claim");
}

/// No one keeps more than `CLAIMS_MOST` claims, and the weakest go first; only the living keep claims, which pass to
/// their children at their death; a spouse's claims by marriage end with the marriage.
#[test]
fn claims_are_bounded_kept_by_the_living_and_passed_on() {
    let mut st = world(3, 40);
    let (k, _) = realm_and_duchy(&st);
    let c = person(&mut st, k, 30, false);
    let y = st.year;
    let towns: Vec<usize> = st.towns.iter().filter(|t| t.alive && t.lord == NONE).map(|t| t.id).take(12).collect();
    assert!(towns.len() >= 12, "too few towns to claim");
    for (i, &t) in towns.iter().enumerate() {
        st.add_claim(c, Claim { title: Title::Lordship(t), strong: i % 3 == 0, how: BLOOD, via: FATHER, gen: 1 + (i % 3) as u8, since: y });
    }
    let kept = st.claims_of(c);
    assert_eq!(kept.len(), CLAIMS_MOST);
    let strong = towns.iter().enumerate().filter(|(i, _)| i % 3 == 0).count();
    assert_eq!(kept.iter().filter(|x| x.strong).count(), strong, "a strong claim was pruned before a weak one");
    assert!(kept.windows(2).all(|w| w[0].strong >= w[1].strong), "not strongest first");
    // a weaker claim on the same title by the same road gives way to nothing; a stronger one replaces it
    let t0 = kept[kept.len() - 1].title;
    assert!(!st.add_claim(c, Claim { title: t0, strong: false, how: BLOOD, via: FATHER, gen: 3, since: y }));
    assert!(st.add_claim(c, Claim { title: t0, strong: true, how: BLOOD, via: FATHER, gen: 1, since: y }));
    assert_eq!(st.claims_of(c).iter().filter(|x| x.title == t0).count(), 1);
    // wed and with a child; then dead: the child has the claims a generation down, the dead none, the widow none by marriage
    let wife = person(&mut st, k, 28, true);
    st.wed(c, wife);
    let kid = child(&mut st, k, c, wife, false);
    st.claims_year();
    assert!(st.claims_of(wife).iter().any(|x| x.how == MARRIAGE), "the wife of a strong claimant has no claim by marriage");
    let late = Title::Lordship(towns[11]);
    st.add_claim(c, Claim { title: late, strong: true, how: GRANT, via: 0, gen: 0, since: y });
    st.kill(c, "died of illness".into());
    assert!(st.claims_of(c).is_empty() && !st.claims.contains_key(&c));
    assert!(st.claims_of(wife).iter().all(|x| x.how != MARRIAGE));
    assert!(st.claims_of(kid).iter().any(|x| x.title == late && x.how == BLOOD && x.gen == 1), "a claim gained after the birth did not pass at the death");
    assert!(st.claims.iter().all(|(&p, v)| st.chars[p].alive && !v.is_empty() && v.len() <= CLAIMS_MOST));
}

/// The spouse of a holder has a weak claim by marriage for as long as the marriage lasts: Philip II's English title
/// ended with Mary I in 1558.
#[test]
fn a_holders_spouse_has_a_weak_claim_while_the_marriage_lasts() {
    let mut st = world(4, 40);
    let (k, dk) = realm_and_duchy(&st);
    let t = Title::Duchy(dk);
    let duchess = person(&mut st, k, 30, true);
    st.hold_duchy(dk, duchess, G_GRANTED, E_DIED);
    let husband = person(&mut st, k, 32, false);
    st.wed(duchess, husband);
    st.claims_year();
    let cl = st.claims_of(husband).iter().copied().find(|x| x.title == t).expect("no claim by marriage");
    assert_eq!((cl.strong, cl.how), (false, MARRIAGE));
    // their child has the duchess's blood claim, not a claim by marriage
    let kid = child(&mut st, k, husband, duchess, true);
    assert!(st.claims_of(kid).iter().all(|x| x.how != MARRIAGE));
    st.kill(duchess, "died in childbirth".into());
    assert!(st.claims_of(husband).iter().all(|x| x.how != MARRIAGE), "the widower's claim outlived the marriage");
}

/// Holding most of a duchy's towns gives a weak claim on it, strong after `PRESCRIPTION` years; a weak one ends with
/// the holding, a strong one stays.
#[test]
fn holding_most_of_a_duchys_towns_claims_it() {
    let found = (5..=12).find_map(|seed| {
        let st = world(seed, 80);
        let got = st.duchies.iter().filter(|(_, d)| d.ctrl != NONE && st.active(d.ctrl)).find_map(|(dk, d)| {
            let ts: Vec<usize> = st.alive_towns_of(d.ctrl).into_iter().filter(|&t| st.towns[t].duchy == Some(*dk) && !st.towns[t].capital).collect();
            (ts.len() >= 2 && ts.len() == st.towns.iter().filter(|t| t.alive && t.duchy == Some(*dk)).count()).then_some((*dk, ts))
        });
        got.map(|g| (st, g))
    });
    let (mut st, (dk, towns)) = found.expect("a duchy of two towns or more, none a seat, all of one realm");
    let k = st.towns[towns[0]].realm;
    let lord = person(&mut st, k, 40, false);
    for &t in &towns { st.lose_lordship(t); }
    let most = towns.len() / 2 + 1;
    for &t in towns.iter().take(most) { st.grant_lordship(lord, t, "", _core::governance::GRANTED); }
    let t = Title::Duchy(dk);
    let holding = |st: &State| st.claims_of(lord).iter().copied().find(|x| x.title == t && x.how == HOLDING);
    st.claims_year();
    let first = holding(&st).expect("holding most of its towns gave no claim");
    assert!(!first.strong);
    for _ in 0..PRESCRIPTION - 1 { st.year += 1; st.claims_year(); }
    assert!(!holding(&st).unwrap().strong, "strong before its time");
    st.year += 1;
    st.claims_year();
    assert!(holding(&st).unwrap().strong, "not strong after {PRESCRIPTION} years");
    assert_eq!(holding(&st).unwrap().since, first.since);
    // a strong claim by holding stays when the holding is lost; another lord's weak one ends with it
    st.lose_lordship(towns[0]);
    st.claims_year();
    assert!(holding(&st).is_some_and(|c| c.strong));
    let other = person(&mut st, k, 40, false);
    for &t in &towns { st.lose_lordship(t); }
    for &t in towns.iter().take(most) { st.grant_lordship(other, t, "", _core::governance::GRANTED); }
    st.claims_year();
    assert!(st.claims_of(other).iter().any(|x| x.title == t && x.how == HOLDING && !x.strong));
    st.lose_lordship(towns[0]);
    st.claims_year();
    assert!(st.claims_of(other).iter().all(|x| x.how != HOLDING), "a weak claim by holding outlived the holding");
}

/// A duke who holds most of the duchies of a kingdom title has a claim on the kingdom title: how a great duke becomes a
/// king's rival.
#[test]
fn holding_most_of_a_kingdoms_duchies_claims_it() {
    let mut st = world(6, 60);
    let (kt, dks) = st.ktitles.keys().copied().find_map(|kt| {
        let ds: Vec<DKey> = st.duchies.iter().filter(|(dk, d)| d.kt == kt && st.towns.iter().any(|t| t.alive && t.duchy == Some(**dk))).map(|(dk, _)| *dk).collect();
        (!ds.is_empty() && ds.iter().all(|dk| st.duchies[dk].ctrl != NONE && st.active(st.duchies[dk].ctrl))).then_some((kt, ds))
    }).expect("a kingdom title whose duchies all lie in standing realms");
    let k = st.duchies[&dks[0]].ctrl;
    let duke = person(&mut st, k, 45, false);
    let most = dks.len() / 2 + 1;
    for dk in dks.iter().take(most) { st.hold_duchy(*dk, duke, G_GRANTED, E_DIED); }
    st.claims_year();
    let t = Title::Kingdom(kt);
    if st.title_holder(t) == duke { return; }
    assert!(st.claims_of(duke).iter().any(|x| x.title == t && x.how == HOLDING), "{} holds {most} of {} duchies of {} and has no claim on it",
            st.chars[duke].name, dks.len(), st.title_name(t));
}

/// A scheming ruler's chancery forges a claim: it costs gold now and takes `FORGE_YEARS`; done, it is a weak forged
/// claim, or, uncovered, a shame to the house and a wrong the title's holder remembers.
#[test]
fn a_forgery_costs_gold_and_time_and_shames_when_uncovered() {
    let (mut made, mut uncovered) = (0, 0);
    for seed in 1..=6 {
        let mut st = world(seed, 60);
        let ix = |t: &str| _core::tables::PERSONALITY.iter().position(|p| *p == t).unwrap();
        // every ruler scheming, rich, with a forger, and no realm forging yet
        let active: Vec<usize> = (0..st.realms.len()).filter(|&k| st.active(k)).collect();
        for k in active {
            let r = st.realms[k].ruler;
            st.chars[r].personality.retain(|&p| p != ix("honest") && p != ix("just"));
            if !st.chars[r].personality.contains(&ix("ambitious")) { st.chars[r].personality.push(ix("ambitious")); }
            st.realms[k].gold = 1e6;
            st.realms[k].forgery = None;
        }
        // years pass for the chanceries alone
        let start = st.year;
        let mut seen: Vec<(usize, Title, usize, f64, f64)> = vec![];
        for _ in 0..200 {
            st.year += 1;
            let before: Vec<(f64, Option<(Title, usize, i64)>)> = st.realms.iter().map(|r| (r.gold, r.forgery)).collect();
            let n0 = st.log.len();
            st.forge_year();
            for k in 0..st.realms.len().min(before.len()) {
                match (before[k].1, st.realms[k].forgery) {
                    (None, Some((t, whom, due))) => {
                        assert_eq!(due, st.year + FORGE_YEARS);
                        let paid = before[k].0 - st.realms[k].gold;
                        assert!(paid >= FORGE_LEAST, "a forgery cost {paid}");
                        let h = st.chars[whom].house;
                        seen.push((k, t, whom, if h != NONE { st.houses[h].prestige } else { 0.0 }, paid));
                    }
                    (Some((t, whom, _)), None) => {
                        let told = st.log[n0..].iter().any(|e| e.2.starts_with("**A forgery uncovered.**") && e.2.contains(&st.title_name(t)) && e.2.contains(&st.chars[whom].name));
                        let has = st.claims_of(whom).iter().any(|c| c.title == t && c.how == FORGED && !c.strong);
                        if has { made += 1; assert!(st.log[n0..].iter().any(|e| e.2.contains(_core::metrics::FORGED_TOLD))); }
                        if told {
                            uncovered += 1;
                            let h = st.chars[whom].house;
                            if let Some(s) = seen.iter().find(|s| s.0 == k && s.1 == t && s.2 == whom) { if h != NONE { assert!(st.houses[h].prestige <= s.3 - FORGE_SHAME + 1e-9); } }
                            assert!(!has);
                        }
                        assert!(has || told || !st.chars[whom].alive, "a forgery came to nothing untold");
                    }
                    _ => {}
                }
            }
        }
        assert!(st.year > start);
    }
    eprintln!("{made} forgeries made, {uncovered} uncovered");
    assert!(made > 0 && uncovered > 0, "{made} made, {uncovered} uncovered");
}

/// A crown backs a claimant with a claim on the title it fights for; the claim is told.
#[test]
fn a_ruler_grants_a_claim() {
    let mut st = world(7, 40);
    let (k, _) = realm_and_duchy(&st);
    let o = (0..st.realms.len()).find(|&o| o != k && st.active(o) && st.crown_title(o).is_some()).expect("another realm with a crown");
    let t = st.crown_title(o).unwrap();
    let c = person(&mut st, k, 30, false);
    let n0 = st.log.len();
    st.grant_claim(st.realms[k].ruler, c, t);
    assert!(st.claims_of(c).iter().any(|x| x.title == t && x.how == GRANT && !x.strong));
    assert!(st.log[n0..].iter().any(|e| e.2.contains("a claim on") && e.2.contains(&st.title_name(t))));
}

/// Over a grown world: only the living hold claims, none holds more than eight, claims come by blood and by marriage,
/// strong and weak, and they come back exactly from the world's snapshot.
#[test]
fn a_grown_world_keeps_its_claims_in_order() {
    let st = world(8, 150);
    st.check_invariants().unwrap();
    assert!(!st.claims.is_empty());
    let all: Vec<&Claim> = st.claims.values().flatten().collect();
    for how in [BLOOD, MARRIAGE] { assert!(all.iter().any(|c| c.how == how), "no claim by {}", HOW[how as usize]); }
    assert!(all.iter().any(|c| c.strong) && all.iter().any(|c| !c.strong));
    let (back, _) = State::from_snapshot(&st.to_snapshot("t")).unwrap();
    assert_eq!(back.claims, st.claims);
    let m = st.metrics();
    for key in ["claims", "claimants", "claims_strong_pct", "claims_by_blood", "forgeries_uncovered", "duchies_drifted", "market_charters", "duchy_tenures"] {
        assert!(m.numbers.iter().any(|x| x.0 == key), "{key}");
    }
    // a played person's dispatch tells their claims in words
    let c = *st.claims.keys().next().unwrap();
    let said = st.claims_said(c);
    assert!(said.iter().any(|s| s.contains("claim on")), "{said:?}");
}
