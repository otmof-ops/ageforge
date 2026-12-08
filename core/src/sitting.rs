//! Sittings: a conversation held over several exchanges, with the other side asking back.
//!
//! **A sitting** begins when a played person talks with someone they are not already talking with: it costs one of the
//! year's conversations (`talk::TALKS_A_YEAR`), and the greeting is said once. Every later exchange with the same
//! person that year goes on with it, costing nothing of the year but the other's **patience**: how long they will
//! talk, read from how they feel about the one before them, their temper, their mood and how close they are. An
//! exchange spends about one; rudeness, insults and threats spend more; courtesy, thanks and talk of what is on their
//! mind spend less. When it runs low they say so, and when it is gone they end the talk themselves. A played person
//! may take their leave at any time (`leave`, or words of farewell), which costs nothing. At most `MOST_EXCHANGES`.
//!
//! **Asking back.** At the end of an exchange the other may ask something of the one who came to talk (`ASKS`): who
//! they are and what brings them, where they come from, whether they bring news, what they make of the ruler, the
//! war or the faith, whether they would face the beast, whether they are the one who did a deed the world knows of,
//! or, when the speaker has a trouble and has come to trust them, whether they would hear it. The question waits for
//! an answer in the next exchange, given in the player's own words (`hear`): yes or no, a name, a place, a matter
//! named, or a view leaning well or ill. The answer is weighed against the speaker's own mind (do they agree?), and
//! it moves their heart: a neighbour is welcomed, an unbeliever cooled to, the one who slew the beast honoured. A
//! yes to hearing their trouble brings it out as a request.
//!
//! **Reacting to words.** Before answering anything, the speaker reacts to what was said: thanks, an apology, an
//! insult, a threat, praise, flirting, sympathy, a name, a home town, a boast (weighed against what the world knows:
//! a beast still alive was not slain), a promise, an offer of help, rudeness or courtesy. Each moves the heart a
//! little and patience with it. Nothing here draws on the world's dice.

use serde_json::{json, Value};

use crate::hear::{Ent, Heard};
use crate::people::NONE;
use crate::state::State;
use crate::talk::{grammar, Ctx};

/// A conversation in progress (`Hand::sitting`).
#[derive(Clone, Debug, PartialEq)]
pub struct Sitting {
    /// Whom it is with.
    pub with: usize,
    /// The year it was begun: it lasts that year.
    pub year: i64,
    /// Exchanges so far.
    pub turns: u8,
    /// How much longer they will talk.
    pub patience: f64,
    /// What they asked and wait to hear answered (one of `ASKS`), and the question as they put it.
    pub ask: Option<&'static str>,
    pub line: String,
    /// What they have asked so far, and the topics spoken of.
    pub asked: Vec<&'static str>,
    pub topics: Vec<&'static str>,
    /// How the player has spoken so far: courtesies less rudeness.
    pub tone: i8,
    /// False once it is over (a leave taken, patience spent).
    pub open: bool,
}

/// What a speaker may ask back.
pub const ASKS: [&str; 13] = ["name", "purpose", "whence", "news", "ruler", "faith", "war", "beast", "family", "help", "advice", "deed", "stay"];
/// The most exchanges a sitting holds.
pub const MOST_EXCHANGES: u8 = 8;

fn fnv(s: &str) -> u64 { s.bytes().fold(0xcbf29ce484222325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3)) }
fn mix(a: u64, b: u64) -> u64 {
    let mut z = a ^ b.wrapping_add(0x9e3779b97f4a7c15).wrapping_add(a << 6).wrapping_add(a >> 2);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
    z ^ (z >> 31)
}

/// What an answer leads to.
pub(crate) enum Then { Nothing, Offer, Topic(&'static str) }

/// A patience, in the words of the grammar (`patience:`).
pub fn patience_word(p: f64) -> &'static str {
    if p > 3.5 { "eager" } else if p > 1.75 { "willing" } else if p > 0.5 { "tiring" } else { "spent" }
}

impl State {
    /// The conversation `c` is holding with `o` this year, if one is open.
    pub fn sitting_with(&self, c: usize, o: usize) -> Option<&Sitting> {
        self.hands.get(&c)?.sitting.as_ref().filter(|s| s.open && s.with == o && s.year == self.year)
    }

