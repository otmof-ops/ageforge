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
];

/// The criteria keys a section may test, and the slots a line may name.
pub const CRITERIA: [&str; 46] = [
    "trait", "rel", "op", "station", "people", "sex", "age", "mood", "listener", "again", "has", "school", "class", "amb", "amb_met",
    "origin", "faith", "zeal", "fam", "subj", "ruler", "war", "famine", "plague", "raid", "beast", "size", "ruin", "relic", "book",
    "magic", "price", "port", "town", "harvest", "season", "dead", "love", "outcome", "approach", "kind", "stage", "undead", "race",
    "heard", "rank",
];
pub const SLOTS: [&str; 48] = [
    "speaker", "listener", "town", "realm", "ruler", "season", "year", "foe", "beast", "beast_kind", "place", "ruin", "guardian",
    "relic", "bearer", "work", "author", "dead", "subject", "faith", "god", "spouse", "child", "lover", "rival", "councillor", "seat",
    "good", "town2", "outlaw", "stranger", "spell", "origin", "target", "reward", "giver", "deadline", "referee", "role", "topic",
    "battle", "old_ruler", "people", "kin", "item", "amount", "craft", "event",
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

/// The facts of one moment of conversation: tags its sections are matched on, slots its lines are filled from.
#[derive(Clone, Debug, Default)]
pub struct Ctx { pub tags: HashSet<String>, pub slots: HashMap<String, String>, pub seed: u64 }

impl Ctx {
    pub fn tag(&mut self, k: &str, v: &str) { self.tags.insert(format!("{k}:{v}")); }
    pub fn slot(&mut self, k: &str, v: impl Into<String>) { let v = v.into(); if !v.is_empty() { self.slots.insert(k.to_string(), v); } }
    fn holds(&self, c: &Crit) -> bool {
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
pub const TOPICS: [(&str, &str, &str); 44] = [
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

fn station_of(st: &State, o: usize) -> &'static str {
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
        x.slot("listener", cc.name.clone());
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
        x.slot("craft", oc.classes.last().map(|k| CLASSES[k.0].name.to_lowercase()).unwrap_or_default());
        x
    }

    /// Add the facts of `topic` to a conversation; false when the speaker has nothing to say of it.
    pub fn topic_facts(&self, o: usize, c: usize, topic: &str, x: &mut Ctx) -> bool {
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
                let same = oc.religion == self.chars[c].religion;
                x.tag("faith", if same { "same" } else { "other" });
                x.tag("zeal", if oc.has_trait("zealous") { "zealous" } else if oc.has_trait("cynical") { "cynical" } else { "plain" });
                true
            }
            "gossip" => {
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
                let Some((i, &m)) = self.realms[k].council.iter().enumerate().find(|(_, &m)| m != NONE && m != o && self.chars.has(m) && self.chars[m].alive) else { return false };
                x.slot("councillor", self.chars[m].name.clone());
                x.slot("seat", crate::agency::COUNCIL_SEATS[i]);
                true
            }
            "love" => {
                let lover = oc.loves.iter().find(|l| self.chars.has(l.0) && matches!(l.1, "lover" | "soulmate" | "spouse"));
                match lover {
                    Some(l) => { x.slot("lover", self.chars[l.0].name.clone());
                        let back = self.chars[l.0].loves.iter().any(|m| m.0 == o);
                        x.tag("love", if !self.chars[l.0].alive { "lost" } else if !back { "unrequited" } else if l.1 == "lover" && oc.spouse != l.0 && oc.spouse != NONE { "affair" } else { "happy" }); }
                    None => x.tag("love", "none"),
                }
                true
            }
            "grief" | "death" => {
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
                let foe = (0..self.realms.len()).find(|&j| self.war[k][j]);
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
                    let truce = (0..self.realms.len()).filter(|&j| j != k && self.active(j) && self.truce[k][j] > y).max_by_key(|&j| self.truce[k][j]);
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
                if s.raided_by != NONE && s.raided_by < self.monsters.len() { x.slot("beast", self.monsters[s.raided_by].name.clone()); }
                x.slot("place", s.name.clone());
                true
            }
            "beast" | "calamity" => {
                let pos = self.place_of(o);
                let pick = if topic == "calamity" { self.beasts.iter().copied().find(|&m| self.monsters[m].alive && self.monsters[m].kind == "calamity") }
                    else { pos.and_then(|p| self.beasts.iter().copied().filter(|&m| self.monsters[m].alive && !self.monsters[m].sea && self.monsters[m].kind != "calamity")
                        .min_by(|&a, &b| crate::monsters::mdist(self.monsters[a].pos, p).total_cmp(&crate::monsters::mdist(self.monsters[b].pos, p)))
                        .filter(|&m| crate::monsters::mdist(self.monsters[m].pos, p) <= 40.0)) };
                let Some(m) = pick else { return false };
                let mo = &self.monsters[m];
                x.slot("beast", mo.name.clone());
                x.slot("beast_kind", mo.kind);
                x.tag("beast", mo.kind);
                x.tag("size", if mo.kind == "calamity" { "calamity" } else if mo.power > 2000.0 { "great" } else if mo.power > 300.0 { "fell" } else { "small" });
                if let Some(t) = self.nearest_town_to(mo.pos) { x.slot("place", self.towns[t].name.clone()); }
                true
            }
            "ruin" => {
                let Some(p) = self.place_of(o) else { return false };
                let mut best: Option<(f64, usize)> = None;
                self.ruins_near(p, 40.0, |r| { let d = crate::monsters::mdist(self.ruins[r].pos, p); if best.is_none_or(|b| d < b.0) { best = Some((d, r)); } });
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
                let Some(it) = self.items.ids().filter(|&i| self.items[i].rarity >= 5).max_by_key(|&i| (mix(i as u64, o as u64) % 97, i)) else { return false };
                x.slot("relic", self.items[it].name.clone());
                match self.where_is(it) {
                    crate::acts::Place::Person(b) => { x.slot("bearer", self.chars[b].name.clone()); x.tag("relic", "borne"); }
                    crate::acts::Place::Treasury(k2) => { x.slot("place", self.realms[k2].name.clone()); x.tag("relic", "treasury"); }
                    crate::acts::Place::Ruin(r) => { x.slot("ruin", self.ruins[r].name.clone()); x.tag("relic", "ruin"); }
                    crate::acts::Place::Beast(m) => { x.slot("beast", self.monsters[m].name.clone()); x.tag("relic", "hoard"); }
                    _ => x.tag("relic", "lost"),
                }
                true
            }
            "book" => {
                let w = self.works.iter().filter(|w| w.lost.is_none() && matches!(w.kind, "treatise" | "philosophy" | "chronicle" | "epic" | "theology") && (ht.is_some_and(|t| w.copies.contains(&t)) || w.realm == k)).last();
                let Some(w) = w else { return false };
                x.slot("work", w.title.clone());
                if w.maker < self.chars.len() && self.chars.has(w.maker) { x.slot("author", self.chars[w.maker].name.clone()); }
                x.tag("book", w.kind);
                true
            }
            "magic" => {
                x.tag("magic", if self.school(oc).is_some() { "caster" } else if oc.has_trait("zealous") || oc.has_trait("paranoid") { "fearful" } else { "wondering" });
                if let Some(s) = self.known_spells(o).first().map(|&i| crate::spells::catalogue()[i].name.clone()) { x.slot("spell", s); }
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
        if let Some(n) = self.needs_of(o).first() { out.push((3.0 + n.urgency, "need")); }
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

    /// A played person talks with someone (`acts::talk`): a topic raised, an approach tried, a request settled. Returns
    /// the exchange as it was spoken, told of `c` in the third person.
    pub(crate) fn talk(&mut self, c: usize, a: &Map<String, Value>) -> Result<String, String> {
        let y = self.year;
        let o = self.arg_person(c, a, "whom")?;
        let (cc, oc) = (&self.chars[c], &self.chars[o]);
        let near = cc.home == oc.home && cc.home != NONE
            || [oc.spouse, oc.father, oc.mother].contains(&c) || oc.children.contains(&c)
            || oc.relations.iter().any(|r| r.0 == c && r.1) || oc.loves.iter().any(|l| l.0 == c)
            || (cc.realm == oc.realm && (self.realm_ruled_by(o).is_some() || self.realms.get(oc.realm).is_some_and(|r| r.council.contains(&o)) || self.realms.get(cc.realm).is_some_and(|r| r.council.contains(&c)) || self.realm_ruled_by(c).is_some()));
        if !near { return Err(format!("{} is not within reach: travel to {} first", oc.name, if oc.home != NONE && oc.home < self.towns.len() { self.towns[oc.home].name.clone() } else { "them".into() })); }
        let approach = a.get("approach").and_then(|v| v.as_str()).map(|s| s.trim().to_lowercase()).unwrap_or_else(|| "ask".into());
        if !APPROACHES.iter().any(|x| x.0 == approach) { return Err(format!("unknown approach {approach}; the approaches are {}", APPROACHES.iter().map(|x| x.0).collect::<Vec<_>>().join(", "))); }
        let reply = a.get("reply").and_then(|v| v.as_str()).map(|s| s.trim().to_lowercase());
        // the year's breath; answering a request, or being paid for one, costs none
        let settling = self.requests.iter().any(|r| r.giver == o && r.taker == c && (r.state == 2 || (r.state == 0 && reply.is_some())));
        let used = self.hands.get(&c).map(|h| if h.talks_year == y { h.talks_used } else { 0 }).unwrap_or(0);
        if used >= TALKS_A_YEAR && !settling { return Err(format!("{} has talked enough for one year ({TALKS_A_YEAR} conversations)", self.chars[c].name)); }
        let words: Option<String> = a.get("words").and_then(|v| v.as_str()).map(|s| s.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(300).collect::<String>()).filter(|s| !s.is_empty());
        if approach == "bribe" { let g = a.get("gold").and_then(|v| v.as_f64()).unwrap_or(0.0); if g <= 0.0 || g > self.chars[c].gold { return Err("a bribe needs gold, and gold enough".into()); } }
        // the topic: named, a pending request, or what is most on the speaker's mind
        let named = a.get("about").and_then(|v| v.as_str()).and_then(|s| self.topic_named(o, c, s));
        let topic: &'static str = if let Some(t) = named { t } else if reply.is_some() { "quest" } else { self.salient_topics(o, c).first().map(|t| t.1).unwrap_or("weather") };
        let times = self.hands.get(&c).map(|h| h.talked.iter().filter(|t| t.0 == o && t.2 == topic).count()).unwrap_or(0) as u64;
        let mut x = self.talk_ctx(o, c, fnv(topic).wrapping_add(times));
        if times > 0 { x.tag("again", "yes"); }
        let g = grammar();
        let (cn, on) = (self.chars[c].name.clone(), self.chars[o].name.clone());
        let mut out: Vec<String> = vec![];
        let quote = |s: Option<String>| s.map(|t| format!("\"{t}\""));
        // they may not want to talk at all
        let op = self.opinion(o, c);
        if op <= -60.0 && !matches!(approach.as_str(), "intimidate" | "threaten" | "bribe" | "flatter") {
            let line = g.expand("narr.refuse", &x, 1).unwrap_or_else(|| format!("{on} turns away from {cn}."));
            self.note_talk(c, o, topic);
            return Ok(line);
        }
        // the greeting, read on the pair and how often they have met, and never the one they gave last time
        let met = self.hands.get(&c).map(|h| h.talked.iter().filter(|t| t.0 == o).count()).unwrap_or(0) as u64;
        let mut mx = x.clone();
        mx.seed = mix(mix(o as u64, (c as u64).wrapping_mul(0x9e37)), 0x6d6565);
        let meet = |k: u64| g.expand("narr.meet", &mx, 2 + k.wrapping_mul(7919));
        let last = if met > 0 { meet(met - 1) } else { None };
        let mut greeting = meet(met);
        for k in 1..6u64 { if greeting.is_none() || greeting != last { break; } greeting = meet(met + k * 1_000_003); }
        if let Some(l) = greeting { out.push(l); }
        // a request settled first: one done is rewarded, one offered is answered, one taken is asked after when the
        // talk is of their trouble (or of nothing named)
        let of_trouble = named.is_none() || matches!(topic, "need" | "quest");
        if let Some(t) = self.settle_requests(c, o, reply.as_deref(), &approach, of_trouble, &mut x, &mut out) {
            if settling { self.note_talk_free(c, o, "quest"); } else { self.note_talk(c, o, "quest"); }
            return Ok(t);
        }
        // the topic opened
        let has_facts = self.topic_facts(o, c, topic, &mut x);
        if topic == "need" {
            match self.offer_request(o, c, &mut x) {
                Some(line) => { out.push(line); self.note_talk(c, o, "need"); return Ok(out.join(" ")); }
                None => { if let Some(l) = quote(g.expand("say.topic.need.none", &x, 3)) { out.push(format!("{on}: {l}")); } }
            }
        } else if !has_facts {
            if let Some(l) = quote(g.expand("say.dontknow", &x, 4)) { out.push(format!("{on}: {l}")); }
            if let Some((r, role)) = self.referral(o, c, topic) {
                x.slot("referee", self.chars[r].name.clone()); x.slot("role", role);
                if let Some(l) = quote(g.expand("say.referral", &x, 5)) { out.push(format!("{on}: {l}")); }
                self.hook(c, r, format!("{on} sent {cn} to {} ({role}) about {}", self.chars[r].name, TOPICS.iter().find(|t| t.0 == topic).map(|t| t.2).unwrap_or(topic)));
            }
        } else {
            let open = format!("say.topic.{topic}");
            let body = g.expand(&open, &x, 6);
            let v_open = g.expand("voice.open", &x, 7).unwrap_or_default();
            let v_close = g.expand("voice.close", &x, 8).unwrap_or_default();
            if let Some(b) = body { out.push(format!("{on}: \"{}\"", tidy(&format!("{v_open} {b} {v_close}")))); }
            // what they cannot tell, they send you to someone who could, once
            if !self.knows_about(o, topic) {
                if let Some((r, role)) = self.referral(o, c, topic).filter(|(r, _)| !self.hands.get(&c).is_some_and(|h| h.hooks.iter().any(|k| k.0 == *r))) {
                    x.slot("referee", self.chars[r].name.clone()); x.slot("role", role);
                    if let Some(l) = quote(g.expand("say.referral", &x, 5)) { out.push(format!("{on}: {l}")); }
                    self.hook(c, r, format!("{on} sent {cn} to {} ({role}) about {}", self.chars[r].name, TOPICS.iter().find(|t| t.0 == topic).map(|t| t.2).unwrap_or(topic)));
                }
            }
        }
        // the approach
        x.tag("approach", &approach);
        let mut won = false;
        if approach != "ask" {
            let pc = words.clone().map(|w| format!("{cn}: \"{w}\"")).or_else(|| g.expand(&format!("pc.{approach}"), &x, 9));
            if let Some(p) = pc { out.push(p); }
            let win = self.speech_roll(c, o, &approach, a);
            won = win;
            x.tag("outcome", if win { "win" } else { "lose" });
            if let Some(l) = quote(g.expand(&format!("say.approach.{approach}.{}", if win { "win" } else { "lose" }), &x, 10)) { out.push(format!("{on}: {l}")); }
            self.approach_effects(c, o, &approach, win, a);
            if win && has_facts && matches!(approach.as_str(), "probe" | "persuade" | "flatter" | "bribe" | "intimidate" | "reason") {
                if let Some(r) = self.reveal(o, c, topic, &mut x) { out.push(r); }
            }
        } else if let Some(w) = words.clone() {
            out.insert(out.len().min(1), format!("{cn}: \"{w}\""));
            if has_facts && times > 0 {
                if let Some(l) = quote(g.expand(&format!("say.topic.{topic}.more"), &x, 11)) { out.push(format!("{on}: {l}")); }
            }
        } else if has_facts && times > 0 {
            if let Some(l) = quote(g.expand(&format!("say.topic.{topic}.more"), &x, 11)) { out.push(format!("{on}: {l}")); }
            if let Some(r) = self.reveal(o, c, topic, &mut x) { out.push(r); }
        } else if has_facts && self.knows_about(o, topic) && matches!(topic, "beast" | "ruin" | "relic" | "raid" | "calamity") && op >= 10.0 {
            if let Some(r) = self.reveal(o, c, topic, &mut x) { out.push(r); }
        }
        // a talk moves the heart a little either way, as `converse` does, but by the speaker's voice
        let warm = op > 0.0 || self.chars[o].has_trait("gregarious") || self.chars[o].has_trait("kind");
        self.remember(o, c, "spoke with me", if warm { 4.0 } else { -2.0 }, 1.0);
        // what the talk could turn to next: the leads, and anyone they were sent to
        let next: Vec<&str> = leads(topic).iter().copied().filter(|t| { let mut z = Ctx::default(); self.topic_facts(o, c, t, &mut z) }).take(4).collect();
        if !next.is_empty() {
            out.push(format!("({} could ask {} about {}.)", cn, on, crate::prose::list(&next.iter().map(|t| TOPICS.iter().find(|x| x.0 == *t).map(|x| x.2).unwrap_or(t).to_string()).collect::<Vec<_>>())));
        }
        if topic != "need" && !self.needs_of(o).is_empty() && !self.requests_between(o, c).iter().any(|r| r.state <= 2) {
            out.push(format!("({on} seems to have something on their mind: ask them about their trouble.)"));
        }
        self.note_talk(c, o, topic);
        self.life(o, "heart", format!("Speaks with {cn}."));
        self.requests_after_talk(c, o, &approach, won);
        Ok(out.join(" "))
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
            h.talks_used += cost;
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
    fn speech_roll(&mut self, c: usize, o: usize, approach: &str, a: &Map<String, Value>) -> bool {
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
        let p = 1.0 / (1.0 + (-(mine + mood - theirs) / 2.5).exp());
        self.rng.random() < p.clamp(0.05, 0.95)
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
    fn reveal(&mut self, o: usize, c: usize, topic: &str, x: &mut Ctx) -> Option<String> {
        if !self.knows_about(o, topic) { return None; }
        let on = self.chars[o].name.clone();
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
        let line = grammar().expand(&format!("say.reveal.{}", ["beast", "ruin", "relic", "plot"][kind as usize]), x, 12)?;
        let y = self.year;
        if let Some(h) = self.hands.get_mut(&c) {
            if !h.known.iter().any(|k| k.0 == kind && k.1 == id) { h.known.push((kind, id, y)); }
            if h.known.len() > 200 { h.known.remove(0); }
        }
        Some(format!("{on}: \"{line}\""))
    }

    /// The people around `c` and what is on their minds: the hooks of the world, for whoever plays them.
    pub fn talk_hooks(&self, c: usize) -> Value {
        let ch = &self.chars[c];
        let mut out = vec![];
        let around: Vec<usize> = self.living.iter().copied().filter(|&p| p != c && self.chars.has(p) && self.chars[p].alive && self.chars[p].adult(self.year)
            && (self.chars[p].home == ch.home && ch.home != NONE && (self.chars[p].renown > 30.0 || self.chars[p].house != NONE || self.chars[p].hero || !self.chars[p].lordships.is_empty()))).take(60).collect();
        for p in around {
            let top = self.salient_topics(p, c);
            let Some(&(_, t)) = top.first() else { continue };
            let mood = match t {
                "need" => "has a trouble they might ask help with", "grief" => "is grieving", "war" => "talks of nothing but the war", "famine" => "worries about bread",
                "plague" => "fears the sickness", "raid" => "is shaken by the raid", "beast" => "keeps looking towards the wilds", "calamity" => "speaks of doom",
                "crowning" => "has opinions about the new ruler", "death" => "is in mourning colours", "gossip" => "has gossip to share", "crime" => "mutters about outlaws",
                "strangers" => "eyes the strangers in town", "quest" => "is waiting to hear from you", _ => "would pass the time of day",
            };
            out.push(json!({"id": p, "name": self.who(p), "on_their_mind": mood, "topic": t}));
            if out.len() >= 16 { break; }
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
        json!({"people": out, "leads": hooks, "known": known, "talks_left": TALKS_A_YEAR.saturating_sub(used),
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
pub fn plain_name(st: &State, c: usize) -> String {
    let w = st.who(c);
    match w.find(" (") { Some(i) => w[..i].to_string(), None => w }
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
