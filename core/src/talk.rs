//! Talk: conversations with the people of the world, composed from a grammar of authored fragments.
//!
//! **The grammar.** Lines are written in `core/data/talk/*.talk`: under a header `== symbol [criteria]` each line is
//! one alternative. An alternative is text with `[symbol]` (another symbol, expanded in turn), `{slot}` (a fact of
//! the conversation: a name, a place, a beast) and `{a.slot}` (the same with its article); `~` is the empty line. A
//! header's criteria (`trait:cruel`, `rel:friend|kin`, `!mood:glad`, `has:beast`) say when its lines fit. Of the
//! sections whose criteria hold, the more specific are likelier (as Valve's response rules prefer the rule that
//! matches more facts), and the choice among them is a hash of who speaks, to whom, about what, in which year and how
//! often they have spoken of it before: the same conversation reads the same on replay, a repeated one reads
//! differently, and no line ever draws on the world's dice.
//!
//! **What is counted.** `census` counts every distinct line each top-level symbol (`say.*`, `narr.*`, `bark.*`,
//! `pc.*`) can compose, before its slots are filled with names: the honest measure of how much the people of the
//! world can say. The fragments it is composed from are counted beside it.
//!
//! **Conversations.** A played person talks (`talk`) with someone within reach: about a topic (`TOPICS`), or about
//! what is most on the other's mind. The topic gives the facts of the conversation (a war and how it goes, a beast
//! and where it lairs, a relic and who bears it); the speaker's traits, station, mood and feeling for the listener
//! give its voice; an approach (`APPROACHES`) is a speech check, and its outcome moves opinion, draws out what the
//! speaker knows, or settles a request (`requests`). Every topic leads to others (`LEADS`), and what a speaker does not
//! know they send you to someone who would (`referral`): conversations branch, and the branches cross from person to
//! person.

use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

use serde_json::{json, Map, Value};

use crate::hear::Ent;
use crate::beats::Beat;
use crate::people::*;
use crate::state::State;
use crate::tables::*;

// ---------------------------------------------------------------- the grammar

/// The grammar's files, in the order they are read.
pub const FILES: &[(&str, &str)] = &[
    ("core", include_str!("../data/talk/core.talk")),
    ("voice", include_str!("../data/talk/voice.talk")),
    ("social", include_str!("../data/talk/social.talk")),
    ("world", include_str!("../data/talk/world.talk")),
    ("knowledge", include_str!("../data/talk/knowledge.talk")),
    ("society", include_str!("../data/talk/society.talk")),
    ("requests", include_str!("../data/talk/requests.talk")),
    ("approaches", include_str!("../data/talk/approaches.talk")),
    ("barks-a", include_str!("../data/talk/barks-a.talk")),
    ("barks-b", include_str!("../data/talk/barks-b.talk")),
    ("sittings", include_str!("../data/talk/sittings.talk")),
    ("requests2", include_str!("../data/talk/requests2.talk")),
    ("folk", include_str!("../data/talk/folk.talk")),
    ("hearing", include_str!("../data/talk/hearing.talk")),
    ("focus", include_str!("../data/talk/focus.talk")),
    ("threads", include_str!("../data/talk/threads.talk")),
    ("repairs", include_str!("../data/talk/repairs.talk")),
];

/// The criteria keys a section may test, and the slots a line may name.
pub const CRITERIA: [&str; 62] = [
    "trait", "rel", "op", "station", "people", "sex", "age", "mood", "listener", "again", "has", "school", "class", "amb", "amb_met",
    "origin", "faith", "zeal", "fam", "subj", "ruler", "war", "famine", "plague", "raid", "beast", "size", "ruin", "relic", "book",
    "magic", "price", "port", "town", "harvest", "season", "dead", "love", "outcome", "approach", "kind", "stage", "undead", "race",
    "heard", "rank",
    // a conversation of several exchanges (`sitting`), the words heard (`hear`), townsfolk (`folk`), and the places named
    "turn", "patience", "tone", "ask", "answer", "agree", "welcome", "claim", "place", "realm", "trade", "lsex",
    // the thread of a sitting, whether the listener is of the town, what the speaker holds against them, a closing
    "local", "grudge", "deep", "closing",
];
pub const SLOTS: [&str; 57] = [
    "speaker", "listener", "town", "realm", "ruler", "season", "year", "foe", "beast", "beast_kind", "place", "ruin", "guardian",
    "relic", "bearer", "work", "author", "dead", "subject", "faith", "god", "spouse", "child", "lover", "rival", "councillor", "seat",
    "good", "town2", "outlaw", "stranger", "spell", "origin", "target", "reward", "giver", "deadline", "referee", "role", "topic",
    "battle", "old_ruler", "people", "kin", "item", "amount", "craft", "event",
    "given", "from", "asked", "trade", "realm2", "ruler2", "deed",
    "known", "claimed",
];

#[derive(Debug)]
pub enum Part { Text(String), Sym(String), Slot(String), ASlot(String) }

#[derive(Debug)]
pub enum Crit { Any(String, Vec<String>), Not(String, Vec<String>), Has(String) }

#[derive(Debug)]
pub struct Section {
    pub crit: Vec<Crit>,
    pub alts: Vec<Vec<Part>>,
    pub file: &'static str,
    pub line: usize,
    /// Each alternative's weight: the square root of the lines it can compose (a plain line weighs 1), so a richer
    /// composition is said more often, but not in proportion; and their sum.
    pub weights: Vec<u64>,
    pub weight: u64,
}

pub struct Grammar { pub syms: HashMap<String, Vec<Section>>, pub errors: Vec<String> }

/// The slots that name something real of the world: a line with one of them filled is grounded.
pub const WORLD_SLOTS: [&str; 34] = ["town", "realm", "ruler", "foe", "beast", "beast_kind", "place", "ruin", "guardian", "relic", "bearer", "work",
    "author", "dead", "subject", "god", "spouse", "child", "lover", "rival", "councillor", "seat", "good", "town2", "outlaw", "stranger", "spell",
    "battle", "kin", "item", "realm2", "ruler2", "given", "from"];

/// Whether a line names something real of the world: one of its world slots, filled.
pub fn grounded_line(l: &str, x: &Ctx) -> bool {
    WORLD_SLOTS.iter().any(|k| x.slots.get(*k).is_some_and(|v| v.len() > 2 && l.contains(v.as_str())))
}

/// The facts of one moment of conversation: tags its sections are matched on, slots its lines are filled from.
#[derive(Clone, Debug, Default)]
pub struct Ctx { pub tags: HashSet<String>, pub slots: HashMap<String, String>, pub seed: u64 }

impl Ctx {
    /// The same moment for the narrator, who knows the played person's name whether or not the one they talk to
    /// has been told it: `{listener}` is the name only in what is said aloud (`State::name_known_by`).
    pub fn narrated(&self, name: &str) -> Ctx { let mut n = self.clone(); n.slot("listener", name); n }
    pub fn tag(&mut self, k: &str, v: &str) { self.tags.insert(format!("{k}:{v}")); }
    pub fn slot(&mut self, k: &str, v: impl Into<String>) { let v = v.into(); if !v.is_empty() { self.slots.insert(k.to_string(), v); } }
    /// Whether a criterion holds in this moment.
    pub fn holds(&self, c: &Crit) -> bool {
        match c {
            Crit::Any(k, vs) => vs.iter().any(|v| self.tags.contains(&format!("{k}:{v}"))),
            Crit::Not(k, vs) => !vs.iter().any(|v| self.tags.contains(&format!("{k}:{v}"))),
            Crit::Has(s) => self.slots.contains_key(s),
        }
    }
}

fn fnv(s: &str) -> u64 { s.bytes().fold(0xcbf29ce484222325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3)) }
fn mix(a: u64, b: u64) -> u64 {
    let mut z = a ^ b.wrapping_add(0x9e3779b97f4a7c15).wrapping_add(a << 6).wrapping_add(a >> 2);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
    z ^ (z >> 31)
}

fn parse_alt(s: &str, file: &str, line: usize, errors: &mut Vec<String>) -> Vec<Part> {
    let mut parts = vec![];
    let mut text = String::new();
    let mut it = s.char_indices().peekable();
    while let Some((i, ch)) = it.next() {
        if ch == '[' || ch == '{' {
            let close = if ch == '[' { ']' } else { '}' };
            match s[i + 1..].find(close) {
                Some(j) => {
                    let name = &s[i + 1..i + 1 + j];
                    if !text.is_empty() { parts.push(Part::Text(std::mem::take(&mut text))); }
                    if ch == '[' { parts.push(Part::Sym(name.to_string())); }
                    else if let Some(n) = name.strip_prefix("a.") { parts.push(Part::ASlot(n.to_string())); }
                    else { parts.push(Part::Slot(name.to_string())); }
                    for _ in 0..=j { it.next(); }
                }
                None => { errors.push(format!("{file}:{line}: an unclosed {ch}")); text.push(ch); }
            }
        } else {
            text.push(ch);
        }
    }
    if !text.is_empty() { parts.push(Part::Text(text)); }
    parts
}

fn parse_crit(tok: &str) -> Crit {
    if let Some(s) = tok.strip_prefix("has:") { return Crit::Has(s.to_string()); }
    let (neg, t) = match tok.strip_prefix('!') { Some(t) => (true, t), None => (false, tok) };
    let (k, v) = t.split_once(':').unwrap_or((t, "yes"));
    let vs: Vec<String> = v.split('|').map(String::from).collect();
    if neg { Crit::Not(k.to_string(), vs) } else { Crit::Any(k.to_string(), vs) }
}

impl Grammar {
    pub fn parse(files: &[(&'static str, &'static str)]) -> Grammar {
        let mut syms: HashMap<String, Vec<Section>> = HashMap::new();
        let mut errors = vec![];
        for &(file, text) in files {
            let mut cur: Option<(String, Section)> = None;
            for (n, raw) in text.lines().enumerate() {
                let line = raw.trim();
                if line.is_empty() || line.starts_with('#') { continue; }
                if let Some(h) = line.strip_prefix("==") {
                    if let Some((name, sec)) = cur.take() { syms.entry(name).or_default().push(sec); }
                    let mut toks = h.split_whitespace();
                    let name = toks.next().unwrap_or("").to_string();
                    if name.is_empty() { errors.push(format!("{file}:{}: a header without a symbol", n + 1)); }
                    let rest: String = toks.collect::<Vec<_>>().join(" ");
                    let rest = rest.trim().trim_start_matches('[').trim_end_matches(']');
                    let crit = rest.split_whitespace().map(parse_crit).collect();
                    cur = Some((name, Section { crit, alts: vec![], file, line: n + 1, weights: vec![], weight: 0 }));
                    continue;
                }
                let Some((_, sec)) = cur.as_mut() else { errors.push(format!("{file}:{}: a line before any header", n + 1)); continue };
                let alt = if line == "~" { vec![] } else { parse_alt(line, file, n + 1, &mut errors) };
                sec.alts.push(alt);
            }
            if let Some((name, sec)) = cur.take() { syms.entry(name).or_default().push(sec); }
        }
        let mut g = Grammar { syms, errors };
        g.weigh();
        g
    }

    /// Weighs every alternative by the square root of the lines it can compose (`Section::weights`).
    fn weigh(&mut self) {
        let mut memo = HashMap::new();
        let mut all: Vec<(String, usize, Vec<u64>)> = vec![];
        for (name, secs) in &self.syms {
            for (i, sec) in secs.iter().enumerate() {
                let w = sec.alts.iter().map(|alt| {
                    let n = alt.iter().fold(1u128, |n, p| if let Part::Sym(s) = p { n.saturating_mul(self.count_at(s, &mut memo, &mut HashSet::new()).max(1)) } else { n });
                    ((n.min(1 << 40) as f64).sqrt() as u64).max(1)
                }).collect();
                all.push((name.clone(), i, w));
            }
        }
        for (name, i, w) in all {
            let sec = &mut self.syms.get_mut(&name).unwrap()[i];
            sec.weight = w.iter().sum();
            sec.weights = w;
        }
    }

    /// One line of `sym` for the moment `ctx`, or None when nothing fits (a slot it needs is missing).
    pub fn expand(&self, sym: &str, ctx: &Ctx, salt: u64) -> Option<String> {
        let raw = self.expand_at(sym, ctx, salt, 0)?;
        Some(tidy(&raw))
    }

    fn expand_at(&self, sym: &str, ctx: &Ctx, salt: u64, depth: u32) -> Option<String> {
        if depth > 10 { return None; }
        let secs = self.syms.get(sym)?;
        // each line weighs by its section's specificity (a line written for one condition of the moment counts as
        // three plain lines, for two as five), so lines written for a temper colour it without being worn out, and
        // the plain lines keep their share (measured: `many_distinct_lines_are_said_in_a_living_world`)
        let elig: Vec<(&Section, u64)> = secs.iter().filter(|s| !s.alts.is_empty() && s.crit.iter().all(|c| ctx.holds(c)))
            .map(|s| (s, (1 + 2 * s.crit.len() as u64) * s.weight)).collect();
        if elig.is_empty() { return None; }
        let total: u64 = elig.iter().map(|e| e.1).sum();
        for attempt in 0..10u64 {
            let h = mix(mix(ctx.seed, fnv(sym)), salt.wrapping_add(attempt.wrapping_mul(0x51ed)));
            let mut r = h % total;
            let mut sec = elig[0].0;
            for (s, w) in &elig { if r < *w { sec = s; break; } r -= w; }
            let mut r = mix(h, 0xa5a5) % sec.weight;
            let mut ix = 0;
            for (i, w) in sec.weights.iter().enumerate() { if r < *w { ix = i; break; } r -= w; }
            let alt = &sec.alts[ix];
            if let Some(t) = self.render(alt, ctx, h, depth) { return Some(t); }
        }
        None
    }

    fn render(&self, alt: &[Part], ctx: &Ctx, h: u64, depth: u32) -> Option<String> {
        let mut out = String::new();
        for (i, p) in alt.iter().enumerate() {
            match p {
                Part::Text(t) => out.push_str(t),
                Part::Slot(n) => out.push_str(ctx.slots.get(n)?),
                Part::ASlot(n) => out.push_str(&crate::prose::a(ctx.slots.get(n)?)),
                Part::Sym(n) => out.push_str(&self.expand_at(n, ctx, mix(h, i as u64 + 1), depth + 1)?),
            }
        }
        Some(out)
    }

    /// How many distinct lines `sym` can compose, before its slots are filled: every alternative of every section,
    /// each the product of what its symbols can compose.
    pub fn count(&self, sym: &str) -> u128 {
        let mut memo: HashMap<String, u128> = HashMap::new();
        self.count_at(sym, &mut memo, &mut HashSet::new())
    }

    fn count_at(&self, sym: &str, memo: &mut HashMap<String, u128>, stack: &mut HashSet<String>) -> u128 {
        if let Some(&n) = memo.get(sym) { return n; }
        if !stack.insert(sym.to_string()) { return 1; }
        let mut total: u128 = 0;
        for sec in self.syms.get(sym).into_iter().flatten() {
            for alt in &sec.alts {
                let mut n: u128 = 1;
                for p in alt { if let Part::Sym(s) = p { n = n.saturating_mul(self.count_at(s, memo, stack).max(1)); } }
                total = total.saturating_add(n);
            }
        }
        stack.remove(sym);
        memo.insert(sym.to_string(), total);
        total
    }

    /// The census: lines each top-level symbol can compose, their sum, and the fragments they are composed from.
    pub fn census(&self) -> Census {
        let mut top: Vec<(String, u128)> = self.syms.keys().filter(|s| ["say.", "narr.", "bark.", "pc."].iter().any(|p| s.starts_with(p)))
            .map(|s| (s.clone(), self.count(s))).collect();
        top.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        let fragments = self.syms.values().flatten().map(|s| s.alts.len()).sum();
        let sections = self.syms.values().map(|v| v.len()).sum();
        Census { lines: top.iter().map(|t| t.1).sum(), fragments, sections, symbols: self.syms.len(), top }
    }

