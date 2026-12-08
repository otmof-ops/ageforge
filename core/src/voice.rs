//! The voice: a reading of the player's words, and the reply in natural speech, from whoever the game asks.
//!
//! **The engine decides, the voice speaks.** Everything that happens in a talk is decided here, by rule: what is
//! heard, what the other answers, what they ask, what a request is worth, how long they will talk. A voice (a program
//! the game runs, such as `tools/agents/voice.py`) may do two things around that, and nothing else:
//! - **read** the player's words before the talk is done: its reading travels in the talk order (`reading`), is
//!   written into the world's record with it, and is merged here with what the rules hear (`apply_reading`). Every
//!   name it gives is looked up in the world's own index, and every field is bounded, so a reading can sharpen what is
//!   heard but cannot make the world do what its rules would not;
//! - **speak** the reply after it is decided: the plan of the exchange (`voice_plan`: who speaks, to whom, what they
//!   remember, the beats of the reply in order with the grammar's lines as drafts, what must be kept) is the only
//!   thing it is given, and what it says is checked against the plan (`check_voiced`: the sums, the names, the question
//!   asked back, the length, the words of another age) before it is used. A voicing changes nothing in the world; the
//!   game writes it into the record beside the order, for the screen, and replays without it.
//!
//! Without a voice, or when it is slow, silent or wrong, the grammar's own lines are said, as before.

use serde_json::{json, Map, Value};

use crate::beats::Beat;
use crate::hear::{Ent, Heard, ACTS};
use crate::people::NONE;
use crate::state::State;

/// How the words may stand to the other's last line, in a reading.
pub const STANCES: [&str; 6] = ["accepts", "disputes", "doubts", "mocks", "echoes", "evades"];
/// What an argument may lean on, in a reading and in the rules' own hearing.
pub const APPEAL_KINDS: [&str; 10] = ["kin", "faith", "coin", "honour", "safety", "home", "realm", "ruler", "grievance", "duty"];

/// Words no one in this world says: a voicing that uses one is not used.
pub const MODERN: &[&str] = &["okay", "ok", "radio", "telephone", "phone", "television", "awesome", "weekend", "weekends", "teenager", "percent",
    "dollar", "dollars", "guys", "gonna", "wanna", "kinda", "yeah", "yep", "nope", "police", "cop", "cops", "gun", "guns", "pistol", "rifle",
    "cannon", "museum", "newspaper", "machine", "machines", "factory", "electric", "o'clock", "clockwork", "saturday", "sunday", "monday",
    "tuesday", "wednesday", "thursday", "friday", "stress", "stressed", "basically", "literally", "process", "minutes", "hello", "hi", "bye",
    "player", "players", "npc", "simulation", "ai", "quest log", "programme", "program", "computer", "online", "internet"];
/// Old words that make a parody of old speech: a voicing that uses one is not used.
pub const ARCHAIC: &[&str] = &["thee", "thou", "thy", "thine", "prithee", "forsooth", "verily", "ye", "doth", "hath", "goeth", "saith",
    "art thou", "dost", "wilt", "shalt", "hast", "methinks", "mayhap", "anon", "whilst thou"];

/// A deadline as the people of the world reckon it, for "by {deadline}": "the year's end", "this time next year",
/// "this time two years hence", "the fourth winter from now".
pub fn deadline_words(due: i64, now: i64) -> String {
    match due - now {
        d if d <= 0 => "the year's end".into(),
        1 => "this time next year".into(),
        2 => "this time two years hence".into(),
        3 => "this time three years hence".into(),
        d if d <= 10 => format!("the {} winter from now", crate::prose::ordinal(d)),
        _ => "many winters hence".into(),
    }
}

/// The digit runs of a text: the sums and counts it states.
fn numbers_in(text: &str) -> Vec<String> {
    let mut out = vec![];
    let mut cur = String::new();
    for ch in text.chars() {
        if ch.is_ascii_digit() { cur.push(ch); } else if !cur.is_empty() { out.push(std::mem::take(&mut cur)); }
    }
    if !cur.is_empty() { out.push(cur); }
    out
}

