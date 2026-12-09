//! Upbringing (#75 part 10): a child's education is chosen by their station, family and need, with a parent's best
//! attribute one weight among several; noble children are raised in other houses and bound to them for life; and
//! lifestyle paths are chosen by who a person is and what they need, at a pace a human life allows.

use std::sync::OnceLock;

use _core::court::{perk_points, perk_value, DAUGHTER, FOSTER_BOND, HEIR, NO_HOUSE, YOUNGER_SON};
use _core::engine::seed_state;
use _core::people::NONE;
use _core::state::State;
use _core::tables::{ADULT, LIFESTYLES, PERSONALITY};
use serde_json::{json, Map, Value};

fn grow(seed: u64, w: usize, h: usize, years: i64) -> State {
    let (s, i) = seed_state(seed);
    let mut st = State::new_world(w, h, s, i);
    st.run_years(years);
    st
}

/// One full-sized world of 160 years, read by the tests that count (it is grown once, as its snapshot).
fn shared() -> State {
    static SNAP: OnceLock<Vec<u8>> = OnceLock::new();
    let bytes = SNAP.get_or_init(|| grow(2, 480, 270, 160).to_snapshot(""));
    State::from_snapshot(bytes).unwrap().0
}

fn copy(st: &State) -> State { State::from_snapshot(&st.to_snapshot("")).unwrap().0 }

fn args(v: Value) -> Map<String, Value> { v.as_object().unwrap().clone() }

fn trait_ix(name: &str) -> usize { PERSONALITY.iter().position(|p| *p == name).unwrap() }

fn share(w: &[f64; 5], a: usize) -> f64 { w[a] / w.iter().sum::<f64>() }

/// Every human of a house the world remembers who came of age with parents in the world: (person, station, focus).
fn raised(st: &State) -> Vec<(usize, usize, usize)> {
    st.chars.iter().filter(|c| c.people == 0 && c.house != NONE && (c.father != NONE || c.mother != NONE))
        .filter_map(|c| c.education.map(|e| (c.id, st.station(c.id, c.born + ADULT[0] as i64), e.0))).collect()
}

#[test]
fn heirs_younger_sons_and_daughters_are_raised_for_their_station() {
    let st = shared();
    let all = raised(&st);
    let of = |s: usize| all.iter().filter(|x| x.1 == s).map(|x| x.2).collect::<Vec<usize>>();
    let pct = |v: &[usize], f: &dyn Fn(usize) -> bool| 100.0 * v.iter().filter(|&&x| f(x)).count() as f64 / v.len().max(1) as f64;
    let (heirs, sons, daughters) = (of(HEIR), of(YOUNGER_SON), of(DAUGHTER));
    assert!(heirs.len() >= 100 && sons.len() >= 100 && daughters.len() >= 100, "too few to judge: {} {} {}", heirs.len(), sons.len(), daughters.len());
    let foci: Vec<usize> = all.iter().map(|x| x.2).collect();
    // intrigue is no longer the most common noble education (until rules 32: 31%)
    assert!(pct(&foci, &|f| f == 3) < 12.0, "nobles raised in intrigue: {:.1}%", pct(&foci, &|f| f == 3));
    assert!(pct(&heirs, &|f| f == 1 || f == 2) > 50.0, "heirs at arms or to rule: {:.1}%", pct(&heirs, &|f| f == 1 || f == 2));
    assert!(pct(&sons, &|f| f == 1) > 40.0, "younger sons at arms: {:.1}%", pct(&sons, &|f| f == 1));
    assert!(pct(&sons, &|f| f == 4) > 15.0, "younger sons to learning: {:.1}%", pct(&sons, &|f| f == 4));
    assert!(pct(&daughters, &|f| f == 1) < 10.0, "human daughters at arms: {:.1}%", pct(&daughters, &|f| f == 1));
    // a parent's best attribute is one weight among several, no longer the deciding one (until rules 32: 90%)
    let best = |p: usize| (0..5).max_by(|&a, &b| st.chars[p].attrs[a].total_cmp(&st.chars[p].attrs[b])).unwrap();
    let followed = all.iter().filter(|x| { let c = &st.chars[x.0]; [c.father, c.mother].iter().any(|&p| p != NONE && best(p) == x.2) }).count();
    let followed = 100.0 * followed as f64 / all.len() as f64;
    assert!(followed < 60.0, "{followed:.1}% were educated in a parent's best attribute");
}

