//! Talk and requests (`talk`, `requests`): conversations composed from the grammar, approaches as speech checks, and
//! requests offered, taken, settled by the world and paid.

use _core::engine::seed_state;
use _core::people::NONE;
use _core::state::State;
use _core::talk::{grammar, TOPICS};
use serde_json::{json, Map, Value};

fn world(seed: u64, years: i64) -> State {
    let (s, i) = seed_state(seed);
    let mut st = State::new_world(120, 68, s, i);
    st.run_years(years);
    st
}

fn args(v: Value) -> Map<String, Value> { v.as_object().unwrap().clone() }

/// A played newcomer, and someone grown who lives in the same town.
fn pair(st: &mut State) -> (usize, usize) {
    let y = st.year;
    let k = (0..st.realms.len()).find(|&k| st.active(k) && st.capital_of(k) != NONE).unwrap();
    let t = st.capital_of(k);
    let a = json!({"name": "Tamsin", "people": 0, "female": true, "age": 30, "realm": k, "cls": "Bard", "level": 12, "home": t,
                   "attrs": {"dip": 16, "intr": 14, "lrn": 14}});
    let c: usize = st.god_act("create_character", &args(a)).unwrap().parse().unwrap();
    st.order_act("take", &args(json!({"c": c, "seat": "T"}))).unwrap();
    st.chars[c].gold = 1000.0;
    let o = st.living.iter().copied().find(|&o| o != c && st.chars[o].alive && st.chars[o].home == t && st.chars[o].adult(y)).expect("no one in town");
    (c, o)
}

fn talk(st: &mut State, c: usize, mut a: Value) -> Result<String, String> {
    a["c"] = json!(c);
    st.order_act("talk", &args(a))
}

#[test]
fn the_grammar_reads_whole_and_says_millions_of_lines() {
    let g = grammar();
    let p = g.problems();
    assert!(p.is_empty(), "{} problems, the first: {:?}", p.len(), &p[..p.len().min(10)]);
    let census = g.census();
    eprintln!("talk grammar: {} fragments in {} sections of {} symbols compose {} distinct lines", census.fragments, census.sections, census.symbols, census.lines);
    assert!(census.fragments >= 6000, "only {} fragments", census.fragments);
    assert!(census.lines >= 2_000_000, "only {} lines", census.lines);
    for t in TOPICS.iter().map(|t| t.0).filter(|t| !["need", "quest"].contains(t)) {
        assert!(g.count(&format!("say.topic.{t}")) >= 1000, "the topic {t} says only {} lines", g.count(&format!("say.topic.{t}")));
    }
}

#[test]
fn a_conversation_is_spoken_and_remembered() {
    let mut st = world(51, 80);
    let (c, o) = pair(&mut st);
    let on = st.chars[o].name.clone();
    let t = talk(&mut st, c, json!({"whom": o})).unwrap();
    assert!(t.contains(&format!("{on}: \"")), "{t}");
    let (last, used, topic) = { let h = &st.hands[&c]; (h.talked.last().map(|x| x.0), h.talks_used, h.talked.last().unwrap().2.clone()) };
    assert_eq!(last, Some(o));
    assert_eq!(used, 1);
    // talking costs no undertaking
    assert_eq!(st.acts_left(c), 3);
    // the same talk again reads differently, and draws on what was said before
    let again = talk(&mut st, c, json!({"whom": o, "about": topic})).unwrap();
    assert_ne!(t, again);
    // and a year holds only so many
    for _ in 0..10 { let _ = talk(&mut st, c, json!({"whom": o, "about": "weather"})); }
    assert!(talk(&mut st, c, json!({"whom": o})).unwrap_err().contains("talked enough"));
}

#[test]
fn an_approach_is_a_check_and_moves_the_heart() {
    let mut st = world(52, 80);
    let (c, o) = pair(&mut st);
    let before = st.opinion(o, c);
    let mut said = String::new();
    for ap in ["persuade", "flatter", "comfort", "threaten"] {
        said = talk(&mut st, c, json!({"whom": o, "about": "town", "approach": ap})).unwrap();
    }
    assert!(said.contains("Tamsin"), "{said}");
    assert_ne!(st.opinion(o, c), before, "four approaches and their heart never moved");
    assert!(talk(&mut st, c, json!({"whom": o, "approach": "sing"})).unwrap_err().contains("unknown approach"));
    assert!(talk(&mut st, c, json!({"whom": o, "approach": "bribe"})).unwrap_err().contains("gold"));
}