/// The runs of words written with a capital that do not open a sentence ("the Old Songs" gives "Old Songs"): the
/// names a text gives. "I" is no name.
pub fn capital_runs(text: &str) -> Vec<String> {
    let mut out = vec![];
    let mut cur: Vec<String> = vec![];
    let mut open = true;
    let mut word = String::new();
    let flush_word = |word: &mut String, cur: &mut Vec<String>, out: &mut Vec<String>, open: &mut bool| {
        if word.is_empty() { return; }
        let w = std::mem::take(word);
        let cap = w.chars().next().is_some_and(|c| c.is_uppercase()) && w != "I" && !w.starts_with("I'");
        let joins = matches!(w.as_str(), "of" | "the" | "upon" | "in");
        if (cap && !*open) || (joins && !cur.is_empty()) { cur.push(w); }
        else if !cur.is_empty() {
            while cur.last().is_some_and(|x| matches!(x.as_str(), "of" | "the" | "upon" | "in")) { cur.pop(); }
            if !cur.is_empty() { out.push(cur.join(" ")); }
            cur.clear();
        }
        *open = false;
    };
    for ch in text.chars() {
        if ch.is_alphanumeric() || ch == '\'' || ch == '-' { word.push(ch); continue; }
        flush_word(&mut word, &mut cur, &mut out, &mut open);
        if matches!(ch, '.' | '!' | '?' | ':' | ';' | '"') {
            while cur.last().is_some_and(|x| matches!(x.as_str(), "of" | "the" | "upon" | "in")) { cur.pop(); }
            if !cur.is_empty() { out.push(cur.join(" ")); }
            cur.clear();
            open = true;
        }
    }
    flush_word(&mut word, &mut cur, &mut out, &mut open);
    while cur.last().is_some_and(|x| matches!(x.as_str(), "of" | "the" | "upon" | "in")) { cur.pop(); }
    if !cur.is_empty() { out.push(cur.join(" ")); }
    out
}

/// The sums a text gives in words, each as the number word that heads it before a coin ("ninety thousand gold" gives
/// "ninety thousand gold").
fn sum_words(text: &str) -> Vec<String> {
    const NUMBERS: [&str; 28] = ["two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve", "twenty", "thirty",
        "forty", "fifty", "sixty", "seventy", "eighty", "ninety", "hundred", "thousand", "score", "dozen", "fifteen", "sixteen", "eighteen", "thirteen",
        "fourteen"];
    const COIN: [&str; 6] = ["gold", "silver", "coin", "coins", "crowns", "pieces"];
    let ws = word_set(text);
    let mut out = vec![];
    for (i, w) in ws.iter().enumerate() {
        if !COIN.contains(&w.as_str()) { continue; }
        let mut j = i;
        while j > 0 && (NUMBERS.contains(&ws[j - 1].as_str()) || ws[j - 1] == "and") { j -= 1; }
        while j < i && ws[j] == "and" { j += 1; }
        if j < i && NUMBERS.contains(&ws[j].as_str()) { out.push(ws[j..=i].join(" ")); }
    }
    out
}

/// The words of a text, lowercased, for the lists of words no one says.
fn word_set(text: &str) -> Vec<String> {
    text.split(|c: char| !(c.is_alphanumeric() || c == '\'')).filter(|w| !w.is_empty()).map(|w| w.to_lowercase()).collect()
}