    /// The conversation `c` is holding this year, if any.
    pub fn sitting_of(&self, c: usize) -> Option<&Sitting> {
        self.hands.get(&c)?.sitting.as_ref().filter(|s| s.open && s.year == self.year)
    }

    pub(crate) fn sitting_mut(&mut self, c: usize) -> Option<&mut Sitting> {
        self.hands.get_mut(&c)?.sitting.as_mut()
    }

    /// Begin a sitting of `c` with `o` (any other one of theirs is over). One who ended a talk with `c` this year for
    /// want of patience has little more for a second.
    pub(crate) fn begin_sitting(&mut self, c: usize, o: usize) {
        let y = self.year;
        let mut p = self.patience_of(o, c);
        if let Some(prev) = self.hands.get(&c).and_then(|h| h.sitting.as_ref()).filter(|s| s.with == o && s.year == y && !s.open) {
            if prev.patience <= 0.5 { p = p.min(prev.patience.max(0.0) + 1.5); }
        }
        if let Some(h) = self.hands.get_mut(&c) {
            match h.met.iter_mut().find(|m| m.0 == o) { Some(m) => m.1 += 1, None => h.met.push((o, 1)) }
            if h.met.len() > 200 { h.met.remove(0); }
            h.sitting = Some(Sitting { with: o, year: y, turns: 0, patience: p, ask: None, line: String::new(), asked: vec![], topics: vec![], tone: 0, open: true });
        }
    }

    pub(crate) fn end_sitting(&mut self, c: usize) {
        if let Some(s) = self.sitting_mut(c) { s.open = false; s.ask = None; }
    }

    /// How long `o` will talk with `c`: their feeling for them, how close they are, their temper, mood and station.
    pub fn patience_of(&self, o: usize, c: usize) -> f64 {
        let oc = &self.chars[o];
        let op = self.opinion(o, c);
        let mut p = 3.5 + (op / 20.0).clamp(-2.0, 3.0);
        if oc.spouse == c || oc.loves.iter().any(|l| l.0 == c && matches!(l.1, "lover" | "soulmate")) { p += 3.0; }
        else if [oc.father, oc.mother].contains(&c) || oc.children.contains(&c) { p += 2.5; }
        else if let Some(r) = oc.relations.iter().find(|r| r.0 == c) { p += if r.1 { 2.0 } else { -1.0 }; }
        for (t, v) in [("gregarious", 2.0), ("shy", -1.0), ("impatient", -1.0), ("patient", 1.0), ("kind", 0.5), ("callous", -0.5), ("arrogant", -0.5),
                       ("humble", 0.5), ("compassionate", 0.5), ("paranoid", -0.5), ("lazy", 0.5), ("diligent", -0.5)] {
            if oc.has_trait(t) { p += v; }
        }
        p += match oc.grief > 30.0 || oc.stress > 60.0 { true => -1.0, false => if oc.happy > 25.0 { 1.0 } else { 0.0 } };
        if self.chars[c].renown >= 600.0 || self.realm_ruled_by(c).is_some() { p += 1.0; }
        if (self.realm_ruled_by(o).is_some() || self.realms.get(oc.realm).is_some_and(|r| r.council.contains(&o))) && oc.spouse != c { p -= 1.0; }
        if oc.trade.is_some_and(|t| matches!(t, "innkeeper" | "minstrel" | "peddler" | "beggar" | "servant")) { p += 1.0; }
        p.clamp(1.5, 9.0)
    }

    /// The deed of `c`'s the world talks of, as "slew Ghessa", "cleared Oldmoor Crypt", "rules Varn": the greatest.
    pub fn deed_of(&self, c: usize) -> Option<String> {
        if let Some(k) = self.realm_ruled_by(c) { return Some(format!("rules {}", self.realms[k].name)); }
        let beast = (0..self.monsters.len()).filter(|&m| !self.monsters[m].alive && self.monsters[m].slain_by == c)
            .max_by(|&a, &b| self.monsters[a].power.total_cmp(&self.monsters[b].power));
        if let Some(m) = beast { return Some(format!("slew {}", self.monsters[m].name)); }
        let ruin = self.ruins.ids().find(|&r| self.ruins[r].conquests.iter().any(|x| x.1 == c));
        ruin.map(|r| format!("cleared {}", self.ruins[r].name))
    }