#[test]
fn a_request_is_offered_taken_done_and_paid() {
    let mut st = world(53, 80);
    let (c, o) = pair(&mut st);
    let t = st.chars[o].home;
    st.towns[t].famine = 5.0;
    st.chars[o].gold = 500.0;
    assert_eq!(st.needs_of(o).first().map(|n| n.kind), Some("relieve"), "a starving town is not their first need");
    let offer = talk(&mut st, c, json!({"whom": o, "about": "their trouble"})).unwrap();
    assert!(offer.contains("Reply accept"), "{offer}");
    let r = st.requests.iter().position(|r| r.giver == o && r.taker == c).unwrap();
    assert_eq!(st.requests[r].state, 0);
    talk(&mut st, c, json!({"whom": o, "reply": "accept"})).unwrap();
    assert_eq!(st.requests[r].state, 1);
    assert!(st.hand_view(c)["requests"]["taken"].as_array().unwrap().iter().any(|q| q["marker"]["go_to"].is_string()));
    // the town fed with gold: done, and the marker turns back to the one who asked
    let need = st.requests[r].amount;
    st.order_act("donate", &args(json!({"c": c, "gold": need}))).unwrap();
    assert_eq!(st.requests[r].state, 2, "a town fed and the request not done");
    let gold = st.chars[c].gold;
    let paid = talk(&mut st, c, json!({"whom": o})).unwrap();
    assert_eq!(st.requests[r].state, 3, "{paid}");
    assert!(st.chars[c].gold > gold || st.requests[r].reward == 0.0, "no pay");
    assert!(st.chars[o].memories.iter().any(|m| m.0 == c && m.1 == "did me a great service"));
}

#[test]
fn answering_a_request_costs_no_breath_and_one_is_offered_at_a_time() {
    let mut st = world(59, 80);
    let (c, o) = pair(&mut st);
    let t = st.chars[o].home;
    st.towns[t].famine = 5.0;
    st.chars[o].gold = 500.0;
    talk(&mut st, c, json!({"whom": o, "about": "trouble"})).unwrap();
    let again = talk(&mut st, c, json!({"whom": o, "about": "trouble"})).unwrap();
    assert!(again.contains("still waits for an answer"), "{again}");
    assert_eq!(st.requests.iter().filter(|r| r.giver == o && r.taker == c).count(), 1, "a second request offered beside the first");
    // the year's talk spent, answering still goes
    while talk(&mut st, c, json!({"whom": o, "about": "weather"})).is_ok() {}
    let h = talk(&mut st, c, json!({"whom": o, "reply": "haggle"})).unwrap();
    assert!(h.contains("The terms stand at"), "{h}");
    let twice = talk(&mut st, c, json!({"whom": o, "reply": "haggle"})).unwrap();
    assert!(twice.contains("will not haggle twice"), "{twice}");
    talk(&mut st, c, json!({"whom": o, "reply": "accept"})).unwrap();
    let r = st.requests.iter().position(|r| r.giver == o && r.taker == c).unwrap();
    assert_eq!(st.requests[r].state, 1);
    // a talk of something else, next year, is that talk, not a question after the request
    st.year += 1;
    let other = talk(&mut st, c, json!({"whom": o, "about": "weather"})).unwrap();
    assert!(!other.contains("Still to do"), "{other}");
    let asked = talk(&mut st, c, json!({"whom": o, "about": "trouble"})).unwrap();
    assert!(asked.contains("Still to do"), "{asked}");
}