#[test]
fn the_younger_child_becomes_the_heir_when_the_elder_dies() {
    let mut st = shared();
    let y = st.year;
    // two living children of one human mother, of a house, the elder older
    let (elder, younger) = st.living.iter().filter_map(|&m| {
        let mc = &st.chars[m];
        if mc.people != 0 || !mc.female { return None; }
        let mut kids: Vec<usize> = mc.children.iter().copied().filter(|&k| st.chars[k].alive && st.chars[k].people == 0 && st.chars[k].house != NONE).collect();
        kids.sort_by_key(|&k| (st.chars[k].born, k));
        (kids.len() >= 2 && st.chars[kids[0]].born < st.chars[kids[1]].born).then(|| (kids[0], kids[1]))
    }).next().expect("no mother with two living children of a house");
    assert_eq!(st.station(elder, y), HEIR);
    let younger_station = if st.chars[younger].female { DAUGHTER } else { YOUNGER_SON };
    assert_eq!(st.station(younger, y), younger_station);
    st.chars[elder].alive = false;
    st.chars[elder].died = Some(y - 1);
    assert_eq!(st.station(younger, y), HEIR, "the elder is dead and the younger is not the heir");
    // and before the elder died, the younger was not
    assert_eq!(st.station(younger, y - 2), younger_station);
    // one of no house is of no house, whatever their family
    let c = st.living.iter().copied().find(|&c| st.chars[c].house == NONE).unwrap();
    assert_eq!(st.station(c, y), NO_HOUSE);
}

#[test]
fn nature_family_and_need_move_the_education() {
    let mut st = shared();
    let y = st.year;
    // a noble child near coming of age with a living father in a standing realm
    let c = st.living.iter().copied().find(|&c| {
        let cc = &st.chars[c];
        cc.house != NONE && !cc.adult(y) && cc.father != NONE && st.chars[cc.father].alive && cc.realm < st.realms.len() && st.active(cc.realm)
            && st.chars[cc.father].realm == cc.realm && st.realm_ruled_by(cc.father).is_none()
    }).expect("no noble child with a living father");
    st.chars[c].personality.clear();
    st.chars[c].fostered = NONE;
    st.chars[c].tutored = 0.0;
    let (k, f) = (st.chars[c].realm, st.chars[c].father);
    // a plain household: no trade, no profession, no spymaster's seat
    for p in [f, st.chars[c].mother] { if p != NONE { st.chars[p].profession = None; st.chars[p].trade = None; } }
    st.realms[k].council[2] = NONE;
    let plain = st.education_weights(c);
    // a deceitful child leans to intrigue, and a spymaster's child more
    st.chars[c].personality.push(trait_ix("deceitful"));
    let deceitful = st.education_weights(c);
    assert!(share(&deceitful, 3) > 1.8 * share(&plain, 3), "deceitful: {:.3} against {:.3}", share(&deceitful, 3), share(&plain, 3));
    st.realms[k].council[2] = f;
    let spy = st.education_weights(c);
    assert!(share(&spy, 3) > 1.8 * share(&deceitful, 3), "a spymaster's child: {:.3} against {:.3}", share(&spy, 3), share(&deceitful, 3));
    st.realms[k].council[2] = NONE;
    st.chars[c].personality.clear();
    // a brave child leans to arms, a zealous one to learning and the church
    st.chars[c].personality.push(trait_ix("brave"));
    assert!(share(&st.education_weights(c), 1) > share(&plain, 1));
    st.chars[c].personality = vec![trait_ix("zealous")];
    assert!(share(&st.education_weights(c), 4) > share(&plain, 4));
    st.chars[c].personality.clear();
    // a merchant father raises a child to the counting-house
    st.chars[f].profession = Some("merchant");
    // (the stewardship weight itself: its share rises less where the child's stewardship is already most of it)
    assert!(st.education_weights(c)[2] >= 2.4 * plain[2], "a merchant's child: {:.3} against {:.3}", st.education_weights(c)[2], plain[2]);
    st.chars[f].profession = None;
    // the household that fostered them pulls toward its own education
    let host = st.living.iter().copied().find(|&h| h != c && h != f && st.chars[h].education.is_some_and(|e| e.0 == 4) && st.chars[h].adult(y)).unwrap();
    st.chars[c].fostered = host;
    assert!(share(&st.education_weights(c), 4) > share(&plain, 4), "fostered by a scholar's household");
    st.chars[c].fostered = NONE;
    // a realm at war wants its sons at arms
    let o = (0..st.realms.len()).find(|&o| o != k).unwrap();
    for x in st.war[k].iter_mut() { *x = false; }
    let peace = st.education_weights(c);
    st.war[k][o] = true;
    st.war[o][k] = true;
    let war = st.education_weights(c);
    if st.station(c, y) != DAUGHTER { assert!(share(&war, 1) > share(&peace, 1), "a war does not call the sons to arms"); }
}