    /// Fill the slots a question needs; false when it cannot be asked now.
    pub(crate) fn ask_slots(&self, o: usize, c: usize, kind: &str, x: &mut Ctx) -> bool {
        let oc = &self.chars[o];
        let k = oc.realm;
        let realm_ok = k < self.realms.len() && self.active(k);
        match kind {
            "ruler" => x.slots.contains_key("ruler") && realm_ok && self.realms[k].ruler != o && self.realms[k].ruler != c,
            "faith" => x.slots.contains_key("faith"),
            "war" => {
                if !realm_ok { return false; }
                let Some(j) = (0..self.realms.len()).find(|&j| self.war[k][j]) else { return false };
                x.slot("foe", self.realms[j].name.clone());
                true
            }
            "beast" => {
                if x.slots.contains_key("beast") { return true; }
                let mut z = Ctx::default();
                if !self.topic_facts(o, c, "beast", &mut z) { return false; }
                for s in ["beast", "beast_kind"] { if let Some(v) = z.slots.get(s) { x.slot(s, v.clone()); } }
                true
            }
            "deed" => match self.deed_of(c) { Some(d) => { x.slot("deed", d); true } None => false },
            "news" => {
                let home = oc.home;
                if home != NONE && home < self.towns.len() {
                    let pos = self.towns[home].pos;
                    if let Some(t) = self.towns.iter().filter(|t| t.alive && t.id != home && t.landmass == self.towns[home].landmass)
                        .min_by(|a, b| crate::monsters::mdist(a.pos, pos).total_cmp(&crate::monsters::mdist(b.pos, pos))) { x.slot("town2", t.name.clone()); }
                }
                true
            }
            "help" => self.raisable_need(o, c, true).is_some() && !self.requests.iter().any(|r| r.giver == o && r.taker == c && r.state <= 2),
            _ => true,
        }
    }