    /// Every symbol named and never defined, every slot or criterion the engine does not know.
    pub fn problems(&self) -> Vec<String> {
        let mut out = self.errors.clone();
        for (name, secs) in &self.syms {
            for s in secs {
                for c in &s.crit {
                    let k = match c { Crit::Any(k, _) | Crit::Not(k, _) => k.as_str(), Crit::Has(sl) => { if !SLOTS.contains(&sl.as_str()) { out.push(format!("{}:{}: unknown slot {sl} in has:", s.file, s.line)); } continue; } };
                    if !CRITERIA.contains(&k) { out.push(format!("{}:{}: unknown criterion {k} on {name}", s.file, s.line)); }
                }
                for alt in &s.alts {
                    for p in alt {
                        match p {
                            Part::Sym(x) if !self.syms.contains_key(x) => out.push(format!("{}:{}: {name} names {x}, which is never defined", s.file, s.line)),
                            Part::Slot(x) | Part::ASlot(x) if !SLOTS.contains(&x.as_str()) => out.push(format!("{}:{}: unknown slot {x} on {name}", s.file, s.line)),
                            _ => {}
                        }
                    }
                }
            }
        }
        out.sort();
        out.dedup();
        out
    }
}

pub struct Census { pub lines: u128, pub fragments: usize, pub sections: usize, pub symbols: usize, pub top: Vec<(String, u128)> }

/// Spaces and capitals put right after composing.
fn tidy(s: &str) -> String {
    let mut t = s.split_whitespace().collect::<Vec<_>>().join(" ");
    for (a, b) in [(" .", "."), (" ,", ","), (" ?", "?"), (" !", "!"), (" ;", ";"), (" :", ":"), ("..", "."), (",.", "."), (".,", ","),
                   (" the the ", " the "), ("The the ", "The "), (" the The ", " the "), ("the the ", "the ")] { t = t.replace(a, b); }
    let mut out = String::with_capacity(t.len());
    let mut cap = true;
    for ch in t.chars() {
        if cap && ch.is_alphabetic() { out.extend(ch.to_uppercase()); cap = false; } else { out.push(ch); }
        if matches!(ch, '.' | '!' | '?') { cap = true; }
    }
    out
}

/// The world's grammar, read once.
pub fn grammar() -> &'static Grammar {
    static G: OnceLock<Grammar> = OnceLock::new();
    G.get_or_init(|| Grammar::parse(FILES))
}

// ---------------------------------------------------------------- topics, leads and approaches

/// The topics of conversation: (id, the words a player may name it by, how it is spoken of).
pub const TOPICS: [(&str, &str, &str); 46] = [
    ("weather", "weather|the weather|seasons|the season|sky", "the weather"),
    ("harvest", "harvest|crops|fields|the harvest|food", "the harvest"),
    ("town", "town|the town|this place|home|here", "the town"),
    ("self", "yourself|you|how are you|them|their life", "how they are"),
    ("family", "family|children|kin|spouse|husband|wife", "their family"),
    ("work", "work|trade|craft|calling|what they do", "their work"),
    ("past", "past|their past|where they come from|origin|story", "their past"),
    ("ambition", "ambition|dreams|what they want|hopes|goal", "what they want"),
    ("faith", "faith|gods|the gods|religion|prayer|god", "the faith"),
    ("gossip", "gossip|news of people|people|others", "the people they know"),
    ("ruler", "ruler|the ruler|king|queen|crown|throne|lord", "the ruler"),
    ("council", "council|the council|court", "the council"),
    ("love", "love|lovers|heart|marriage", "love"),
    ("grief", "grief|loss|the dead they mourn|mourning", "their grief"),
    ("you", "me|what they think of me|myself|my name", "what they make of you"),
    ("history", "history|old days|the past age|old wars|legends", "the old days"),
    ("war", "war|the war|battle|fighting|the enemy|foe", "the war"),
    ("peace", "peace|the peace|truce", "the peace"),
    ("famine", "famine|hunger|starving|bread", "the hunger"),
    ("plague", "plague|sickness|pestilence|fever|disease", "the sickness"),
    ("raid", "raid|the raid|raiders|attack", "the raid"),
    ("beast", "beast|monster|the beast|the monster|creature", "the beast"),
    ("calamity", "calamity|the calamity|doom|great beast", "the calamity"),
    ("ruin", "ruin|ruins|the ruin|dungeon|tomb|old places", "the ruin"),
    ("relic", "relic|treasure|the relic|artifact|weapon of legend", "the relic"),
    ("book", "book|books|learning|writing|a book", "books and learning"),
    ("magic", "magic|sorcery|spells|wizards|mages", "magic"),
    ("trade", "trade|market|prices|goods|merchants", "trade"),
    ("road", "road|roads|travel|the way|journey", "the roads"),
    ("sea", "sea|ships|the sea|pirates|harbour", "the sea"),
    ("crime", "crime|thieves|outlaws|bounty|bounties|wanted", "crime"),
    ("heresy", "heresy|heretics|other faiths|unbelievers", "heresy"),
    ("death", "death|the dead|who died|funeral", "a death"),
    ("crowning", "crowning|the new ruler|coronation|succession", "the new ruler"),
    ("wedding", "wedding|the wedding|marriage", "a wedding"),
    ("birth", "birth|the child|newborn|a birth", "a birth"),
    ("strangers", "strangers|outsiders|newcomers|foreigners", "strangers"),
    ("poverty", "poverty|the poor|hard times|money", "hard times"),
    ("taxes", "taxes|tax|the tax|levies", "the taxes"),
    ("building", "building|buildings|works|walls|the mill", "the building"),
    ("plots", "plots|plotting|treason|conspiracy|secrets", "plots"),
    ("need", "trouble|help|their trouble|need|what troubles them|favour|work for me|task", "what troubles them"),
    ("quest", "quest|the quest|our bargain|the task|the job|reward", "the task between you"),
    ("rumours", "rumours|rumors|news|what they have heard|tidings", "rumours"),
    ("place", "that town|another town|the town named", "that town"),
    ("realm", "that realm|another realm|the realm named", "that realm"),
];

/// Which topics a topic leads to: the branches a conversation can take next.
pub fn leads(topic: &str) -> &'static [&'static str] {
    match topic {
        "weather" => &["harvest", "road", "sea", "town"], "harvest" => &["famine", "trade", "taxes", "weather", "faith"],
        "town" => &["building", "ruler", "trade", "crime", "strangers", "raid", "rumours"], "self" => &["family", "work", "grief", "ambition", "love", "past"],
        "family" => &["love", "grief", "birth", "wedding", "self"], "work" => &["trade", "ambition", "book", "magic", "need"],
        "past" => &["history", "family", "faith", "strangers"], "ambition" => &["need", "ruler", "council", "work", "magic"],
        "faith" => &["heresy", "death", "magic", "grief"], "gossip" => &["love", "ruler", "crime", "plots", "council"],
        "ruler" => &["council", "war", "taxes", "crowning", "plots", "gossip"], "council" => &["ruler", "plots", "war", "taxes"],
        "love" => &["family", "gossip", "wedding", "grief"], "grief" => &["death", "faith", "family", "need"], "you" => &["gossip", "need", "rumours"],
        "history" => &["ruin", "relic", "war", "calamity", "book"], "war" => &["ruler", "death", "famine", "raid", "need", "peace"],
        "peace" => &["war", "trade", "ruler"], "famine" => &["harvest", "ruler", "trade", "need", "poverty"],
        "plague" => &["death", "faith", "magic", "need"], "raid" => &["beast", "need", "town", "building"],
        "beast" => &["raid", "ruin", "relic", "need", "calamity"], "calamity" => &["beast", "magic", "faith", "history"],
        "ruin" => &["relic", "beast", "book", "history", "need"], "relic" => &["ruin", "book", "magic", "crime", "history"],
        "book" => &["magic", "history", "relic", "work"], "magic" => &["book", "relic", "calamity", "faith"],
        "trade" => &["road", "sea", "taxes", "poverty", "famine"], "road" => &["trade", "crime", "beast", "town"],
        "sea" => &["trade", "crime", "strangers"], "crime" => &["plots", "town", "need", "gossip"], "heresy" => &["faith", "ruler", "plots"],
        "death" => &["grief", "crowning", "faith", "need"], "crowning" => &["ruler", "council", "plots"], "wedding" => &["love", "family", "gossip"],
        "birth" => &["family", "faith"], "strangers" => &["magic", "rumours", "you"], "poverty" => &["taxes", "famine", "trade", "need"],
        "taxes" => &["ruler", "poverty", "war"], "building" => &["town", "ruler", "trade"], "plots" => &["ruler", "council", "crime", "need"],
        "need" => &["quest", "rumours"], "quest" => &["need", "rumours"], "rumours" => &["beast", "ruin", "relic", "plots", "gossip", "strangers"],
        "place" => &["road", "trade", "war", "rumours"], "realm" => &["war", "peace", "ruler", "trade", "rumours"],
        _ => &["rumours"],
    }
}

/// The approaches a speaker may take, each tried as a speech check (`dialogue::speech_checks_for`).
pub const APPROACHES: [(&str, &str, &str); 11] = [
    ("ask", "", "ask plainly"),
    ("persuade", "Diplomacy", "persuade them with good words"),
    ("reason", "Reasoning", "reason with them"),
    ("inspire", "Inspiration", "stir them"),
    ("deceive", "Deception", "deceive them"),
    ("probe", "Espionage", "draw out what they hide"),
    ("intimidate", "Intimidation", "frighten them"),
    ("flatter", "Diplomacy", "flatter them"),
    ("comfort", "Inspiration", "comfort them"),
    ("threaten", "Intimidation", "threaten them"),
    ("bribe", "", "pay them (gold)"),
];

/// Conversations a played person may hold in a year (they cost no other undertaking).
pub const TALKS_A_YEAR: u8 = 8;

// ---------------------------------------------------------------- the facts of a conversation

pub(crate) fn station_of(st: &State, o: usize) -> &'static str {
    let ch = &st.chars[o];
    if st.realm_ruled_by(o).is_some() { return "ruler"; }
    if st.realms.iter().any(|r| r.council.contains(&o)) { return "council"; }
    if !ch.lordships.is_empty() || !ch.duchies.is_empty() { return "lord"; }
    if ch.hero { return "hero"; }
    match ch.profession {
        Some("priest") => return "priest", Some("merchant") => return "merchant", Some("smith") => return "smith",
        Some("pirate") | Some("captain") => return "sailor", _ => {}
    }
    if ch.classes.iter().any(|x| CLASSES[x.0].school >= 0 && x.1 >= 5) { return "mage"; }
    if ch.attr(4, st.year) >= 16.0 { return "scholar"; }
    if ch.classes.iter().any(|x| matches!(CLASSES[x.0].name, "Rogue" | "Assassin" | "Shadowblade")) { return "rogue"; }
    if ch.classes.iter().any(|x| matches!(CLASSES[x.0].name, "Warrior" | "Knight" | "Warlord" | "Sentinel" | "Commander")) && ch.level >= 5 { return "soldier"; }
    "commoner"
}

/// What the work of each calling is called, as an activity (`{craft}`); a calling not here is "work".
const CLASS_CRAFT: &[(&str, &str)] = &[
    ("Warrior", "soldiering"), ("Knight", "knighthood"), ("Ranger", "woodcraft"), ("Wizard", "wizardry"), ("Priest", "ministry"), ("Druid", "druidry"),
    ("Runesmith", "runesmithing"), ("Shaman", "spirit-work"), ("Necromancer", "necromancy"), ("Archmage", "wizardry"), ("Spellblade", "blade-work"),
    ("Saint", "ministry"), ("Lich", "necromancy"), ("Dragonslayer", "dragon-hunting"), ("Warlord", "soldiering"), ("Rune-Lord", "rune-craft"),
    ("Archdruid", "druidry"), ("Spirit-King", "spirit-work"), ("Sentinel", "guard-work"), ("Duelist", "swordplay"), ("Berserker", "soldiering"),
    ("Lancer", "soldiering"), ("Elementalist", "elementalism"), ("Enchanter", "enchanting"), ("Oracle", "soothsaying"), ("Geomancer", "geomancy"),
    ("Hexer", "hexcraft"), ("Medium", "spirit-work"), ("Monk", "devotion"), ("Bard", "minstrelsy"), ("Beastmaster", "beast-taming"), ("Alchemist", "alchemy"),
    ("Artificer", "artifice"), ("Scribe", "scribing"), ("Commander", "soldiering"), ("Templar", "soldiering"), ("Inquisitor", "inquiry"),
    ("Stormcaller", "storm-calling"), ("Pyromancer", "fire-craft"), ("Chronomancer", "time-craft"), ("Diviner", "divination"), ("Illusionist", "illusion"),
    ("Soulbinder", "soul-binding"), ("Gravewarden", "grave-keeping"), ("Warden", "wardenship"), ("Spellsword", "blade-work"), ("Runecarver", "rune-carving"),
    ("Starcaller", "star-reading"), ("Dawnbringer", "ministry"), ("Worldsinger", "song-craft"), ("Lorekeeper", "lore-keeping"), ("Plaguelord", "plague-craft"),
    ("Kingbreaker", "soldiering"), ("Thousand-Hands", "work"),
];

/// What `o` is, as a person (`{trade}`: an innkeeper, a smith, a druid), and what they do, as an activity (`{craft}`:
/// innkeeping, smithing, druidry; "work" when nothing better fits). A townsperson by their trade; a smith, a merchant
/// or a priest by their profession; one far along a calling by its name; anyone else by their station. Those whose
/// work is best not named (thieves, assassins) are named by their station.
pub fn trade_and_craft(st: &State, o: usize) -> (&'static str, &'static str) {
    let ch = &st.chars[o];
    if let Some(t) = ch.trade {
        let craft = crate::folk::TRADES.iter().find(|x| x.0 == t).map(|x| x.1).unwrap_or("work");
        let noun = match (t, ch.female) { ("watchman", true) => "watchwoman", ("ferryman", true) => "ferrywoman", _ => t };
        return (noun, craft);
    }
    match ch.profession {
        Some("smith") => return ("smith", "smithing"), Some("enchanter") => return ("enchanter", "enchanting"), Some("alchemist") => return ("alchemist", "alchemy"),
        Some("merchant") => return ("merchant", "trading"), Some("priest") => return ("priest", "ministry"), Some("shipwright") => return ("shipwright", "shipbuilding"),
        Some("captain") => return ("captain", "seafaring"), Some("tamer") => return ("beast-tamer", "beast-taming"), _ => {}
    }
    if let Some(&(k, lv)) = ch.classes.last() {
        let name = CLASSES[k].name;
        if let Some(&(_, craft)) = CLASS_CRAFT.iter().find(|x| x.0 == name) {
            if lv >= 5 || ch.level >= 5 || CLASSES[k].school >= 0 {
                return (crate::folk::interned(&name.to_lowercase()), craft);
            }
        }
    }
    match station_of(st, o) {
        "ruler" => ("ruler", "rule"), "council" => ("councillor", "counsel"), "lord" => (if ch.female { "lady" } else { "lord" }, "lordship"),
        "hero" => ("adventurer", "adventuring"), "priest" => ("priest", "ministry"), "merchant" => ("merchant", "trading"), "smith" => ("smith", "smithing"),
        "sailor" => ("sailor", "seafaring"), "mage" => ("mage", "magecraft"), "scholar" => ("scholar", "study"), "soldier" => ("soldier", "soldiering"),
        "rogue" => ("traveller", "work"), _ => (if ch.female { "townswoman" } else { "townsman" }, "work"),
    }
}

fn mood_of(ch: &Character) -> &'static str {
    if ch.grief > 30.0 { "grieving" } else if ch.stress > 60.0 { "weary" } else if ch.happy < -15.0 { "sad" } else if ch.happy > 25.0 { "glad" } else { "even" }
}

