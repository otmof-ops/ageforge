//! How deep talk is from a played person's seat, measured on a grown world (seed 57, year 150): who can be talked to,
//! what they can say on each topic and how often it repeats, how much of it is theirs and how much names the world,
//! what a conversation looks like (exchanges, questions asked back), whether a thing named is the thing answered about,
//! who has a trouble and of what kind, and how many lines say something untrue of the one speaking or the one spoken to.
//! The numbers in `research/2026-12-08-dialogue-and-quests/README.md` are this test's output:
//! `cargo test --release -p ageforge_core --test depth -- --ignored --nocapture`.
use _core::engine::seed_state;
use _core::state::State;
use _core::talk::{grammar, leads, Crit, Ctx, Grammar, Part, TOPICS};
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, HashMap, HashSet};

fn args(v: Value) -> Map<String, Value> { v.as_object().unwrap().clone() }
fn fnv(s: &str) -> u64 { s.bytes().fold(0xcbf29ce484222325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3)) }

const IDENTITY: [&str; 20] = ["trait", "station", "people", "sex", "age", "mood", "school", "class", "amb", "amb_met", "origin", "undead", "race", "rel", "op", "listener", "rank",
    "trade", "fam", "lsex"];
const WORLD_SLOTS: [&str; 34] = ["town", "realm", "ruler", "foe", "beast", "beast_kind", "place", "ruin", "guardian", "relic", "bearer", "work", "author", "dead", "subject",
    "god", "spouse", "child", "lover", "rival", "councillor", "seat", "good", "town2", "outlaw", "stranger", "spell", "battle", "kin", "item", "realm2", "ruler2", "given", "from"];

fn key(c: &Crit) -> &str { match c { Crit::Any(k, _) | Crit::Not(k, _) => k, Crit::Has(_) => "has" } }