#[test]
fn a_request_not_done_in_time_fails_and_one_that_passed_by_itself_is_void() {
    let mut st = world(54, 80);
    let (c, o) = pair(&mut st);
    let t = st.chars[o].home;
    st.towns[t].famine = 5.0;
    talk(&mut st, c, json!({"whom": o, "about": "trouble"})).unwrap();
    talk(&mut st, c, json!({"whom": o, "reply": "accept"})).unwrap();
    let r = st.requests.iter().position(|r| r.giver == o && r.taker == c).unwrap();
    assert!(st.requests[r].due > st.year, "a request taken without a deadline ahead");
    // the deadline passes with the town still starving
    st.requests[r].due = st.year - 1;
    st.check_requests(None);
    assert_eq!(st.requests[r].state, 4);
    assert!(st.chars[o].memories.iter().any(|m| m.0 == c && m.1 == "failed what I asked of them"));
    // a second asker, whose famine ends with the harvest before the taker lifts a finger: void, and no grudge
    let mut st = world(54, 80);
    let (c, o) = pair(&mut st);
    let t = st.chars[o].home;
    st.towns[t].famine = 5.0;
    talk(&mut st, c, json!({"whom": o, "about": "trouble"})).unwrap();
    talk(&mut st, c, json!({"whom": o, "reply": "accept"})).unwrap();
    let r = st.requests.iter().position(|r| r.giver == o && r.taker == c).unwrap();
    st.towns[t].famine = 0.0;
    st.check_requests(None);
    assert_eq!(st.requests[r].state, 5, "{}", st.requests[r].note);
    assert!(st.requests[r].note.contains("passed before help came"));
    assert!(!st.chars[o].memories.iter().any(|m| m.0 == c && m.1 == "failed what I asked of them"));
}

#[test]
fn what_a_speaker_does_not_know_they_send_you_to_someone_who_does() {
    // across a few worlds, a townsperson who knows nothing of the realm's plots, in a realm with a spymaster
    let mut tried = 0;
    for seed in 55..70 {
        let mut st = world(seed, 120);
        let (c, _) = pair(&mut st);
        let t = st.chars[c].home;
        let k = st.towns[t].realm;
        let spy = st.realms[k].council[2];
        if spy == NONE || spy == c || !st.chars[spy].alive { continue; }
        let y = st.year;
        let Some(o) = st.living.iter().copied().find(|&o| o != c && o != spy && st.chars[o].alive && st.chars[o].home == t && st.chars[o].adult(y)
            && st.chars[o].realm == k && !st.knows_about(o, "plots")) else { continue };
        tried += 1;
        let said = talk(&mut st, c, json!({"whom": o, "about": "plots"})).unwrap();
        let spy_name = st.chars[spy].name.clone();
        assert!(st.hands[&c].hooks.iter().any(|h| h.0 == spy), "no lead to the spymaster {spy_name}: {said}");
        assert!(said.contains(&spy_name), "the referral does not name them: {said}");
        // and asked again, they do not send you there twice
        let again = talk(&mut st, c, json!({"whom": o, "about": "plots"})).unwrap();
        assert_eq!(st.hands[&c].hooks.iter().filter(|h| h.0 == spy).count(), 1, "{again}");
        if tried >= 3 { break; }
    }
    assert!(tried > 0, "no world had a spymaster and a townsperson who knew nothing of plots");
}

#[test]
fn the_same_talk_on_two_worlds_reads_the_same() {
    let run = || {
        let mut st = world(56, 60);
        let (c, o) = pair(&mut st);
        let mut out = vec![];
        for (about, ap) in [("weather", "ask"), ("town", "persuade"), ("their trouble", "ask"), ("ruler", "probe")] {
            out.push(talk(&mut st, c, json!({"whom": o, "about": about, "approach": ap})).unwrap_or_default());
        }
        st.run_years(2);
        (out, st.to_snapshot("t"))
    };
    assert!(run() == run());
}

