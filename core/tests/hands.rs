//! The acts of the played (`acts`): each one done through `order_act`, as an agent's orders are, and what it changes
//! in the world checked where the world keeps it.

use _core::engine::seed_state;
use _core::people::NONE;
use _core::state::State;
use serde_json::{json, Map, Value};

fn world(seed: u64, years: i64) -> State {
    let (s, i) = seed_state(seed);
    let mut st = State::new_world(120, 68, s, i);
    st.run_years(years);
    st
}

fn args(v: Value) -> Map<String, Value> { v.as_object().unwrap().clone() }

/// A realm that stands, with a ruler and at least two towns.
fn a_realm(st: &State) -> usize {
    (0..st.realms.len()).find(|&k| st.active(k) && st.capital_of(k) != NONE && st.alive_towns_of(k).len() >= 2
        && st.realms[k].ruler != NONE && st.chars[st.realms[k].ruler].alive).unwrap()
}

/// A person made by hand in realm `k` and played. `strong` is a sorceress of the eighth circle and more; otherwise
/// a gifted, learned courtier of no great strength.
fn person(st: &mut State, k: usize, strong: bool, home: Option<usize>) -> usize {
    let mut a = if strong {
        json!({"name": "Vaelith", "people": 1, "female": true, "age": 140, "realm": k, "cls": "Wizard", "level": 90, "talent": 9,
               "classes": [["Wizard", 60], ["Archmage", 30]], "attrs": {"dip": 12, "mar": 6, "ste": 8, "intr": 18, "lrn": 22, "lore": 22},
               "genetic": ["genius", "artistic"], "personality": ["ambitious", "diligent", "deceitful"]})
    } else {
        json!({"name": "Mirel", "people": 0, "female": false, "age": 30, "realm": k, "cls": "Bard", "level": 8, "talent": 2,
               "attrs": {"dip": 16, "mar": 6, "ste": 8, "intr": 10, "lrn": 18, "lore": 18}, "genetic": ["genius"], "personality": ["diligent", "gregarious"]})
    };
    if let Some(t) = home { a["home"] = json!(t); }
    let c: usize = st.god_act("create_character", &args(a)).unwrap().parse().unwrap();
    st.order_act("take", &args(json!({"c": c, "seat": "Tester"}))).unwrap();
    st.chars[c].gold = 2000.0;
    c
}

fn act(st: &mut State, c: usize, what: &str, mut a: Value) -> Result<String, String> {
    a["c"] = json!(c);
    st.order_act(what, &args(a))
}

/// Grown, living people of realm `k` other than `c`, the most renowned first.
fn others(st: &State, k: usize, c: usize) -> Vec<usize> {
    let y = st.year;
    let mut v: Vec<usize> = st.living.iter().copied().filter(|&x| x != c && st.chars[x].alive && st.chars[x].realm == k && st.chars[x].adult(y)).collect();
    v.sort_by(|&a, &b| st.chars[b].renown.total_cmp(&st.chars[a].renown).then(a.cmp(&b)));
    v
}

#[test]
fn a_year_holds_three_acts_and_a_refusal_costs_none() {
    let mut st = world(3, 60);
    let k = a_realm(&st);
    let c = person(&mut st, k, false, None);
    let o = others(&st, k, c)[0];
    assert_eq!(st.acts_left(c), 3);
    // refused: nobody of that name; too much gold; an unknown seat
    assert!(act(&mut st, c, "befriend", json!({"whom": "Nobody Ofthatname"})).is_err());
    assert!(act(&mut st, c, "gift", json!({"whom": o, "gold": 1e9})).is_err());
    assert!(act(&mut st, c, "petition", json!({"seat": "jester"})).is_err());
    assert_eq!(st.acts_left(c), 3, "a refusal used time");
    for _ in 0..3 { act(&mut st, c, "gift", json!({"whom": o, "gold": 1})).unwrap(); }
    assert_eq!(st.acts_left(c), 0);
    let e = act(&mut st, c, "gift", json!({"whom": o, "gold": 1})).unwrap_err();
    assert!(e.contains("all a year holds"), "{e}");
    // a free act still goes
    act(&mut st, c, "rival", json!({"whom": o})).unwrap();
    st.run_years(1);
    assert_eq!(st.acts_left(c), 3, "a new year did not bring new time");
}