#[test]
fn noble_children_are_raised_in_other_houses_and_bound_to_them() {
    let mut st = shared();
    let all = raised(&st);
    let fostered: Vec<usize> = all.iter().map(|x| x.0).filter(|&c| st.chars[c].fostered != NONE).collect();
    let pct = 100.0 * fostered.len() as f64 / all.len() as f64;
    assert!((20.0..70.0).contains(&pct), "{pct:.1}% of human nobles born in the world were raised in another house");
    for &c in &fostered {
        let (cc, f) = (&st.chars[c], st.chars[c].fostered);
        assert!(f != cc.father && f != cc.mother && f != c, "{} was fostered by a parent", cc.name);
        assert!(st.chars[f].house != NONE && st.chars[f].people == cc.people, "{} was fostered outside a noble house of their people", cc.name);
    }
    // the bond, both ways, with the head of the household and with its house
    let c = fostered.iter().copied().find(|&c| { let f = st.chars[c].fostered; st.chars[c].alive && st.chars[f].alive && st.chars[f].fostered == NONE })
        .expect("no living child of a living foster parent");
    let f = st.chars[c].fostered;
    let (to, from) = (st.opinion(c, f), st.opinion(f, c));
    let kin = st.living.iter().copied().find(|&x| x != f && x != c && st.chars[x].house == st.chars[f].house && st.chars[x].fostered == NONE);
    let to_kin = kin.map(|x| st.opinion(c, x));
    assert!(st.fostered_by(c, f));
    st.chars[c].fostered = NONE;
    assert_eq!(to - st.opinion(c, f), FOSTER_BOND, "the foster child's regard for the household");
    assert_eq!(from - st.opinion(f, c), FOSTER_BOND, "the household's regard for the foster child");
    if let (Some(x), Some(v)) = (kin, to_kin) { assert_eq!(v - st.opinion(c, x), FOSTER_BOND, "the regard for the foster house"); }
}

#[test]
fn a_household_to_raise_a_child_is_a_liege_a_kinsman_or_an_ally() {
    let st = shared();
    let y = st.year;
    let mut liege = false;
    for &c in &st.living {
        let cc = &st.chars[c];
        if cc.house == NONE || cc.adult(y) || cc.father == NONE || !st.chars[cc.father].alive { continue; }
        let homes = st.foster_homes(c);
        for &(h, w, _) in &homes {
            let hc = &st.chars[h];
            assert!(hc.alive && hc.adult(y) && hc.house != NONE && hc.people == cc.people && h != cc.father && h != cc.mother, "an unfit household");
            assert!(w > 0.0);
        }
        let p = cc.father;
        let k = st.chars[p].realm;
        if k < st.realms.len() && st.active(k) && st.realms[k].ruler != p {
            let r = st.realms[k].ruler;
            // (a ruler dead this year is not yet followed and takes no child: the dynasty's year crowns the heir)
            let fit = st.chars[r].alive && st.chars[r].people == cc.people && st.chars[r].house != NONE && st.chars[r].adult(y) && !st.chars[r].undead && r != cc.mother && r != c;
            if fit {
                assert!(homes.iter().any(|x| x.0 == r && x.2 == "their liege"), "{}'s liege is not among the households that would take them", cc.name);
                liege = true;
            }
        }
    }
    assert!(liege, "no noble child with a liege to be raised by");
}

#[test]
fn lifestyle_paths_are_chosen_not_taken_in_table_order() {
    let st = shared();
    let mut first = [0usize; 3];
    for c in st.chars.iter() {
        let (Some((f, _)), Some(p)) = (c.education, c.perk_list.first()) else { continue };
        first[LIFESTYLES[f].iter().position(|t| t.0 == p.0).unwrap()] += 1;
    }
    let n: usize = first.iter().sum();
    assert!(n >= 300, "too few on a path: {n}");
    // until rules 32 every first path was the first of the table
    for (i, &k) in first.iter().enumerate() { assert!(k * 100 >= 15 * n, "the {}th path is the first of only {k} of {n}", i + 1); }
}

