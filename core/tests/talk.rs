//! Talk and requests (`talk`, `requests`): conversations composed from the grammar, approaches as speech checks, and
//! requests offered, taken, settled by the world and paid.

use _core::engine::seed_state;
use _core::hear::Ent;
use _core::people::NONE;
use _core::requests::Request;
use _core::sitting::MOST_EXCHANGES;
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
    // and a year holds only so many conversations: each a sitting, left or worn out
    let mut opened = 1;
    for _ in 0..40 {
        if st.sitting_with(c, o).is_some() { talk(&mut st, c, json!({"whom": o, "leave": true})).unwrap(); }
        match talk(&mut st, c, json!({"whom": o, "about": "weather"})) { Ok(_) => opened += 1, Err(e) => { assert!(e.contains("talked enough"), "{e}"); break; } }
    }
    assert_eq!(opened, 8, "a year held {opened} conversations");
}

#[test]
fn a_conversation_goes_back_and_forth() {
    let mut st = world(61, 80);
    let (c, o) = pair(&mut st);
    let on = st.chars[o].name.clone();
    let first = talk(&mut st, c, json!({"whom": o, "words": "Good day to you."})).unwrap();
    assert_eq!(st.hands[&c].talks_used, 1);
    assert!(st.sitting_with(c, o).is_some(), "no conversation open after the first exchange: {first}");
    // going on with it costs nothing of the year, and no one is greeted twice
    let second = talk(&mut st, c, json!({"whom": o, "about": "town"})).unwrap();
    assert_eq!(st.hands[&c].talks_used, 1, "the second exchange cost a conversation: {second}");
    assert!(second.contains(&format!("{on}: \"")), "{second}");
    assert_eq!(st.sitting_with(c, o).map(|s| s.turns), Some(2));
    // taking one's leave ends it, at no cost
    let bye = talk(&mut st, c, json!({"whom": o, "words": "Farewell, and my thanks."})).unwrap();
    assert!(st.sitting_with(c, o).is_none(), "{bye}");
    assert_eq!(st.hands[&c].talks_used, 1);
    assert!(talk(&mut st, c, json!({"whom": o, "leave": true})).is_err(), "a leave taken of no conversation");
    // talked to without end, they end it themselves, within the most a sitting holds
    talk(&mut st, c, json!({"whom": o, "about": "weather"})).unwrap();
    let mut n = 1;
    let mut last = String::new();
    while st.sitting_with(c, o).is_some() && n < 20 { last = talk(&mut st, c, json!({"whom": o, "about": "weather"})).unwrap(); n += 1; }
    assert!(st.sitting_with(c, o).is_none() && n <= MOST_EXCHANGES as usize, "{n} exchanges: {last}");
    assert_eq!(st.hands[&c].talks_used, 2);
}

#[test]
fn a_question_asked_back_is_answered_and_weighed() {
    let mut st = world(62, 80);
    let (c, o) = pair(&mut st);
    talk(&mut st, c, json!({"whom": o})).unwrap();
    let ask = |st: &mut State, k: &'static str| { let s = st.hands.get_mut(&c).unwrap().sitting.as_mut().unwrap(); s.ask = Some(k); s.line = format!("({k}?)"); };
    // where do you come from? Their own town: a neighbour
    ask(&mut st, "whence");
    let home = st.towns[st.chars[o].home].name.clone();
    let said = talk(&mut st, c, json!({"whom": o, "words": format!("I come from {home}, the same as you.")})).unwrap();
    assert!(st.chars[o].memories.iter().any(|m| m.0 == c && m.1 == "is a neighbour"), "{said}");
    assert!(st.sitting_with(c, o).is_none_or(|s| s.ask != Some("whence")), "the question still waits after it was answered");
    // who are you? A name given
    ask(&mut st, "name");
    let said = talk(&mut st, c, json!({"whom": o, "words": "I am Tamsin, a singer of songs."})).unwrap();
    assert!(st.chars[o].memories.iter().any(|m| m.0 == c && m.1 == "told me their name"), "{said}");
    // would you hear my trouble? Yes: and it is told, as a request
    if st.needs_of(o).iter().any(|n| n.urgency >= 1.0) {
        ask(&mut st, "help");
        let said = talk(&mut st, c, json!({"whom": o, "words": "Yes, tell me."})).unwrap();
        assert!(st.requests.iter().any(|r| r.giver == o && r.taker == c), "a yes to hearing their trouble brought none: {said}");
    }
}