impl State {
    /// The base facts of `o` speaking to `c`: who they are, how they stand to each other, where they are.
    pub fn talk_ctx(&self, o: usize, c: usize, salt: u64) -> Ctx {
        let y = self.year;
        let (oc, cc) = (&self.chars[o], &self.chars[c]);
        let mut x = Ctx { seed: mix(mix(o as u64, (c as u64).wrapping_mul(0x9e37)), (y as u64).wrapping_mul(31) ^ salt), ..Default::default() };
        for &p in &oc.personality { x.tag("trait", PERSONALITY[p]); }
        x.tag("station", station_of(self, o));
        x.tag("people", &SINGULAR[oc.people.min(3)].to_lowercase());
        x.tag("sex", if oc.female { "woman" } else { "man" });
        let frac = oc.age(y) as f64 / LIFESPAN[oc.people.min(3)];
        x.tag("age", if frac < 0.22 { "young" } else if frac > 0.6 { "old" } else { "grown" });
        x.tag("mood", mood_of(oc));
        if oc.undead { x.tag("undead", "yes"); }
        if let Some(r) = self.race_of(o) { x.tag("race", &crate::callings_table::RACES[r].0.replace("the ", "").replace(' ', "-")); }
        if let Some(s) = self.school(oc) { x.tag("school", &SCHOOLS[s].to_lowercase()); }
        if let Some(&(k, _)) = oc.classes.last() { x.tag("class", &CLASSES[k].name.to_lowercase().replace(' ', "-")); }
        x.tag("amb", oc.ambition);
        x.tag("amb_met", if oc.ambition_met.is_some() { "yes" } else { "no" });
        x.tag("origin", oc.origin);
        // how the speaker stands to the listener
        let rel = if oc.spouse == c { "spouse" } else if oc.loves.iter().any(|l| l.0 == c && matches!(l.1, "lover" | "soulmate")) { "lover" }
            else if [oc.father, oc.mother].contains(&c) || oc.children.contains(&c) || (oc.father != NONE && oc.father == cc.father) { "kin" }
            else if let Some(r) = oc.relations.iter().find(|r| r.0 == c) { if r.1 { "friend" } else { "rival" } }
            else if self.realm_ruled_by(c) == Some(oc.realm) { "liege" }
            else if self.realm_ruled_by(o) == Some(cc.realm) { "vassal" }
            else if oc.memories.iter().any(|m| m.0 == c) { "known" } else { "stranger" };
        x.tag("rel", rel);
        let op = self.opinion(o, c);
        x.tag("op", if op >= 40.0 { "warm" } else if op >= 10.0 { "fair" } else if op > -20.0 { "cool" } else { "cold" });
        // how the speaker sees the listener
        if cc.renown >= 600.0 { x.tag("listener", "famous"); } else if cc.renown < 30.0 { x.tag("listener", "unknown"); }
        if self.realm_ruled_by(c).is_some() { x.tag("listener", "ruler"); }
        if self.school(cc).is_some() && self.tier(cc) >= 4 { x.tag("listener", "mage"); }
        if cc.hero { x.tag("listener", "hero"); }
        if cc.custom { x.tag("listener", "stranger"); }
        if cc.undead { x.tag("listener", "undead"); }
        if cc.people != oc.people { x.tag("listener", "foreign"); }
        if cc.bounty >= 50.0 { x.tag("listener", "wanted"); }
        if self.realm_ruled_by(o).is_some() || oc.renown > cc.renown * 3.0 + 100.0 { x.tag("rank", "above"); } else if cc.renown > oc.renown * 3.0 + 100.0 || self.realm_ruled_by(c).is_some() { x.tag("rank", "below"); } else { x.tag("rank", "even"); }
        // names
        x.slot("speaker", oc.name.clone());
        // the listener by name when the speaker knows it (told it, kin or friend, or it is famous); else as anyone would
        // address a stranger
        x.slot("listener", self.name_known_by(o, c).unwrap_or_else(|| self.address_of(o, c).to_string()));
        let k = oc.realm;
        if k < self.realms.len() {
            x.slot("realm", self.realms[k].name.clone());
            let r = self.realms[k].ruler;
            if r != NONE && self.chars.has(r) { x.slot("ruler", plain_name(self, r)); }
        }
        if oc.home != NONE && oc.home < self.towns.len() { x.slot("town", self.towns[oc.home].name.clone()); }
        let season = ["spring", "summer", "autumn", "winter"][(mix(y as u64, 7) % 4) as usize];
        x.slot("season", season);
        x.tag("season", season);
        x.slot("year", y.to_string());
        x.slot("people", PEOPLES[oc.people.min(3)]);
        let f = oc.religion.min(self.religions.len().saturating_sub(1));
        if !self.religions.is_empty() { x.slot("faith", self.religions[f].name.clone()); x.slot("god", self.religions[f].deity.clone()); }
        if oc.spouse != NONE && self.chars.has(oc.spouse) { x.slot("spouse", self.chars[oc.spouse].name.clone()); }
        if let Some(&k) = oc.children.iter().find(|&&k| self.chars.has(k) && self.chars[k].alive) { x.slot("child", self.chars[k].name.clone()); }
        if let Some(r) = oc.relations.iter().find(|r| !r.1 && self.chars.has(r.0) && self.chars[r.0].alive) { x.slot("rival", self.chars[r.0].name.clone()); }
        // what they are and do; their household, on every line, so no line claims a wife, a husband or children they
        // do not have; the listener's sex, so no line calls a woman "lad"
        let (trade, craft) = trade_and_craft(self, o);
        x.slot("trade", trade);
        x.slot("craft", craft);
        if let Some(t) = oc.trade { x.tag("trade", t); } else if oc.profession == Some("smith") { x.tag("trade", "smith"); }
        let living = |p: usize| p != NONE && self.chars.has(p) && self.chars[p].alive;
        x.tag("fam", if living(oc.spouse) { "married" } else if oc.spouse != NONE || !oc.former.is_empty() { "widowed" } else { "unwed" });
        x.tag("fam", if oc.children.iter().any(|&k| living(k)) { "children" } else { "childless" });
        if oc.children.iter().any(|&k| self.chars.has(k) && !self.chars[k].alive) { x.tag("fam", "bereaved"); }
        x.tag("lsex", if cc.female { "woman" } else { "man" });
        x.tag("turn", "first");
        x.tag("patience", "eager");
        x.tag("tone", "plain");
        x
    }

    /// Add the facts of `topic` to a conversation; false when the speaker has nothing to say of it.
    pub fn topic_facts(&self, o: usize, c: usize, topic: &str, x: &mut Ctx) -> bool { self.topic_facts_on(o, c, topic, None, x) }