#[test]
fn many_distinct_lines_are_said_in_a_living_world() {
    // the honest count: lines actually composed for real people about real topics in a grown world, without repeats
    let mut st = world(57, 150);
    let (c, _) = pair(&mut st);
    let g = grammar();
    let mut seen = std::collections::HashSet::new();
    let mut said = 0usize;
    let mut by_topic: std::collections::BTreeMap<&str, (usize, std::collections::HashMap<String, usize>)> = Default::default();
    let people: Vec<usize> = st.living.iter().copied().filter(|&p| p != c && st.chars[p].alive && st.chars[p].adult(st.year)).take(400).collect();
    for &p in &people {
        for (i, t) in TOPICS.iter().enumerate() {
            let mut x = st.talk_ctx(p, c, i as u64);
            if !st.topic_facts(p, c, t.0, &mut x) { continue; }
            for salt in 0..3u64 {
                if let Some(l) = g.expand(&format!("say.topic.{}", t.0), &x, salt) {
                    said += 1;
                    let e = by_topic.entry(t.0).or_default();
                    e.0 += 1;
                    *e.1.entry(l.clone()).or_default() += 1;
                    seen.insert(l);
                }
            }
        }
    }
    eprintln!("in a world of year {}: {said} lines said by {} people, {} distinct", st.year, people.len(), seen.len());
    let mut worst: Vec<(&str, usize, usize)> = by_topic.iter().map(|(t, (n, m))| (*t, *n, m.len())).collect();
    worst.sort_by(|a, b| (a.2 as f64 / a.1 as f64).total_cmp(&(b.2 as f64 / b.1 as f64)));
    for (t, n, d) in worst.iter().take(8) {
        let top = by_topic[t].1.iter().max_by_key(|e| e.1).map(|e| format!("{}x {}", e.1, e.0)).unwrap_or_default();
        eprintln!("  {t}: {d} distinct of {n}; most said: {top}");
    }
    assert!(seen.len() as f64 >= said as f64 * 0.95, "repetition: {} distinct of {said}", seen.len());
    assert!(seen.len() >= 10_000, "only {} distinct lines", seen.len());
}

/// Prints a run of conversations to read: `cargo test --release -p ageforge_core --test talk show -- --ignored --nocapture`.
#[test]
#[ignore]
fn show_conversations() {
    let mut st = world(58, 120);
    let (c, o) = pair(&mut st);
    let t = st.chars[o].home;
    let p2 = st.living.iter().copied().find(|&p| p != c && p != o && st.chars[p].alive && st.chars[p].home == t && st.chars[p].adult(st.year)).unwrap();
    for (whom, a) in [(o, json!({})), (o, json!({"about": "ruler", "approach": "probe"})), (o, json!({"about": "war"})), (o, json!({"about": "war"})),
                      (p2, json!({"about": "beast", "approach": "flatter"})), (p2, json!({"about": "plots"})), (p2, json!({"about": "magic", "approach": "threaten"}))] {
        let mut a = a;
        a["whom"] = json!(whom);
        println!("> {a}\n{}\n", talk(&mut st, c, a.clone()).unwrap_or_else(|e| format!("(refused: {e})")));
    }
    st.towns[t].famine = 5.0;
    st.chars[o].gold = 400.0;
    for a in [json!({"about": "trouble"}), json!({"reply": "haggle"}), json!({"reply": "accept"})] {
        let mut a = a;
        a["whom"] = json!(o);
        println!("> {a}\n{}\n", talk(&mut st, c, a.clone()).unwrap_or_else(|e| format!("(refused: {e})")));
    }
    if let Some(r) = st.requests.iter().find(|r| r.taker == c && r.state == 1 && r.amount > 0.0).map(|r| r.amount) {
        st.order_act("donate", &args(json!({"c": c, "gold": r}))).unwrap();
        println!("> donate {r}\n{}\n", talk(&mut st, c, json!({"whom": o})).unwrap_or_else(|e| format!("(refused: {e})")));
    }
    println!("requests: {}\n", serde_json::to_string_pretty(&st.hand_view(c)["requests"]).unwrap());
    println!("talk hooks: {}\n", serde_json::to_string_pretty(&st.hand_view(c)["talk"]["leads"]).unwrap());
    for (cat, line) in [("war", "The marshal musters the levies"), ("people", "Sickness in the lower town"), ("economy", "Grain dear at market"), ("lives", "The old duke is dead")] {
        for l in st.overheard(c, &[(cat, line)]) { println!("overheard ({cat}): {l}"); }
    }
}