/// Distinct strings `sym` can produce in this moment: eligible sections only, alternatives whose slots are known.
fn ctx_count(g: &Grammar, sym: &str, x: &Ctx, memo: &mut HashMap<String, u128>) -> u128 {
    if let Some(&n) = memo.get(sym) { return n; }
    let mut total = 0u128;
    for sec in g.syms.get(sym).into_iter().flatten() {
        if !sec.crit.iter().all(|c| x.holds(c)) { continue; }
        'alt: for alt in &sec.alts {
            let mut n = 1u128;
            for p in alt {
                match p {
                    Part::Slot(s) | Part::ASlot(s) => if !x.slots.contains_key(s) { continue 'alt; },
                    Part::Sym(s) => { let c = ctx_count(g, s, x, memo); if c == 0 { continue 'alt; } n = n.saturating_mul(c); }
                    Part::Text(_) => {}
                }
            }
            total += n;
        }
    }
    memo.insert(sym.to_string(), total);
    total
}

/// The pick distribution over one fragment symbol's lines in this moment, and each line's class
/// (0 plain, 1 situation, 2 who the speaker is).
fn picks(g: &Grammar, sym: &str, x: &Ctx) -> Vec<((usize, usize), f64, u8)> {
    let secs = match g.syms.get(sym) { Some(s) => s, None => return vec![] };
    let elig: Vec<(usize, u64)> = secs.iter().enumerate().filter(|(_, s)| !s.alts.is_empty() && s.crit.iter().all(|c| x.holds(c)))
        .map(|(i, s)| (i, (1 + 2 * s.crit.len() as u64) * s.weight)).collect();
    let total: u64 = elig.iter().map(|e| e.1).sum();
    let mut out = vec![];
    for (i, w) in elig {
        let s = &secs[i];
        let class = if s.crit.iter().any(|c| IDENTITY.contains(&key(c))) { 2 } else if s.crit.is_empty() { 0 } else { 1 };
        for (j, aw) in s.weights.iter().enumerate() {
            out.push(((i, j), (w as f64 / total as f64) * (*aw as f64 / s.weight as f64), class));
        }
    }
    out
}

/// The talk act's own reach rule (talk.rs), copied: same town; kin, friends and lovers; the court of one's realm.
fn reaches(st: &State, c: usize, o: usize) -> bool {
    let (cc, oc) = (&st.chars[c], &st.chars[o]);
    cc.home == oc.home && cc.home != _core::people::NONE
        || [oc.spouse, oc.father, oc.mother].contains(&c) || oc.children.contains(&c)
        || oc.relations.iter().any(|r| r.0 == c && r.1) || oc.loves.iter().any(|l| l.0 == c)
        || (cc.realm == oc.realm && (st.realm_ruled_by(o).is_some() || st.realms.get(oc.realm).is_some_and(|r| r.council.contains(&o)) || st.realms.get(cc.realm).is_some_and(|r| r.council.contains(&c)) || st.realm_ruled_by(c).is_some()))
}

fn pct(v: &mut [f64], q: f64) -> f64 { v.sort_by(|a, b| a.total_cmp(b)); if v.is_empty() { 0.0 } else { v[((v.len() - 1) as f64 * q).round() as usize] } }

#[test]
#[ignore]
fn depth() {
    let (s, i) = seed_state(57);
    let mut st = State::new_world(120, 68, s, i);
    st.run_years(150);
    let y0 = st.year;
    let k = (0..st.realms.len()).find(|&k| st.active(k) && st.capital_of(k) != _core::people::NONE).unwrap();
    let t = st.capital_of(k);
    let a = json!({"name": "Tamsin", "people": 0, "female": true, "age": 30, "realm": k, "cls": "Bard", "level": 12, "home": t, "attrs": {"dip": 16, "intr": 14, "lrn": 14}});
    let c: usize = st.god_act("create_character", &args(a)).unwrap().parse().unwrap();
    st.order_act("take", &args(json!({"c": c, "seat": "T"}))).unwrap();
    st.chars[c].gold = 1000.0;
    let g = grammar();
    // the topics anyone can be asked about unprompted (a town or a realm elsewhere needs naming: [10])
    let topics: Vec<&str> = TOPICS.iter().map(|t| t.0).filter(|t| !["need", "quest", "place", "realm"].contains(t)).collect();
    let here: Vec<usize> = st.living.iter().copied().filter(|&p| p != c && st.chars[p].alive && st.chars[p].home == t && st.chars[p].adult(y0)).collect();
    let town: Vec<usize> = st.living.iter().copied().filter(|&p| p != c && st.chars[p].alive && st.chars[p].adult(y0)).collect();
    let pop: f64 = st.towns.iter().filter(|x| x.alive).map(|x| x.pop).sum();
    let towns_alive = st.towns.iter().filter(|x| x.alive).count();
    let mut per_town: HashMap<usize, usize> = HashMap::new();
    for &p in &town { *per_town.entry(st.chars[p].home).or_default() += 1; }
    let pt: Vec<f64> = (0..st.towns.len()).filter(|&i| st.towns[i].alive).map(|i| *per_town.get(&i).unwrap_or(&0) as f64).collect();
    println!("world year {y0}: {pop:.0} people in {towns_alive} towns, of whom {} are named grown persons (the ones you can talk to)", town.len());
    println!("[0] named grown persons per town: median {:.0}, p90 {:.0}, max {:.0}; towns with none: {}", pct(&mut pt.clone(), 0.5), pct(&mut pt.clone(), 0.9), pct(&mut pt.clone(), 1.0), pt.iter().filter(|&&n| n == 0.0).count());
    println!("    in the player's own town (a capital): {}", here.len());
    // who the newcomer can reach today: the reach rule answers before anything is spent
    let reach: Vec<usize> = town.iter().copied().filter(|&p| reaches(&st, c, p)).collect();
    let folk_here = st.folk_of(t).len();
    let folk_all: usize = (0..st.towns.len()).filter(|&i| st.towns[i].alive).map(|i| st.folk_of(i).len()).sum();
    let fpt: Vec<f64> = (0..st.towns.len()).filter(|&i| st.towns[i].alive).map(|i| st.folk_of(i).len() as f64).collect();
    println!("    people a newcomer in that capital can talk to today: {} named (their town, and the court of their realm) and {folk_here} townsfolk: {}", reach.len(), reach.len() + folk_here);
    println!("    townsfolk in the world: {folk_all}; per town: median {:.0}, min {:.0}, max {:.0}", pct(&mut fpt.clone(), 0.5), pct(&mut fpt.clone(), 0.0), pct(&mut fpt.clone(), 1.0));
    println!("    people about in the player's view: {}", st.hand_view(c)["talk"]["people"].as_array().map(|a| a.len()).unwrap_or(0));
    println!("    topics: {}", topics.len());

    // 1-2. topics each person can speak to, and the distinct lines they have on each
    let (mut known, mut referred, mut body, mut perspeaker, mut withvoice) = (vec![], vec![], vec![], vec![], vec![]);
    let mut by_topic: BTreeMap<&str, Vec<f64>> = BTreeMap::new();
    let mut referees = HashSet::new();
    for &p in &town {
        let (mut kn, mut rf, mut tot) = (0, 0, 0u128);
        for (ti, tp) in topics.iter().enumerate() {
            let mut x = st.talk_ctx(p, c, ti as u64);
            if st.topic_facts(p, c, tp, &mut x) {
                kn += 1;
                let mut memo = HashMap::new();
                let n = ctx_count(g, &format!("say.topic.{tp}"), &x, &mut memo);
                let vo = ctx_count(g, "voice.open", &x, &mut memo);
                let vc = ctx_count(g, "voice.close", &x, &mut memo);
                body.push(n as f64);
                withvoice.push((n * vo * vc) as f64);
                by_topic.entry(tp).or_default().push(n as f64);
                tot += n;
                if !st.knows_about(p, tp) { if let Some((r, _)) = st.referral(p, c, tp) { rf += 1; referees.insert(r); } }
            } else if let Some((r, _)) = st.referral(p, c, tp) { rf += 1; referees.insert(r); }
        }
        known.push(kn as f64); referred.push(rf as f64); perspeaker.push(tot as f64);
    }
    println!("\n[1] topics a townsperson can speak to: median {}, range {}-{} of {}", pct(&mut known.clone(), 0.5), pct(&mut known.clone(), 0.0), pct(&mut known.clone(), 1.0), topics.len());
    println!("    topics on which they send you to someone else: median {}; {} different people are sent to, from this one town", pct(&mut referred.clone(), 0.5), referees.len());
    println!("[2] distinct answers one person has on one topic (the topic line alone): p10 {:.0}, median {:.0}, p90 {:.0}", pct(&mut body.clone(), 0.1), pct(&mut body.clone(), 0.5), pct(&mut body.clone(), 0.9));
    println!("    with the openers and closers around it: median {:.2e}", pct(&mut withvoice.clone(), 0.5));
    println!("    all topics together, one person: median {:.0}", pct(&mut perspeaker.clone(), 0.5));
    let mut thin: Vec<(f64, &str)> = by_topic.iter().map(|(t, v)| (pct(&mut v.clone(), 0.5), *t)).collect();
    thin.sort_by(|a, b| a.0.total_cmp(&b.0));
    println!("    thinnest topics (median answers): {}", thin.iter().take(6).map(|(n, t)| format!("{t} {n:.0}")).collect::<Vec<_>>().join(", "));
    println!("    richest topics: {}", thin.iter().rev().take(4).map(|(n, t)| format!("{t} {n:.0}")).collect::<Vec<_>>().join(", "));

    // 3. how much of a person's talk is theirs: lines written for who they are, for the situation, or plain
    let (mut idn, mut sit, mut pln) = (0.0, 0.0, 0.0);
    let mut nsym = 0.0;
    let mut ovl = vec![];
    for (pi, &p) in town.iter().enumerate().take(120) {
        for (ti, tp) in topics.iter().enumerate() {
            let mut x = st.talk_ctx(p, c, ti as u64);
            if !st.topic_facts(p, c, tp, &mut x) { continue; }
            for part in ["view", "detail", "turn"] {
                for (_, w, cl) in picks(g, &format!("{tp}.{part}"), &x) { match cl { 2 => idn += w, 1 => sit += w, _ => pln += w } }
                nsym += 1.0;
            }
            // against the next person in town, on the same topic
            let q = town[(pi + 1) % town.len()];
            let mut z = st.talk_ctx(q, c, ti as u64);
            if !st.topic_facts(q, c, tp, &mut z) { continue; }
            for part in ["view", "detail", "turn"] {
                let a: HashMap<(usize, usize), f64> = picks(g, &format!("{tp}.{part}"), &x).into_iter().map(|e| (e.0, e.1)).collect();
                let b: HashMap<(usize, usize), f64> = picks(g, &format!("{tp}.{part}"), &z).into_iter().map(|e| (e.0, e.1)).collect();
                ovl.push(a.iter().map(|(k, v)| v.min(*b.get(k).unwrap_or(&0.0))).sum::<f64>());
            }
        }
    }
    println!("\n[3] where a person's words come from: written for who they are {:.0}%, for the situation {:.0}%, plain {:.0}%",
             100.0 * idn / nsym, 100.0 * sit / nsym, 100.0 * pln / nsym);
    println!("    two neighbours asked the same thing draw from pools that overlap {:.0}% (median)", 100.0 * pct(&mut ovl, 0.5));

    // 4. grounding: lines that name something real in this world
    let (mut said, mut grounded) = (0, 0);
    let mut samples = vec![];
    for &p in town.iter() {
        for (ti, tp) in topics.iter().enumerate() {
            let mut x = st.talk_ctx(p, c, fnv(tp));
            if !st.topic_facts(p, c, tp, &mut x) { continue; }
            if let Some(l) = g.expand(&format!("say.topic.{tp}"), &x, 6) {
                said += 1;
                if WORLD_SLOTS.iter().any(|k| x.slots.get(*k).is_some_and(|v| v.len() > 2 && l.contains(v.as_str()))) { grounded += 1; }
                if samples.len() < 4000 { samples.push((tp.to_string(), st.chars[p].name.clone(), l)); }
            }
            let _ = ti;
        }
    }
    let (mut sex_bad, mut wed_bad, mut kids_bad, mut lsex_bad, mut checked) = (0, 0, 0, 0, 0);
    let manly = ["as a man", "i am a man", "a man like me", "when i was a boy", "as a boy", "i was a lad", "as a lad", "my wife"];
    let womanly = ["as a woman", "i am a woman", "a woman like me", "when i was a girl", "as a girl", "i was a lass", "as a lass", "my husband"];
    for &p in town.iter() {
        for tp in topics.iter() {
            for salt in 0..3u64 {
                let mut x = st.talk_ctx(p, c, fnv(tp).wrapping_add(salt));
                if !st.topic_facts(p, c, tp, &mut x) { continue; }
                let Some(l) = g.expand(&format!("say.topic.{tp}"), &x, 6) else { continue };
                let low = l.to_lowercase();
                checked += 1;
                let ch = &st.chars[p];
                if (ch.female && manly.iter().any(|m| low.contains(m))) || (!ch.female && womanly.iter().any(|m| low.contains(m))) {
                    sex_bad += 1;
                    if sex_bad <= 4 { println!("    untrue (sex, {}): {l}", if ch.female { "a woman" } else { "a man" }); }
                }
                if ch.spouse == _core::people::NONE && ["my wife", "my husband", "my spouse"].iter().any(|m| low.contains(m)) { wed_bad += 1; }
                if ch.children.is_empty() && (["my children", "my son", "my daughter", "my boy ", "my girl ", "my little ones", "my grandchildren"].iter().any(|m| low.contains(m))
                    || ["my eldest", "my youngest"].iter().any(|m| low.match_indices(m).any(|(i, _)| !["sibling", "brother", "sister", "cousin", "uncle", "aunt"].iter().any(|k| low[i + m.len()..].trim_start().starts_with(k))))) {
                    kids_bad += 1;
                    if kids_bad <= 4 { println!("    untrue (children): {l}"); }
                }
                // the listener is a woman: nothing should call her lad, sir, young man or my lord
                if [", lad", "lad,", ", sir", "sir,", "young man", "my lord", "a man like you", "good man,"].iter().any(|m| low.contains(m)) { lsex_bad += 1; }
            }
        }
    }
    println!("\n[9] lines that say something untrue of the speaker, of {checked} said: wrong sex {sex_bad} ({:.1}%), a spouse they do not have {wed_bad} ({:.1}%), children they do not have {kids_bad} ({:.1}%); of the listener (a woman, called lad, sir or my lord): {lsex_bad} ({:.1}%)",
             100.0 * sex_bad as f64 / checked as f64, 100.0 * wed_bad as f64 / checked as f64, 100.0 * kids_bad as f64 / checked as f64, 100.0 * lsex_bad as f64 / checked as f64);
    println!("\n[4] lines that name something real in the world (a person, town, beast, ruin, relic, foe, spell...): {grounded} of {said} ({:.0}%)", 100.0 * grounded as f64 / said as f64);

    // 5. asking the same person about the same thing, again and again (eight times a year, the year moving on)
    let mut first_repeat = vec![];
    let mut distinct_of_100 = vec![];
    for &p in town.iter().take(40) {
        for tp in ["war", "ruler", "town", "self", "weather", "gossip", "faith", "family"] {
            let mut seen = HashSet::new();
            let mut first = None;
            for k in 0..400u64 {
                st.year = y0 + (k / 8) as i64;
                let mut x = st.talk_ctx(p, c, fnv(tp).wrapping_add(k));
                if k > 0 { x.tag("again", "yes"); }
                if !st.topic_facts(p, c, tp, &mut x) { break; }
                let Some(l) = g.expand(&format!("say.topic.{tp}"), &x, 6) else { continue };
                if !seen.insert(l) && first.is_none() { first = Some(k + 1); }
                if k == 99 { distinct_of_100.push(seen.len() as f64); }
            }
            if let Some(f) = first { first_repeat.push(f as f64); } else if !seen.is_empty() { first_repeat.push(401.0); }
        }
    }
    st.year = y0;
    println!("\n[5] the same person, the same topic, asked again and again: first word-for-word repeat at ask p10 {:.0}, median {:.0} (eight asks a year)",
             pct(&mut first_repeat.clone(), 0.1), pct(&mut first_repeat.clone(), 0.5));
    println!("    of 100 asks, distinct answers: median {:.0}", pct(&mut distinct_of_100, 0.5));

    // 6. requests: who has a trouble to bring you
    let mut kinds: BTreeMap<&str, usize> = BTreeMap::new();
    let mut with = 0;
    for &p in &town { if let Some(n) = st.needs_of(p).into_iter().find(|n| n.urgency >= _core::requests::RAISED_AT) { with += 1; *kinds.entry(n.kind).or_default() += 1; } }
    let top = kinds.values().copied().max().unwrap_or(0);
    println!("\n[6] named people with a trouble they would ask a stranger's help with: {with} of {} ({:.0}%); {} kinds, the commonest {:.0}% of them: {:?}",
             town.len(), 100.0 * with as f64 / town.len() as f64, kinds.len(), 100.0 * top as f64 / with.max(1) as f64, kinds);

    // 7. the topic graph, and what a conversation looks like on the page
    let edges: usize = topics.iter().map(|t| leads(t).len()).sum();
    println!("\n[7] topic graph: {} topics, {edges} leads between them ({:.1} each)", topics.len(), edges as f64 / topics.len() as f64);
    let mut words = vec![];
    let mut sentences = vec![];
    let mut lengths = vec![];
    let (mut exchanges, mut asked, mut answered_by_them, mut ended_by_them) = (0usize, 0usize, 0usize, 0usize);
    let lines = ["Good day to you.", "Tell me more of that.", "What do you make of the war?", "And how do things stand with you?", "Is anything troubling you?",
                 "What news of the roads?", "Who rules here, and how well?", "I see. Go on."];
    let answer = |k: &str| match k {
        "name" => "I am Tamsin, a singer of songs.", "whence" => "I come from the south, from the river towns.", "purpose" => "News, and work if there is any.",
        "news" => "They say the roads north are full of soldiers.", "ruler" => "A fair ruler, I think.", "faith" => "I keep the old ways.",
        "war" => "I would stand with you.", "beast" => "No, and I would rather not.", "family" => "No family; the road is my kin.", "help" => "Yes, tell me.",
        "advice" => "I would wait a season and see.", "deed" => "Aye.", _ => "A while, if the town will have me.",
    };
    let mut whom: Vec<Value> = reach.iter().map(|&p| json!(p)).collect();
    whom.extend(st.folk_of(t).iter().map(|f| json!(format!("{} the {}", f.name, f.trade))));
    for (n, w) in whom.iter().enumerate().take(48) {
        if n % 8 == 0 { st.year += 1; }
        let mut held = 0;
        let mut words_said = lines[n % lines.len()].to_string();
        while let Ok(r) = st.order_act("talk", &args(json!({"c": c, "whom": w, "words": words_said}))) {
            held += 1;
            exchanges += 1;
            words.push(r.split_whitespace().count() as f64);
            sentences.push(r.matches(['.', '?', '!']).count() as f64);
            if n == 1 && held <= 3 { println!("    sample exchange {held}: {r}"); }
            let Some(s) = st.sitting_of(c) else { ended_by_them += 1; break };
            match s.ask { Some(k) => { asked += 1; answered_by_them += 1; words_said = answer(k).to_string(); } None => { words_said = lines[(n + held) % lines.len()].to_string(); } }
            if held >= 5 { let with = s.with; let _ = st.order_act("talk", &args(json!({"c": c, "whom": with, "leave": true, "words": "Farewell."}))); break; }
        }
        lengths.push(held as f64);
    }
    let _ = answered_by_them;
    println!("    a conversation held: median {:.0} exchanges (asking up to 5, then leaving); {:.0}% ended by the other's patience first; a question asked back in {:.0}% of exchanges",
             pct(&mut lengths.clone(), 0.5), 100.0 * ended_by_them as f64 / lengths.len().max(1) as f64, 100.0 * asked as f64 / exchanges.max(1) as f64);
    println!("    an exchange on the page: median {:.0} words, {:.0} sentences", pct(&mut words, 0.5), pct(&mut sentences, 0.5));

    // 8. a lifetime
    println!("\n[8] a played life of 60 years holds at most {} conversations, each of up to {} exchanges", 60 * 8, _core::sitting::MOST_EXCHANGES);

    // 10. a thing named is the thing answered about
    let (mut asked_of, mut taken, mut known_of) = (0, 0, 0);
    let p0 = st.place_of(c).unwrap();
    let beasts: Vec<usize> = st.beasts.iter().copied().filter(|&m| st.monsters[m].alive && !st.monsters[m].sea && _core::monsters::mdist(st.monsters[m].pos, p0) <= 120.0).collect();
    let towns: Vec<usize> = st.towns.iter().filter(|x| x.alive && x.id != t).map(|x| x.id).collect();
    for (i, &p) in town.iter().enumerate().take(120) {
        let things: Vec<(String, _core::hear::Ent, &str)> = [
            beasts.get(i % beasts.len().max(1)).map(|&m| (st.monsters[m].name.clone(), _core::hear::Ent::Beast(m), "beast")),
            towns.get(i % towns.len().max(1)).map(|&x| (st.towns[x].name.clone(), _core::hear::Ent::Town(x), "place")),
        ].into_iter().flatten().collect();
        for (name, e, tp) in things {
            let tp = if e == _core::hear::Ent::Town(st.chars[p].home) { "town" } else { tp };
            asked_of += 1;
            let h = st.hear(p, c, &format!("What do you know of {name}?"));
            let (topic, focus) = st.topic_from_heard(p, c, &h);
            let same = |f: &(_core::hear::Ent, String)| f.0 == e || matches!((f.0, e), (_core::hear::Ent::Beast(a), _core::hear::Ent::Beast(b)) if st.monsters[a].name == st.monsters[b].name);
            if (!focus.as_ref().is_some_and(same) || topic != Some(tp)) && asked_of - taken <= 8 {
                println!("    not taken: {name:?} as {topic:?} {:?} (named {:?})", focus.clone().map(|f| f.1), h.named.iter().map(|n| n.1.clone()).collect::<Vec<_>>());
            }
            if focus.as_ref().is_some_and(same) && topic == Some(tp) {
                taken += 1;
                let mut x = st.talk_ctx(p, c, 1);
                if st.topic_facts_on(p, c, tp, focus.as_ref().map(|f| f.0), &mut x) { known_of += 1; }
            }
        }
    }
    println!("\n[10] a beast or a town asked after by name: taken as that very thing {taken} of {asked_of} ({:.0}%); the speaker has something to say of it {known_of} ({:.0}%), the rest send you on",
             100.0 * taken as f64 / asked_of.max(1) as f64, 100.0 * known_of as f64 / asked_of.max(1) as f64);

    // 11-14, 4b, 5b: conversations as they are held (the thread, one turn, repairs, fresh and grounded lines, and what
    // a voice would be held to), through the talk order itself
    let order = |st: &mut State, a: serde_json::Value| -> Result<String, String> {
        let mut a = a;
        a["c"] = serde_json::json!(c);
        st.order_act("talk", a.as_object().unwrap())
    };
    let kinds = |st: &State| -> Vec<String> {
        st.scratch.talks.get(&c).map(|t| t.beats.iter().filter_map(|b| match b { _core::beats::Beat::Says { kind, .. } => Some(kind.clone()), _ => None }).collect()).unwrap_or_default()
    };
    let (mut cont, mut on_thread, mut drifted, mut exchanges, mut one_turn, mut drafts, mut drafts_ok) = (0, 0, 0, 0, 0, 0, 0);
    let (mut planted, mut caught) = (0, 0);
    let mut fails: Vec<String> = vec![];
    // the named of the town, and its townsfolk by their trade
    let mut whoms: Vec<serde_json::Value> = st.folk_of(t).iter().map(|f| serde_json::json!(format!("the {}", f.trade))).collect();
    whoms.extend(town.iter().filter(|&&p| st.chars[p].home == t).map(|&p| serde_json::json!(p)));
    for whom in whoms.iter().take(80) {
        if let Some(h) = st.hands.get_mut(&c) { h.talks_used = 0; h.sitting = None; }
        // a first word, to meet them and learn who they are
        if order(&mut st, serde_json::json!({"whom": whom, "words": "Good day."})).is_err() { continue; }
        let Some(p) = st.scratch.talks.get(&c).map(|x| x.with) else { continue };
        if st.sitting_with(c, p).is_some() { let _ = order(&mut st, serde_json::json!({"whom": p, "leave": true})); }
        if let Some(h) = st.hands.get_mut(&c) { h.talks_used = 0; }
        let on = st.chars[p].name.clone();
        let mut said = |st: &mut State, w: &str| -> Option<String> {
            let r = order(st, serde_json::json!({"whom": p, "words": w})).ok()?;
            exchanges += 1;
            if r.matches(&format!("{on}: \"")).count() <= 1 { one_turn += 1; }
            if let Some(t) = st.scratch.talks.get(&c) {
                drafts += 1;
                let d = _core::beats::spoken(&t.beats).join(" ");
                match st.check_voiced(c, &d) { Ok(()) => drafts_ok += 1, Err(e) => if fails.len() < 4 { fails.push(format!("{e}: {d}")) } }
            }
            Some(r)
        };
        if said(&mut st, "Hail. Any news in these parts?").is_none() { continue; }
        for _ in 0..3 {
            let Some(s) = st.sitting_with(c, p).cloned() else { break };
            if s.ask.is_some() { if said(&mut st, "I would rather not say.").is_none() { break; } continue; }
            let Some(th) = s.thread.clone() else { break };
            cont += 1;
            if said(&mut st, "Go on.").is_none() { break; }
            let k = kinds(&st);
            let other = k.iter().any(|x| x.starts_with("topic.") && !x.starts_with(&format!("topic.{}", th.topic)));
            let follows = k.iter().any(|x| x.starts_with(&format!("topic.{}", th.topic)) || x.starts_with("reveal.") || x.starts_with("need.") || x == "thread.done" || x == "end" || x == "tired");
            if other { drifted += 1; } else if follows { on_thread += 1; }
        }
        if st.sitting_with(c, p).is_some() { let _ = order(&mut st, serde_json::json!({"whom": p, "leave": true})); }
        // planted: new in town, and from it, in one sitting
        if let Some(h) = st.hands.get_mut(&c) { h.talks_used = 0; }
        let Some(here) = st.towns.get(st.chars[p].home).map(|x| x.name.clone()) else { continue };
        if order(&mut st, serde_json::json!({"whom": p, "words": "Good day. I am new in town."})).is_ok() && st.sitting_with(c, p).is_some() {
            planted += 1;
            if order(&mut st, serde_json::json!({"whom": p, "words": format!("I come from {here}, as it happens.")})).is_ok() && kinds(&st).iter().any(|x| x == "repair.stranger") { caught += 1; }
        }
        if st.sitting_with(c, p).is_some() { let _ = order(&mut st, serde_json::json!({"whom": p, "leave": true})); }
    }
    println!("\n[11] \"go on\" with a thread open: answered on the thread {on_thread} of {cont} ({:.0}%); turned to another topic {drifted}", 100.0 * on_thread as f64 / cont.max(1) as f64);
    println!("[12] exchanges said in one turn: {one_turn} of {exchanges} ({:.0}%)", 100.0 * one_turn as f64 / exchanges.max(1) as f64);
    println!("[13] planted contradictions caught (new in town, and from it): {caught} of {planted} ({:.0}%)", 100.0 * caught as f64 / planted.max(1) as f64);
    println!("[14] a reply's own draft passes the check a voicing is held to: {drafts_ok} of {drafts} ({:.0}%)", 100.0 * drafts_ok as f64 / drafts.max(1) as f64);
    for f in &fails { println!("    refused: {f}"); }
    // 4b, 5b: lines picked fresh (none said again to the same ears while others are left) and grounded where they can be
    let (mut said_b, mut grounded_b) = (0, 0);
    if let Some(h) = st.hands.get_mut(&c) { h.heard_lines.clear(); }
    for &p in town.iter() {
        for tp in topics.iter() {
            let mut x = st.talk_ctx(p, c, fnv(tp));
            if !st.topic_facts(p, c, tp, &mut x) { continue; }
            if let Some(l) = st.fresh_line(c, p, &format!("say.topic.{tp}"), &x, 6, true) {
                said_b += 1;
                if _core::talk::grounded_line(&l, &x) { grounded_b += 1; }
            }
        }
    }
    println!("\n[4b] topic lines as now picked (grounded where one can be had): {grounded_b} of {said_b} name something real ({:.0}%)", 100.0 * grounded_b as f64 / said_b.max(1) as f64);
    let mut first_repeat_b = vec![];
    for &p in town.iter().take(40) {
        for tp in ["war", "ruler", "town", "self", "weather", "gossip", "faith", "family"] {
            if let Some(h) = st.hands.get_mut(&c) { h.heard_lines.clear(); }
            let mut seen = HashSet::new();
            let mut first = None;
            for k in 0..400u64 {
                st.year = y0 + (k / 8) as i64;
                let mut x = st.talk_ctx(p, c, fnv(tp).wrapping_add(k));
                if k > 0 { x.tag("again", "yes"); }
                if !st.topic_facts(p, c, tp, &mut x) { break; }
                let Some(l) = st.fresh_line(c, p, &format!("say.topic.{tp}"), &x, 6, true) else { continue };
                if !seen.insert(l) && first.is_none() { first = Some(k + 1); }
            }
            if let Some(f) = first { first_repeat_b.push(f as f64); } else if !seen.is_empty() { first_repeat_b.push(401.0); }
        }
    }
    st.year = y0;
    println!("[5b] the same person, the same topic, asked again and again, lines as now picked: first word-for-word repeat at ask p10 {:.0}, median {:.0}",
             pct(&mut first_repeat_b.clone(), 0.1), pct(&mut first_repeat_b.clone(), 0.5));

    // lines to read by eye
    println!("\nrandom lines said in this town:");
    for i in [31usize, 411, 777, 1130, 1590, 2010, 2470, 2830, 3310, 3790] { if let Some((tp, who, l)) = samples.get(i) { println!("  [{tp}] {who}: {l}"); } }
}