    /// What `o` asks `c` at the end of an exchange, if anything: one question a sitting of each kind, the likelier
    /// those the moment invites (a stranger is asked who they are, talk of the war asks where they stand).
    pub(crate) fn ask_back(&self, o: usize, c: usize, topic: Option<&str>, s: &Sitting, x: &mut Ctx) -> Option<&'static str> {
        let oc = &self.chars[o];
        let stranger = x.tags.contains("rel:stranger");
        let mut w: Vec<(&'static str, f64)> = vec![];
        let t = topic.unwrap_or("");
        let push = |w: &mut Vec<(&'static str, f64)>, k: &'static str, v: f64| if v > 0.0 && !s.asked.contains(&k) { w.push((k, v)); };
        if stranger { push(&mut w, "name", if s.turns <= 2 { 3.0 } else { 1.0 }); push(&mut w, "purpose", if s.turns <= 2 { 2.0 } else { 0.5 }); }
        if x.tags.contains("listener:foreign") || x.tags.contains("listener:stranger") { push(&mut w, "whence", 1.5); }
        if self.deed_of(c).is_some() && !oc.memories.iter().any(|m| m.0 == c && m.1 == "met the one who did it") { push(&mut w, "deed", 2.5); }
        let curious = oc.has_trait("gregarious") || oc.trade.is_some_and(|tr| matches!(tr, "innkeeper" | "peddler" | "minstrel" | "servant" | "beggar"));
        push(&mut w, "news", if curious { 2.0 } else { 0.6 });
        if matches!(t, "ruler" | "taxes" | "crowning" | "council") { push(&mut w, "ruler", 2.5); }
        if matches!(t, "faith" | "heresy" | "death") || oc.has_trait("zealous") { push(&mut w, "faith", if oc.has_trait("zealous") { 2.0 } else { 1.5 }); }
        if matches!(t, "war" | "peace" | "raid") { push(&mut w, "war", 2.5); }
        if matches!(t, "beast" | "raid" | "calamity" | "road") { push(&mut w, "beast", 2.0); }
        if matches!(t, "family" | "love" | "self" | "wedding" | "birth") { push(&mut w, "family", 1.5); }
        if matches!(t, "grief" | "ambition" | "poverty" | "love") { push(&mut w, "advice", 1.2); }
        if s.turns >= 2 && self.opinion(o, c) >= 0.0 && !matches!(t, "need" | "quest") { push(&mut w, "help", 2.5); }
        push(&mut w, "stay", 0.4);
        w.retain(|(k, _)| { let mut z = x.clone(); self.ask_slots(o, c, k, &mut z) });
        if w.is_empty() { return None; }
        // whether they ask at all: about half the time, more for the talkative, less for the shy and the tiring
        let h = mix(mix(o as u64, (c as u64).wrapping_mul(0x9e37)), (self.year as u64).wrapping_mul(31) ^ s.turns as u64);
        let mut chance = 45i64;
        if oc.has_trait("gregarious") { chance += 15; }
        if oc.has_trait("shy") { chance -= 15; }
        if s.patience < 1.75 { chance -= 20; }
        if stranger && s.turns == 1 { chance += 15; }
        if (h % 100) as i64 >= chance { return None; }
        let total: f64 = w.iter().map(|k| k.1).sum();
        let mut r = (mix(h, 0x61736b) % 10_000) as f64 / 10_000.0 * total;
        for (k, v) in &w {
            if r < *v { self.ask_slots(o, c, k, x); return Some(k); }
            r -= v;
        }
        let k = w.last().map(|k| k.0)?;
        self.ask_slots(o, c, k, x);
        Some(k)
    }

    /// `c` answers what `o` asked (`ask`), in the words heard: the answer read, weighed against the speaker's own mind,
    /// remembered, and said back. What it leads to: the speaker's trouble told, or a matter taken up.
    pub(crate) fn answered(&mut self, o: usize, c: usize, ask: &'static str, h: &Heard, x: &mut Ctx, out: &mut Vec<String>) -> Then {
        let on = self.chars[o].name.clone();
        let oc_realm = self.chars[o].realm;
        let mut then = Then::Nothing;
        let yes = h.yes;
        let lean = if h.lean != 0 { h.lean } else { match yes { Some(true) => 1, Some(false) => -1, None => 0 } };
        let named_thing = h.named.first().map(|n| n.1.clone());
        let answer: &'static str = match ask {
            "name" => match &h.given { Some(g) => { x.slot("given", g.clone()); "named" } None => "none" },
            "purpose" => {
                let t = self.topic_from_heard(o, c, h).0.or_else(|| h.topics.iter().copied().find(|t| !matches!(*t, "need" | "quest")));
                match t {
                    Some(t) => { x.slot("topic", crate::talk::TOPICS.iter().find(|x| x.0 == t).map(|x| x.2).unwrap_or(t)); then = Then::Topic(t); "named" }
                    None => if h.acts.contains(&"offer") { then = Then::Offer; "named" } else { "none" },
                }
            }
            "whence" => {
                let place = h.from.clone().map(|f| (f.0, f.1)).or_else(|| h.named.iter().find(|n| matches!(n.0, Ent::Town(_) | Ent::Realm(_))).map(|n| (Some(n.0), n.1.clone())))
                    .or_else(|| h.unknown.clone().map(|u| (None, u)));
                match place {
                    Some((e, said)) => { x.slot("from", said); x.tag("place", self.place_against(o, e)); "named" }
                    None => "none",
                }
            }
            "news" => match named_thing.or_else(|| h.topics.iter().find(|t| !matches!(**t, "need" | "quest" | "self" | "you")).map(|t| crate::talk::TOPICS.iter().find(|x| x.0 == *t).map(|x| x.2.to_string()).unwrap_or_default())) {
                Some(n) if !n.is_empty() => { x.slot("asked", n); "named" }
                _ => "none",
            },
            "ruler" | "war" | "advice" => if lean > 0 { "warm" } else if lean < 0 { "cold" } else if h.named.is_empty() && h.topics.is_empty() { "none" } else if ask == "advice" { "named" } else { "none" },
            _ => match yes { Some(true) => "yes", Some(false) => "no", None => "none" },
        };
        x.tag("ask", ask);
        x.tag("answer", answer);
        // does the speaker share the view given?
        let agree = match ask {
            // a view not given is no view to agree or disagree with
            "ruler" | "war" if !matches!(answer, "warm" | "cold") => None,
            "ruler" => {
                let r = self.realms.get(oc_realm).map(|k| k.ruler).unwrap_or(NONE);
                let likes = r != NONE && self.chars.has(r) && self.opinion(o, r) >= 0.0;
                Some((answer == "warm") == likes)
            }
            "war" => {
                let oc = &self.chars[o];
                let hawk = ["brave", "wrathful", "ambitious", "cruel", "vengeful"].iter().any(|t| oc.has_trait(t))
                    || matches!(crate::talk::station_of(self, o), "soldier" | "ruler" | "council" | "hero" | "lord");
                Some((answer == "warm") == hawk)
            }
            "faith" => Some(answer == "yes" && self.chars[c].religion == self.chars[o].religion),
            _ => None,
        };
        if let Some(a) = agree { x.tag("agree", if a { "yes" } else { "no" }); }
        if ask == "deed" { x.tag("claim", if answer == "yes" { "true" } else { "false" }); }
        // the heart
        let zealous = self.chars[o].has_trait("zealous");
        let (why, v): (&'static str, f64) = match (ask, answer, agree) {
            ("name", "named", _) => ("told me their name", 3.0),
            ("name", _, _) => ("would not give their name", -3.0),
            ("whence", "named", _) => match x.tags.iter().find(|t| t.starts_with("place:")).map(|t| t.as_str()) {
                Some("place:here") => ("is a neighbour", 4.0), Some("place:ours") => ("is of our realm", 2.0), Some("place:enemy") => ("comes from the enemy", -6.0), _ => ("told me where they come from", 1.0),
            },
            ("news", "named", _) => ("brought me news", 3.0),
            ("ruler" | "war", _, Some(true)) => ("thinks as I do", 4.0),
            ("ruler", _, Some(false)) => ("spoke against my mind on the crown", -5.0),
            ("war", _, Some(false)) => ("spoke against my mind on the war", -4.0),
            ("faith", "yes", Some(true)) => ("keeps the faith", 4.0),
            ("faith", "no", _) => if zealous { ("does not keep the faith", -10.0) } else { ("keeps another faith", -1.0) },
            ("beast", "yes", _) => if self.chars[o].has_trait("brave") { ("would face the beast", 4.0) } else { ("would face the beast", 2.0) },
            ("family", "yes" | "no", _) => ("spoke of their family", 1.0),
            ("help", "yes", _) => { then = Then::Offer; ("would hear my trouble", 2.0) }
            ("help", "no", _) => ("would not hear my trouble", -2.0),
            ("advice", "warm" | "cold" | "named", _) => ("gave me counsel", 2.0),
            ("deed", "yes", _) => ("met the one who did it", 6.0),
            ("stay", "yes", _) => ("means to stay", 1.0),
            _ => ("", 0.0),
        };
        if v != 0.0 { self.remember(o, c, why, v, 0.5); }
        if let Some(s) = self.sitting_mut(c) { s.patience += if v > 0.0 { 0.5 } else if v < 0.0 { -0.5 } else { 0.0 }; }
        if let Some(l) = grammar().expand(&format!("say.answer.{ask}"), x, 40) { out.push(format!("{on}: \"{l}\"")); }
        then
    }