#[test]
fn names_find_people_towns_and_faiths() {
    let mut st = world(3, 60);
    let k = a_realm(&st);
    let c = person(&mut st, k, false, None);
    let r = st.realms[k].ruler;
    let name = st.chars[r].name.clone();
    // the ruler is the one of that name the courtier has most to do with
    assert_eq!(st.person_named(c, &name), Some(r));
    assert_eq!(st.person_named(c, &st.who(r)), Some(r));
    let cap = st.capital_of(k);
    assert_eq!(st.town_named(c, &st.towns[cap].name.to_uppercase()), Some(cap));
    let f = st.chars[c].religion;
    assert_eq!(st.faith_named(&st.religions[f].name.clone()), Some(f));
    // and an act may name them
    let t = act(&mut st, c, "gift", json!({"whom": name, "gold": 5})).unwrap();
    assert!(t.contains("gives") && t.contains("5 gold"), "{t}");
}

#[test]
fn friendship_love_and_marriage_are_the_worlds_own() {
    let mut st = world(4, 60);
    let k = a_realm(&st);
    let c = person(&mut st, k, false, None);
    st.chars[c].orientation = 2;
    let y = st.year;
    let mut friend = None;
    let mut wed = None;
    let mut c = c;
    for _ in 0..40 {
        // one who dies in the years of asking (seed 4's newcomer under rules 43 did in their second) is followed by
        // another newcomer, who begins again
        if !st.chars[c].alive {
            c = person(&mut st, k, false, None);
            st.chars[c].orientation = 2;
            (friend, wed) = (None, None);
        }
        // friendship with the court, and a match among the unwed who could love a man
        let people = others(&st, k, c);
        if friend.is_none() {
            for &o in people.iter().take(2) {
                let was = st.opinion(o, c);
                let _ = act(&mut st, c, "befriend", json!({"whom": o}));
                if st.chars[c].relations.iter().any(|r| r.0 == o && r.1) {
                    // a friendship is the two of them's, and counts in what the friend thinks of them. Asked now, as it
                    // is won: friends may drift apart in the years of courting that follow, which is the world's own
                    // (until rules 46 it was asked after the wedding, and held where the friendship outlasted the wait)
                    assert!(st.chars[o].relations.iter().any(|r| r.0 == c && r.1), "friendship is one-sided");
                    let now = st.opinion(o, c);
                    assert!(now >= (was + _core::opinion::TIE_WEIGHT).min(100.0) - 0.5, "a friend's opinion does not count the friendship: {was} before it, {now} with it");
                    friend = Some(o);
                    break;
                }
            }
        }
        if wed.is_none() {
            // up to three of them a year, as one asks more than one when the first will not have him (under rules 43 the
            // first in seed 4's court turned him down for forty years)
            let cands: Vec<usize> = people.iter().copied().filter(|&o| { let x = &st.chars[o]; (x.spouse == NONE || !st.chars[x.spouse].alive) && x.age(st.year) as f64 >= _core::tables::ADULT[x.people]
                && (x.orientation == 2 || (x.orientation == 0 && x.female) || (x.orientation == 1 && !x.female)) && !st.close_kin(c, o) }).take(3).collect();
            for o in cands {
                let _ = act(&mut st, c, "court", json!({"whom": o}));
                let _ = act(&mut st, c, "marry", json!({"whom": o}));
                if st.chars[c].spouse == o { wed = Some(o); break; }
            }
        }
        if friend.is_some() && wed.is_some() { break; }
        st.run_years(1);
    }
    friend.expect("no friend in forty years of trying");
    let w = wed.expect("no marriage in forty years of asking");
    assert_eq!(st.chars[w].spouse, c);
    assert!(st.year - y < 40);
}