impl State {
    /// What the rules heard in the words, sharpened by a voice's reading of them (`reading` in a talk order): the acts,
    /// the answer, a question, the names (each found in the world's own index, or kept as unknown), who "he" or "it"
    /// is, the name and home given, a stranger's word, claims of the world, the tone, a call to go on, how the words
    /// stand to the other's last line, what an argument leans on, irony, and the gist. Anything else is ignored, and
    /// every field is bounded.
    pub fn apply_reading(&self, o: usize, c: usize, rule: Heard, r: &Map<String, Value>) -> Heard {
        let mut h = rule;
        let text = |k: &str, cap: usize| r.get(k).and_then(|v| v.as_str()).map(|s| s.trim().chars().take(cap).collect::<String>()).filter(|s| !s.is_empty());
        // a name, a home or a thing named is letters, spaces, an apostrophe or a hyphen, and nothing else
        let name = |s: &str| -> Option<String> {
            let n: String = s.chars().filter(|ch| ch.is_alphabetic() || matches!(ch, ' ' | '\'' | '-')).collect::<String>().split_whitespace().collect::<Vec<_>>().join(" ");
            (!n.is_empty()).then(|| n.chars().take(80).collect())
        };
        if let Some(acts) = r.get("acts").and_then(|v| v.as_array()) {
            let mut a: Vec<&'static str> = acts.iter().filter_map(|v| v.as_str()).filter_map(|s| ACTS.iter().copied().find(|x| x.eq_ignore_ascii_case(s.trim()))).collect();
            // what the rules found said of the speaker themselves (a name, a home, a deed) carries its words, and stands
            for keep in ["name", "origin", "boast"] { if h.acts.contains(&keep) && !a.contains(&keep) { a.push(keep); } }
            h.acts = a;
        }
        if let Some(q) = r.get("question").and_then(|v| v.as_bool()) { h.question = q; }
        match r.get("yes") {
            Some(Value::String(s)) => h.yes = match s.as_str() { "yes" => Some(true), "no" => Some(false), _ => None },
            Some(Value::Bool(b)) => h.yes = Some(*b),
            Some(Value::Null) => h.yes = None,
            _ => {}
        }
        // a leaning the rules heard in the words stands unless the reading turns it (irony may)
        if let Some(t) = r.get("lean").and_then(|v| v.as_i64()) { if t != 0 || h.lean == 0 { h.lean = t.clamp(-1, 1) as i8; } }
        // the names: each looked up in the world's own index, the one "he" or "it" points to among them
        let mut names: Vec<String> = r.get("names").and_then(|v| v.as_array())
            .map(|a| a.iter().filter_map(|v| v.as_str()).filter_map(name).take(8).collect()).unwrap_or_default();
        if let Some(rt) = text("refers_to", 80).and_then(|t| name(&t)) { names.push(rt); }
        for n in names {
            let mut z = Heard::default();
            self.names_in(o, c, &n, &mut z);
            if z.named.is_empty() {
                if h.unknown.is_none() && n.chars().next().is_some_and(|ch| ch.is_uppercase()) && h.given.as_deref() != Some(n.as_str()) { h.unknown = Some(n); }
                continue;
            }
            for e in z.named { if !h.named.iter().any(|x| x.0 == e.0) { h.named.push(e); } }
        }
        if !h.named.is_empty() { h.unknown = None; }
        if let Some(g) = text("given_name", 60).and_then(|t| name(&t)) { if h.given.is_none() { h.given = Some(g); h.acts.push("name"); } }
        if let Some(f) = text("from", 80).and_then(|t| name(&t)) {
            if h.from.is_none() { let e = self.place_named_as(o, &f); h.from = Some((e, f)); h.acts.push("origin"); }
        }
        if r.get("new_here").and_then(|v| v.as_bool()) == Some(true) { h.stranger = true; }
        h.stance = r.get("stance").and_then(|v| v.as_str()).and_then(|s| STANCES.iter().copied().find(|x| *x == s));
        let only_more = !h.acts.iter().any(|a| matches!(*a, "insult" | "threat" | "farewell" | "name" | "origin"));
        if (r.get("continues").and_then(|v| v.as_bool()) == Some(true) || h.stance == Some("echoes")) && h.named.is_empty() && only_more { h.more = true; }
        if let Some(ap) = r.get("appeals").and_then(|v| v.as_array()) {
            let mut a: Vec<&'static str> = ap.iter().filter_map(|v| v.as_str()).filter_map(|s| APPEAL_KINDS.iter().copied().find(|x| *x == s)).collect();
            a.sort(); a.dedup();
            h.appeals = a;
        }
        h.irony = r.get("irony").and_then(|v| v.as_bool()).unwrap_or(false);
        h.gist = text("gist", 240);
        // claims of the world, and a deed claimed, each of a thing the world holds
        if let Some(cl) = r.get("claims").and_then(|v| v.as_array()) {
            for k in cl.iter().take(4) {
                let (Some(about), Some(says)) = (k.get("about").and_then(|v| v.as_str()), k.get("says").and_then(|v| v.as_str())) else { continue };
                let mut z = Heard::default();
                self.names_in(o, c, about, &mut z);
                let Some((e, said)) = z.named.first().cloned() else { continue };
                let what: &'static str = match says { "dead" => "dead", "alive" => "alive", "war" => "war", "peace" => "peace", "ruler" => "ruler", "slain" => "slain", _ => continue };
                if what == "slain" {
                    if h.claim.is_none() { h.claim = Some((said.clone(), self.deed_claim(o, c, e))); h.acts.push("boast"); }
                } else if !h.claims.iter().any(|x| x.0 == e) {
                    h.claims.push((e, what));
                }
                if !h.named.iter().any(|x| x.0 == e) { h.named.push((e, said)); }
            }
        }
        // praise said in mockery is no praise; the tone follows what the words do
        if h.irony && h.acts.contains(&"praise") { h.acts.retain(|a| *a != "praise"); }
        h.acts.sort_by_key(|a| ACTS.iter().position(|x| x == a).unwrap_or(99));
        h.acts.dedup();
        let tone = r.get("tone").and_then(|v| v.as_i64()).map(|t| t.clamp(-1, 1) as i8);
        h.tone = match tone {
            Some(t) => t,
            None if h.acts.iter().any(|a| matches!(*a, "insult" | "threat")) => -1,
            None => h.tone,
        };
        if h.stance == Some("mocks") { h.tone = -1; }
        h
    }