#[test]
fn need_and_nature_choose_the_path() {
    let mut st = shared();
    let r = (0..st.realms.len()).find(|&k| st.active(k) && st.chars[st.realms[k].ruler].education.is_some()).map(|k| st.realms[k].ruler).expect("no educated ruler");
    let k = st.realm_ruled_by(r).unwrap();
    let argmax = |w: [f64; 3]| (0..3).max_by(|&a, &b| w[a].total_cmp(&w[b])).unwrap();
    let set = |st: &mut State, focus: usize, traits: &[&str]| {
        st.chars[r].education = Some((focus, 1));
        st.chars[r].personality = traits.iter().map(|t| trait_ix(t)).collect();
        st.chars[r].tyranny = 0.0;
        st.chars[r].legitimacy = Some(60.0);
    };
    st.realms[k].factions.clear();
    st.realms[k].over_vassals = 0.0;
    st.realms[k].domain_penalty = 0.0;
    // Majesty for a ruler whose legitimacy is low
    set(&mut st, 0, &[]);
    st.chars[r].legitimacy = Some(5.0);
    assert_eq!(argmax(st.path_weights(r)), 2, "a ruler of doubtful claim: {:?}", st.path_weights(r));
    // Chivalry for the brave
    set(&mut st, 1, &["brave"]);
    for x in st.war[k].iter_mut() { *x = false; }
    assert_eq!(argmax(st.path_weights(r)), 1, "a brave martial noble: {:?}", st.path_weights(r));
    // Commerce for a merchant
    set(&mut st, 2, &["greedy"]);
    st.chars[r].profession = Some("merchant");
    assert_eq!(argmax(st.path_weights(r)), 2, "a merchant: {:?}", st.path_weights(r));
    st.chars[r].profession = None;
    // Fear for the cruel ruler, Schemes for the ambitious and deceitful
    set(&mut st, 3, &["cruel"]);
    assert_eq!(argmax(st.path_weights(r)), 2, "a cruel ruler: {:?}", st.path_weights(r));
    set(&mut st, 3, &["ambitious", "deceitful"]);
    assert_eq!(argmax(st.path_weights(r)), 1, "an ambitious schemer: {:?}", st.path_weights(r));
    // Medicine for the compassionate learner, Faith for the zealous
    set(&mut st, 4, &["compassionate"]);
    assert_eq!(argmax(st.path_weights(r)), 2, "a compassionate learner: {:?}", st.path_weights(r));
    set(&mut st, 4, &["zealous"]);
    assert_eq!(argmax(st.path_weights(r)), 1, "a zealous learner: {:?}", st.path_weights(r));
    // every path keeps a weight of its own
    for f in 0..5 { set(&mut st, f, &[]); assert!(st.path_weights(r).iter().all(|&w| w > 0.0)); }
}

#[test]
fn a_played_person_follows_the_path_they_order() {
    let mut st = shared();
    let r = (0..st.realms.len()).find(|&k| st.active(k) && st.chars[st.realms[k].ruler].education.is_some()).map(|k| st.realms[k].ruler).unwrap();
    let focus = st.chars[r].education.unwrap().0;
    st.order_act("take", &args(json!({"c": r, "seat": "Tester"}))).unwrap();
    // (a ruler of years may have finished paths already: they are set aside, so the third can be ordered)
    st.chars[r].perk_list.clear();
    assert!(st.order_act("path", &args(json!({"c": r, "path": "Nowhere"}))).is_err(), "an unknown path was taken");
    let third = LIFESTYLES[focus][2].0;
    st.order_act("path", &args(json!({"c": r, "path": third.to_lowercase()}))).unwrap();
    assert_eq!(st.hand_view(r)["orders"]["path"], json!(third));
    st.chars[r].perk_list.clear();
    st.chars[r].ls_xp = perk_points(0) + 1.0;
    st.courts_and_people_year();
    assert_eq!(st.chars[r].perk_list.first().map(|p| p.0), Some(third), "the next perk was not taken in the ordered path");
    // a finished path cannot be ordered, and one with no education can order none
    st.chars[r].perk_list = LIFESTYLES[focus][2].2.iter().map(|&p| (third, LIFESTYLES[focus][2].1, p)).collect();
    assert!(st.order_act("path", &args(json!({"c": r, "path": third}))).is_err(), "a finished path was ordered");
    st.order_act("path", &args(json!({"c": r, "path": null}))).unwrap();
    let y = st.year;
    let child = st.living.iter().copied().find(|&c| !st.chars[c].adult(y) && st.chars[c].education.is_none()).unwrap();
    st.order_act("take", &args(json!({"c": child, "seat": "Young"}))).unwrap();
    assert!(st.order_act("path", &args(json!({"c": child, "path": "Lore"}))).is_err(), "a child chose a path");
    assert!(st.hand_view(child)["options"]["path"].is_null());
    // the order is a standing one, written in the world: it survives a snapshot
    st.order_act("path", &args(json!({"c": r, "path": LIFESTYLES[focus][0].0}))).unwrap();
    let back = copy(&st);
    assert_eq!(back.hands[&r].path, Some(0));
}

