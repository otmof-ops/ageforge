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

use crate::beats::Beat;
use crate::hear::{Ent, Heard};
use crate::people::NONE;
use crate::state::State;
use crate::talk::Ctx;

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
    /// What the other said last, in their own words: what a question may give back to them ("The pass above
    /// Araloth?"), and what a voice is told they said.
    pub said: String,
    /// What the talk is of now (`Thread`): what "go on" goes on with.
    pub thread: Option<Thread>,
    /// What the player has said of themselves in this sitting: "stranger" (newly come), "from" (a town of the world,
    /// by its place on the roll), "name" (the name they gave).
    pub claims: Vec<(&'static str, String)>,
    /// Whether their open question has been put again once already (met with "go on"), and whether a trouble of
    /// theirs left unanswered has been brought back once.
    pub nagged: bool,
    pub reminded: bool,
}

/// What a sitting is of now: a trouble of theirs the speaker has asked help with (`request`, a request's id), or a
/// topic and the thing it is about (`focus`, as it was named); and how far it has been opened out (`depth`).
#[derive(Clone, Debug, PartialEq)]
pub struct Thread {
    pub topic: &'static str,
    pub focus: String,
    pub request: usize,
    pub depth: u8,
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
            h.sitting = Some(Sitting { with: o, year: y, turns: 0, patience: p, ask: None, line: String::new(), asked: vec![], topics: vec![], tone: 0, open: true,
                                     said: String::new(), thread: None, claims: vec![], nagged: false, reminded: false });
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
    pub(crate) fn answered(&mut self, o: usize, c: usize, ask: &'static str, h: &Heard, x: &mut Ctx, out: &mut Vec<Beat>) -> Then {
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
        if let Some(l) = self.fresh_line(c, o, &format!("say.answer.{ask}"), x, 40, false) { out.push(Beat::says(format!("answer.{ask}"), l)); }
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

    /// The speaker's reactions to what was said, with what each does to the heart: every act moves it, and the reply
    /// answers them in one line (two acts or more together, `say.heard.multi`, where a line is written for them; else
    /// the weightiest alone). `quiet`: the effects only, the line left to whoever answers (a closing). Returns what they
    /// cost of patience (negative) or gave back (positive).
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn react_to_words(&mut self, o: usize, c: usize, h: &Heard, approach: &str, first: bool, answering: Option<&str>, quiet: bool, x: &mut Ctx, out: &mut Vec<Beat>) -> f64 {
        let on = self.chars[o].name.clone();
        // the reactions that would be said, weightiest first, by symbol and salt
        let mut lines: Vec<(&'static str, u64)> = vec![];
        let mut patience = 0.0;
        let oc_trait = |st: &State, t: &str| st.chars[o].has_trait(t);
        let acts = h.acts.clone();
        let has = |a: &str| acts.contains(&a);
        // an insult or a threat first: nothing else said matters as much
        if has("insult") {
            let v = if oc_trait(self, "wrathful") { -18.0 } else if oc_trait(self, "calm") || oc_trait(self, "humble") { -6.0 } else { -12.0 };
            self.remember(o, c, "insulted me", v, 1.0);
            patience -= if oc_trait(self, "wrathful") { 3.0 } else { 2.0 };
            lines.push(("say.heard.insult", 41));
        }
        if has("threat") && !matches!(approach, "intimidate" | "threaten") {
            self.remember(o, c, "threatened me", -10.0, 1.0);
            if oc_trait(self, "craven") { self.chars[o].stress = (self.chars[o].stress + 5.0).min(100.0); patience -= 0.5; } else { patience -= 2.0; }
            lines.push(("say.heard.threat", 42));
        }
        if has("condolence") && (self.chars[o].grief > 10.0 || x.slots.contains_key("dead")) {
            self.remember(o, c, "shared my grief", 6.0, 0.5);
            self.chars[o].grief = (self.chars[o].grief - 3.0).max(0.0);
            patience += 0.5;
            lines.push(("say.heard.condolence", 43));
        }
        if has("apology") {
            let grudge = self.opinion(o, c) < 0.0;
            let v = if !grudge { 1.0 } else if oc_trait(self, "forgiving") { 8.0 } else if oc_trait(self, "vengeful") { 1.0 } else { 4.0 };
            self.remember(o, c, "apologised to me", v, 0.5);
            patience += 0.3;
            lines.push(("say.heard.apology", 44));
        }
        if has("thanks") {
            self.remember(o, c, "thanked me", 2.0, 1.0);
            patience += 0.3;
            lines.push(("say.heard.thanks", 45));
        }
        if has("flirt") {
            let oc = &self.chars[o];
            let welcome = (oc.spouse == NONE || oc.spouse == c || !self.chars.has(oc.spouse) || !self.chars[oc.spouse].alive) && self.attracted(o, c)
                && self.opinion(o, c) >= 10.0 && !oc.has_trait("chaste") && oc.adult(self.year) && self.chars[c].adult(self.year);
            x.tag("welcome", if welcome { "yes" } else { "no" });
            if welcome { self.remember(o, c, "flirted with me", 5.0, 1.0); } else { self.remember(o, c, "pressed unwanted words on me", -4.0, 1.0); patience -= 0.5; }
            lines.push(("say.heard.flirt", 46));
        }
        if has("praise") && approach != "flatter" {
            let v = if oc_trait(self, "arrogant") { 4.0 } else if oc_trait(self, "cynical") { -1.0 } else { 2.0 };
            self.remember(o, c, "spoke well of me", v, 1.0);
            patience += 0.3;
            lines.push(("say.heard.praise", 47));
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
                lines.push(("say.heard.boast", 48));
            }
        }
        if has("name") && answering != Some("name") {
            if let Some(gv) = &h.given { x.slot("given", gv.clone()); self.remember(o, c, "told me their name", 2.0, 0.5); lines.push(("say.heard.name", 49)); }
        }
        if has("origin") && answering != Some("whence") {
            if let Some((e, said_as)) = h.from.clone() {
                x.slot("from", said_as);
                x.tag("place", self.place_against(o, e));
                lines.push(("say.heard.origin", 50));
            }
        }
        // a newcomer, met for the first time: taken in
        if h.stranger && first { lines.push(("say.heard.newcomer", 58)); }
        if has("promise") { lines.push(("say.heard.promise", 51)); }
        if has("greet") && first && lines.is_empty() { lines.push(("say.heard.greeting", 52)); }
        if has("whoami") { lines.push(("say.heard.whoami", 53)); }
        if lines.is_empty() && h.tone < 0 && !has("insult") && !has("threat") {
            self.remember(o, c, "spoke rudely to me", -3.0, 1.0);
            patience -= 1.0;
            lines.push(("say.heard.rude", 54));
        } else if lines.is_empty() && h.tone > 0 && mix(fnv(&on), self.year as u64 ^ c as u64) % 100 < 35 && !self.chars[o].has_trait("cynical") {
            self.remember(o, c, "was courteous", 1.0, 1.0);
            patience += 0.3;
            lines.push(("say.heard.courteous", 55));
        }
        if quiet || lines.is_empty() { return patience; }
        // one line: the acts answered together, where a line is written for them, else the weightiest
        x.tags.retain(|t| !t.starts_with("heard:"));
        for a in &h.acts { x.tag("heard", a); }
        // (an insult or a threat is answered for itself, never folded into a warm line with the thanks beside it)
        let several = h.acts.iter().filter(|a| !matches!(**a, "more")).count() >= 2 && !has("insult") && !has("threat");
        let multi = if several { self.fresh_line(c, o, "say.heard.multi", x, 57, false) } else { None };
        match multi {
            Some(l) => out.push(Beat::says("react.multi", l)),
            None => {
                let (sym, salt) = lines[0];
                if let Some(l) = self.fresh_line(c, o, sym, x, salt, false) { out.push(Beat::says(format!("react.{}", sym.rsplit('.').next().unwrap_or(sym)), l)); }
            }
        }
        patience
    }

    /// Whether `o` knows the faces of their own town: it is small, or their work or rank puts every face before them.
    pub(crate) fn knows_faces(&self, o: usize) -> bool {
        let oc = &self.chars[o];
        if oc.home == NONE || oc.home >= self.towns.len() { return false; }
        self.folk_count(oc.home) <= 14
            || matches!(oc.trade, Some("innkeeper" | "watchman" | "gravedigger" | "midwife" | "acolyte" | "stablehand" | "ferryman" | "beggar"))
            || self.towns[oc.home].lord == o
            || matches!(crate::talk::station_of(self, o), "ruler" | "lord" | "priest")
    }

    /// The one repair an exchange may need, said before anything else (`repairs.talk`):
    /// - a name given unlike the one given this speaker before;
    /// - a stranger here who says they are from here, in one sitting;
    /// - a false claim to come from the speaker's own town, to one who knows its faces;
    /// - a claim of the world (a death, a life, a war, a peace, a ruler): false and known to be (repaired), or true
    ///   (news the speaker did not have, or news they had).
    ///
    /// The name and the home are kept (`Hand::known_as`, `Sitting::claims`) for the next time. Returns what it cost of
    /// patience, and the repair said, if any.
    pub(crate) fn repair(&mut self, o: usize, c: usize, h: &Heard, x: &mut Ctx, out: &mut Vec<Beat>) -> (f64, Option<&'static str>) {
        let (home_o, home_c) = (self.chars[o].home, self.chars[c].home);
        let mut said: Option<(&'static str, &'static str)> = None;
        let mut patience = 0.0;
        // a second name
        if let Some(g) = h.given.clone() {
            let known = self.hands.get(&c).and_then(|hd| hd.known_as.iter().find(|k| k.0 == o).map(|k| k.1.clone()));
            match known {
                Some(k) if !k.eq_ignore_ascii_case(&g) => {
                    x.slot("given", g.clone());
                    x.slot("known", k);
                    self.remember(o, c, "gave me two names", -4.0, 0.5);
                    patience -= 0.5;
                    said = Some(("say.repair.name", "repair.name"));
                }
                Some(_) => {}
                None => if let Some(hd) = self.hands.get_mut(&c) { hd.known_as.push((o, g.clone())); if hd.known_as.len() > 400 { hd.known_as.remove(0); } },
            }
            if let Some(s) = self.sitting_mut(c) { s.claims.push(("name", g)); }
        }
        // a stranger who is from here, or one from here who is a stranger
        let from_town = match h.from.as_ref().and_then(|f| f.0) { Some(Ent::Town(t)) => Some(t), _ => None };
        let (was_stranger, was_here) = self.sitting_of(c).map(|s| (s.claims.iter().any(|k| k.0 == "stranger"), s.claims.iter().any(|k| k.0 == "from" && k.1 == home_o.to_string()))).unwrap_or((false, false));
        if let Some(s) = self.sitting_mut(c) {
            if h.stranger && !s.claims.iter().any(|k| k.0 == "stranger") { s.claims.push(("stranger", String::new())); }
            if let Some(t) = from_town { s.claims.push(("from", t.to_string())); }
        }
        let here_now = from_town == Some(home_o) && home_o != NONE;
        if said.is_none() && home_o != NONE && ((h.stranger && (was_here || here_now)) || (here_now && was_stranger)) {
            x.slot("town", self.towns[home_o].name.clone());
            x.slot("from", h.from.as_ref().map(|f| f.1.clone()).unwrap_or_else(|| self.towns[home_o].name.clone()));
            self.remember(o, c, "told me two tales of where they come from", -3.0, 0.5);
            patience -= 0.5;
            said = Some(("say.repair.stranger", "repair.stranger"));
        }
        // a false home, said to one who knows the town's faces
        if said.is_none() && here_now && home_c != home_o && self.knows_faces(o) {
            x.slot("from", h.from.as_ref().map(|f| f.1.clone()).unwrap_or_default());
            x.slot("town", self.towns[home_o].name.clone());
            self.remember(o, c, "lied to me about where they come from", -5.0, 0.5);
            patience -= 0.5;
            said = Some(("say.repair.origin", "repair.origin"));
        }
        // a claim of the world: weighed against what the speaker would know
        if said.is_none() {
            let k = self.chars[o].realm;
            for &(e, what) in &h.claims {
                let name = h.named.iter().find(|n| n.0 == e).map(|n| n.1.clone()).unwrap_or_default();
                let verdict: Option<(&'static str, &'static str, &'static str)> = match (e, what) {
                    // (symbol, kind, what was claimed, as said back)
                    (Ent::Person(p), "dead") if self.knows_person(o, p) => Some(("say.repair.alive", "repair.alive", "dead")),
                    (Ent::Dead(p), "dead") => {
                        let known = self.knows_person(o, p) || self.chars[p].died.is_some_and(|d| self.year - d >= 2 && self.chars[p].renown >= 150.0);
                        Some(if known { ("say.news.known", "news.known", "dead") } else { ("say.news.true", "news.true", "dead") })
                    }
                    (Ent::Dead(p), "alive") if self.knows_person(o, p) => Some(("say.repair.dead", "repair.dead", "alive")),
                    (Ent::Beast(m), "dead") if self.knows_about(o, "beast") => Some(if self.monsters[m].alive { ("say.repair.alive", "repair.alive", "dead") } else { ("say.news.known", "news.known", "dead") }),
                    (Ent::Beast(m), "alive") if self.knows_about(o, "beast") && !self.monsters[m].alive => Some(("say.repair.dead", "repair.dead", "alive")),
                    (Ent::Realm(j), "war" | "peace") if k < self.realms.len() && j < self.realms.len() && j != k => {
                        let at_war = self.war[k][j];
                        Some(match (what, at_war) {
                            ("war", true) => ("say.news.known", "news.known", "at war"),
                            ("war", false) => ("say.repair.war", "repair.war", "at war"),
                            ("peace", true) => ("say.repair.war", "repair.war", "at peace"),
                            _ => ("say.news.known", "news.known", "at peace"),
                        })
                    }
                    (Ent::Person(p) | Ent::Dead(p), "ruler") => {
                        let rules = (0..self.realms.len()).any(|j| self.active(j) && self.realms[j].ruler == p);
                        if rules { Some(("say.news.known", "news.known", "on the throne")) }
                        else {
                            let r = self.realms.get(k).map(|r| r.ruler).filter(|&r| r != NONE && self.chars.has(r));
                            match r {
                                Some(r) => {
                                    x.slot("ruler", self.chars[r].name.clone());
                                    if let Some(rl) = self.realms.get(k) { x.slot("realm", rl.name.clone()); }
                                    Some(("say.repair.ruler", "repair.ruler", "on the throne"))
                                }
                                None => None,
                            }
                        }
                    }
                    _ => None,
                };
                let Some((sym, kind, claimed)) = verdict else { continue };
                x.slot("asked", name);
                x.slot("claimed", claimed);
                match kind {
                    "news.true" => { self.remember(o, c, "brought me news", 3.0, 0.5); patience += 0.3; }
                    "repair.alive" | "repair.dead" | "repair.war" | "repair.ruler" => { self.remember(o, c, "spread a false tale", -3.0, 0.5); patience -= 0.3; }
                    _ => {}
                }
                said = Some((sym, kind));
                break;
            }
        }
        let Some((sym, kind)) = said else { return (patience, None) };
        if let Some(l) = self.fresh_line(c, o, sym, x, 70, false) { out.push(Beat::says(kind, l)); }
        (patience, Some(kind))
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