    /// The facts of `topic`, about the thing `focus` when the listener named one (the wyvern they asked after, not the
    /// nearest beast; the man they named, not the speaker's own friend); false when the speaker has nothing to say of it.
    pub fn topic_facts_on(&self, o: usize, c: usize, topic: &str, focus: Option<Ent>, x: &mut Ctx) -> bool {
        let y = self.year;
        let oc = &self.chars[o];
        let home = oc.home;
        let ht = (home != NONE && home < self.towns.len() && self.towns[home].alive).then_some(home);
        let k = oc.realm;
        let realm_ok = k < self.realms.len() && self.active(k);
        x.slot("topic", TOPICS.iter().find(|t| t.0 == topic).map(|t| t.2).unwrap_or(topic));
        match topic {
            "weather" | "self" | "you" | "past" | "ambition" | "work" | "rumours" => true,
            "harvest" => { let Some(t) = ht else { return false }; let s = &self.towns[t];
                x.tag("harvest", if s.famine > 0.0 { "famine" } else if s.food_prod > s.pop * 1.1 { "good" } else { "poor" }); true }
            "town" => { let Some(t) = ht else { return false }; let s = &self.towns[t];
                if s.capital { x.tag("town", "capital"); }
                if s.port { x.tag("port", "yes"); x.tag("town", "port"); }
                x.tag("town", if s.poverty > 0.5 { "poor" } else if s.wealth > s.pop * 2.0 { "thriving" } else { "middling" });
                if s.walls >= 3 { x.tag("town", "walled"); } true }
            "family" => {
                x.tag("fam", if oc.spouse != NONE && self.chars.has(oc.spouse) && self.chars[oc.spouse].alive { "married" } else if oc.spouse != NONE { "widowed" } else { "unwed" });
                let kids = oc.children.iter().filter(|&&k| self.chars.has(k) && self.chars[k].alive).count();
                x.tag("fam", if kids > 0 { "children" } else { "childless" });
                if oc.children.iter().any(|&k| self.chars.has(k) && !self.chars[k].alive) { x.tag("fam", "bereaved"); }
                true
            }
            "faith" => {
                let same = match focus { Some(Ent::Faith(f)) => oc.religion == f, _ => oc.religion == self.chars[c].religion };
                x.tag("faith", if same { "same" } else { "other" });
                x.tag("zeal", if oc.has_trait("zealous") { "zealous" } else if oc.has_trait("cynical") { "cynical" } else { "plain" });
                true
            }
            "gossip" => {
                if let Some(Ent::Person(p)) = focus {
                    if !self.chars.has(p) || !self.chars[p].alive || p == o || p == c { return false; }
                    let pc = &self.chars[p];
                    let how = if oc.spouse == p { "spouse" } else if oc.children.contains(&p) { "child" } else if [oc.father, oc.mother].contains(&p) { "parent" }
                        else if oc.father != NONE && (oc.father == pc.father || (oc.mother != NONE && oc.mother == pc.mother)) { "kin" }
                        else if oc.loves.iter().any(|l| l.0 == p && matches!(l.1, "lover" | "soulmate")) { "lover" }
                        else if oc.vendettas.iter().any(|v| v.0 == p) { "enemy" }
                        else if let Some(r) = oc.relations.iter().find(|r| r.0 == p) { if r.1 { "friend" } else { "rival" } }
                        else if realm_ok && self.realms[k].ruler == p { "ruler" }
                        else if realm_ok && self.realms[k].council.contains(&p) { "councillor" }
                        else if pc.bounty >= 20.0 { "outlaw" }
                        else if pc.hero { "hero" }
                        else if (pc.home == home && home != NONE) || oc.memories.iter().any(|m| m.0 == p) || pc.renown > 300.0 { "" }
                        else { "stranger" };
                    if !how.is_empty() { x.tag("subj", how); }
                    if how == "councillor" {
                        if let Some(i) = self.realms[k].council.iter().position(|&m| m == p) { x.slot("seat", crate::agency::COUNCIL_SEATS[i]); }
                    }
                    x.slot("subject", pc.name.clone());
                    for &q in pc.personality.iter().take(2) { x.tag("kind", PERSONALITY[q]); }
                    return true;
                }
                let subj = oc.relations.iter().find(|r| r.0 != c && self.chars.has(r.0) && self.chars[r.0].alive).map(|r| (r.0, if r.1 { "friend" } else { "rival" }))
                    .or_else(|| oc.loves.iter().find(|l| l.0 != c && self.chars.has(l.0) && self.chars[l.0].alive && l.1 == "lover").map(|l| (l.0, "lover")))
                    .or_else(|| { let r = if realm_ok { self.realms[k].ruler } else { NONE }; (r != NONE && r != o && r != c && self.chars.has(r)).then_some((r, "ruler")) });
                let Some((s, how)) = subj else { return false };
                x.tag("subj", how);
                x.slot("subject", self.chars[s].name.clone());
                for &p in self.chars[s].personality.iter().take(2) { x.tag("kind", PERSONALITY[p]); }
                true
            }
            "ruler" | "crowning" | "taxes" => {
                if !realm_ok { return false; }
                let r = self.realms[k].ruler;
                if r == NONE || !self.chars.has(r) || r == o { return false; }
                let rc = &self.chars[r];
                let op = self.opinion(o, r);
                x.tag("ruler", if op >= 30.0 { "loved" } else if op <= -30.0 { "hated" } else { "doubted" });
                if rc.tyranny >= 40.0 { x.tag("ruler", "tyrant"); }
                let reign = rc.ruled.map(|r| y - r.1).unwrap_or(0);
                if reign <= 3 { x.tag("ruler", "new"); } else if reign >= 25 { x.tag("ruler", "old"); }
                if topic == "crowning" && reign > 4 { return false; }
                if topic == "taxes" { x.tag("price", if self.realms[k].tax_now > 0.18 { "dear" } else { "fair" }); }
                true
            }
            "council" => {
                if !realm_ok { return false; }
                if let Some(Ent::Person(p)) = focus {
                    if let Some(i) = self.realms[k].council.iter().position(|&m| m == p && m != o) {
                        x.slot("councillor", self.chars[p].name.clone());
                        x.slot("seat", crate::agency::COUNCIL_SEATS[i]);
                        return true;
                    }
                }
                let Some((i, &m)) = self.realms[k].council.iter().enumerate().find(|(_, &m)| m != NONE && m != o && self.chars.has(m) && self.chars[m].alive) else { return false };
                x.slot("councillor", self.chars[m].name.clone());
                x.slot("seat", crate::agency::COUNCIL_SEATS[i]);
                true
            }
            "love" => {
                let named = match focus { Some(Ent::Person(p)) => Some(p), _ => None };
                let lover = oc.loves.iter().find(|l| named.is_none_or(|p| l.0 == p) && self.chars.has(l.0) && matches!(l.1, "lover" | "soulmate" | "spouse"));
                match lover {
                    Some(l) => { x.slot("lover", self.chars[l.0].name.clone());
                        let back = self.chars[l.0].loves.iter().any(|m| m.0 == o);
                        x.tag("love", if !self.chars[l.0].alive { "lost" } else if !back { "unrequited" } else if l.1 == "lover" && oc.spouse != l.0 && oc.spouse != NONE { "affair" } else { "happy" }); }
                    None => x.tag("love", "none"),
                }
                true
            }
            "grief" | "death" => {
                if let Some(Ent::Dead(d)) = focus {
                    if !self.chars.has(d) || self.chars[d].alive { return false; }
                    x.slot("dead", self.chars[d].name.clone());
                    let how = self.chars[d].cause.clone().unwrap_or_default();
                    x.tag("dead", if oc.spouse == d || oc.former.contains(&d) { "spouse" } else if oc.children.contains(&d) { "child" } else if [oc.father, oc.mother].contains(&d) { "parent" }
                        else if realm_ok && self.realms[k].reigns.iter().any(|r| r.id == d) { "ruler" }
                        else if oc.relations.iter().any(|r| r.0 == d) || oc.memories.iter().any(|m| m.0 == d) { "friend" }
                        else if self.chars[d].renown > 300.0 { "famous" } else { "stranger" });
                    x.tag("dead", if how.contains("murder") || how.contains("slain") || how.contains("killed") || how.contains("put to death") { "violent" } else if how.contains("age") { "age" } else if how.contains("ill") || how.contains("plague") { "illness" } else { "other" });
                    return true;
                }
                // the most lately dead the speaker knew: kin, spouse, friend, their ruler
                let known: Vec<usize> = [oc.spouse, oc.father, oc.mother].into_iter().chain(oc.children.iter().copied()).chain(oc.relations.iter().map(|r| r.0))
                    .chain(if realm_ok { self.realms[k].reigns.iter().rev().take(2).map(|r| r.id).collect::<Vec<_>>() } else { vec![] })
                    .filter(|&d| d != NONE && self.chars.has(d) && !self.chars[d].alive && self.chars[d].died.is_some_and(|dy| y - dy <= 10)).collect();
                let Some(&d) = known.iter().max_by_key(|&&d| self.chars[d].died.unwrap_or(0)) else { return false };
                x.slot("dead", self.chars[d].name.clone());
                let how = self.chars[d].cause.clone().unwrap_or_default();
                x.tag("dead", if oc.spouse == d { "spouse" } else if oc.children.contains(&d) { "child" } else if [oc.father, oc.mother].contains(&d) { "parent" }
                    else if realm_ok && self.realms[k].reigns.iter().any(|r| r.id == d) { "ruler" } else { "friend" });
                x.tag("dead", if how.contains("murder") || how.contains("slain") || how.contains("killed") || how.contains("put to death") { "violent" } else if how.contains("age") { "age" } else if how.contains("ill") || how.contains("plague") { "illness" } else { "other" });
                true
            }
            "history" => {
                let Some(b) = self.battles_fought.iter().rev().nth((mix(o as u64, 3) % 5) as usize).or(self.battles_fought.last()) else { return false };
                x.slot("battle", crate::war::clash_name(&b.1, b.4, b.5));
                x.slot("event", format!("the year {}", b.0));
                true
            }
            "war" | "peace" => {
                if !realm_ok { return false; }
                let named = match focus { Some(Ent::Realm(j)) if j < self.realms.len() => Some(j), _ => None };
                let foe = named.filter(|&j| self.war[k][j]).or_else(|| (0..self.realms.len()).find(|&j| self.war[k][j]));
                if topic == "war" {
                    let Some(j) = foe else { return false };
                    x.slot("foe", self.realms[j].name.clone());
                    let score = self.wars.iter().find(|w| (w.attacker == k && w.defender == j) || (w.attacker == j && w.defender == k)).map(|w| if w.attacker == k { w.score } else { -w.score }).unwrap_or(0.0);
                    x.tag("war", if score > 25.0 { "winning" } else if score < -25.0 { "losing" } else { "even" });
                    let since = self.war_since[k][j];
                    x.tag("war", if y - since <= 1 { "new" } else if y - since >= 8 { "long" } else { "ongoing" });
                    true
                } else {
                    if foe.is_some() { return false; }
                    let truce = named.filter(|&j| j != k && self.truce[k][j] > y)
                        .or_else(|| (0..self.realms.len()).filter(|&j| j != k && self.active(j) && self.truce[k][j] > y).max_by_key(|&j| self.truce[k][j]));
                    match truce { Some(j) => { x.slot("foe", self.realms[j].name.clone()); x.tag("war", "truce"); } None => x.tag("war", "none") }
                    true
                }
            }
            "famine" => {
                let near = ht.map(|t| self.towns_near_talk(t, 25.0)).unwrap_or_default();
                if let Some(t) = ht.filter(|&t| self.towns[t].famine > 0.0) { x.tag("famine", "here"); x.slot("place", self.towns[t].name.clone()); true }
                else if let Some(&t) = near.iter().find(|&&t| self.towns[t].famine > 0.0) { x.tag("famine", "near"); x.slot("place", self.towns[t].name.clone()); true }
                else { false }
            }
            "plague" => {
                let Some(t) = ht else { return false };
                if self.towns[t].sick_now > 0.0 { x.tag("plague", "here"); x.slot("place", self.towns[t].name.clone()); true }
                else if let Some(&n) = self.towns_near_talk(t, 30.0).iter().find(|&&n| self.towns[n].sick_now > 0.0) { x.tag("plague", "near"); x.slot("place", self.towns[n].name.clone()); true }
                else { false }
            }
            "raid" => {
                let Some(t) = ht else { return false };
                let s = &self.towns[t];
                if y - s.raided_year > 3 || s.raided_year == 0 { return false; }
                x.tag("raid", if s.raided_by != NONE && s.raided_by < self.monsters.len() { "beast" } else { "raiders" });
                if s.raided_by != NONE && s.raided_by < self.monsters.len() { x.slot("beast", beast_name(&self.monsters[s.raided_by].name)); }
                x.slot("place", s.name.clone());
                true
            }
            "beast" | "calamity" => {
                let pos = self.place_of(o);
                let named = match focus {
                    Some(Ent::Beast(m)) if m < self.monsters.len() && self.monsters[m].alive => {
                        let mo = &self.monsters[m];
                        let heard_of = mo.kind == "calamity" || mo.power > 2000.0 || pos.is_some_and(|p| crate::monsters::mdist(mo.pos, p) <= 120.0);
                        heard_of.then_some(m)
                    }
                    _ => None,
                };
                let pick = if named.is_some() { named } else if topic == "calamity" { self.beasts.iter().copied().find(|&m| self.monsters[m].alive && self.monsters[m].kind == "calamity") }
                    else { pos.and_then(|p| self.beasts.iter().copied().filter(|&m| self.monsters[m].alive && !self.monsters[m].sea && self.monsters[m].kind != "calamity")
                        .min_by(|&a, &b| crate::monsters::mdist(self.monsters[a].pos, p).total_cmp(&crate::monsters::mdist(self.monsters[b].pos, p)))
                        .filter(|&m| crate::monsters::mdist(self.monsters[m].pos, p) <= 40.0)) };
                let Some(m) = pick else { return false };
                let mo = &self.monsters[m];
                x.slot("beast", beast_name(&mo.name));
                x.slot("beast_kind", mo.kind);
                x.tag("beast", mo.kind);
                x.tag("size", if mo.kind == "calamity" { "calamity" } else if mo.power > 2000.0 { "great" } else if mo.power > 300.0 { "fell" } else { "small" });
                if let Some(t) = self.nearest_town_to(mo.pos) { x.slot("place", self.towns[t].name.clone()); }
                true
            }
            "ruin" => {
                let Some(p) = self.place_of(o) else { return false };
                let mut best: Option<(f64, usize)> = None;
                match focus {
                    Some(Ent::Ruin(r)) if self.ruins.has(r) && (crate::monsters::mdist(self.ruins[r].pos, p) <= 120.0 || self.knows_about(o, "ruin")) => best = Some((0.0, r)),
                    _ => self.ruins_near(p, 40.0, |r| { let d = crate::monsters::mdist(self.ruins[r].pos, p); if best.is_none_or(|b| d < b.0) { best = Some((d, r)); } }),
                }
                let Some((_, r)) = best else { return false };
                let ru = &self.ruins[r];
                x.slot("ruin", ru.name.clone());
                x.slot("guardian", ru.boss.0.clone());
                x.tag("ruin", ru.kind);
                x.tag("ruin", if ru.conquered.is_some() { "cleared" } else if ru.floors >= 5 { "deep" } else { "shallow" });
                if let Some(t) = self.nearest_town_to(ru.pos) { x.slot("place", self.towns[t].name.clone()); }
                true
            }
            "relic" => {
                let named = match focus { Some(Ent::Thing(i)) if self.items.has(i) => Some(i), _ => None };
                let Some(it) = named.or_else(|| self.items.ids().filter(|&i| self.items[i].rarity >= 5).max_by_key(|&i| (mix(i as u64, o as u64) % 97, i))) else { return false };
                x.slot("relic", self.items[it].name.clone());
                match self.where_is(it) {
                    crate::acts::Place::Person(b) => { x.slot("bearer", self.chars[b].name.clone()); x.tag("relic", "borne"); }
                    crate::acts::Place::Treasury(k2) => { x.slot("place", self.realms[k2].name.clone()); x.tag("relic", "treasury"); }
                    crate::acts::Place::Ruin(r) => { x.slot("ruin", self.ruins[r].name.clone()); x.tag("relic", "ruin"); }
                    crate::acts::Place::Beast(m) => { x.slot("beast", beast_name(&self.monsters[m].name)); x.tag("relic", "hoard"); }
                    _ => x.tag("relic", "lost"),
                }
                true
            }
            "book" => {
                let named = match focus { Some(Ent::Work(i)) => self.works.get(i).filter(|w| w.lost.is_none()), _ => None };
                let w = named.or_else(|| self.works.iter().filter(|w| w.lost.is_none() && matches!(w.kind, "treatise" | "philosophy" | "chronicle" | "epic" | "theology") && (ht.is_some_and(|t| w.copies.contains(&t)) || w.realm == k)).last());
                let Some(w) = w else { return false };
                x.slot("work", w.title.clone());
                if w.maker < self.chars.len() && self.chars.has(w.maker) { x.slot("author", self.chars[w.maker].name.clone()); }
                x.tag("book", w.kind);
                true
            }
            "magic" => {
                x.tag("magic", if self.school(oc).is_some() { "caster" } else if oc.has_trait("zealous") || oc.has_trait("paranoid") { "fearful" } else { "wondering" });
                let named = match focus { Some(Ent::Spell(s)) => crate::spells::catalogue().iter().find(|sp| sp.id == s).map(|sp| sp.name.clone()), _ => None };
                if let Some(s) = named.or_else(|| self.known_spells(o).first().map(|&i| crate::spells::catalogue()[i].name.clone())) { x.slot("spell", s); }
                true
            }
            "trade" => {
                let Some(t) = ht else { return false };
                let Some(m) = self.trade.markets.iter().find(|m| m.town == t) else { return false };
                let g = (0..m.price.0.len()).max_by(|&a, &b| m.price.0[a].total_cmp(&m.price.0[b])).unwrap_or(0);
                x.slot("good", crate::goods::GOODS[g].name);
                x.tag("price", if m.price.0[g] > 1.5 * m.norm.0[g].max(0.01) { "dear" } else { "fair" });
                true
            }
            "road" => {
                let Some(t) = ht else { return false };
                let other = self.towns_near_talk(t, 30.0).into_iter().find(|&n| n != t);
                let Some(n) = other else { return false };
                x.slot("town2", self.towns[n].name.clone());
                true
            }
            "sea" => { let Some(t) = ht else { return false }; if !self.towns[t].port { return false; } x.tag("port", "yes"); true }
            "crime" => {
                let Some(t) = ht else { return false };
                let out = self.living.iter().copied().find(|&p| p != o && p != c && self.chars.has(p) && self.chars[p].alive && self.chars[p].home == t && self.chars[p].bounty >= 20.0);
                match out { Some(p) => { x.slot("outlaw", self.chars[p].name.clone()); x.tag("kind", "outlaw"); } None => x.tag("kind", "quiet") }
                true
            }
            "heresy" => {
                if !realm_ok { return false; }
                x.tag("faith", if oc.religion == self.realms[k].faith { "same" } else { "other" });
                x.tag("zeal", if oc.has_trait("zealous") { "zealous" } else if oc.has_trait("cynical") { "cynical" } else { "plain" });
                true
            }
            "wedding" | "birth" => {
                let recent = if topic == "wedding" { oc.children.iter().copied().find(|&k| self.chars.has(k) && self.chars[k].spouse != NONE && self.chars[k].alive) }
                    else { oc.children.iter().copied().find(|&k| self.chars.has(k) && self.chars[k].alive && y - self.chars[k].born <= 3) };
                let Some(kid) = recent else { return false };
                x.slot("kin", self.chars[kid].name.clone());
                true
            }
            "strangers" => {
                let Some(t) = ht else { return false };
                let s = self.living.iter().copied().find(|&p| p != o && self.chars.has(p) && self.chars[p].alive && self.chars[p].custom && (self.chars[p].home == t || self.chars[p].renown > 500.0));
                let Some(p) = s else { return false };
                x.slot("stranger", self.chars[p].name.clone());
                if p == c { x.tag("listener", "stranger"); }
                true
            }
            "poverty" => { let Some(t) = ht else { return false }; if self.towns[t].poverty < 0.3 { return false; } x.tag("town", "poor"); true }
            "building" => { let Some(t) = ht else { return false }; let s = &self.towns[t];
                let b = (0..8).max_by_key(|&b| s.bld[b]).unwrap_or(0); if s.bld[b] == 0 { return false; }
                x.slot("item", crate::stewardship::BUILDINGS[b].0.to_lowercase()); true }
            "plots" => {
                if !realm_ok { return false; }
                let spy = self.realms[k].council[2] == o;
                x.tag("station", if spy { "spymaster" } else { station_of(self, o) });
                true
            }
            "need" | "quest" => true,
            "place" => {
                let Some(Ent::Town(t)) = focus else { return false };
                if t >= self.towns.len() || !self.towns[t].alive || ht == Some(t) { return false; }
                let s = &self.towns[t];
                x.slot("place", s.name.clone());
                if s.realm < self.realms.len() { x.slot("realm2", self.realms[s.realm].name.clone()); }
                let d = ht.map(|h| crate::monsters::mdist(self.towns[h].pos, s.pos)).unwrap_or(99.0);
                x.tag("place", if d <= 25.0 { "near" } else { "far" });
                x.tag("place", self.place_against(o, Some(Ent::Town(t))));
                if s.capital { x.tag("place", "capital"); }
                if s.port { x.tag("place", "port"); }
                if s.walls >= 3 { x.tag("place", "walled"); }
                x.tag("place", if s.poverty > 0.5 { "poor" } else if s.wealth > s.pop * 2.0 { "thriving" } else { "middling" });
                if s.famine > 0.0 { x.tag("place", "famine"); }
                if s.sick_now > 0.0 { x.tag("place", "plague"); }
                if s.raided_year > 0 && y - s.raided_year <= 3 { x.tag("place", "raided"); }
                let born = oc.birthplace == t;
                if born { x.tag("place", "born"); }
                let kin = [oc.spouse, oc.father, oc.mother].into_iter().chain(oc.children.iter().copied())
                    .find(|&p| p != NONE && self.chars.has(p) && self.chars[p].alive && self.chars[p].home == t);
                if let Some(p) = kin { x.tag("place", "kin"); x.slot("kin", self.chars[p].name.clone()); }
                if d > 60.0 && !born && kin.is_none() { x.tag("place", "unknown"); }
                if let Some(m) = self.beasts.iter().copied().filter(|&m| self.monsters[m].alive && !self.monsters[m].sea && crate::monsters::mdist(self.monsters[m].pos, s.pos) <= 25.0)
                    .min_by(|&a, &b| crate::monsters::mdist(self.monsters[a].pos, s.pos).total_cmp(&crate::monsters::mdist(self.monsters[b].pos, s.pos))) {
                    x.slot("beast", beast_name(&self.monsters[m].name));
                }
                true
            }
            "realm" => {
                let Some(Ent::Realm(j)) = focus else { return false };
                if j >= self.realms.len() || !self.active(j) || j == k { return false; }
                let rj = &self.realms[j];
                x.slot("realm2", rj.name.clone());
                if rj.ruler != NONE && self.chars.has(rj.ruler) && self.chars[rj.ruler].alive { x.slot("ruler2", plain_name(self, rj.ruler)); }
                let cap = self.capital_of(j);
                if cap != NONE && cap < self.towns.len() { x.slot("place", self.towns[cap].name.clone()); }
                if realm_ok {
                    let r = &self.realms[k];
                    x.tag("realm", if self.war[k][j] { "foe" } else if self.truce[k][j] > y { "truce" } else if r.allies.contains(&j) { "ally" }
                        else if r.overlord == j { "overlord" } else if rj.overlord == k { "vassal" } else { "foreign" });
                } else { x.tag("realm", "foreign"); }
                x.tag("realm", if self.alive_towns_of(j).len() >= 6 { "great" } else { "small" });
                x.tag("faith", if rj.faith == oc.religion { "same" } else { "other" });
                true
            }
            _ => false,
        }
    }

    fn towns_near_talk(&self, t: usize, reach: f64) -> Vec<usize> {
        let pos = self.towns[t].pos;
        self.towns.iter().filter(|s| s.alive && s.id != t && s.landmass == self.towns[t].landmass && crate::monsters::mdist(s.pos, pos) <= reach).map(|s| s.id).collect()
    }

    fn nearest_town_to(&self, pos: (usize, usize)) -> Option<usize> {
        self.towns.iter().filter(|s| s.alive).min_by(|a, b| crate::monsters::mdist(a.pos, pos).total_cmp(&crate::monsters::mdist(b.pos, pos))).map(|s| s.id)
    }

    /// What is most on speaker `o`'s mind when `c` comes to them: the topics they would raise, likeliest first.
    pub fn salient_topics(&self, o: usize, c: usize) -> Vec<(f64, &'static str)> {
        let mut out: Vec<(f64, &'static str)> = vec![];
        let oc = &self.chars[o];
        if self.requests_between(o, c).iter().any(|r| r.state == 2) { out.push((10.0, "quest")); }
        if let Some(n) = self.raisable_need(o, c, false) { out.push((3.0 + n.urgency, "need")); }
        if oc.grief > 30.0 { out.push((4.0, "grief")); }
        let probe = |t: &'static str| { let mut x = Ctx::default(); self.topic_facts(o, c, t, &mut x) };
        for (w, t) in [(4.5, "war"), (4.5, "famine"), (4.0, "plague"), (4.0, "raid"), (3.5, "beast"), (3.0, "calamity"), (2.5, "crowning"), (2.5, "death"),
                       (2.0, "gossip"), (1.5, "crime"), (1.5, "strangers"), (1.2, "harvest"), (1.0, "town"), (1.0, "work"), (0.8, "ruin"), (0.6, "weather")] {
            if probe(t) { out.push((w + (mix(o as u64, fnv(t)) % 100) as f64 / 200.0, t)); }
        }
        out.sort_by(|a, b| b.0.total_cmp(&a.0));
        out
    }

    /// A topic by what the player called it: its id, its words, or the name of something it is about.
    pub fn topic_named(&self, o: usize, c: usize, about: &str) -> Option<&'static str> {
        let a = about.trim().to_lowercase();
        let a = a.trim_start_matches("about ").trim_start_matches("the ");
        if let Some(t) = TOPICS.iter().find(|t| t.0 == a || t.1.split('|').any(|w| w.trim_start_matches("the ") == a)) { return Some(t.0); }
        // a name: a beast, a ruin, a relic, a person
        if self.beast_named(o, a).is_some() { return Some("beast"); }
        if self.ruin_named(o, a).is_some() { return Some("ruin"); }
        if self.thing_named(o, a).is_some() { return Some("relic"); }
        if self.person_named(o, a).is_some_and(|p| p != c) { return Some("gossip"); }
        TOPICS.iter().find(|t| a.contains(t.0)).map(|t| t.0)
    }