#[test]
fn people_ask_back() {
    // across a town's people, named and townsfolk, a first and a second exchange each: how often, and what, they ask
    let mut st = world(63, 120);
    let (c, _) = pair(&mut st);
    let t = st.chars[c].home;
    let y = st.year;
    let mut whom: Vec<Value> = st.living.iter().copied().filter(|&p| p != c && st.chars[p].alive && st.chars[p].home == t && st.chars[p].adult(y)).map(|p| json!(p)).collect();
    whom.extend(st.folk_of(t).iter().filter(|f| f.met.is_none()).map(|f| json!(format!("{} the {}", f.name, f.trade))));
    let mut asks: std::collections::BTreeMap<&str, usize> = Default::default();
    let mut exchanges = 0;
    for w in whom.iter().take(40) {
        st.hands.get_mut(&c).unwrap().talks_used = 0;
        for words in ["Good day.", "And how do things stand with you?"] {
            if talk(&mut st, c, json!({"whom": w, "words": words})).is_err() { break; }
            exchanges += 1;
            if let Some(k) = st.sitting_of(c).and_then(|s| s.ask) { *asks.entry(k).or_default() += 1; }
        }
        if let Some(o) = st.sitting_of(c).map(|s| s.with) { let _ = talk(&mut st, c, json!({"whom": o, "leave": true})); }
    }
    let total: usize = asks.values().sum();
    eprintln!("{exchanges} exchanges, {total} questions asked back: {asks:?}");
    assert!(total * 5 >= exchanges, "only {total} questions in {exchanges} exchanges");
    assert!(asks.len() >= 4, "only {} kinds of question: {asks:?}", asks.len());
}

#[test]
fn what_is_said_is_heard() {
    let mut st = world(64, 100);
    let (c, o) = pair(&mut st);
    let h = st.hear(o, c, "Thank you, good sir. You are a fool, though.");
    assert!(h.acts.contains(&"thanks") && h.acts.contains(&"insult"), "{:?}", h.acts);
    assert_eq!(h.tone, -1);
    assert!(st.hear(o, c, "Please, if you would, tell me of the harvest.").tone > 0);
    // a beast by its name, asked after
    if let Some(m) = st.beasts.iter().copied().find(|&m| st.monsters[m].alive && !st.monsters[m].sea) {
        let name = st.monsters[m].name.clone();
        let h = st.hear(o, c, &format!("Where does {name} make its lair?"));
        // (of two beasts of one name, the nearer living one is meant)
        assert!(h.named.iter().any(|n| matches!(n.0, Ent::Beast(b) if st.monsters[b].name == name)), "{name}: {:?}", h.named);
        assert!(h.question && h.topics.contains(&"beast"));
        // a boast weighed against the world: it lives, so it was not slain (by anyone near enough to know)
        let h = st.hear(o, c, &format!("I slew {name} with my own hands."));
        assert!(h.acts.contains(&"boast") && h.claim.as_ref().is_some_and(|x| x.1 != "true"), "{:?}", h.claim);
    }
    // a town, as where one comes from
    let home = st.chars[o].home;
    let town = st.towns.iter().find(|t| t.alive && t.id != home).unwrap();
    let (tid, tname) = (town.id, town.name.clone());
    let h = st.hear(o, c, &format!("I hail from {tname}, far from here."));
    assert!(h.acts.contains(&"origin") && h.from.as_ref().is_some_and(|f| f.0 == Some(Ent::Town(tid))), "{:?}", h.from);
    // a name given, and one no one knows
    assert_eq!(st.hear(o, c, "I am Tamsin of the Long Road.").given.as_deref(), Some("Tamsin of the Long Road"));
    assert_eq!(st.hear(o, c, "Have you heard tell of Quillibrand?").unknown.as_deref(), Some("Quillibrand"));
    // yes, no, and neither
    assert_eq!(st.hear(o, c, "Aye, gladly.").yes, Some(true));
    assert_eq!(st.hear(o, c, "I'm afraid not.").yes, Some(false));
    assert_eq!(st.hear(o, c, "Perhaps; I am not sure.").yes, None);
    // and an idle sound means nothing
    let h = st.hear(o, c, "Hmm.");
    assert!(h.named.is_empty() && h.acts.is_empty() && h.topics.is_empty());
}