#[test]
fn travel_to_another_realm_makes_a_subject_of_it() {
    let mut st = world(5, 80);
    let k = a_realm(&st);
    let c = person(&mut st, k, false, None);
    let home = st.chars[c].home;
    let land = st.towns[home].landmass;
    let t = st.towns.iter().find(|t| t.alive && t.realm != k && t.landmass == land && st.active(t.realm)).map(|t| t.id).expect("no foreign town on the land");
    let tn = st.towns[t].name.clone();
    let to = st.towns[t].realm;
    st.realms[k].council[1] = c;
    let said = act(&mut st, c, "travel", json!({"to": tn})).unwrap();
    assert!(said.contains("subject"), "{said}");
    assert_eq!(st.chars[c].home, t);
    assert_eq!(st.chars[c].realm, to);
    assert_ne!(st.realms[k].council[1], c, "kept a seat at the court they left");
    st.run_years(5);
    assert!(st.chars[c].alive);
}

#[test]
fn a_book_written_is_a_work_of_the_world() {
    // books need writing, which the small worlds' peoples come to in their third century: the first of seeds 8 to 15
    // with a realm that has it at 300 (seed 8 under rules 29; its history is another under rules 30)
    let writing = |st: &State| (0..st.realms.len()).find(|&k| st.active(k) && st.capital_of(k) != NONE && st.cultures[st.realms[k].people].era >= 1 && st.alive_towns_of(k).len() >= 2);
    let (mut st, k) = (8u64..=15).map(|seed| world(seed, 300)).find_map(|st| writing(&st).map(|k| (st, k))).expect("no realm with writing in eight worlds");
    let p = st.realms[k].people;
    let c = person(&mut st, k, true, None);
    st.chars[c].people = p;
    act(&mut st, c, "write", json!({"form": "philosophy", "field": "alchemy", "title": "Of the Nine Circles", "about": "the circles of sorcery, and what lies between them"})).unwrap();
    assert!(st.hand_view(c)["around"]["pursuit"]["need"].as_f64().unwrap() > 1.0);
    // looked at in the year it is finished: a town that falls later takes its copy with it
    let mut seen = false;
    for _ in 0..4 {
        st.run_years(1);
        // the work the order asked for: the writer may make others meanwhile (a lay for a passing)
        let Some(w) = st.works.iter().find(|w| w.maker == c && w.kind == "philosophy") else { continue };
        assert_eq!(w.title, "Of the Nine Circles");
        assert_eq!(w.kind, "philosophy");
        assert_eq!(w.field, "alchemy");
        assert_eq!(w.subject, "the circles of sorcery, and what lies between them");
        assert!(!w.copies.is_empty(), "a book with no copy is read nowhere");
        seen = true;
        break;
    }
    assert!(seen, "no work after four years");
    assert!(st.hands[&c].pursuit.is_none());
}

#[test]
fn study_can_raise_the_circle() {
    let mut st = world(7, 60);
    let k = a_realm(&st);
    // a mage whose gift lags their training: study can deepen the gift, and the circle rises with it
    let a = json!({"name": "Orrin", "people": 0, "female": false, "age": 40, "realm": k, "cls": "Wizard", "level": 45, "talent": 3,
                   "attrs": {"lrn": 22, "lore": 22}, "genetic": ["genius"], "personality": ["diligent"]});
    let c: usize = st.god_act("create_character", &args(a)).unwrap().parse().unwrap();
    st.order_act("take", &args(json!({"c": c, "seat": "Tester"}))).unwrap();
    let before = st.tier(&st.chars[c]);
    let mut rose = false;
    for _ in 0..60 {
        if st.hands[&c].pursuit.is_none() { act(&mut st, c, "research", json!({"aim": "the folding of the ninth circle"})).unwrap(); }
        st.run_years(1);
        if st.tier(&st.chars[c]) > before { rose = true; break; }
    }
    assert!(rose, "sixty years of study and the circle never rose (talent {})", st.chars[c].talent);
}