    // ---------------------------------------------------------------- what a speaker knows, and who would know

    /// Whether speaker `o` would know the hidden matter of `topic` (where a beast lairs, who bears a relic, who plots).
    pub fn knows_about(&self, o: usize, topic: &str) -> bool {
        if self.chars[o].trade.is_some_and(|t| crate::folk::trade_knows(t, topic)) { return true; }
        let st = station_of(self, o);
        match topic {
            "beast" | "raid" => true,
            "ruin" | "calamity" | "history" => matches!(st, "hero" | "scholar" | "mage" | "lord" | "ruler" | "council" | "rogue" | "soldier"),
            "relic" => matches!(st, "hero" | "scholar" | "mage" | "lord" | "ruler" | "council" | "rogue" | "merchant") || self.chars[o].renown > 150.0,
            "plots" => st == "council" && self.realms.get(self.chars[o].realm).is_some_and(|r| r.council[2] == o) || st == "rogue" || st == "ruler",
            "book" | "magic" => matches!(st, "scholar" | "mage" | "priest" | "council"),
            "trade" | "road" | "sea" => matches!(st, "merchant" | "sailor" | "lord" | "commoner" | "smith"),
            "heresy" | "faith" => matches!(st, "priest" | "ruler" | "council") || self.chars[o].has_trait("zealous"),
            _ => true,
        }
    }

    /// Someone of speaker `o`'s realm who would know of `topic`, for a referral.
    pub fn referral(&self, o: usize, c: usize, topic: &str) -> Option<(usize, &'static str)> {
        let k = self.chars[o].realm;
        if k >= self.realms.len() { return None; }
        let council = &self.realms[k].council;
        let seat = |i: usize, role: &'static str| (council[i] != NONE && council[i] != o && council[i] != c && self.chars.has(council[i]) && self.chars[council[i]].alive).then_some((council[i], role));
        let by_station = |want: &str, role: &'static str| self.living.iter().copied()
            .filter(|&p| p != o && p != c && self.chars.has(p) && self.chars[p].alive && self.chars[p].realm == k && station_of(self, p) == want)
            .max_by(|&a, &b| self.chars[a].renown.total_cmp(&self.chars[b].renown)).map(|p| (p, role));
        match topic {
            "plots" | "crime" => seat(2, "the spymaster").or_else(|| by_station("rogue", "a rogue who hears things")),
            "war" | "raid" => seat(0, "the marshal").or_else(|| by_station("soldier", "a soldier")),
            "ruin" | "history" | "book" => seat(4, "the loremaster").or_else(|| by_station("scholar", "a scholar")),
            "magic" | "calamity" => seat(3, "the court mage").or_else(|| by_station("mage", "a mage")),
            "relic" | "beast" => by_station("hero", "a hero who hunts such things").or_else(|| seat(4, "the loremaster")),
            "trade" | "road" | "sea" | "taxes" => seat(1, "the steward").or_else(|| by_station("merchant", "a merchant")),
            "faith" | "heresy" => by_station("priest", "a priest"),
            _ => None,
        }
    }

    // ---------------------------------------------------------------- the conversation