#[test]
fn naming_a_thing_turns_the_answer_to_it() {
    let mut st = world(65, 120);
    let (c, o) = pair(&mut st);
    let p = st.place_of(o).unwrap();
    let d = |st: &State, m: usize| _core::monsters::mdist(st.monsters[m].pos, p);
    let mut near: Vec<usize> = st.beasts.iter().copied().filter(|&m| st.monsters[m].alive && !st.monsters[m].sea && st.monsters[m].kind != "calamity" && d(&st, m) <= 110.0).collect();
    near.sort_by(|&a, &b| d(&st, a).total_cmp(&d(&st, b)));
    // not the nearest beast, but the one asked after
    if near.len() >= 2 {
        let m = near[1];
        let name = st.monsters[m].name.clone();
        let words = format!("What do you know of {name}?");
        let h = st.hear(o, c, &words);
        let (topic, focus) = st.topic_from_heard(o, c, &h);
        assert_eq!(topic, Some("beast"));
        assert_eq!(focus.as_ref().map(|f| f.0), Some(Ent::Beast(m)));
        let mut x = st.talk_ctx(o, c, 1);
        assert!(st.topic_facts_on(o, c, "beast", Some(Ent::Beast(m)), &mut x));
        assert_eq!(x.slots.get("beast"), Some(&name), "the talk is not of the beast asked after");
        let said = talk(&mut st, c, json!({"whom": o, "words": words})).unwrap();
        assert_eq!(st.hands[&c].talked.last().map(|t| t.2.as_str()), Some("beast"), "{said}");
    }
    // a town elsewhere: the talk turns to it
    let home = st.chars[o].home;
    let other = st.towns.iter().filter(|t| t.alive && t.id != home && t.landmass == st.towns[home].landmass).map(|t| t.id).next();
    if let Some(t) = other {
        let name = st.towns[t].name.clone();
        let h = st.hear(o, c, &format!("Have you been to {name}?"));
        assert_eq!(st.topic_from_heard(o, c, &h).0, Some("place"));
        let mut x = st.talk_ctx(o, c, 1);
        assert!(st.topic_facts_on(o, c, "place", Some(Ent::Town(t)), &mut x));
        assert_eq!(x.slots.get("place"), Some(&name));
    }
    // someone the speaker knows, by name
    let y = st.year;
    if let Some(q) = st.living.iter().copied().find(|&q| q != c && q != o && st.chars[q].alive && st.chars[q].home == home && st.chars[q].adult(y)) {
        let name = st.chars[q].name.clone();
        let h = st.hear(o, c, &format!("What do you make of {name}?"));
        assert!(h.named.iter().any(|n| n.0 == Ent::Person(q) || matches!(n.0, Ent::Person(_))), "{name}: {:?}", h.named);
    }
}

#[test]
fn a_town_is_full_of_people_and_meeting_one_leaves_the_dice_alone() {
    let mut st = world(66, 100);
    let (c, _) = pair(&mut st);
    let t = st.chars[c].home;
    let folk = st.folk_of(t);
    assert!(folk.len() >= 6, "only {} townsfolk", folk.len());
    assert_eq!(folk[0].trade, "innkeeper");
    assert_eq!(st.folk_of(t), folk, "the townsfolk are not the same when looked at twice");
    let people = st.hand_view(c)["talk"]["people"].as_array().unwrap().len();
    assert!(people >= folk.len(), "{people} people about");
    // the innkeeper met: one of the world's named now, and the world's dice as they were
    let dice = (st.rng.state, st.rng.inc);
    let n = st.living.len();
    let said = talk(&mut st, c, json!({"whom": "the innkeeper"})).unwrap();
    assert_eq!((st.rng.state, st.rng.inc), dice, "meeting someone drew on the world's dice");
    let o = st.living[n];
    assert_eq!(st.chars[o].trade, Some("innkeeper"));
    assert_eq!(st.chars[o].name, folk[0].name);
    assert_eq!(st.chars[o].home, t);
    assert!(said.contains(&folk[0].name), "{said}");
    assert_eq!(st.folk_of(t)[0].met, Some(o));
    // by name, the same person, in the same conversation
    talk(&mut st, c, json!({"whom": folk[0].name.clone(), "about": "rumours"})).unwrap();
    assert_eq!(st.living.len(), n + 1, "a second innkeeper was made");
    assert_eq!(st.sitting_of(c).map(|s| s.with), Some(o));
}