    /// Where a place named stands to `o`: this very town, their realm, a foreign realm, an enemy's, or unknown.
    pub(crate) fn place_against(&self, o: usize, e: Option<Ent>) -> &'static str {
        let oc = &self.chars[o];
        let k = oc.realm;
        let realm = match e {
            Some(Ent::Town(t)) => { if t == oc.home { return "here"; } self.towns[t].realm }
            Some(Ent::Realm(j)) => j,
            _ => return "unknown",
        };
        if realm == k { "ours" } else if k < self.realms.len() && realm < self.realms.len() && self.war[k][realm] { "enemy" } else { "foreign" }
    }

    /// The speaker's reactions to what was said (at most two lines), with what they do to the heart. Returns what
    /// they cost of patience (negative) or gave back (positive).
    pub(crate) fn react_to_words(&mut self, o: usize, c: usize, h: &Heard, approach: &str, first: bool, answering: Option<&str>, x: &mut Ctx, out: &mut Vec<String>) -> f64 {
        let on = self.chars[o].name.clone();
        let g = grammar();
        let mut said = 0;
        let mut patience = 0.0;
        let say = |st: &State, sym: &str, x: &Ctx, salt: u64, out: &mut Vec<String>, said: &mut i32| {
            if *said >= 2 { return; }
            if let Some(l) = g.expand(sym, x, salt) { out.push(format!("{on}: \"{l}\"")); *said += 1; }
            let _ = st;
        };
        let oc_trait = |st: &State, t: &str| st.chars[o].has_trait(t);
        let acts = h.acts.clone();
        let has = |a: &str| acts.contains(&a);
        // an insult or a threat first: nothing else said matters as much
        if has("insult") {
            let v = if oc_trait(self, "wrathful") { -18.0 } else if oc_trait(self, "calm") || oc_trait(self, "humble") { -6.0 } else { -12.0 };
            self.remember(o, c, "insulted me", v, 1.0);
            patience -= if oc_trait(self, "wrathful") { 3.0 } else { 2.0 };
            say(self, "say.heard.insult", x, 41, out, &mut said);
        }
        if has("threat") && !matches!(approach, "intimidate" | "threaten") {
            self.remember(o, c, "threatened me", -10.0, 1.0);
            if oc_trait(self, "craven") { self.chars[o].stress = (self.chars[o].stress + 5.0).min(100.0); patience -= 0.5; } else { patience -= 2.0; }
            say(self, "say.heard.threat", x, 42, out, &mut said);
        }
        if has("condolence") && (self.chars[o].grief > 10.0 || x.slots.contains_key("dead")) {
            self.remember(o, c, "shared my grief", 6.0, 0.5);
            self.chars[o].grief = (self.chars[o].grief - 3.0).max(0.0);
            patience += 0.5;
            say(self, "say.heard.condolence", x, 43, out, &mut said);
        }
        if has("apology") {
            let grudge = self.opinion(o, c) < 0.0;
            let v = if !grudge { 1.0 } else if oc_trait(self, "forgiving") { 8.0 } else if oc_trait(self, "vengeful") { 1.0 } else { 4.0 };
            self.remember(o, c, "apologised to me", v, 0.5);
            patience += 0.3;
            say(self, "say.heard.apology", x, 44, out, &mut said);
        }
        if has("thanks") {
            self.remember(o, c, "thanked me", 2.0, 1.0);
            patience += 0.3;
            say(self, "say.heard.thanks", x, 45, out, &mut said);
        }
        if has("flirt") {
            let oc = &self.chars[o];
            let welcome = (oc.spouse == NONE || oc.spouse == c || !self.chars.has(oc.spouse) || !self.chars[oc.spouse].alive) && self.attracted(o, c)
                && self.opinion(o, c) >= 10.0 && !oc.has_trait("chaste") && oc.adult(self.year) && self.chars[c].adult(self.year);
            x.tag("welcome", if welcome { "yes" } else { "no" });
            if welcome { self.remember(o, c, "flirted with me", 5.0, 1.0); } else { self.remember(o, c, "pressed unwanted words on me", -4.0, 1.0); patience -= 0.5; }
            say(self, "say.heard.flirt", x, 46, out, &mut said);
        }
        if has("praise") && approach != "flatter" {
            let v = if oc_trait(self, "arrogant") { 4.0 } else if oc_trait(self, "cynical") { -1.0 } else { 2.0 };
            self.remember(o, c, "spoke well of me", v, 1.0);
            patience += 0.3;
            say(self, "say.heard.praise", x, 47, out, &mut said);
        }
        if has("boast") && answering != Some("deed") {
            if let Some((what, truth)) = h.claim.clone() {
                x.slot("asked", what);
                x.tag("claim", truth);
                match truth {
                    "true" => self.remember(o, c, "did a great deed", 5.0, 0.3),
                    "false" => { self.remember(o, c, "boasted falsely", -8.0, 0.5); patience -= 0.5; }
                    _ => {}
                }
                say(self, "say.heard.boast", x, 48, out, &mut said);
            }
        }
        if has("name") && answering != Some("name") {
            if let Some(gv) = &h.given { x.slot("given", gv.clone()); self.remember(o, c, "told me their name", 2.0, 0.5); say(self, "say.heard.name", x, 49, out, &mut said); }
        }
        if has("origin") && answering != Some("whence") {
            if let Some((e, said_as)) = h.from.clone() {
                x.slot("from", said_as);
                x.tag("place", self.place_against(o, e));
                say(self, "say.heard.origin", x, 50, out, &mut said);
            }
        }
        if has("promise") { say(self, "say.heard.promise", x, 51, out, &mut said); }
        if has("greet") && first && said == 0 { say(self, "say.heard.greeting", x, 52, out, &mut said); }
        if has("whoami") { say(self, "say.heard.whoami", x, 53, out, &mut said); }
        if said == 0 && h.tone < 0 && !has("insult") && !has("threat") {
            self.remember(o, c, "spoke rudely to me", -3.0, 1.0);
            patience -= 1.0;
            say(self, "say.heard.rude", x, 54, out, &mut said);
        } else if said == 0 && h.tone > 0 && mix(fnv(&on), self.year as u64 ^ c as u64) % 100 < 35 && !self.chars[o].has_trait("cynical") {
            self.remember(o, c, "was courteous", 1.0, 1.0);
            patience += 0.3;
            say(self, "say.heard.courteous", x, 55, out, &mut said);
        }
        patience
    }