#[test]
fn a_murder_by_the_strong_kills_and_may_be_seen() {
    let mut st = world(8, 60);
    let k = a_realm(&st);
    let c = person(&mut st, k, true, None);
    act(&mut st, c, "stance", json!({"stance": "fight"})).unwrap();
    let y = st.year;
    let victims: Vec<usize> = st.living.iter().copied().filter(|&o| o != c && st.chars[o].alive && st.chars[o].adult(y) && st.cr(&st.chars[o], true) < 50.0
        && st.realm_ruled_by(o).is_none() && !st.realms.iter().any(|r| r.council.contains(&o))).take(10).collect();
    assert!(victims.len() >= 5);
    let (mut dead, mut tried) = (0, 0);
    for v in victims {
        if tried == 5 { break; }
        if tried == 3 && st.year == y { st.run_years(1); }
        // one who died in the year between is passed over
        if !st.chars[v].alive { continue; }
        tried += 1;
        let t = act(&mut st, c, "murder", json!({"whom": v})).unwrap();
        if !st.chars[v].alive { dead += 1; assert_eq!(st.chars[v].cause.as_deref(), Some("was murdered"), "{t}"); }
    }
    assert_eq!(tried, 5, "fewer than five of the weak lived to be tried");
    assert!(dead >= 4, "the strong could not kill the weak: {dead} of 5");
    assert!(st.chars[c].alive, "the strong were put to death");
}

#[test]
fn the_strong_seize_a_town_and_rule_it() {
    let mut st = world(9, 60);
    let k = a_realm(&st);
    let cap = st.capital_of(k);
    let t = st.alive_towns_of(k).into_iter().find(|&t| t != cap).unwrap();
    let c = person(&mut st, k, true, Some(t));
    let tn = st.towns[t].name.clone();
    let realms = st.realms.len();
    let said = act(&mut st, c, "seize", json!({"as": "Thornmarch"})).unwrap();
    assert!(said.contains("takes"), "{said}");
    assert_eq!(st.realms.len(), realms + 1);
    let n = st.towns[t].realm;
    assert_eq!(st.realms[n].name, "the Thornmarch");
    assert_eq!(st.realm_ruled_by(c), Some(n));
    assert!(st.relation[k][n] < -50.0);
    assert!(st.hand_view(c)["ruler_view"].is_object(), "the new ruler sees no realm to rule");
    st.run_years(20);
    let _ = tn;
}

#[test]
fn the_strong_take_a_throne() {
    let mut st = world(10, 60);
    let k = a_realm(&st);
    let c = person(&mut st, k, true, None);
    let r = st.realms[k].ruler;
    let said = act(&mut st, c, "usurp", json!({})).unwrap();
    assert!(said.contains("crowned"), "{said}");
    assert_eq!(st.realm_ruled_by(c), Some(k));
    assert_ne!(st.realms[k].ruler, r);
    st.run_years(10);
}

#[test]
fn a_seat_on_the_council_may_be_asked_for() {
    let mut st = world(11, 60);
    let k = a_realm(&st);
    let c = person(&mut st, k, true, None);
    let r = st.realms[k].ruler;
    let mut got = false;
    for _ in 0..20 {
        st.chars[r].memories.push((c, "gave me gifts", 50.0, 0.0, st.year));
        let _ = act(&mut st, c, "petition", json!({"seat": "court mage"}));
        if st.realms[k].council[3] == c { got = true; break; }
        st.run_years(1);
    }
    assert!(got, "twenty years of asking, and no seat");
    assert!(st.hand_view(c)["offices"]["now"].as_array().unwrap().iter().any(|s| s.as_str().unwrap().starts_with("court mage")));
    act(&mut st, c, "resign", json!({"seat": "court mage"})).unwrap();
    assert_ne!(st.realms[k].council[3], c);
}