#[test]
fn troubles_are_of_many_kinds_and_shown_not_hinted() {
    let mut st = world(57, 150);
    let (c, _) = pair(&mut st);
    // the townsfolk of the realm's towns met, so they are counted too
    let k = st.chars[c].realm;
    for t in st.alive_towns_of(k).into_iter().take(6) {
        for f in st.folk_of(t).into_iter().filter(|f| f.met.is_none()) { let _ = st.folk_named(c, &f.name); }
    }
    let y = st.year;
    let mut kinds: std::collections::BTreeMap<&str, usize> = Default::default();
    let (mut all, mut with) = (0usize, 0usize);
    for &p in st.living.iter().filter(|&&p| p != c && st.chars[p].alive && st.chars[p].adult(y)) {
        all += 1;
        if let Some(n) = st.needs_of(p).into_iter().find(|n| n.urgency >= _core::requests::RAISED_AT) { with += 1; *kinds.entry(n.kind).or_default() += 1; }
    }
    let top = kinds.values().copied().max().unwrap_or(0);
    eprintln!("{with} of {all} people have a trouble to raise; first troubles by kind: {kinds:?}");
    assert!(kinds.len() >= 10, "only {} kinds of trouble: {kinds:?}", kinds.len());
    assert!((top as f64) <= with as f64 * 0.4, "one kind is {top} of {with}: {kinds:?}");
    assert!((with as f64) <= all as f64 * 0.75, "{with} of {all} have a trouble to raise with anyone");
    // the game's old hint is never said
    let (c2, o2) = pair(&mut st);
    for about in ["weather", "town", "war", "rumours"] {
        let t = talk(&mut st, c2, json!({"whom": o2, "about": about})).unwrap_or_default();
        assert!(!t.contains("ask them about their trouble"), "{t}");
    }
}