    /// A played person talks with someone (`acts::talk`): one exchange of a conversation. The first exchange of the
    /// year with someone opens a sitting (`sitting`): a greeting, and one of the year's conversations spent; later ones
    /// go on with it, until the player takes their leave or the other's patience is spent. In each exchange the other
    /// reacts to the player's own words (`hear`), answers what they asked them back, settles a request, speaks of a
    /// topic (the one named, the thing the words named, or what is on their mind), weighs an approach, and may ask
    /// something back. Returns the exchange as it was spoken, told of `c` in the third person.
    pub(crate) fn talk(&mut self, c: usize, a: &Map<String, Value>) -> Result<String, String> {
        let y = self.year;
        // whom: someone of the world's named, or one of the townsfolk of c's town, met for the first time
        let (named_o, folk) = self.talk_whom(c, a)?;
        if let Some(o) = named_o {
            let (cc, oc) = (&self.chars[c], &self.chars[o]);
            let near = cc.home == oc.home && cc.home != NONE
                || [oc.spouse, oc.father, oc.mother].contains(&c) || oc.children.contains(&c)
                || oc.relations.iter().any(|r| r.0 == c && r.1) || oc.loves.iter().any(|l| l.0 == c)
                || (cc.realm == oc.realm && (self.realm_ruled_by(o).is_some() || self.realms.get(oc.realm).is_some_and(|r| r.council.contains(&o)) || self.realms.get(cc.realm).is_some_and(|r| r.council.contains(&c)) || self.realm_ruled_by(c).is_some()));
            if !near { return Err(format!("{} is not within reach: travel to {} first", oc.name, if oc.home != NONE && oc.home < self.towns.len() { self.towns[oc.home].name.clone() } else { "them".into() })); }
        }
        let approach = a.get("approach").and_then(|v| v.as_str()).map(|s| s.trim().to_lowercase()).unwrap_or_else(|| "ask".into());
        if !APPROACHES.iter().any(|x| x.0 == approach) { return Err(format!("unknown approach {approach}; the approaches are {}", APPROACHES.iter().map(|x| x.0).collect::<Vec<_>>().join(", "))); }
        let reply = a.get("reply").and_then(|v| v.as_str()).map(|s| s.trim().to_lowercase());
        if let Some(r) = reply.as_deref().filter(|r| !matches!(*r, "accept" | "decline" | "haggle")) { return Err(format!("unknown reply {r}; reply accept, decline or haggle")); }
        let leave = a.get("leave").and_then(|v| v.as_bool()).unwrap_or(false);
        let words: Option<String> = a.get("words").or_else(|| a.get("answer")).and_then(|v| v.as_str())
            .map(|s| s.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(400).collect::<String>()).filter(|s| !s.is_empty());
        let continuing = named_o.is_some_and(|o| self.sitting_with(c, o).is_some());
        // the year's breath: a sitting begun costs one; going on with it, answering a request, or being paid, none
        let settling = named_o.is_some_and(|o| self.requests.iter().any(|r| r.giver == o && r.taker == c && (r.state == 2 || (r.state == 0 && reply.is_some()))));
        let used = self.hands.get(&c).map(|h| if h.talks_year == y { h.talks_used } else { 0 }).unwrap_or(0);
        if leave && !continuing {
            let who = named_o.map(|o| self.chars[o].name.clone()).or_else(|| folk.as_ref().map(|f| f.name.clone())).unwrap_or_default();
            return Err(format!("{} is not in a conversation with {who}", self.chars[c].name));
        }
        if used >= TALKS_A_YEAR && !settling && !continuing { return Err(format!("{} has talked enough for one year ({TALKS_A_YEAR} conversations)", self.chars[c].name)); }
        if approach == "bribe" { let g = a.get("gold").and_then(|v| v.as_f64()).unwrap_or(0.0); if g <= 0.0 || g > self.chars[c].gold { return Err("a bribe needs gold, and gold enough".into()); } }
        // a townsperson met becomes one of the world's named
        let o = match (named_o, &folk) { (Some(o), _) => o, (None, Some(f)) => { let f = f.clone(); self.meet_folk(&f) } _ => return Err("no one to talk with".into()) };
        let heard = words.as_deref().map(|w| self.hear(o, c, w)).unwrap_or_default();
        // a voice's reading of the words, recorded with the order, sharpens what the rules heard (`voice`)
        let reading = a.get("reading").and_then(|v| v.as_object()).filter(|_| words.is_some());
        let mut heard = match reading { Some(r) => self.apply_reading(o, c, heard, r), None => heard };
        let read = reading.is_some();
        // "who is he?", "where is it?": the one thing the speaker named last, when they named one
        if heard.refers && heard.named.is_empty() {
            if let Some(last) = self.sitting_with(c, o).map(|s| s.said.clone()).filter(|s| !s.is_empty()) {
                let mut z = crate::hear::Heard::default();
                self.names_in(o, c, &last, &mut z);
                z.named.retain(|n| n.0 != crate::hear::Ent::Person(o) && n.0 != crate::hear::Ent::Person(c));
                z.named.dedup_by(|a, b| a.0 == b.0);
                if z.named.len() == 1 { heard.named = z.named; heard.refers = false; }
            }
        }
        let (cn, on) = (self.chars[c].name.clone(), self.chars[o].name.clone());
        // what these ears had heard of topics before this exchange began (`dedupe_sentences` below can trim a fresh
        // line down to words said before)
        let heard_before: HashSet<u64> = self.hands.get(&c).map(|h| h.heard_lines.iter().map(|e| e.1).collect()).unwrap_or_default();
        let g = grammar();
        // taking one's leave: farewells said, the sitting over, nothing spent
        // (a word in passing, "that was the road talking", does not make a leave-taking into talk of the road)
        let only_farewell = heard.acts.contains(&"farewell") && heard.named.is_empty() && !heard.question && reply.is_none()
            && a.get("about").is_none() && approach == "ask" && (heard.topic_weight < 2.0 || heard.topics.iter().all(|t| matches!(*t, "need" | "quest")));
        if continuing && (leave || only_farewell) {
            let mut x = self.talk_ctx(o, c, fnv("farewell").wrapping_add(y as u64));
            self.exchange_tags(o, c, &mut x, &heard);
            x.tag("closing", "yes");
            let mut out: Vec<Beat> = vec![];
            if let Some(w) = &words { out.push(Beat::Player(w.clone())); }
            // what was said in leaving is heard as anything else, and moves the heart; a closing said kindly is answered
            // in one line that takes the thanks, the apology and the leave together (`say.sitting.farewell`, read on
            // the acts heard and any grudge), and parting words after an insult are not returned kindly
            let kind = heard.tone >= 0;
            if words.is_some() { self.react_to_words(o, c, &heard, &approach, false, None, kind, &mut x, &mut out); }
            if kind { if let Some(l) = self.fresh_line(c, o, "say.sitting.farewell", &x, 60, false) { out.push(Beat::says("farewell", l)); } }
            let exchange = self.sitting_of(c).map(|s| s.turns.saturating_add(1)).unwrap_or(1);
            self.end_sitting(c);
            self.note_talk_free(c, o, "farewell");
            return Ok(self.told(c, o, out, &heard, read, None, exchange));
        }
        // the topic: named, a request answered, what the words name, an offer of help, or (opening) what is most on
        // the speaker's mind
        let about = a.get("about").and_then(|v| v.as_str()).map(|s| s.chars().take(200).collect::<String>());
        let about_heard = about.as_deref().map(|s| self.hear(o, c, s));
        let (about_topic, about_focus) = match (&about, &about_heard) {
            (Some(s), Some(h)) => {
                let (t, f) = self.topic_from_heard(o, c, h);
                if f.is_some() { (t, f) } else { (self.topic_named(o, c, s), None) }
            }
            _ => (None, None),
        };
        let (word_topic, word_focus) = self.topic_from_heard(o, c, &heard);
        if !continuing { self.begin_sitting(c, o); }
        let sit = self.sitting_of(c).cloned().ok_or("the conversation could not begin")?;
        let pending = sit.ask;
        // going on with what the talk is of: words that only ask the other to go on, or ask after "it" or "him", turn
        // back to the thread (`sitting::Thread`), never to whatever else is on the speaker's mind
        let thread = sit.thread.clone().filter(|_| continuing);
        // ("go on", "continue" or "and then?" to "would you hear my trouble?" is a yes to it)
        if pending == Some("help") && heard.more && heard.yes.is_none() { heard.yes = Some(true); }
        // (an answer to a question of theirs comes first: "Yes, tell me" to "would you hear my trouble?" is a yes)
        // ("go on" itself says yes only to that one question; to any other it asks them to go on)
        let answers_them = pending.is_some() && ((heard.yes.is_some() && (!heard.more || pending == Some("help")))
            || heard.given.is_some() || heard.from.is_some() || (heard.lean != 0 && !heard.more));
        let follow = (heard.more || heard.refers) && thread.is_some() && reply.is_none() && about.is_none() && heard.named.is_empty() && !answers_them;
        let thread_depth = thread.as_ref().map(|t| t.depth).unwrap_or(0);
        // a question of theirs met with "go on" is put again, once (a nag); met so twice, it is let go, with patience.
        // To "would you hear my trouble?" a "go on" is a yes, and answers it.
        let nag = continuing && heard.more && !answers_them && pending.is_some_and(|k| k != "help") && reply.is_none() && about.is_none() && heard.named.is_empty();
        let nag_first = nag && !sit.nagged;
        if nag && !nag_first { if let Some(s) = self.sitting_mut(c) { s.ask = None; s.line.clear(); s.nagged = false; } }
        let pending = if nag && !nag_first { None } else { pending };
        // a question asked back to their question, answering nothing of it ("And who is that?"): theirs waits, the
        // player's is answered, and theirs is put again at the end, once
        let counter = continuing && pending.is_some_and(|k| k != "help") && heard.question && !nag && heard.yes.is_none() && heard.lean == 0
            && heard.given.is_none() && heard.from.is_none() && heard.claim.is_none() && reply.is_none();
        let answering = pending.filter(|_| words.is_some() && !nag && !counter);
        // a request of theirs still unanswered, gone on with: opened out, then pressed
        let follow_req = thread.as_ref().filter(|_| follow && !nag_first).map(|t| t.request)
            .filter(|&i| self.requests.get(i).is_some_and(|r| r.giver == o && r.taker == c && r.state == 0));
        // "who is he?", "where is it?" while their trouble is the thread: answered about what the trouble is about (the
        // debtor, the beast, the ruin), not pressed
        let about_req: Option<(&'static str, (crate::hear::Ent, String))> = follow_req.filter(|_| heard.refers).and_then(|i| {
            use crate::hear::Ent;
            let r = &self.requests[i];
            let (e, name) = match r.tkind {
                0 => { let p = self.chars.get(r.target)?; (if p.alive { Ent::Person(r.target) } else { Ent::Dead(r.target) }, p.name.clone()) }
                1 => (Ent::Town(r.target), self.towns.get(r.target)?.name.clone()),
                2 => (Ent::Beast(r.target), self.monsters.get(r.target)?.name.clone()),
                3 => (Ent::Ruin(r.target), self.ruins.get(r.target)?.name.clone()),
                4 => (Ent::Thing(r.target), self.items.get(r.target)?.name.clone()),
                5 => (Ent::Realm(r.target), self.realms.get(r.target)?.name.clone()),
                _ => return None,
            };
            let h = crate::hear::Heard { named: vec![(e, name)], ..Default::default() };
            let (topic, focus) = self.topic_from_heard(o, c, &h);
            Some((topic?, focus?))
        });
        let follow_req = if about_req.is_some() { None } else { follow_req };
        let follow_topic: Option<&'static str> = about_req.as_ref().map(|a| a.0)
            .or_else(|| thread.as_ref().filter(|t| follow && !nag_first && follow_req.is_none() && t.request == NONE).map(|t| t.topic));
        let follow_focus = match &about_req {
            Some(a) => Some(a.1.clone()),
            None => thread.as_ref().filter(|_| follow_topic.is_some()).map(|t| t.focus.clone()).filter(|f| !f.is_empty())
                .and_then(|f| { let h = self.hear(o, c, &f); self.topic_from_heard(o, c, &h).1 }),
        };
        let named_topic: Option<&'static str> = about_topic;
        // the words turn the talk when they ask something, name something, or are about one thing at length; a word in
        // passing among thanks, apologies and farewells, or in answering what was asked, does not
        let parting = !continuing && heard.acts.contains(&"farewell") && !heard.question && heard.named.is_empty();
        let about_it = heard.question || word_focus.is_some() || (heard.acts.is_empty() && answering.is_none()) || heard.topic_weight >= 2.0;
        let word_topic = word_topic.filter(|_| about_it);
        let topic_wanted: Option<&'static str> = follow_topic.or(named_topic)
            .or(if reply.is_some() { Some("quest") } else { None })
            .or(word_topic.filter(|t| !(answering.is_some() && matches!(*t, "need" | "quest"))))
            .or(if heard.acts.contains(&"offer") { Some("need") } else { None })
            .or(if heard.acts.contains(&"howfare") { Some("self") } else { None });
        let focus = if follow_topic.is_some() { follow_focus } else {
            about_focus.clone().or_else(|| if named_topic.is_none() || named_topic == word_topic { word_focus.clone() } else { None })
        };
        let opening = !continuing;
        let topic_for_salt = topic_wanted.unwrap_or("talk");
        let times = self.hands.get(&c).map(|h| h.talked.iter().filter(|t| t.0 == o && t.2 == topic_for_salt).count()).unwrap_or(0) as u64;
        let mut x = self.talk_ctx(o, c, fnv(topic_for_salt).wrapping_add(times).wrapping_add((sit.turns as u64) << 32));
        if times > 0 { x.tag("again", "yes"); }
        self.exchange_tags(o, c, &mut x, &heard);
        let mut out: Vec<Beat> = vec![];
        // they may not want to talk at all
        let op = self.opinion(o, c);
        if opening && op <= -60.0 && !matches!(approach.as_str(), "intimidate" | "threaten" | "bribe" | "flatter") {
            let line = g.expand("narr.refuse", &x.narrated(&cn), 1).unwrap_or_else(|| format!("{on} turns away from {cn}."));
            self.end_sitting(c);
            self.note_talk(c, o, topic_for_salt);
            return Ok(self.told(c, o, vec![Beat::Narr(line)], &heard, read, None, 1));
        }
        if opening {
            // the greeting, read on the pair and how often they have met, and never the one they gave last time
            let met = self.hands.get(&c).and_then(|h| h.met.iter().find(|m| m.0 == o)).map(|m| m.1.saturating_sub(1)).unwrap_or(0) as u64;
            let mut mx = x.narrated(&cn);
            mx.seed = mix(mix(o as u64, (c as u64).wrapping_mul(0x9e37)), 0x6d6565);
            let meet = |k: u64| g.expand("narr.meet", &mx, 2 + k.wrapping_mul(7919));
            let last = if met > 0 { meet(met - 1) } else { None };
            let mut greeting = meet(met);
            for k in 1..6u64 { if greeting.is_none() || greeting != last { break; } greeting = meet(met + k * 1_000_003); }
            if let Some(l) = greeting { out.push(Beat::Narr(l)); }
        } else if mix(x.seed, 0x636f6e74) % 100 < 45 {
            if let Some(l) = g.expand("narr.continue", &x.narrated(&cn), 56) { out.push(Beat::Narr(l)); }
        }
        if let Some(w) = &words { out.push(Beat::Player(w.clone())); }
        let mut patience_delta = 0.0;
        // a contradiction, or a claim of the world, repaired first (`sitting::repair`): a second name, a stranger who
        // is from here, a false home, a death that is not so, a war that is not; or news taken as news
        let (cost, repaired) = if words.is_some() { self.repair(o, c, &heard, &mut x, &mut out) } else { (0.0, None) };
        patience_delta += cost;
        // what was said, reacted to in one line; a name or a home a repair has answered is not welcomed besides
        let mut felt = heard.clone();
        if repaired == Some("repair.name") { felt.acts.retain(|a| *a != "name"); }
        if matches!(repaired, Some("repair.origin" | "repair.stranger")) { felt.acts.retain(|a| *a != "origin"); }
        if words.is_some() && !nag_first { patience_delta += self.react_to_words(o, c, &felt, &approach, opening, answering, false, &mut x, &mut out); }
        // a question of theirs met with "go on": put again, once
        if nag_first {
            if let Some(l) = self.fresh_line(c, o, "say.ask.again", &x, 69, false) { out.push(Beat::says("ask.again", l)); }
            if let Some(k) = pending { out.push(Beat::says(format!("ask.{k}"), sit.line.clone())); }
            if let Some(s) = self.sitting_mut(c) { s.nagged = true; }
            patience_delta -= 0.25;
        } else if nag { patience_delta -= 0.75; }
        // what they asked, answered (a home they doubted is not welcomed as a neighbour's, nor a second name as a name)
        let mut then = crate::sitting::Then::Nothing;
        if let Some(k) = answering {
            let doubted = (k == "whence" && matches!(repaired, Some("repair.origin" | "repair.stranger"))) || (k == "name" && repaired == Some("repair.name"));
            if !doubted { then = self.answered(o, c, k, &heard, &mut x, &mut out); }
            if let Some(s) = self.sitting_mut(c) { s.ask = None; s.line.clear(); s.nagged = false; }
        }
        // a view of the crown or the war given unasked: agreed with, or not, by the speaker's own mind (as an answer to
        // their own question would be)
        if answering.is_none() && !nag_first && heard.lean != 0 && !heard.question {
            if let Some(k) = topic_wanted.filter(|t| matches!(*t, "ruler" | "war")) { self.answered(o, c, k, &heard, &mut x, &mut out); }
        }
        // a weighty turn (a repair, an insult, a threat) is answered on its own, with nothing new brought in unasked
        let weighty = repaired.is_some() || heard.acts.iter().any(|a| matches!(*a, "insult" | "threat"));
        let topic: Option<&'static str> = if nag_first || follow_req.is_some() || (weighty && topic_wanted.is_none()) { None } else { topic_wanted.or(match then { crate::sitting::Then::Topic(t) => Some(t), crate::sitting::Then::Offer => Some("need"), _ => None })
            // opening: what is most on their mind; but words that open with an insult or a threat are answered, not
            // talked past
            .or_else(|| if opening && !parting && !heard.acts.iter().any(|a| matches!(*a, "insult" | "threat")) {
                // their trouble is not put to one met a moment ago unasked: it shows as a sign, below
                Some(self.salient_topics(o, c).into_iter().map(|t| t.1).find(|t| *t != "need").unwrap_or("weather"))
            } else { None })
            .or_else(|| {
                // going on with nothing named and nothing answered: what else is on their mind, or where the last topic leads
                if answering.is_some() || words.as_ref().is_some_and(|_| !heard.acts.is_empty()) { return None; }
                self.salient_topics(o, c).into_iter().map(|t| t.1).find(|t| !sit.topics.contains(t))
                    .or_else(|| sit.topics.last().and_then(|l| leads(l).iter().copied().find(|t| !sit.topics.contains(t) && { let mut z = Ctx::default(); self.topic_facts(o, c, t, &mut z) })))
            })
            // nothing said and nothing left unspoken: what is most on their mind, again
            .or_else(|| if words.is_none() && reply.is_none() { Some(self.salient_topics(o, c).first().map(|t| t.1).unwrap_or("weather")) } else { None }) };
        // a matter that is not so (a war in a realm at peace, a famine in a fed town) is answered with what is: the
        // peace, the harvest; a matter they cannot know of is answered with a referral, below
        let topic = topic.map(|t| if focus.is_some() { t } else { self.present_topic(o, c, t) });
        // told before: counted on the topic now spoken of
        let told = topic.map(|t| self.hands.get(&c).map(|h| h.talked.iter().filter(|x| x.0 == o && x.2 == t).count()).unwrap_or(0)).unwrap_or(0);
        x.tags.remove("again:yes");
        if told > 0 { x.tag("again", "yes"); }
        // a request settled first: one done is rewarded, one offered is answered, one taken is asked after when the
        // talk is of their trouble (or of nothing named)
        let of_trouble = matches!(topic, Some("need" | "quest")) || (opening && named_topic.is_none() && word_topic.is_none());
        let mut settled = false;
        if self.settle_requests(c, o, reply.as_deref(), &approach, of_trouble, &mut x, &mut out) { settled = true; }
        // a request of theirs gone on with: opened out (`say.need.more.<kind>`), then pressed (`say.need.pressed`)
        if let Some(i) = follow_req {
            let r = self.requests[i].clone();
            let mut z = x.clone();
            self.request_slots(&r, &mut z);
            let deep = thread_depth >= 2;
            if deep { z.tag("deep", "yes"); }
            let sym = if deep { "say.need.pressed".to_string() } else { format!("say.need.more.{}", r.kind) };
            let line = self.fresh_line(c, o, &sym, &z, 68, !deep).or_else(|| self.fresh_line(c, o, "say.need.pressed", &z, 68, false));
            if let Some(l) = line { out.push(Beat::says(if deep { "need.pressed".to_string() } else { format!("need.more.{}", r.kind) }, l)); }
            out.push(Beat::Note(format!("(Their request still waits for an answer: {}, for {} gold. Reply accept, decline or haggle.)", crate::requests::words_for(self, i), r.reward.round())));
        }
        // "who is he?", "where would I find her?": who they are, and where they are found
        let asks_who = heard.question && words.as_deref().is_some_and(|w| { let p = format!(" {} ", w.to_lowercase().replace(['?', ',', '.'], " ")); [" who ", " whom ", " where "].iter().any(|k| p.contains(k)) });
        let who = focus.as_ref().and_then(|f| match f.0 { crate::hear::Ent::Person(p) if self.chars.has(p) && self.chars[p].alive => Some(p), _ => None }).filter(|_| asks_who);
        let mut answered_who = false;
        if let (Some(p), false) = (who, settled) {
            let mut z = x.clone();
            z.slot("subject", self.chars[p].name.clone());
            z.slot("role", self.role_of(p));
            if let Some(tw) = self.towns.get(self.chars[p].home) {
                z.slot("place", tw.name.clone());
                z.tags.retain(|t| !t.starts_with("place:"));
                if self.chars[p].home == self.chars[o].home { z.tag("place", "here"); } else if tw.realm != self.chars[o].realm { z.tag("place", "far"); }
            }
            if let Some(l) = self.fresh_line(c, o, "say.who.person", &z, 73, false) { out.push(Beat::says("answer.who", l)); answered_who = true; }
        } else if asks_who && heard.refers && heard.named.is_empty() && about_req.is_none() && follow_req.is_none() && !settled {
            if let Some(l) = self.fresh_line(c, o, "say.who.none", &x, 74, false) { out.push(Beat::says("answer.who", l)); answered_who = true; }
        }
        // the topic opened
        let mut has_facts = false;
        let mut offered = false;
        if !settled && !answered_who {
            if let Some(topic) = topic {
                has_facts = self.topic_facts_on(o, c, topic, focus.as_ref().map(|f| f.0), &mut x);
                if let Some((_, said)) = focus.as_ref().filter(|_| has_facts) { x.slot("asked", said.split(" (").next().unwrap_or(said).to_string()); }
                if topic == "need" {
                    match self.offer_request(o, c, &mut x) {
                        Some(lines) => { out.extend(lines); offered = true; }
                        None => {
                            if heard.acts.contains(&"offer") { if let Some(l) = g.expand("say.heard.offer", &x, 3) { out.push(Beat::says("react.offer", l)); } }
                            else if let Some(l) = g.expand("say.topic.need.none", &x, 3) { out.push(Beat::says("need.none", l)); }
                        }
                    }
                } else if !has_facts {
                    if let Some(l) = self.fresh_line(c, o, "say.dontknow", &x, 4, false) { out.push(Beat::says("dontknow", l)); }
                    self.refer(o, c, topic, &mut x, &mut out);
                } else if follow_topic.is_some() && about_req.is_none() {
                    // gone on with: what was said is not said again; what more there is comes below
                } else {
                    let echo = focus.is_some() && mix(x.seed, 0x6563686f) % 100 < 60;
                    let v_open = if echo { g.expand("say.echo", &x, 57).unwrap_or_default() }
                        else if continuing { self.fresh_line(c, o, "voice.again", &x, 58, false).unwrap_or_default() } else { self.fresh_line(c, o, "voice.open", &x, 7, false).unwrap_or_default() };
                    let body = self.fresh_line(c, o, &format!("say.topic.{topic}"), &x, 6, true);
                    let v_close = g.expand("voice.close", &x, 8).unwrap_or_default();
                    match body {
                        Some(b) => out.push(Beat::says(format!("topic.{topic}"), tidy(&format!("{v_open} {b} {v_close}")))),
                        None => if let Some(l) = self.fresh_line(c, o, "say.thread.done", &x, 67, false) { out.push(Beat::says("thread.done", l)); },
                    }
                    // what they cannot tell, they send you to someone who could, once
                    if !self.knows_about(o, topic) { self.refer(o, c, topic, &mut x, &mut out); }
                }
            } else if let Some(u) = heard.unknown.clone().filter(|_| heard.question && heard.named.is_empty()) {
                x.slot("asked", u);
                if let Some(l) = g.expand("say.heard.unknown", &x, 59) { out.push(Beat::says("unknown", l)); }
            } else if words.is_some() && heard.acts.is_empty() && answering.is_none() && heard.yes.is_none() && !nag && !counter && !heard.more && !follow {
                if let Some(l) = g.expand("say.heard.unclear", &x, 61) { out.push(Beat::says("unclear", l)); }
            }
        }
        // the approach
        let topic_s = topic.unwrap_or("talk");
        x.tag("approach", &approach);
        let mut won = false;
        if approach != "ask" {
            if words.is_none() { if let Some(p) = g.expand(&format!("pc.{approach}"), &x.narrated(&cn), 9) { out.push(Beat::Narr(p)); } }
            let weight = self.argument_weight(o, &heard, &approach);
            let win = self.speech_roll(c, o, &approach, a, weight);
            won = win;
            x.tag("outcome", if win { "win" } else { "lose" });
            if let Some(l) = g.expand(&format!("say.approach.{approach}.{}", if win { "win" } else { "lose" }), &x, 10) { out.push(Beat::says(format!("approach.{approach}.{}", if win { "win" } else { "lose" }), l)); }
            self.approach_effects(c, o, &approach, win, a);
            if win && has_facts && matches!(approach.as_str(), "probe" | "persuade" | "flatter" | "bribe" | "intimidate" | "reason") {
                if let Some(r) = self.reveal(o, c, topic_s, &mut x) { out.push(r); }
            }
        } else if has_facts && told > 0 {
            // told before, or gone on with: more of it, and what they know beyond; gone on with past what they know,
            // they say so (`say.thread.done`) and the talk can turn
            let deep = follow_topic.is_some() && thread_depth >= 2;
            if deep { x.tag("deep", "yes"); }
            let more = self.fresh_line(c, o, &format!("say.topic.{topic_s}.more"), &x, 11, true);
            let rev = self.reveal(o, c, topic_s, &mut x);
            let done = deep && rev.is_none();
            if !done { if let Some(l) = more { out.push(Beat::says(format!("topic.{topic_s}.more"), l)); } }
            if let Some(r) = rev { out.push(r); }
            if done { if let Some(l) = self.fresh_line(c, o, "say.thread.done", &x, 67, false) { out.push(Beat::says("thread.done", l)); } }
        } else if has_facts && self.knows_about(o, topic_s) && matches!(topic_s, "beast" | "ruin" | "relic" | "raid" | "calamity") && (op >= 10.0 || focus.is_some()) {
            if let Some(r) = self.reveal(o, c, topic_s, &mut x) { out.push(r); }
        }
        // a talk moves the heart a little either way, as `converse` does, but by the speaker's voice: once a sitting
        if opening {
            let warm = op > 0.0 || self.chars[o].has_trait("gregarious") || self.chars[o].has_trait("kind");
            self.remember(o, c, "spoke with me", if warm { 4.0 } else { -2.0 }, 1.0);
        }
        // patience spent: one an exchange, more for rudeness; courtesy, and talk of what is on their mind, spend less
        let rude = (heard.tone < 0) as u8 as f64;
        let courteous = (heard.tone > 0) as u8 as f64;
        let dear = topic.is_some_and(|t| self.salient_topics(o, c).iter().take(3).any(|s| s.1 == t)) as u8 as f64;
        let patience_delta = patience_delta + 0.25 * courteous + 0.5 * dear;
        let (turns, left) = {
            let s = self.sitting_mut(c).ok_or("the conversation was lost")?;
            s.turns += 1;
            s.patience += patience_delta - 1.0 - rude * 0.5;
            s.tone += heard.tone;
            if let Some(t) = topic { if !s.topics.contains(&t) { s.topics.push(t); } }
            (s.turns, s.patience)
        };
        let parting = parting && !offered;
        let over = left <= 0.5 || turns >= crate::sitting::MOST_EXCHANGES || parting;
        x.tags.retain(|t| !t.starts_with("patience:"));
        x.tag("patience", crate::sitting::patience_word(left));
        // their own question, waiting through a question of the player's: put again at the end (once; then let go)
        let mut asked = nag_first || weighty;
        if counter && !over && !nag_first {
            if let Some(k) = pending {
                if !sit.nagged {
                    if let Some(l) = self.fresh_line(c, o, "say.ask.again", &x, 72, false) { out.push(Beat::says("ask.again", l)); }
                    out.push(Beat::says(format!("ask.{k}"), sit.line.clone()));
                    if let Some(s) = self.sitting_mut(c) { s.nagged = true; }
                } else if let Some(s) = self.sitting_mut(c) { s.ask = None; s.line.clear(); s.nagged = false; }
            }
            asked = true;
        }
        // asking back, while they still have the patience and no offer of theirs waits (and not when their own question
        // was just put again: one question waits at a time)
        if !over && !offered && !settled && !asked {
            let s = self.sitting_of(c).cloned();
            if let Some(s) = s {
                if let Some(k) = self.ask_back(o, c, topic, &s, &mut x) {
                    if let Some(l) = self.fresh_line(c, o, &format!("say.ask.{k}"), &x, 62, false) {
                        out.push(Beat::says(format!("ask.{k}"), l.clone()));
                        if let Some(sm) = self.sitting_mut(c) { sm.ask = Some(k); sm.line = l; sm.asked.push(k); sm.nagged = false; }
                        asked = true;
                    }
                }
            }
        }
        // a request of theirs left unanswered while the talk went elsewhere: brought back once, at the end
        if !over && !asked && !offered && follow_req.is_none() && !parting && !sit.reminded && !matches!(topic, Some("need" | "quest")) {
            let back = thread.as_ref().map(|t| t.request).filter(|&i| self.requests.get(i).is_some_and(|r| r.giver == o && r.taker == c && r.state == 0));
            if let Some(i) = back {
                let r = self.requests[i].clone();
                let mut z = x.clone();
                self.request_slots(&r, &mut z);
                if let Some(l) = self.fresh_line(c, o, "say.thread.back", &z, 71, false) { out.push(Beat::says("thread.back", l)); }
                if let Some(s) = self.sitting_mut(c) { s.reminded = true; }
            }
        }
        if parting {
            if let Some(l) = self.fresh_line(c, o, "say.sitting.farewell", &x, 60, false) { out.push(Beat::says("farewell", l)); }
            self.end_sitting(c);
        } else if over {
            if let Some(l) = self.fresh_line(c, o, "say.sitting.end", &x, 63, false) { out.push(Beat::says("end", l)); }
            if let Some(l) = g.expand("narr.end", &x.narrated(&cn), 64) { out.push(Beat::Narr(l)); }
            self.end_sitting(c);
        } else if left < 1.5 && !asked && mix(x.seed, 0x7469726564) % 100 < 70 {
            if let Some(l) = self.fresh_line(c, o, "say.sitting.tired", &x, 65, false) { out.push(Beat::says("tired", l)); }
        }
        // a sign of their trouble, in the first exchange, for whoever has eyes for it
        if opening && !over && !offered && !matches!(topic, Some("need" | "quest")) && !self.requests_between(o, c).iter().any(|r| r.state <= 2) {
            if let Some(n) = self.needs_of(o).into_iter().next().filter(|n| n.urgency >= crate::requests::RAISED_AT) {
                if mix(mix(o as u64, c as u64), y as u64 ^ 0x7472) % 100 < (40.0 + 15.0 * n.urgency) as u64 {
                    let mut z = x.narrated(&cn);
                    self.need_slots(o, &n, &mut z);
                    if let Some(l) = g.expand(&format!("narr.trouble.{}", n.kind), &z, 66) { out.push(Beat::Narr(l)); }
                }
            }
        }
        // what the talk could turn to next: the leads of a topic new to the sitting, and anyone they were sent to
        if let Some(t) = topic.filter(|t| !sit.topics.contains(t)) {
            let next: Vec<&str> = leads(t).iter().copied().filter(|t| { let mut z = Ctx::default(); self.topic_facts(o, c, t, &mut z) }).take(4).collect();
            if !next.is_empty() && !over {
                out.push(Beat::Note(format!("({} could ask {} about {}.)", cn, on, crate::prose::list(&next.iter().map(|t| TOPICS.iter().find(|x| x.0 == *t).map(|x| x.2).unwrap_or(t).to_string()).collect::<Vec<_>>()))));
            }
        }
        // what the talk is of now, for whatever "go on" comes next, and what they said last
        let open_req = self.requests.iter().rposition(|r| r.giver == o && r.taker == c && r.state == 0);
        let new_thread = if offered { open_req.map(|i| crate::sitting::Thread { topic: "need", focus: String::new(), request: i, depth: 1 }) }
            else if let Some(i) = follow_req { Some(crate::sitting::Thread { topic: "need", focus: String::new(), request: i, depth: thread_depth.saturating_add(1) }) }
            else if let Some(t) = topic.filter(|t| has_facts && !matches!(*t, "need" | "quest") && !answered_who) {
                let f = focus.as_ref().map(|f| f.1.clone()).unwrap_or_default();
                let depth = match &thread { Some(th) if th.topic == t && th.request == NONE => th.depth.saturating_add(1), _ => 1 };
                Some(crate::sitting::Thread { topic: t, focus: f, request: NONE, depth })
            } else { None };
        crate::beats::dedupe_sentences(&mut out);
        // a topic's line trimmed of a sentence said earlier in the exchange can come down to words these ears heard in
        // another exchange: it is not said again (rules 32, seed 68: "Spring has that thin light ... Nothing has turned
        // in the sky since we spoke" lost its first sentence and repeated an old line word for word)
        out.retain(|b| !matches!(b, Beat::Says { kind, line } if kind.starts_with("topic.") && heard_before.contains(&fnv(line))));
        // what was said, as it was said: a trimmed line is remembered as trimmed, so the same words are not picked
        // again later as a line never heard
        if let Some(h) = self.hands.get_mut(&c) {
            for b in &out { if let Beat::Says { kind, line } = b { if kind.starts_with("topic.") { h.heard_lines.push((o, fnv(line))); } } }
            let kept = crate::agency::HEARD_KEPT;
            if h.heard_lines.len() > kept { let n = h.heard_lines.len() - kept; h.heard_lines.drain(0..n); }
        }
        let said_now = crate::beats::spoken(&out).join(" ");
        if let Some(s) = self.sitting_mut(c) {
            if let Some(t) = new_thread { s.thread = Some(t); }
            if !said_now.is_empty() { s.said = said_now; }
        }
        if opening && !settling { self.note_talk(c, o, topic_s); } else { self.note_talk_free(c, o, topic_s); }
        if opening { self.life(o, "heart", format!("Speaks with {cn}.")); }
        self.requests_after_talk(c, o, &approach, won);
        let asked_line = self.sitting_of(c).filter(|s| s.ask.is_some()).map(|s| s.line.clone());
        Ok(self.told(c, o, out, &heard, read, asked_line, turns))
    }

    /// An exchange told: kept for whoever gives the other a voice (`beats::LastTalk`), and said as text, the other's lines
    /// in one breath.
    #[allow(clippy::too_many_arguments)]
    fn told(&mut self, c: usize, o: usize, beats: Vec<Beat>, heard: &crate::hear::Heard, read: bool, asked: Option<String>, exchange: u8) -> String {
        self.scratch.talk_serial = self.scratch.talk_serial.wrapping_add(1);
        let s = self.sitting_of(c);
        let last = crate::beats::LastTalk {
            serial: self.scratch.talk_serial,
            with: o, year: self.year, exchange, over: s.is_none(), beats, heard: heard.clone(), read, asked,
            patience: crate::sitting::patience_word(s.map(|s| s.patience).unwrap_or(0.0)),
            thread: s.and_then(|s| s.topics.last().map(|t| t.to_string())).unwrap_or_default(),
        };
        let text = crate::beats::render(&last.beats, &self.chars[o].name, &self.chars[c].name);
        self.scratch.talks.insert(c, last);
        text
    }

    /// `topic`, or, when it is a matter of the world that is simply not so for `o` (no war, no famine, no wedding),
    /// the matter that is: the peace, the harvest, the family.
    fn present_topic(&self, o: usize, c: usize, topic: &'static str) -> &'static str {
        let mut z = Ctx::default();
        if self.topic_facts(o, c, topic, &mut z) { return topic; }
        let instead = match topic {
            "war" => "peace", "famine" => "harvest", "plague" | "raid" | "poverty" | "strangers" | "building" | "gossip" => "town",
            "crowning" | "council" | "taxes" => "ruler", "wedding" | "birth" | "death" | "grief" => "family", _ => return topic,
        };
        let mut z = Ctx::default();
        if self.topic_facts(o, c, instead, &mut z) { instead } else { topic }
    }

    /// Who a talk is with: someone of the world's named (by id, or by name, the closest first), or one of the
    /// townsfolk of `c`'s town by name or trade ("the innkeeper"), not yet met. A name that is someone within reach is
    /// taken before a townsperson of that name, and a townsperson before someone of that name far off.
    pub(crate) fn talk_whom(&self, c: usize, a: &Map<String, Value>) -> Result<(Option<usize>, Option<crate::folk::Folk>), String> {
        let v = a.get("whom").ok_or("missing argument whom: whom")?;
        if let Value::String(s) = v {
            let named = self.person_named(c, s).filter(|&o| self.chars[o].alive);
            let here = |o: usize| self.chars[o].home == self.chars[c].home && self.chars[c].home != NONE;
            if let Some(o) = named.filter(|&o| here(o) || self.sitting_with(c, o).is_some()) { return Ok((Some(o), None)); }
            if let Some(f) = self.folk_named(c, s) {
                return Ok(match f.met { Some(o) if self.chars.has(o) && self.chars[o].alive => (Some(o), None), Some(_) => return Err(format!("{} is dead", f.name)), None => (None, Some(f)) });
            }
        }
        self.arg_person(c, a, "whom").map(|o| (Some(o), None))
    }

    /// The facts of the moment on every line of an exchange: how far into the sitting, how much patience is left, how
    /// the player has been speaking.
    fn exchange_tags(&self, o: usize, c: usize, x: &mut Ctx, heard: &crate::hear::Heard) {
        let s = self.sitting_of(c);
        let turns = s.map(|s| s.turns).unwrap_or(0) + 1;
        let tone = s.map(|s| s.tone).unwrap_or(0) + heard.tone;
        x.tags.retain(|t| !["turn:", "patience:", "tone:", "heard:", "local:", "grudge:", "deep:", "closing:"].iter().any(|p| t.starts_with(p)));
        // what the words do, each act (`say.heard.multi`, the closings); whether the listener is of this town (a
        // neighbour is not told to mind their purse); what the speaker holds against them
        for a in &heard.acts { x.tag("heard", a); }
        let local = self.chars[c].home != NONE && self.chars[c].home == self.chars[o].home;
        x.tag("local", if local { "yes" } else { "no" });
        if let Some(g) = self.grudge_of(o, c) { x.tag("grudge", g); }
        x.tag("turn", if turns <= 1 { "first" } else if turns <= 3 { "next" } else { "late" });
        x.tag("patience", crate::sitting::patience_word(s.map(|s| s.patience).unwrap_or(4.0)));
        x.tag("tone", if tone > 0 { "courteous" } else if tone < 0 { "rude" } else { "plain" });
    }

    /// Send `c` to someone who would know of `topic`, once for each person.
    fn refer(&mut self, o: usize, c: usize, topic: &str, x: &mut Ctx, out: &mut Vec<Beat>) {
        let Some((r, role)) = self.referral(o, c, topic).filter(|(r, _)| !self.hands.get(&c).is_some_and(|h| h.hooks.iter().any(|k| k.0 == *r))) else { return };
        let (cn, on) = (self.chars[c].name.clone(), self.chars[o].name.clone());
        x.slot("referee", self.chars[r].name.clone());
        x.slot("role", role);
        if let Some(l) = self.fresh_line(c, o, "say.referral", x, 5, false) { out.push(Beat::says("referral", l)); }
        self.hook(c, r, format!("{on} sent {cn} to {} ({role}) about {}", self.chars[r].name, TOPICS.iter().find(|t| t.0 == topic).map(|t| t.2).unwrap_or(topic)));
    }

    fn note_talk(&mut self, c: usize, o: usize, topic: &str) {
        self.note_talk_as(c, o, topic, 1);
    }

    /// A talk that settled a request: remembered, but costing none of the year's breath.
    fn note_talk_free(&mut self, c: usize, o: usize, topic: &str) {
        self.note_talk_as(c, o, topic, 0);
    }

    fn note_talk_as(&mut self, c: usize, o: usize, topic: &str, cost: u8) {
        let y = self.year;
        if let Some(h) = self.hands.get_mut(&c) {
            if h.talks_year != y { h.talks_year = y; h.talks_used = 0; }
            h.talks_used = h.talks_used.saturating_add(cost);
            h.talked.push((o, y, topic.to_string()));
            if h.talked.len() > 120 { h.talked.remove(0); }
        }
    }

    /// Something for whoever plays `c` to follow up: a person to see, and why.
    pub(crate) fn hook(&mut self, c: usize, whom: usize, why: String) {
        let y = self.year;
        if let Some(h) = self.hands.get_mut(&c) {
            h.hooks.retain(|x| x.0 != whom);
            h.hooks.push((whom, why, y));
            if h.hooks.len() > 24 { h.hooks.remove(0); }
        }
    }

    /// The speech check for an approach: the speaker's score against the listener's resistance, rolled on the world's
    /// dice (as every act's outcome is). True on a win.
    fn speech_roll(&mut self, c: usize, o: usize, approach: &str, a: &Map<String, Value>, argument: f64) -> bool {
        let y = self.year;
        let check = APPROACHES.iter().find(|x| x.0 == approach).map(|x| x.1).unwrap_or("");
        let (mine, theirs) = if approach == "bribe" {
            let g = a.get("gold").and_then(|v| v.as_f64()).unwrap_or(0.0);
            let greed = if self.chars[o].has_trait("greedy") { 2.0 } else if self.chars[o].has_trait("honest") { 0.3 } else { 1.0 };
            (g * greed / 10.0, (self.chars[o].gold.max(0.0) / 20.0).max(3.0))
        } else {
            let checks = crate::dialogue::speech_checks_for(&self.chars[c], &self.chars[o], y);
            checks.iter().find(|k| k.name == check).map(|k| (k.your_score, k.difficulty)).unwrap_or((10.0, 10.0))
        };
        let mood = if approach == "comfort" && self.chars[o].grief > 20.0 { 3.0 } else { 0.0 };
        let p = 1.0 / (1.0 + (-(mine + mood + argument - theirs) / 2.5).exp());
        self.rng.random() < p.clamp(0.05, 0.95)
    }

    /// What someone is, as another would say it: their trade, their rule, or their station.
    pub fn role_of(&self, p: usize) -> String {
        let pc = &self.chars[p];
        if let Some(t) = pc.trade { return format!("the {t}"); }
        if let Some(k) = self.realm_ruled_by(p) { if let Some(r) = self.realms.get(k) { return format!("who rules {}", r.name); } }
        match station_of(self, p) {
            "council" => "one of the council".into(), "lord" => "a lord".into(), "priest" => "a priest".into(), "merchant" => "a merchant".into(),
            "soldier" => "a soldier".into(), "mage" => "one who works magic".into(), "scholar" => "a scholar".into(), "hero" => "one with a name for deeds".into(),
            "smith" => "a smith".into(), "sailor" => "a sailor".into(), "rogue" => "no honest trade, by most accounts".into(),
            "spymaster" => "one who keeps the realm's secrets".into(), "ruler" => "the ruler".into(), _ => "one of the common folk".into(),
        }
    }

    /// What the words' argument weighs with `o`, for an approach that argues (persuade, reason, inspire): each thing it
    /// leans on that they care about (their kin, their faith, coin, honour, their safety, their home, the realm, a
    /// grievance, duty) adds a little to the check, at most two points.
    fn argument_weight(&self, o: usize, h: &crate::hear::Heard, approach: &str) -> f64 {
        if !matches!(approach, "persuade" | "reason" | "inspire") { return 0.0; }
        let oc = &self.chars[o];
        let has = |t: &str| oc.has_trait(t);
        let station = station_of(self, o);
        let kin = oc.spouse != NONE || !oc.children.is_empty();
        let cares = |a: &str| match a {
            "kin" => kin,
            "faith" => has("zealous") || station == "priest",
            "coin" => has("greedy") || station == "merchant",
            "honour" => has("brave") || has("just") || has("honest") || has("arrogant"),
            "safety" => has("craven") || has("paranoid") || kin,
            "home" => oc.home != NONE,
            "realm" | "ruler" => matches!(station, "ruler" | "council" | "lord" | "soldier"),
            "grievance" => has("vengeful") || has("wrathful") || oc.grief > 20.0,
            "duty" => has("just") || has("diligent") || has("honest"),
            _ => false,
        };
        (h.appeals.iter().filter(|a| cares(a)).count() as f64 * 1.25).min(2.0)
    }

    /// A line of `sym` for the moment that `o` has not said to `c` lately (`Hand::heard_lines`), while another is left
    /// to say; and, when `grounded`, one that names something real of the world when one can be had. Remembered as said.
    pub fn fresh_line(&mut self, c: usize, o: usize, sym: &str, x: &Ctx, salt: u64, grounded: bool) -> Option<String> {
        let g = grammar();
        // (a topic's line, grounded, is not said twice to the same ears by anyone: two neighbours do not share a sentence)
        let heard: HashSet<u64> = self.hands.get(&c).map(|h| h.heard_lines.iter().filter(|e| e.0 == o || grounded).map(|e| e.1).collect()).unwrap_or_default();
        // up to 32 draws: a speaker asked of one thing scores of times has heard most of what twelve draws find, long
        // before the grammar runs dry (rules 30, seed 68: three lines said twice in 95 on the weather)
        let mut pick: Option<(String, u8)> = None;
        for k in 0..32u64 {
            let Some(l) = g.expand(sym, x, salt.wrapping_add(k.wrapping_mul(0x9e37_79b9))) else { if k == 0 { return None; } continue };
            // a line heard word for word is the last resort: a sentence heard before, in a line not said before, is
            // better than the same line again
            let whole = heard.contains(&fnv(&l));
            let part = grounded && crate::beats::sentence_keys(&l).iter().any(|k| heard.contains(k));
            let rank = if !whole && !part { if !grounded || grounded_line(&l, x) { 0 } else { 1 } } else if !whole { 2 } else { 3 };
            if pick.as_ref().is_none_or(|p| rank < p.1) { pick = Some((l, rank)); }
            if rank == 0 { break; }
        }
        // a topic's line said word for word to the same ears is not said again: the speaker has told all they have
        // (the caller says so), as a person asked of the weather a hundredth time does
        let (l, rank) = pick?;
        if grounded && rank == 3 { return None; }
        if let Some(h) = self.hands.get_mut(&c) {
            h.heard_lines.push((o, fnv(&l)));
            if grounded { for k in crate::beats::sentence_keys(&l) { h.heard_lines.push((o, k)); } }
            let kept = crate::agency::HEARD_KEPT;
            if h.heard_lines.len() > kept { let n = h.heard_lines.len() - kept; h.heard_lines.drain(0..n); }
        }
        Some(l)
    }

    /// What an approach does to the listener's heart, won or lost.
    fn approach_effects(&mut self, c: usize, o: usize, approach: &str, win: bool, a: &Map<String, Value>) {
        let (name, v): (&'static str, f64) = match (approach, win) {
            ("persuade" | "reason" | "inspire", true) => ("spoke to my mind", 8.0),
            ("flatter", true) => ("flattered me", 10.0), ("flatter", false) => ("tried to flatter me", -8.0),
            ("comfort", true) => ("comforted me", 18.0), ("comfort", false) => ("pressed their pity on me", -3.0),
            ("deceive", false) => ("lied to me", -35.0), ("probe", false) => ("pried at my secrets", -15.0),
            ("intimidate", true) => ("frightened me", -15.0), ("intimidate", false) => ("tried to frighten me", -20.0),
            ("threaten", true) => ("threatened me", -30.0), ("threaten", false) => ("threatened me and failed", -25.0),
            ("bribe", true) => ("paid me well", 12.0), ("bribe", false) => ("insulted me with a bribe", -20.0),
            _ => ("spoke with me", 0.0),
        };
        if v != 0.0 { self.remember(o, c, name, v, 1.0); }
        if approach == "bribe" && win {
            let g = a.get("gold").and_then(|v| v.as_f64()).unwrap_or(0.0).min(self.chars[c].gold.max(0.0));
            self.chars[c].gold -= g; self.chars[o].gold += g;
        }
        if approach == "intimidate" && win { self.chars[o].stress = (self.chars[o].stress + 10.0).min(100.0); }
    }

    /// The hidden matter of a topic, told: where a beast lairs, who bears a relic, what lies in a ruin, who plots. It
    /// becomes known to whoever plays `c` (`Hand::known`) and is a marker in their view.
    fn reveal(&mut self, o: usize, c: usize, topic: &str, x: &mut Ctx) -> Option<Beat> {
        if !self.knows_about(o, topic) { return None; }
        let (kind, id): (u8, usize) = match topic {
            "beast" | "raid" | "calamity" => { let n = x.slots.get("beast")?.clone(); (0, self.beast_named(o, &n)?) }
            "ruin" => { let n = x.slots.get("ruin")?.clone(); (1, self.ruin_named(o, &n)?) }
            "relic" => { let n = x.slots.get("relic")?.clone(); (2, self.thing_named(o, &n)?) }
            "plots" => {
                let k = self.chars[o].realm;
                let r = self.realms.get(k)?.ruler;
                let p = self.living.iter().copied().find(|&p| p != o && p != c && self.chars.has(p) && self.chars[p].alive && self.chars[p].realm == k
                    && (self.hands.get(&p).is_some_and(|h| h.plot) || (self.chars[p].has_trait("ambitious") && r != NONE && self.opinion(p, r) < -20.0 && self.chars[p].renown > 100.0)))?;
                x.slot("subject", self.chars[p].name.clone());
                (3, p)
            }
            _ => return None,
        };
        // what they have asked someone to find out for them, they cannot tell
        if kind < 3 && self.requests.iter().any(|r| r.giver == o && r.state <= 1 && r.kind == "seek" && r.target == id) { return None; }
        let what = ["beast", "ruin", "relic", "plot"][kind as usize];
        let line = grammar().expand(&format!("say.reveal.{what}"), x, 12)?;
        let y = self.year;
        if let Some(h) = self.hands.get_mut(&c) {
            if !h.known.iter().any(|k| k.0 == kind && k.1 == id) { h.known.push((kind, id, y)); }
            if h.known.len() > 200 { h.known.remove(0); }
        }
        Some(Beat::says(format!("reveal.{what}"), line))
    }

    /// The people around `c` and what is on their minds: the hooks of the world, for whoever plays them.
    pub fn talk_hooks(&self, c: usize) -> Value {
        let ch = &self.chars[c];
        let mut out = vec![];
        let around: Vec<usize> = self.living.iter().copied().filter(|&p| p != c && self.chars.has(p) && self.chars[p].alive && self.chars[p].adult(self.year)
            && (self.chars[p].home == ch.home && ch.home != NONE && (self.chars[p].renown > 30.0 || self.chars[p].house != NONE || self.chars[p].hero || !self.chars[p].lordships.is_empty()))).take(60).collect();
        let mood_of_topic = |t: &str| match t {
            "need" => "seems to have something on their mind", "grief" => "is grieving", "war" => "talks of nothing but the war", "famine" => "worries about bread",
            "plague" => "fears the sickness", "raid" => "is shaken by the raid", "beast" => "keeps looking towards the wilds", "calamity" => "speaks of doom",
            "crowning" => "has opinions about the new ruler", "death" => "is in mourning colours", "gossip" => "has gossip to share", "crime" => "mutters about outlaws",
            "strangers" => "eyes the strangers in town", "quest" => "is waiting to hear from you", "harvest" => "talks of the harvest", "rumours" => "has news to share",
            _ => "would pass the time of day",
        };
        for p in around {
            let top = self.salient_topics(p, c);
            let Some(&(_, t)) = top.first() else { continue };
            out.push(json!({"id": p, "name": self.who(p), "on_their_mind": mood_of_topic(t), "topic": t}));
            if out.len() >= 16 { break; }
        }
        // the townsfolk: those met (named now), and those not met yet, whom anyone could walk up to
        let home = ch.home;
        if home != NONE && home < self.towns.len() {
            for f in self.folk_of(home) {
                if out.len() >= 44 { break; }
                let noun = match (f.trade, f.female) { ("watchman", true) => "watchwoman", ("ferryman", true) => "ferrywoman", (t, _) => t };
                let name = format!("{} the {noun}", f.name);
                match f.met {
                    Some(id) if self.chars.has(id) && self.chars[id].alive => {
                        if out.iter().any(|p| p["id"] == json!(id)) { continue; }
                        let t = self.salient_topics(id, c).first().map(|t| t.1).unwrap_or("work");
                        out.push(json!({"id": id, "name": name, "trade": f.trade, "on_their_mind": mood_of_topic(t), "topic": t, "met": true}));
                    }
                    Some(_) => {}
                    None => {
                        let (mind, t) = self.folk_mind(home, f.trade);
                        out.push(json!({"id": Value::Null, "name": name, "trade": f.trade, "on_their_mind": mind, "topic": t, "met": false}));
                    }
                }
            }
        }
        let hooks: Vec<Value> = self.hands.get(&c).map(|h| h.hooks.iter().filter(|x| self.chars.has(x.0) && self.chars[x.0].alive).map(|x| json!({"id": x.0, "name": self.who(x.0), "why": x.1, "since": x.2})).collect()).unwrap_or_default();
        let known: Vec<Value> = self.hands.get(&c).map(|h| h.known.iter().filter_map(|&(k, id, yr)| {
            let (what, place) = match k {
                0 => { let m = self.monsters.get(id)?; if !m.alive { return None; } (format!("{} ({})", m.name, m.kind), self.nearest_town_to(m.pos).map(|t| self.towns[t].name.clone())) }
                1 => { let r = self.ruins.get(id)?; (r.name.clone(), self.nearest_town_to(r.pos).map(|t| self.towns[t].name.clone())) }
                2 => { let it = self.items.get(id)?; (it.label(), Some(self.place_words(self.where_is(id)))) }
                _ => { if !self.chars.has(id) || !self.chars[id].alive { return None; } (format!("{} plots against their ruler", self.chars[id].name), None) }
            };
            let kind = ["beast", "ruin", "relic", "plotter"][k as usize];
            Some(json!({"kind": kind, "what": what, "near": place, "learnt": yr}))
        }).collect()).unwrap_or_default();
        let used = self.hands.get(&c).map(|h| if h.talks_year == self.year { h.talks_used } else { 0 }).unwrap_or(0);
        json!({"people": out, "leads": hooks, "known": known, "talks_left": TALKS_A_YEAR.saturating_sub(used), "sitting": self.sitting_view(c),
               "topics": TOPICS.iter().map(|t| t.0).collect::<Vec<_>>(), "approaches": APPROACHES.iter().map(|a| json!([a.0, a.2])).collect::<Vec<_>>()})
    }

    /// What the people around `c` were heard saying this year about the news: a line or two each, never drawing dice.
    pub fn overheard(&self, c: usize, news: &[(&str, &str)]) -> Vec<String> {
        let g = grammar();
        let ch = &self.chars[c];
        let mut out = vec![];
        let folk: Vec<usize> = self.living.iter().copied().filter(|&p| p != c && self.chars.has(p) && self.chars[p].alive && self.chars[p].home == ch.home && ch.home != NONE && self.chars[p].adult(self.year)).take(40).collect();
        for (i, (cat, line)) in news.iter().enumerate().take(6) {
            let Some(&p) = folk.get((mix(fnv(line) ^ i as u64, self.year as u64) as usize) % folk.len().max(1)) else { break };
            let ev = match *cat { "war" => "war", "people" | "plague" => "plague", "economy" => "market", "magic" => "magic", "heroes" => "monster", "politics" => "crowning", "lives" => "death", "crime" => "bounty", "faith" => "heresy", _ => "market" };
            let x = self.talk_ctx(p, c, fnv(ev).wrapping_add(fnv(line)).wrapping_add(i as u64));
            if let Some(l) = g.expand(&format!("bark.{ev}"), &x, 13) { out.push(format!("{}: \"{l}\"", self.chars[p].name)); }
        }
        out
    }
}