    /// The name `o` knows the listener `c` by: their own, when kin, friend, rival or famous; else the one they gave `o`
    /// (true or not); else none.
    pub fn name_known_by(&self, o: usize, c: usize) -> Option<String> {
        if !self.chars.has(o) || !self.chars.has(c) { return None; }
        let (oc, cc) = (&self.chars[o], &self.chars[c]);
        let close = [oc.spouse, oc.father, oc.mother].contains(&c) || oc.children.contains(&c) || oc.relations.iter().any(|r| r.0 == c)
            || oc.loves.iter().any(|l| l.0 == c) || cc.renown >= 300.0 || self.realm_ruled_by(c).is_some();
        if close { return Some(cc.name.clone()); }
        self.hands.get(&c).and_then(|h| h.known_as.iter().find(|k| k.0 == o).map(|k| k.1.clone()))
    }

    /// How `o` addresses a listener whose name they do not know: as a friend when they are warm to them, else as a
    /// stranger or a traveller.
    pub fn address_of(&self, o: usize, c: usize) -> &'static str {
        if self.opinion(o, c) >= 15.0 { "friend" } else if (o ^ c.wrapping_mul(31)).is_multiple_of(2) { "stranger" } else { "traveller" }
    }

    /// Where the speaker is found at their work, for whoever voices them: the room their gestures belong to.
    pub fn scene_of(&self, o: usize) -> String {
        let oc = &self.chars[o];
        let town = self.towns.get(oc.home).map(|t| t.name.clone()).unwrap_or_default();
        let at = match oc.trade {
            Some("innkeeper") | Some("brewer") => "the common room of an inn",
            Some("smith") => "a smithy, the forge banked",
            Some("baker") => "a bakehouse, the ovens warm",
            Some("butcher") => "a butcher's stall",
            Some("miller") => "a mill",
            Some("carpenter") | Some("cooper") => "a workshop of shavings and tools",
            Some("mason") => "a mason's yard",
            Some("tanner") => "a tanning yard",
            Some("potter") => "a potter's shed",
            Some("weaver") => "a weaving shed with a loom",
            Some("chandler") => "a chandler's shop",
            Some("herbalist") | Some("midwife") => "a small house hung with drying herbs",
            Some("acolyte") | Some("pilgrim") => "the steps of a temple",
            Some("watchman") | Some("veteran") => "the town gate",
            Some("scribe") | Some("schoolmaster") => "a room with a writing desk",
            Some("fisher") | Some("sailor") | Some("dockhand") | Some("ferryman") => "the quay",
            Some("farmer") | Some("shepherd") | Some("drover") => "the edge of the fields",
            Some("hunter") | Some("woodcutter") => "the edge of the woods",
            Some("minstrel") => "a corner of a tavern",
            Some("stablehand") => "a stable yard",
            Some("gravedigger") => "a churchyard",
            Some("miner") => "the mouth of a mine",
            Some("beggar") | Some("refugee") => "a street corner",
            Some("peddler") => "a market, beside a laden pack",
            Some("servant") => "a household's back door",
            _ => match crate::talk::station_of(self, o) {
                "ruler" | "lord" | "council" => "a hall",
                "priest" => "a temple",
                "merchant" => "a market stall",
                "soldier" => "a guardhouse",
                "mage" | "scholar" => "a study crowded with books",
                "smith" => "a smithy",
                "sailor" => "the quay",
                _ => "a street",
            },
        };
        if town.is_empty() { at.to_string() } else { format!("{at} in {town}") }
    }

    /// What the speaker would know of a person: their own household and kin, their town, their friends and rivals,
    /// those they remember, the rulers and council of their realm, and the famous.
    pub fn knows_person(&self, o: usize, p: usize) -> bool {
        if !self.chars.has(o) || !self.chars.has(p) { return false; }
        let (oc, pc) = (&self.chars[o], &self.chars[p]);
        oc.home != NONE && pc.home == oc.home
            || [oc.spouse, oc.father, oc.mother].contains(&p) || oc.children.contains(&p)
            || oc.relations.iter().any(|r| r.0 == p) || oc.memories.iter().any(|m| m.0 == p)
            || self.realms.get(oc.realm).is_some_and(|r| r.ruler == p || r.council.contains(&p))
            || pc.renown >= 300.0
    }

    /// What the speaker holds against the listener, this year or last: an insult, a threat, or a lie.
    pub fn grudge_of(&self, o: usize, c: usize) -> Option<&'static str> {
        let y = self.year;
        let recent = |names: &[&str]| self.chars[o].memories.iter().any(|m| m.0 == c && y - m.4 <= 1 && names.contains(&m.1));
        if recent(&["insulted me", "spoke rudely to me", "mocked me"]) { Some("insult") }
        else if recent(&["threatened me", "threatened me and failed", "tried to frighten me", "frightened me"]) { Some("threat") }
        else if recent(&["lied to me", "boasted falsely", "gave me two names", "lied to me about where they come from", "spread a false tale"]) { Some("lie") }
        else { None }
    }

    /// The plan of a played person's last exchange, for whoever gives the other a voice: who speaks and to whom, what
    /// they remember of the listener, where, the sitting, what was heard, the beats of the reply in order (the
    /// grammar's lines as drafts), what must be kept (the sums, the names, the question asked back), and the names
    /// that may be spoken. None when there is no exchange in hand.
    pub fn voice_plan(&self, c: usize) -> Option<Value> {
        let t = self.scratch.talks.get(&c)?;
        let o = t.with;
        if !self.chars.has(o) || !self.chars.has(c) { return None; }
        let (oc, cc) = (&self.chars[o], &self.chars[c]);
        let x = self.talk_ctx(o, c, 0);
        // the speaker as the grammar reads them: every tag of the moment, by its key
        let mut card: Map<String, Value> = Map::new();
        for tag in &x.tags {
            let (k, v) = tag.split_once(':').unwrap_or((tag.as_str(), ""));
            if matches!(k, "turn" | "patience" | "tone" | "again" | "heard" | "outcome" | "approach" | "ask" | "answer" | "agree" | "claim" | "kind" | "stage") { continue; }
            let e = card.entry(k.to_string()).or_insert_with(|| Value::Array(vec![]));
            if let Value::Array(a) = e { a.push(json!(v)); }
        }
        for v in card.values_mut() {
            if let Value::Array(a) = v { a.sort_by(|p, q| p.as_str().cmp(&q.as_str())); if a.len() == 1 { *v = a[0].clone(); } }
        }
        let home = |p: usize| self.towns.get(self.chars[p].home).map(|t| t.name.clone()).unwrap_or_default();
        let realm = |p: usize| self.realms.get(self.chars[p].realm).map(|r| r.name.clone()).unwrap_or_default();
        let speaker = json!({
            "name": oc.name, "sex": if oc.female { "woman" } else { "man" }, "age": oc.age(self.year), "trade": oc.trade,
            "traits": oc.personality.iter().map(|&k| crate::tables::PERSONALITY[k]).collect::<Vec<_>>(), "home": home(o),
            // one manner of speech for each: the plain run their words together, the lettered and the highborn do not
            "contractions": !matches!(crate::talk::station_of(self, o), "ruler" | "lord" | "council" | "priest" | "mage" | "scholar" | "spymaster"), "realm": realm(o), "station": crate::talk::station_of(self, o), "as_the_world_reads_them": card,
        });
        let known_as = self.hands.get(&c).and_then(|h| h.known_as.iter().find(|k| k.0 == o).map(|k| k.1.clone()));
        let op = self.opinion(o, c);
        let known_by = self.name_known_by(o, c);
        let listener = json!({
            "name": known_by, "called": known_by.clone().unwrap_or_else(|| self.address_of(o, c).to_string()),
            "sex": if cc.female { "woman" } else { "man" }, "known_as": known_as,
            "opinion": if op >= 40.0 { "warm" } else if op >= 0.0 { "fair" } else if op >= -40.0 { "cool" } else { "cold" },
            "local": cc.home != NONE && cc.home == oc.home,
            "met_before": self.hands.get(&c).and_then(|h| h.met.iter().find(|m| m.0 == o).map(|m| m.1)).unwrap_or(0),
        });
        // what the speaker remembers of the listener, the weightiest first
        let mut mems: Vec<&(usize, &'static str, f64, f64, i64)> = oc.memories.iter().filter(|m| m.0 == c).collect();
        mems.sort_by(|a, b| b.2.abs().total_cmp(&a.2.abs()));
        let memories: Vec<String> = mems.iter().take(6).map(|m| {
            let when = match self.year - m.4 { 0 => "this year".to_string(), 1 => "last year".to_string(), d => format!("{d} years ago") };
            format!("{} ({when})", m.1)
        }).collect();
        let sitting = self.sitting_of(c);
        let draft: Vec<&str> = crate::beats::spoken(&t.beats);
        let words = t.beats.iter().find_map(|b| if let Beat::Player(w) = b { Some(w.clone()) } else { None }).unwrap_or_default();
        let (keep_numbers, allowed) = self.voice_bounds(c);
        let keep_names: Vec<String> = {
            let mut z = Heard::default();
            self.names_in(o, c, &draft.join(" "), &mut z);
            let mut v: Vec<String> = z.named.into_iter().map(|n| n.1).collect();
            v.dedup();
            v
        };
        Some(json!({
            "serial": t.serial, "year": t.year,
            "speaker": speaker, "listener": listener, "memories": memories,
            "place": {"town": home(o), "realm": realm(o), "season": x.slots.get("season"), "scene": self.scene_of(o)},
            "sitting": {"exchange": t.exchange, "patience": t.patience, "over": t.over, "thread": t.thread,
                        "open_question": sitting.and_then(|s| s.ask.map(|_| s.line.clone()))},
            "heard": {"words": words, "gist": t.heard.gist, "acts": t.heard.acts, "named": t.heard.named.iter().map(|n| n.1.clone()).collect::<Vec<_>>(),
                      "question": t.heard.question, "read_by_a_voice": t.read},
            "beats": crate::beats::beats_json(&t.beats),
            "draft": draft.join(" "),
            "keep": {"numbers": keep_numbers, "names": keep_names, "question": t.asked},
            "names_allowed": allowed,
        }))
    }

    /// What a voicing of `c`'s last exchange must keep and may name: the sums in the other's lines, and the names of
    /// the speaker, the listener, their town and realm, and every name in the exchange.
    fn voice_bounds(&self, c: usize) -> (Vec<String>, Vec<String>) {
        let Some(t) = self.scratch.talks.get(&c) else { return (vec![], vec![]) };
        let o = t.with;
        let draft = crate::beats::spoken(&t.beats).join(" ");
        let mut numbers = numbers_in(&draft);
        numbers.dedup();
        let mut allowed: Vec<String> = vec![self.chars[o].name.clone()];
        // the listener by the name the speaker knows them by, if any (the one they gave, true or not)
        if let Some(n) = self.name_known_by(o, c) { allowed.push(n); }
        if let Some(g) = &t.heard.given { allowed.push(g.clone()); }
        if let Some(tn) = self.towns.get(self.chars[o].home) { allowed.push(tn.name.clone()); }
        if let Some(r) = self.realms.get(self.chars[o].realm) { allowed.push(r.name.clone()); }
        let all: String = t.beats.iter().map(|b| b.text()).collect::<Vec<_>>().join(" ");
        let mut z = Heard::default();
        self.names_in(o, c, &all, &mut z);
        for (_, said) in z.named { if !allowed.contains(&said) { allowed.push(said); } }
        (numbers, allowed)
    }

    /// Whether a voicing of `c`'s last exchange may be used: it states no sum the exchange does not and drops none it
    /// does, names no one and nothing of the world the exchange does not (by the world's own index), asks the question
    /// asked back when there is one, is of a speakable length, and uses no word of another age. The reason, when not.
    pub fn check_voiced(&self, c: usize, speech: &str) -> Result<(), String> {
        let Some(t) = self.scratch.talks.get(&c) else { return Err("no exchange in hand".into()) };
        let o = t.with;
        let speech = speech.trim();
        if speech.is_empty() { return Err("nothing said".into()); }
        let draft = crate::beats::spoken(&t.beats).join(" ");
        if speech.chars().count() > 1500 || speech.chars().count() > 4 * draft.chars().count() + 300 { return Err("too long".into()); }
        let (keep, _) = self.voice_bounds(c);
        let said = numbers_in(speech);
        if let Some(n) = said.iter().find(|n| !keep.contains(n)) { return Err(format!("a sum the reply does not hold: {n}")); }
        if let Some(n) = keep.iter().find(|n| !said.contains(n)) { return Err(format!("a sum the reply holds is left out: {n}")); }
        if t.asked.as_deref().is_some_and(|q| q.contains('?')) && !speech.contains('?') { return Err("the question asked back is not asked".into()); }
        // marks that are not speech: a quote closed, a note forged in parentheses, stage marks
        if speech.chars().any(|ch| matches!(ch, '"' | '(' | ')' | '[' | ']' | '*' | '{' | '}') || ch.is_control()) { return Err("marks that are not speech".into()); }
        let ws = word_set(speech);
        let low = format!(" {} ", ws.join(" "));
        // (a word the world's own draft uses is of this age, whatever the lists say)
        let dw = word_set(&draft);
        if let Some(w) = MODERN.iter().chain(ARCHAIC.iter()).find(|w| low.contains(&format!(" {w} ")) && !w.split(' ').all(|p| dw.iter().any(|d| d == p))) { return Err(format!("a word of another age: {w}")); }
        // a sum in words the draft does not hold ("ninety thousand gold")
        if let Some(n) = sum_words(speech).into_iter().find(|n| !sum_words(&draft).contains(n)) { return Err(format!("a sum the reply does not hold: {n}")); }
        // the names: what the world's index finds in the voicing must be in the exchange (or the two of them, and
        // their town and realm)
        let all: String = t.beats.iter().map(|b| b.text()).collect::<Vec<_>>().join(" ");
        let mut z = Heard::default();
        self.names_in(o, c, &all, &mut z);
        let known = self.name_known_by(o, c).as_deref() == Some(self.chars[c].name.as_str());
        let mut allowed: Vec<Ent> = z.named.into_iter().map(|n| n.0).filter(|e| known || *e != Ent::Person(c)).collect();
        allowed.push(Ent::Person(o));
        if known { allowed.push(Ent::Person(c)); }
        if self.chars[o].home != NONE { allowed.push(Ent::Town(self.chars[o].home)); }
        if self.chars[o].realm < self.realms.len() { allowed.push(Ent::Realm(self.chars[o].realm)); }
        let mut v = Heard::default();
        self.names_in(o, c, speech, &mut v);
        if let Some((_, n)) = v.named.iter().find(|n| !allowed.contains(&n.0)) { return Err(format!("a name the reply does not hold: {n}")); }
        // and a name the world's index does not know, made up ("the Old Songs"): every name written mid-sentence must
        // stand in the exchange, or be the two of them, their town or realm
        let (_, names) = self.voice_bounds(c);
        let mut held = format!("{all} {}", names.join(" "));
        // the listener's name is not the speaker's to use until they know it, whatever the game's notes say
        if !known { held = held.replace(self.chars[c].name.as_str(), " "); }
        if let Some(n) = capital_runs(speech).into_iter().find(|n| !held.contains(n.trim_end_matches("'s").trim_end_matches('\''))) { return Err(format!("a name the reply does not hold: {n}")); }
        Ok(())
    }

    /// Whether a voice's gesture for `c`'s last exchange may be told: short, a deed of the speaker's body, with no sum, no
    /// quote, no note in parentheses, and no name the exchange does not hold.
    pub fn check_gesture(&self, c: usize, gesture: &str) -> Result<(), String> {
        let g = gesture.trim();
        if g.is_empty() { return Ok(()); }
        let Some(t) = self.scratch.talks.get(&c) else { return Err("no exchange in hand".into()) };
        if g.chars().count() > 200 { return Err("too long".into()); }
        if g.chars().any(|ch| ch.is_ascii_digit() || matches!(ch, '"' | '(' | ')' | '[' | ']' | '*' | '{' | '}') || ch.is_control()) { return Err("marks that are not a gesture".into()); }
        let (_, names) = self.voice_bounds(c);
        let all: String = t.beats.iter().map(|b| b.text()).collect::<Vec<_>>().join(" ");
        let mut held = format!("{all} {}", names.join(" "));
        if self.name_known_by(t.with, c).as_deref() != Some(self.chars[c].name.as_str()) { held = held.replace(self.chars[c].name.as_str(), " "); }
        // a gesture opens on the speaker's name, which counts as held
        if let Some(n) = capital_runs(&format!(". {g}")).into_iter().chain(g.split(' ').next().map(String::from)).find(|n| !held.contains(n.trim_end_matches("'s").trim_end_matches('\''))) {
            return Err(format!("a name the reply does not hold: {n}"));
        }
        Ok(())
    }

    /// The exchange in hand, said in a voice's words: the gesture (if any), the voicing under the speaker's name, and the
    /// game's own notes after, as `beats::render` tells them. None when there is no exchange in hand.
    pub fn voiced_text(&self, c: usize, speech: &str, gesture: &str) -> Option<String> {
        let t = self.scratch.talks.get(&c)?;
        let (on, cn) = (self.chars[t.with].name.clone(), self.chars[c].name.clone());
        let mut beats: Vec<Beat> = vec![];
        let g = gesture.trim();
        if !g.is_empty() { beats.push(Beat::Narr(g.to_string())); }
        else if let Some(Beat::Narr(n)) = t.beats.first() { beats.push(Beat::Narr(n.clone())); }
        for b in &t.beats { if let Beat::Player(w) = b { beats.push(Beat::Player(w.clone())); } }
        beats.push(Beat::says("voiced", speech.trim()));
        for b in &t.beats { if let Beat::Note(n) = b { beats.push(Beat::Note(n.clone())); } }
        Some(crate::beats::render(&beats, &on, &cn))
    }

    /// What a voice is told before it reads the words of a talk order (`a`, its arguments): who is spoken to (one of
    /// the world's named, or a townsperson not yet met), and the rest as `read_context` gives it.
    pub fn read_context_for(&self, c: usize, a: &Map<String, Value>) -> Value {
        match self.talk_whom(c, a) {
            Ok((Some(o), _)) => self.read_context(c, o),
            Ok((None, Some(f))) => json!({
                "said_to": {"name": f.name, "trade": f.trade},
                "said_by": {"name": self.chars.get(c).map(|x| x.name.clone())},
                "place": self.towns.get(f.town).map(|t| t.name.clone()),
                "last_line": "", "candidates": [], "acts": ACTS,
            }),
            _ => json!({"acts": ACTS, "said_by": {"name": self.chars.get(c).map(|x| x.name.clone())}}),
        }
    }

    /// What a voice is told before it reads the player's words to `o`: who says them (`said_by`) and to whom (`said_to`),
    /// where, what `o` said last in the sitting (and the question they wait on), what the talk is of, the names in play
    /// that "he" or "it" may mean, and the acts it may name.
    pub fn read_context(&self, c: usize, o: usize) -> Value {
        let s = self.sitting_with(c, o);
        let mut candidates: Vec<String> = vec![];
        if let Some(t) = s.and_then(|s| s.thread.as_ref()) {
            if !t.focus.is_empty() { candidates.push(t.focus.clone()); }
            if let Some(ch) = self.requests.get(t.request).filter(|r| r.tkind == 0).and_then(|r| self.chars.get(r.target)) { candidates.push(ch.name.clone()); }
        }
        if let Some(t) = self.scratch.talks.get(&c).filter(|t| t.with == o) {
            let mut z = Heard::default();
            self.names_in(o, c, &crate::beats::spoken(&t.beats).join(" "), &mut z);
            for (_, n) in z.named { if !candidates.contains(&n) { candidates.push(n); } }
        }
        json!({
            "said_to": {"name": self.chars.get(o).map(|x| x.name.clone()), "trade": self.chars.get(o).and_then(|x| x.trade), "station": crate::talk::station_of(self, o)},
            "said_by": {"name": self.chars.get(c).map(|x| x.name.clone())},
            "place": self.chars.get(o).and_then(|x| self.towns.get(x.home)).map(|t| t.name.clone()),
            "last_line": s.map(|s| s.said.clone()).unwrap_or_default(),
            "open_question": s.and_then(|s| s.ask.map(|_| s.line.clone())),
            "thread": s.and_then(|s| s.thread.as_ref()).map(|t| json!({"topic": t.topic, "focus": t.focus,
                "request": self.requests.get(t.request).map(|r| r.kind.clone())})),
            "candidates": candidates,
            "acts": ACTS,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deadlines_are_said_as_people_reckon_them() {
        assert_eq!(deadline_words(100, 100), "the year's end");
        assert_eq!(deadline_words(101, 100), "this time next year");
        assert_eq!(deadline_words(102, 100), "this time two years hence");
        assert!(deadline_words(105, 100).contains("winter from now"));
        assert!(!deadline_words(123, 100).chars().any(|c| c.is_ascii_digit()));
    }

    #[test]
    fn names_are_the_capitals_inside_a_sentence() {
        assert_eq!(capital_runs("Now a word of the Old Songs from you. Bless you, Tamsin."), vec!["Old Songs", "Tamsin"]);
        assert_eq!(capital_runs("I said the Father of Mornings knows it."), vec!["Father of Mornings"]);
        assert!(capital_runs("Go on. I will. Mind the road.").is_empty());
    }

    #[test]
    fn sums_are_read_out_of_a_line() {
        assert_eq!(numbers_in("Press Cedias for the 33 gold; I pay 6."), vec!["33", "6"]);
        assert!(numbers_in("No sums here.").is_empty());
    }
}