#[test]
fn new_troubles_are_settled_by_the_world() {
    let mut st = world(53, 80);
    let (c, o) = pair(&mut st);
    let y = st.year;
    let far = st.living.iter().copied().find(|&p| p != c && p != o && st.chars[p].alive && st.chars[p].adult(y) && st.chars[p].home != st.chars[o].home && st.chars[p].home != NONE).unwrap();
    let req = |st: &mut State, kind: &str, target: usize, tkind: u8, place: usize, amount: f64, state: u8| -> usize {
        let id = st.requests.len();
        st.requests.push(Request { id, kind: kind.into(), giver: o, taker: c, target, tkind, place, amount, reward: 5.0, offered: y, taken: y, due: y + 3, state, base: 0.0, note: String::new(), chain: NONE });
        id
    };
    // coin carried in trust: handed over when the request is taken, delivered by a gift
    st.chars[o].gold = 100.0;
    let far_home = st.chars[far].home;
    let r = req(&mut st, "deliver", far, 0, far_home, 20.0, 0);
    let before = st.chars[c].gold;
    talk(&mut st, c, json!({"whom": o, "reply": "accept"})).unwrap();
    assert_eq!(st.requests[r].state, 1);
    assert!(st.chars[c].gold >= before + 19.0, "the coin was not handed over");
    st.order_act("gift", &args(json!({"c": c, "whom": far, "gold": st.requests[r].amount}))).unwrap();
    assert_eq!(st.requests[r].state, 2, "{}", st.requests[r].note);
    // word brought of someone far off: done when they are spoken with
    let r = req(&mut st, "news", far, 0, far_home, 0.0, 1);
    st.chars[c].home = far_home;
    talk(&mut st, c, json!({"whom": far})).unwrap();
    assert_eq!(st.requests[r].state, 2, "{}", st.requests[r].note);
    // a question answered: what was learnt in talk settles it
    if let Some(m) = st.beasts.iter().copied().find(|&m| st.monsters[m].alive) {
        let r = req(&mut st, "seek", m, 2, NONE, 0.0, 1);
        st.hands.get_mut(&c).unwrap().known.push((0, m, y));
        st.check_requests(Some(c));
        assert_eq!(st.requests[r].state, 2, "{}", st.requests[r].note);
    }
    // an offering made where it was owed
    let t2 = st.towns.iter().find(|t| t.alive && t.id != st.chars[o].home).map(|t| t.id).unwrap();
    let r = req(&mut st, "offering", t2, 1, t2, 15.0, 1);
    st.order_act("donate", &args(json!({"c": c, "gold": 15.0, "town": t2}))).unwrap();
    assert_eq!(st.requests[r].state, 2, "{}", st.requests[r].note);
    // coin kept that was carried in trust: remembered hard
    let r = req(&mut st, "deliver", far, 0, far_home, 20.0, 1);
    st.requests[r].due = y - 1;
    st.check_requests(Some(c));
    assert_eq!(st.requests[r].state, 4);
    assert!(st.chars[o].memories.iter().any(|m| m.0 == c && m.1 == "kept the gold I trusted them with"));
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
    let say = |st: &mut State, whom: Value, a: Value| {
        let mut a = a;
        a["whom"] = whom;
        let out = talk(st, c, a.clone()).unwrap_or_else(|e| format!("(refused: {e})"));
        println!("> {a}\n{out}");
        if let Some(s) = st.sitting_of(c) { println!("  [sitting: {} exchanges, patience {:.1}, asked {:?}]", s.turns, s.patience, s.ask); } else { println!("  [no conversation open]"); }
        println!();
    };
    // answer whatever they asked, as a person would
    let answer = |st: &State| -> String {
        match st.sitting_of(c).and_then(|s| s.ask) {
            Some("name") => "I am Tamsin, a singer of songs.".into(),
            Some("whence") => format!("I come from {}.", st.towns[t].name),
            Some("purpose") => "I came for news of the war, and for work.".into(),
            Some("news") => "They say the roads north are full of soldiers.".into(),
            Some("ruler") => "A fair ruler, I think, and a wise one.".into(),
            Some("faith") => "I keep the old ways, yes.".into(),
            Some("war") => "Aye, I would stand with you.".into(),
            Some("beast") => "No, and I would rather not.".into(),
            Some("family") => "No family; the road is my kin.".into(),
            Some("help") => "Yes, tell me your trouble.".into(),
            Some("advice") => "I would wait a season and see.".into(),
            Some("deed") => "Aye, that was me.".into(),
            Some("stay") => "A while, if the town will have me.".into(),
            _ => "Go on.".into(),
        }
    };
    let beast = st.beasts.iter().copied().find(|&m| st.monsters[m].alive && !st.monsters[m].sea).map(|m| st.monsters[m].name.clone()).unwrap_or_default();
    let other = st.towns.iter().find(|x| x.alive && x.id != t && x.landmass == st.towns[t].landmass).map(|x| x.name.clone()).unwrap_or_default();
    say(&mut st, json!(o), json!({"words": "Good morrow to you. I am new in town."}));
    let a = answer(&st); say(&mut st, json!(o), json!({"words": a}));
    say(&mut st, json!(o), json!({"words": format!("What do you know of {beast}?")}));
    let a = answer(&st); say(&mut st, json!(o), json!({"words": format!("{a} And have you ever been to {other}?")}));
    say(&mut st, json!(o), json!({"words": "You are a fool and a coward."}));
    say(&mut st, json!(o), json!({"words": "Forgive me; that was the road talking. Thank you for your time. Farewell."}));
    // the townsfolk
    for f in st.folk_of(t).into_iter().take(3) {
        let whom = json!(format!("{} the {}", f.name, f.trade));
        say(&mut st, whom.clone(), json!({"words": "Hail. Any news in town?"}));
        let a = answer(&st); say(&mut st, whom.clone(), json!({"words": a}));
        say(&mut st, whom.clone(), json!({"words": "Is anything troubling you? I could lend a hand."}));
        let a = answer(&st); say(&mut st, whom.clone(), json!({"words": a}));
        say(&mut st, whom, json!({"leave": true, "words": "Gods keep you."}));
    }
    println!("people about: {}\n", serde_json::to_string_pretty(&st.hand_view(c)["talk"]["people"]).unwrap());
    println!("requests: {}\n", serde_json::to_string_pretty(&st.hand_view(c)["requests"]).unwrap());
}