/// A person's name as the world says it, without the class tag (`who` carries one).
/// A beast's name as one says it: a dragon's record carries its kind in brackets ("Vyrmathax Goldhoarder (fire-wyrm)"),
/// which is for the books, not for speech.
pub fn beast_name(name: &str) -> String { name.split(" (").next().unwrap_or(name).trim().to_string() }

pub fn plain_name(st: &State, c: usize) -> String {
    let w = st.who(c);
    let w = match w.find(" (") { Some(i) => w[..i].to_string(), None => w };
    spoken_name(&w)
}

/// A name as it is said aloud: a regnal number spoken ("Berwin I" is "Berwin the First"), so it is not read as "I".
pub fn spoken_name(name: &str) -> String {
    const NUMERALS: [(&str, &str); 12] = [("I", "First"), ("II", "Second"), ("III", "Third"), ("IV", "Fourth"), ("V", "Fifth"), ("VI", "Sixth"),
        ("VII", "Seventh"), ("VIII", "Eighth"), ("IX", "Ninth"), ("X", "Tenth"), ("XI", "Eleventh"), ("XII", "Twelfth")];
    let mut words: Vec<&str> = name.split(' ').collect();
    if words.len() >= 2 {
        if let Some(&(_, ord)) = NUMERALS.iter().find(|n| Some(&n.0) == words.last()) {
            words.pop();
            let _ = ord;
            return words.join(" ");
        }
    }
    name.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_grammar_reads_without_a_problem() {
        let g = grammar();
        let p = g.problems();
        assert!(p.is_empty(), "{} problems, the first: {:?}", p.len(), &p[..p.len().min(15)]);
    }

    #[test]
    fn expansion_is_deterministic_and_fills_its_slots() {
        let g = Grammar::parse(&[("t", "== say.t\n[a] {speaker} says {a.beast_kind}.\n== a [trait:kind]\nGently,\n== a\nWell,\n")]);
        let mut x = Ctx { seed: 7, ..Default::default() };
        x.slot("speaker", "Hesk"); x.slot("beast_kind", "owlbear");
        let one = g.expand("say.t", &x, 1).unwrap();
        assert_eq!(one, g.expand("say.t", &x, 1).unwrap());
        assert!(one.ends_with("Hesk says an owlbear."), "{one}");
        x.tag("trait", "kind");
        assert_eq!(g.count("say.t"), 2);
        x.slots.remove("beast_kind");
        assert_eq!(g.expand("say.t", &x, 1), None, "a line with a missing slot was said");
    }
}