    /// The topic the words point at, and the thing they name, as the speaker would take it: a person of theirs, a
    /// town, a realm, a beast, a ruin, a relic, a faith, a book or a spell; or the topic their words are about.
    pub fn topic_from_heard(&self, o: usize, c: usize, h: &Heard) -> (Option<&'static str>, Option<(Ent, String)>) {
        let oc = &self.chars[o];
        let k = oc.realm;
        for (e, said) in &h.named {
            let t: Option<&'static str> = match *e {
                Ent::Person(p) => Some(if oc.spouse == p || oc.loves.iter().any(|l| l.0 == p && matches!(l.1, "lover" | "soulmate")) { "love" }
                    else if [oc.father, oc.mother].contains(&p) || oc.children.contains(&p) { "family" }
                    else if self.realms.get(k).is_some_and(|r| r.ruler == p) { "ruler" }
                    else if self.realms.get(k).is_some_and(|r| r.council.contains(&p)) { "council" }
                    else { "gossip" }),
                Ent::Dead(p) => Some(if oc.spouse == p || oc.children.contains(&p) || [oc.father, oc.mother].contains(&p) { "grief" } else { "death" }),
                Ent::Town(t) => Some(if t == oc.home { "town" } else { "place" }),
                Ent::Realm(j) => Some(if j == k { "ruler" } else if k < self.realms.len() && self.war[k][j] { "war" } else if k < self.realms.len() && self.truce[k][j] > self.year { "peace" } else { "realm" }),
                Ent::Beast(m) if !self.monsters[m].alive => None,
                Ent::Beast(m) => Some(if self.monsters[m].kind == "calamity" { "calamity" } else { "beast" }),
                Ent::Ruin(_) => Some("ruin"),
                Ent::Thing(_) => Some("relic"),
                Ent::Faith(_) => Some("faith"),
                Ent::Work(_) => Some("book"),
                Ent::Spell(_) => Some("magic"),
            };
            if let Some(t) = t { return (Some(t), Some((*e, said.clone()))); }
        }
        let _ = c;
        (h.topics.first().copied(), None)
    }

    /// The conversation `c` is in, for whoever plays them: with whom, what they asked and wait to hear, how much
    /// longer they will talk.
    pub fn sitting_view(&self, c: usize) -> Value {
        let Some(s) = self.sitting_of(c) else { return Value::Null };
        let asked = s.ask.map(|_| s.line.clone());
        json!({"with": self.who(s.with), "id": s.with, "exchanges": s.turns, "patience": patience_word(s.patience),
               "they_asked": asked, "asked_kind": s.ask, "exchanges_left": MOST_EXCHANGES.saturating_sub(s.turns)})
    }
}