#[test]
fn things_may_be_forged_given_bought_and_won() {
    let mut st = world(12, 80);
    let k = a_realm(&st);
    let c = person(&mut st, k, true, None);
    // someone who bears a thing: the strong may win it in a challenge
    let bearer = st.living.iter().copied().find(|&x| st.chars[x].alive && x != c && !st.chars[x].items.is_empty() && st.cr(&st.chars[x], true) < st.cr(&st.chars[c], true) / 10.0
        && st.chars[x].adult(st.year) && !st.chars[x].has_trait("craven"));
    if let Some(b) = bearer {
        let it = st.chars[b].items[0];
        let t = act(&mut st, c, "seek", json!({"thing": it, "how": "challenge"})).unwrap();
        assert!(st.chars[c].items.contains(&it) && !st.chars[b].items.contains(&it), "{t}");
        // and given away, to someone with room to bear it (one who bears four better things sends it to the treasury)
        let o = others(&st, k, c).into_iter().find(|&x| st.chars[x].items.len() < 4).expect("no one of the realm with room to bear a gift");
        act(&mut st, c, "give", json!({"thing": it, "whom": o})).unwrap();
        assert!(st.chars[o].items.contains(&it) && !st.chars[c].items.contains(&it));
    }
    // a smith forges
    st.chars[c].skills[_core::power::skill_ix("Smithing")] = 60.0;
    let n = st.chars[c].items.len();
    act(&mut st, c, "forge", json!({})).unwrap();
    assert!(st.chars[c].items.len() > n || st.chars[c].items.len() == 4);
}

#[test]
fn a_hero_goes_after_the_beast_they_name() {
    let mut st = world(13, 80);
    let k = a_realm(&st);
    let c = person(&mut st, k, true, None);
    act(&mut st, c, "road", json!({})).unwrap();
    let v = st.hand_view(c);
    let Some(b) = v["around"]["beasts"].as_array().unwrap().iter().find(|b| b["kind"] != "calamity") else { return };
    let id = b["id"].as_u64().unwrap() as usize;
    let name = b["name"].as_str().unwrap().to_string();
    act(&mut st, c, "hunt", json!({"beast": name})).unwrap();
    assert_eq!(st.hands[&c].target, Some((0, id)));
    let hp = st.monsters[id].power;
    st.run_years(1);
    assert!(!st.monsters[id].alive || st.monsters[id].power < hp, "the beast named was not hunted");
}

#[test]
fn the_same_acts_on_two_worlds_of_one_seed_leave_the_same_world() {
    let run = || {
        let mut st = world(14, 50);
        let k = a_realm(&st);
        let c = person(&mut st, k, true, None);
        let o = others(&st, k, c)[0];
        for y in 0..12 {
            let _ = act(&mut st, c, "befriend", json!({"whom": o}));
            let r = st.realms[k].ruler;
            let _ = act(&mut st, c, "slander", json!({"whom": r}));
            if y == 0 { act(&mut st, c, "write", json!({"form": "song", "title": "The Song of the Grey Road"})).unwrap(); }
            if y == 3 { let _ = act(&mut st, c, "duel", json!({"whom": o})); }
            st.run_years(1);
        }
        st.to_snapshot("t")
    };
    assert!(run() == run(), "the same acts left two different worlds");
}

#[test]
fn a_played_person_sees_the_world_around_them() {
    let mut st = world(15, 80);
    let k = a_realm(&st);
    let c = person(&mut st, k, true, None);
    let v = st.hand_view(c);
    let a = &v["around"];
    for key in ["people", "beasts", "ruins", "relics", "market", "carried", "towns", "faiths", "council", "works", "acts"] { assert!(a[key].is_array(), "no {key}"); }
    assert!(a["people"].as_array().unwrap().iter().any(|p| p["roles"].as_array().unwrap().iter().any(|r| r.as_str().unwrap().starts_with("ruler of"))), "the ruler is not among those they know");
    assert_eq!(a["acts_left"], 3);
    assert_eq!(a["acts"].as_array().unwrap().len(), _core::acts::ACTS.len());
}