#[test]
fn three_perks_come_in_a_human_generation_and_nine_stay_a_feat() {
    // the points of the first three, six and nine perks
    let upto = |n: usize| (0..n).map(perk_points).sum::<f64>();
    // a titled human of the usual gifts gains about 25 a year (12, a focus attribute of nine, four for a first tier)
    let year = 12.0 + 9.0 + 4.0;
    assert!((15.0..=25.0).contains(&(upto(3) / year)), "a first path in {:.0} years", upto(3) / year);
    assert!((35.0..=55.0).contains(&(upto(6) / year)), "a second path in {:.0} years", upto(6) / year);
    assert!(upto(7) / year < 60.0, "a third path begun only after {:.0} years", upto(7) / year);
    assert!(upto(9) / year > 70.0, "all nine in {:.0} years of a human life", upto(9) / year);
    // the gifted and the dull
    assert!(upto(3) / (12.0 + 15.0 + 12.0) > 10.0 && upto(3) / (12.0 + 5.0) < 35.0);
    // the long-lived go at the pace they grow up: all nine take a dwarf over a century, an elf two
    let pace = |p: usize| ADULT[0] / ADULT[p];
    assert!(upto(9) / (year * pace(2)) > 130.0 && upto(9) / (year * pace(1)) > 200.0);
    // until rules 32 the third path began after 2,520 points, beyond any human life
    assert!(upto(6) < 2520.0 * 0.5);
}

#[test]
fn majesty_steadies_a_doubtful_claim() {
    let st = shared();
    let r = (0..st.realms.len()).find(|&k| st.active(k) && st.chars[st.realms[k].ruler].legitimacy.is_some_and(|l| l < 80.0)).map(|k| st.realms[k].ruler).unwrap();
    let (mut plain, mut regal) = (copy(&st), copy(&st));
    for s in [&mut plain, &mut regal] { s.chars[r].perk_list.retain(|p| p.1 != "legit"); }
    regal.chars[r].perk_list.extend(LIFESTYLES[0][2].2.iter().map(|&p| ("Majesty", "legit", p)));
    assert_eq!(perk_value(&regal.chars[r], "legit"), 12.0);
    plain.govern_year();
    regal.govern_year();
    let (a, b) = (plain.chars[r].legitimacy.unwrap(), regal.chars[r].legitimacy.unwrap());
    assert!((b - a - 1.2).abs() < 1e-9, "the Majesty path moved legitimacy by {:.3}, not a tenth of its twelve", b - a);
    // the Shadows path is two points of guard a perk
    let mut wary = copy(&st);
    wary.chars[r].perk_list = LIFESTYLES[3][0].2.iter().map(|&p| ("Shadows", "guard", p)).collect();
    assert_eq!(perk_value(&wary.chars[r], "guard"), 6.0);
}

#[test]
fn a_small_world_still_fosters_and_chooses_paths() {
    // a world grown from its own start, small and short: someone is fostered and someone has chosen a later path first
    let st = grow(5, 120, 68, 120);
    assert!(st.chars.iter().any(|c| c.fostered != NONE), "no one was fostered in 120 years");
    assert!(st.chars.iter().any(|c| c.education.is_some_and(|e| c.perk_list.first().is_some_and(|p| p.0 != LIFESTYLES[e.0][0].0))), "every first path is the table's first");
    st.check_invariants().unwrap();
}