#[test]
fn what_a_review_found_stays_fixed() {
    let mut st = world(67, 80);
    let (c, o) = pair(&mut st);
    // a reply that is no answer is refused; a talk opened with a reply to nothing still costs a conversation
    assert!(talk(&mut st, c, json!({"whom": o, "reply": "perhaps"})).is_err());
    assert_eq!(st.hands[&c].talks_used, 0);
    talk(&mut st, c, json!({"whom": o, "reply": "accept"})).unwrap();
    assert_eq!(st.hands[&c].talks_used, 1, "a conversation was opened for nothing");
    // refusals are heard as no, and a yes as yes, however they open
    for (w, yes) in [("I will not.", Some(false)), ("I do not keep your faith.", Some(false)), ("I have not the time.", Some(false)),
                     ("I'd rather not.", Some(false)), ("No problem, I would be glad to help.", Some(true)), ("Aye, I will.", Some(true))] {
        assert_eq!(st.hear(o, c, w).yes, yes, "{w}");
    }
    // a hard word about someone else is no insult; said to the listener it is
    for w in ["Only a fool would face that beast alone.", "Is there a rat in the granary?", "The baron is a coward, they say."] {
        assert!(!st.hear(o, c, w).acts.contains(&"insult"), "{w}");
    }
    assert!(st.hear(o, c, "You are a fool.").acts.contains(&"insult"));
    for w in ["I'll make you a fair offer.", "Has the beast hurt you?"] { assert!(!st.hear(o, c, w).acts.contains(&"threat"), "{w}"); }
    assert!(st.hear(o, c, "Cross me again and I will kill you.").acts.contains(&"threat"));
    for w in ["I am pretty sure it was the wolves.", "A beautiful town you have."] { assert!(!st.hear(o, c, w).acts.contains(&"flirt"), "{w}"); }
    // a blessing is no question, and a farewell said with it is a leave
    let h = st.hear(o, c, "May the gods keep you. Farewell.");
    assert!(!h.question && h.acts.contains(&"farewell"), "{h:?}");
    assert!(st.hear(o, c, "Do you know the way north").question);
    // a trade named twice is the one already being talked with, not a second of that trade
    let t = st.chars[c].home;
    let mut counts: std::collections::BTreeMap<&str, usize> = Default::default();
    for f in st.folk_of(t).iter().filter(|f| f.met.is_none()) { *counts.entry(f.trade).or_default() += 1; }
    if let Some((trade, _)) = counts.into_iter().find(|x| x.1 >= 2) {
        let n = st.living.len();
        talk(&mut st, c, json!({"whom": format!("the {trade}")})).unwrap();
        let first = st.sitting_of(c).map(|s| s.with);
        talk(&mut st, c, json!({"whom": format!("the {trade}"), "words": "Tell me more."})).unwrap();
        assert_eq!(st.living.len(), n + 1, "a second {trade} was met");
        assert_eq!(st.sitting_of(c).map(|s| s.with), first);
    }
}

#[test]
fn a_working_done_for_a_request_is_credited() {
    let mut st = world(53, 80);
    let (_, o) = pair(&mut st);
    let y = st.year;
    let k = st.chars[o].realm;
    let a = json!({"name": "Aldis", "people": 0, "female": false, "age": 40, "realm": k, "cls": "Priest", "level": 20, "home": st.chars[o].home});
    let c: usize = st.god_act("create_character", &args(a)).unwrap().parse().unwrap();
    st.order_act("take", &args(json!({"c": c, "seat": "P"}))).unwrap();
    let spell = st.known_spells(c).into_iter().map(|i| &_core::spells::catalogue()[i]).find(|s| matches!(s.effect, "mend" | "restore" | "regenerate")).map(|s| s.name.clone());
    let spell = spell.expect("a priest of the twentieth level knows no healing working");
    let p = st.living.iter().copied().find(|&p| p != c && p != o && st.chars[p].alive && st.chars[p].home == st.chars[o].home && st.chars[p].adult(y)).unwrap();
    let id = st.requests.len();
    st.requests.push(Request { id, kind: "heal".into(), giver: o, taker: c, target: p, tkind: 0, place: st.chars[p].home, amount: 25.0, reward: 5.0,
                               offered: y, taken: y, due: y + 1, state: 1, base: 0.0, note: String::new(), chain: NONE });
    st.order_act("cast", &args(json!({"c": c, "spell": spell, "on": p}))).unwrap();
    assert_eq!(st.requests[id].state, 2, "a healing cast for a request did not settle it: {}", st.requests[id].note);
}
