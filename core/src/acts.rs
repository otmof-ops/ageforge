//! Acts: what a played person does with their own hands, beyond the standing orders of `agency`.
//!
//! A played person may befriend, court, wed, teach, slander, duel or murder the people around them; travel, give,
//! build and buy; ask the crown for a seat on its council or take a town or a throne by force; write a book, study
//! the deep workings of their art, forge, enchant, and go after a named relic, beast or ruin; and change their faith.
//! Every act goes through the world's own rules: opinion and memory (`opinion`), love and marriage (`heart`,
//! `dynasty`), works that are copied and read (`works`), the forge and the enchanter's bench (`crafts`), the odds of
//! strength (`fates`), a realm's justice, its succession wars and its new realms (`dynasty`, `titles`, `war`). What
//! an act does is real: a book written is read in the towns that keep it, a friend made is a friend in every
//! opinion the world weighs, a murder seen is a murder the realm punishes.
//!
//! **Time.** A year holds only so much: a person may undertake `ACTS_A_YEAR` acts between one year and the next. An
//! act refused (the wrong target, too little gold) costs nothing; an act tried and failed has used its time. A
//! book or a course of study is an undertaking (`Pursuit`) that runs on through the years until it is finished or
//! set aside, one at a time, and the year's work on it is done in `hands_year`.
//!
//! **Names.** An act may name what it is about (a person, a town, a beast, a ruin, a thing, a faith) by its id or
//! by its name as the person would know it. A name is found among those the person has most to do with first
//! (`person_named`): kin and friends, then their own town, then their own realm.
//!
//! **Replay.** Acts are orders (`agency::order_act`), written into the world's record and given again on replay;
//! their dice are the world's own, drawn in the same place. A world nobody plays never reaches this module.

use serde_json::{json, Map, Value};

use crate::fates::odds;
use crate::power::skill_ix;
use crate::heroes::DEEDS;
use crate::people::*;
use crate::state::State;
use crate::stewardship::{BUILDINGS, SEAT_TITLES};
use crate::tables::*;

/// How many acts a year holds.
pub const ACTS_A_YEAR: u8 = 3;
/// The longest title or line an act may carry.
pub const TITLE_CHARS: usize = 80;
pub const ABOUT_CHARS: usize = 200;

/// The acts, each with what it takes and what it does, as an agent is told them.
pub const ACTS: [(&str, &str, &str); 38] = [
    ("befriend", "whom", "seek someone's friendship; it turns on how they already see you and on your grace"),
    ("rival", "whom", "declare someone your rival (costs no time)"),
    ("reconcile", "whom", "try to end a rivalry"),
    ("court", "whom", "court someone you are drawn to; they may become your lover"),
    ("marry", "whom", "ask someone to marry you (neither of you may have a living spouse)"),
    ("gift", "whom, gold", "give someone gold from your purse"),
    ("give", "thing, whom", "give something you carry to someone"),
    ("teach", "whom", "teach someone less skilled than you: they learn from your craft"),
    ("slander", "whom", "spread ill words of someone; it may be traced to you"),
    ("duel", "whom, to_the_death (true or false)", "challenge someone to single combat; they may refuse"),
    ("murder", "whom", "try to kill someone in secret; if it is seen, the realm's justice comes for you"),
    ("travel", "to (a town)", "go and live in another town; a town of another realm makes you its subject"),
    ("donate", "gold, town (default: your home)", "give gold to a town's people"),
    ("build", "building, town (default: your home)", "pay for a building in a town: mill and granary, mine works, workshops, market hall, harbour, school, housing, arcane college"),
    ("fund", "gold", "give gold to your ruler's treasury"),
    ("petition", "seat", "ask your ruler for a seat on the council: marshal, steward, spymaster, court mage, loremaster, admiral"),
    ("resign", "seat", "give up a seat on the council (costs no time)"),
    ("seize", "town (where you live), as (a name for your realm, optional)", "take the town you live in by force and rule it as your own realm"),
    ("usurp", "", "raise your banner against your ruler: a war for the throne"),
    ("write", "form, title, about, field", "begin a work: song, painting, carving, tapestry, epic, chronicle, treatise, philosophy (field: medicine, agronomy, astronomy, mathematics, engineering, alchemy) or theology; it takes years"),
    ("research", "aim", "begin a course of study into the deep workings of your magic; it takes years, and may break through to a higher circle"),
    ("abandon", "", "set aside the work or study you are engaged in (costs no time)"),
    ("forge", "", "forge a weapon or armour at the smithy (needs skill at the forge)"),
    ("enchant", "thing", "enchant a weapon or armour you carry (needs skill at enchanting)"),
    ("seek", "thing, how (buy, steal or challenge)", "go after a named thing: buy it, steal it, or challenge its bearer for it"),
    ("hunt", "beast", "go after a named beast this year and each year after, until it is slain (a hero's work)"),
    ("delve", "ruin", "go down into a named ruin this year and each year after, until it is cleared (a hero's work)"),
    ("convert", "faith", "take up another faith"),
    ("cast", "spell, on (whom, town, beast, thing or realm, as the spell needs), boost (amplify, widen, extend, silent, twin, quicken), also", "cast a spell you know; it costs mana, and a working beyond the circles costs years of your life"),
    ("train", "calling", "take up a calling you qualify for (see your callings): what you learn from now on goes to it"),
    ("learn", "spell", "learn a spell of your own circle or below that you do not yet know, from study (needs magic of its school, or of any school past the sixth circle)"),
    ("talk", "whom, about, approach, words, reply, gold", "talk with someone within reach: about a topic or what is on their mind; an approach (ask, persuade, reason, inspire, deceive, probe, intimidate, flatter, comfort, threaten, bribe with gold) is a speech check; reply accept, decline or haggle to a request they make (costs no undertaking; a year holds eight conversations)"),
    ("converse", "whom, about", "seek an audience with someone you know and speak with them; the conversation shapes both your opinions of each other"),
    ("read_work", "thing", "read a book or treatise kept in your town or carried by you; you gain from its learning"),
    ("persuade", "whom, about", "try to convince someone through eloquence and reason [Diplomacy check]; success shifts their opinion and may change their stance on the matter"),
    ("intimidate", "whom, about", "try to cow someone through force of personality and martial prowess [Intimidation check]; success makes them fear you and may force compliance"),
    ("deceive", "whom, about", "try to mislead someone through cunning and social engineering [Deception check]; success plants a false belief but discovery makes an enemy"),
    ("inspire", "whom, about", "try to move someone to action through passion and charisma [Inspiration check]; success forges a strong bond and may earn their loyalty"),
];

/// Acts that cost no time.
const FREE: [&str; 4] = ["rival", "resign", "abandon", "talk"];

/// The forms of work, and how many years of work each takes.
pub const FORMS: [(&str, f64); 9] = [("song", 1.0), ("painting", 1.0), ("carving", 1.0), ("tapestry", 1.0), ("epic", 2.0), ("chronicle", 2.0),
                                     ("treatise", 2.0), ("theology", 2.0), ("philosophy", 3.0)];
const BOOKS: [&str; 5] = ["epic", "chronicle", "treatise", "theology", "philosophy"];
pub const FIELDS: [&str; 6] = ["medicine", "agronomy", "astronomy", "mathematics", "engineering", "alchemy"];

/// A work or a course of study a played person is engaged in, year after year.
#[derive(Clone, Debug, PartialEq)]
pub struct Pursuit {
    /// "write" or "research".
    pub kind: String,
    /// For writing: the form (`FORMS`).
    pub form: String,
    /// For writing: the title chosen (empty: the world names it). For research: what is sought.
    pub title: String,
    /// For writing: what it is about (empty: the world chooses).
    pub about: String,
    /// For natural philosophy: the field (`FIELDS`).
    pub field: String,
    pub started: i64,
    /// Years of work done, against years of work needed.
    pub progress: f64,
    pub need: f64,
}

/// Where a thing is now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Place { Person(usize), Treasury(usize), Market(usize), Beast(usize), Ruin(usize), Lost }

fn norm(s: &str) -> String { s.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase() }

fn text(a: &Map<String, Value>, k: &str, max: usize) -> Option<String> {
    let s = a.get(k)?.as_str()?;
    let s: String = s.split_whitespace().collect::<Vec<_>>().join(" ").chars().filter(|c| !c.is_control()).take(max).collect();
    if s.is_empty() { None } else { Some(s) }
}

fn number(a: &Map<String, Value>, k: &str) -> Result<f64, String> {
    let v = a.get(k).ok_or_else(|| format!("missing argument {k}"))?;
    let x = v.as_f64().or_else(|| v.as_str().and_then(|s| s.trim().trim_end_matches(" gold").parse().ok())).ok_or_else(|| format!("{k} is a number"))?;
    if !x.is_finite() || x <= 0.0 { return Err(format!("{k} must be more than nought")); }
    Ok(x)
}

fn round1(x: f64) -> f64 { (x * 10.0).round() / 10.0 }

/// A seat on the council, by its name or a word for it.
pub fn seat_named(s: &str) -> Option<usize> {
    let s = norm(s);
    let s = s.trim_start_matches("the ").trim_start_matches("lord ").trim_start_matches("high ");
    crate::agency::COUNCIL_SEATS.iter().position(|x| *x == s).or(match s {
        "mage" | "court wizard" | "archmage" => Some(3), "lore master" | "chancellor" | "scholar" => Some(4), "general" | "commander" => Some(0),
        "treasurer" | "chamberlain" => Some(1), "spy" | "spy master" | "master of whispers" => Some(2), "lord admiral" | "admiralty" => Some(5),
        _ => None,
    })
}

/// A building, by its name or a word for it.
pub fn building_named(s: &str) -> Option<usize> {
    let s = norm(s);
    BUILDINGS.iter().position(|b| norm(b.0) == s).or(match s.trim_start_matches("a ").trim_start_matches("an ").trim_start_matches("the ") {
        "mill" | "granary" | "mills" => Some(0), "mine" | "mines" => Some(1), "workshop" | "workshops" => Some(2), "market" | "market hall" => Some(3),
        "harbour" | "harbor" | "port" | "docks" => Some(4), "school" | "schools" => Some(5), "housing" | "houses" => Some(6),
        "college" | "arcane college" | "academy" | "college of mages" => Some(7), _ => None,
    })
}

impl State {
    // ---------------------------------------------------------------- names

    /// How much person `c` has to do with person `o`: kin and those they love or hate first, then their own town and
    /// their own realm, then the famous.
    fn closeness(&self, c: usize, o: usize) -> f64 {
        let (cc, oc) = (&self.chars[c], &self.chars[o]);
        let mut s = 0.0;
        if cc.spouse == o || cc.father == o || cc.mother == o || cc.children.contains(&o) || oc.father == c || oc.mother == c { s += 100.0; }
        if cc.relations.iter().any(|r| r.0 == o) || oc.relations.iter().any(|r| r.0 == c) { s += 80.0; }
        if cc.loves.iter().any(|l| l.0 == o) { s += 70.0; }
        if cc.realm < self.realms.len() && (self.realms[cc.realm].ruler == o || self.realms[cc.realm].council.contains(&o)) { s += 50.0; }
        if cc.home != NONE && cc.home == oc.home { s += 40.0; }
        if cc.realm == oc.realm { s += 20.0; }
        if self.hands.contains_key(&o) { s += 5.0; }
        s + (oc.renown / 100.0).min(10.0)
    }

    /// The living person called `name` whom `c` has most to do with.
    pub fn person_named(&self, c: usize, name: &str) -> Option<usize> {
        let want = norm(name);
        if want.is_empty() { return None; }
        let mut best: Option<(f64, usize)> = None;
        for &i in &self.living {
            if i == c || !self.chars.has(i) || !self.chars[i].alive { continue; }
            let n = norm(&self.chars[i].name);
            if !want.starts_with(&n) && !want.contains(&n) { continue; }
            let full = norm(&self.who(i));
            if !(n == want || full == want || full.starts_with(&format!("{want} ")) || full.starts_with(&format!("{want},")) || full.ends_with(&format!(" {want}"))
                 || full.contains(&format!(" {want},")) || full.contains(&format!(" {want} "))) { continue; }
            let s = self.closeness(c, i);
            if best.is_none_or(|b| s > b.0) { best = Some((s, i)); }
        }
        best.map(|b| b.1)
    }

    pub(crate) fn arg_person(&self, c: usize, a: &Map<String, Value>, key: &str) -> Result<usize, String> {
        let v = a.get(key).ok_or_else(|| format!("missing argument {key}: whom"))?;
        let o = match v {
            Value::Number(n) => n.as_u64().map(|x| x as usize).ok_or_else(|| format!("{key}: no such person"))?,
            Value::String(s) => self.person_named(c, s).ok_or_else(|| format!("no one called {s} is known to {}", self.chars[c].name))?,
            _ => return Err(format!("{key}: a person, by name")),
        };
        if o >= self.chars.len() || !self.chars.has(o) { return Err(format!("there is no person {o}")); }
        if !self.chars[o].alive { return Err(format!("{} is dead", self.chars[o].name)); }
        if o == c { return Err("that is themself".into()); }
        Ok(o)
    }

    /// The living town called `name` nearest to person `c`, their own realm's first.
    pub fn town_named(&self, c: usize, name: &str) -> Option<usize> {
        let want = norm(name);
        let want = want.trim_start_matches("the town of ").trim_start_matches("town of ");
        let here = self.place_of(c);
        let mine = self.chars[c].realm;
        self.towns.iter().filter(|t| t.alive && norm(&t.name) == want)
            .min_by(|a, b| {
                let ka = (a.realm != mine, here.map(|p| crate::monsters::mdist(p, a.pos)).unwrap_or(0.0));
                let kb = (b.realm != mine, here.map(|p| crate::monsters::mdist(p, b.pos)).unwrap_or(0.0));
                ka.0.cmp(&kb.0).then(ka.1.total_cmp(&kb.1))
            }).map(|t| t.id)
    }

    fn arg_town(&self, c: usize, a: &Map<String, Value>, key: &str) -> Result<Option<usize>, String> {
        let Some(v) = a.get(key) else { return Ok(None) };
        let t = match v {
            Value::Null => return Ok(None),
            Value::Number(n) => n.as_u64().map(|x| x as usize).filter(|&t| t < self.towns.len()).ok_or("no such town")?,
            Value::String(s) => self.town_named(c, s).ok_or_else(|| format!("there is no town called {s}"))?,
            _ => return Err(format!("{key}: a town, by name")),
        };
        if !self.towns[t].alive { return Err(format!("{} is no more", self.towns[t].name)); }
        Ok(Some(t))
    }

    /// Where person `c` is: their home town, or their realm's seat.
    pub fn place_of(&self, c: usize) -> Option<(usize, usize)> {
        let ch = &self.chars[c];
        if ch.home != NONE && ch.home < self.towns.len() && self.towns[ch.home].alive { return Some(self.towns[ch.home].pos); }
        if ch.realm < self.realms.len() { let cap = self.capital_of(ch.realm); if cap != NONE { return Some(self.towns[cap].pos); } }
        None
    }

    /// The living beast called `name` nearest to person `c`.
    pub fn beast_named(&self, c: usize, name: &str) -> Option<usize> {
        let want = norm(name);
        let here = self.place_of(c).unwrap_or((0, 0));
        self.beasts.iter().copied().filter(|&m| self.monsters[m].alive && !self.monsters[m].sea && (norm(&self.monsters[m].name) == want || norm(&self.monsters[m].name).trim_start_matches("the ") == want.trim_start_matches("the ")))
            .min_by(|&a, &b| crate::monsters::mdist(self.monsters[a].pos, here).total_cmp(&crate::monsters::mdist(self.monsters[b].pos, here)))
    }

    /// The ruin called `name` nearest to person `c`.
    pub fn ruin_named(&self, c: usize, name: &str) -> Option<usize> {
        let want = norm(name);
        let want = want.trim_start_matches("the ");
        let here = self.place_of(c).unwrap_or((0, 0));
        self.ruins.ids().filter(|&r| norm(&self.ruins[r].name).trim_start_matches("the ") == want)
            .min_by(|&a, &b| crate::monsters::mdist(self.ruins[a].pos, here).total_cmp(&crate::monsters::mdist(self.ruins[b].pos, here)))
    }

    /// The thing called `name`: what person `c` carries first, then the rarest of that name in the world.
    pub fn thing_named(&self, c: usize, name: &str) -> Option<usize> {
        let want = norm(name);
        let want = want.trim_start_matches("the ");
        let is = |i: usize| -> bool {
            let it = &self.items[i];
            let n = norm(&it.name);
            let n = n.trim_start_matches("the ");
            n == want || norm(&it.label()).trim_start_matches("the ") == want || it.desc.as_deref().is_some_and(|d| norm(d).trim_start_matches("the ") == want)
        };
        if let Some(&i) = self.chars[c].items.iter().find(|&&i| self.items.has(i) && is(i)) { return Some(i); }
        self.items.ids().filter(|&i| is(i) && self.where_is(i) != Place::Lost).max_by_key(|&i| (self.items[i].rarity, usize::MAX - i))
    }

    /// The faith called `name` (or by its god's name) that still has followers.
    pub fn faith_named(&self, name: &str) -> Option<usize> {
        let want = norm(name);
        let want = want.trim_start_matches("the ");
        self.religions.iter().filter(|r| !r.dead && (norm(&r.name).trim_start_matches("the ") == want || norm(&r.deity) == want)).map(|r| r.id).next()
    }

    /// Where thing `it` is now.
    pub fn where_is(&self, it: usize) -> Place {
        if let Some(&b) = self.items.get(it).and_then(|x| x.bearers.last()) {
            if self.chars.has(b) && self.chars[b].alive && self.chars[b].items.contains(&it) { return Place::Person(b); }
        }
        for &i in &self.living { if self.chars.has(i) && self.chars[i].alive && self.chars[i].items.contains(&it) { return Place::Person(i); } }
        for (k, r) in self.realms.iter().enumerate() {
            if r.extinct { continue; }
            if r.treasury.contains(&it) { return Place::Treasury(k); }
            if r.market.contains(&it) { return Place::Market(k); }
        }
        for &m in &self.beasts { if self.monsters[m].alive && self.monsters[m].items.contains(&it) { return Place::Beast(m); } }
        for r in self.ruins.ids() { if self.ruins[r].loot.contains(&it) { return Place::Ruin(r); } }
        Place::Lost
    }

    pub(crate) fn place_words(&self, p: Place) -> String {
        match p {
            Place::Person(b) => format!("borne by {}", self.who(b)),
            Place::Treasury(k) => format!("in the treasury of {}", self.realms[k].name),
            Place::Market(k) => format!("for sale in the market of {}", self.realms[k].name),
            Place::Beast(m) => format!("in the hoard of {}", self.monsters[m].name),
            Place::Ruin(r) => format!("somewhere in {}", self.ruins[r].name),
            Place::Lost => "lost".into(),
        }
    }

    // ---------------------------------------------------------------- the year's time

    /// How many acts person `c` has left this year.
    pub fn acts_left(&self, c: usize) -> u8 {
        match self.hands.get(&c) { Some(h) if h.acts_year == self.year => ACTS_A_YEAR.saturating_sub(h.acts_used), Some(_) => ACTS_A_YEAR, None => 0 }
    }

    fn spend(&mut self, c: usize) {
        let y = self.year;
        if let Some(h) = self.hands.get_mut(&c) {
            if h.acts_year != y { h.acts_year = y; h.acts_used = 0; }
            h.acts_used += 1;
        }
    }

    /// Whether `act` is one of this module's.
    pub fn is_act(act: &str) -> bool { ACTS.iter().any(|x| x.0 == act) }

    /// An act of a played person (already checked to be played and alive). Returns what came of it, in words; a
    /// refusal changes nothing and costs no time.
    pub(crate) fn act(&mut self, c: usize, act: &str, a: &Map<String, Value>) -> Result<String, String> {
        let y = self.year;
        if self.chars[c].jailed_until > y { return Err(format!("{} is in irons until year {}", self.chars[c].name, self.chars[c].jailed_until)); }
        if let Some(k) = self.spell_bound(c) {
            let how = match k { "petrify" => "turned to stone", "polymorph" => "in a beast's shape", "imprison" => "shut away by sorcery", _ => "held in an enchanted sleep" };
            return Err(format!("{} is {how}, and can do nothing", self.chars[c].name));
        }
        let free = FREE.contains(&act);
        let before = self.requests_before(c, act, a);
        if !free && self.acts_left(c) == 0 { return Err(format!("{} has done all a year holds: {ACTS_A_YEAR} undertakings; the rest must wait for next year", self.chars[c].name)); }
        let t = match act {
            "befriend" => self.act_befriend(c, a),
            "rival" => self.act_declare_rival(c, a),
            "reconcile" => self.act_reconcile(c, a),
            "court" => self.act_court_someone(c, a),
            "marry" => self.act_ask_to_marry(c, a),
            "gift" => self.act_gift(c, a),
            "give" => self.act_give_thing(c, a),
            "teach" => self.act_teach(c, a),
            "slander" => self.act_slander(c, a),
            "duel" => self.act_duel(c, a),
            "murder" => self.act_murder(c, a),
            "travel" => self.act_travel(c, a),
            "donate" => self.act_donate(c, a),
            "build" => self.act_build_for(c, a),
            "fund" => self.act_fund(c, a),
            "petition" => self.act_petition(c, a),
            "resign" => self.act_resign(c, a),
            "seize" => self.act_seize(c, a),
            "usurp" => self.act_usurp(c),
            "write" => self.act_begin_writing(c, a),
            "research" => self.act_begin_research(c, a),
            "abandon" => self.act_abandon(c),
            "forge" => self.act_forge_thing(c),
            "enchant" => self.act_enchant_thing(c, a),
            "seek" => self.act_seek(c, a),
            "hunt" => self.act_target(c, a, 0),
            "delve" => self.act_target(c, a, 1),
            "convert" => self.act_convert(c, a),
            "cast" => {
                let (t, quick) = self.cast(c, a)?;
                if !quick && self.chars[c].alive { self.spend(c); }
                // what the working may have done for a request (`requests`): a ward set, a town fed or cured, a body healed
                self.requests_after_act(c, act, a, &before);
                return Ok(self.hand_note(c, t));
            }
            "learn" => self.act_learn(c, a),
            "train" => self.train(c, a),
            "converse" => self.act_converse(c, a),
            "read_work" => self.act_read_work(c, a),
            "persuade" => self.act_persuade(c, a),
            "intimidate" => self.act_intimidate(c, a),
            "deceive" => self.act_deceive(c, a),
            "inspire" => self.act_inspire(c, a),
            "talk" => self.talk(c, a),
            _ => return Err(format!("there is no act {act}")),
        };
        // an act tried has used its time whether it went well or not; a refusal (Err) has not
        let t = t?;
        if !free { self.spend(c); }
        // what the act may have done for a request (`requests`)
        self.requests_after_act(c, act, a, &before);
        Ok(self.hand_note(c, t))
    }

    // ---------------------------------------------------------------- people

    fn act_befriend(&mut self, c: usize, a: &Map<String, Value>) -> Result<String, String> {
        let o = self.arg_person(c, a, "whom")?;
        if self.chars[c].relations.iter().any(|r| r.0 == o && r.1) { return Err(format!("{} is a friend already", self.chars[o].name)); }
        let y = self.year;
        let op = self.opinion(o, c);
        let rival = self.chars[c].relations.iter().any(|r| r.0 == o && !r.1);
        let p = (0.25 + (self.chars[c].attr(0, y) - 8.0) * 0.025 + self.chars[c].attributes[6] / 400.0 + op / 150.0).clamp(0.05, 0.9) * if rival { 0.3 } else { 1.0 };
        let (cn, on) = (self.chars[c].name.clone(), self.chars[o].name.clone());
        if self.rng.random() < p {
            for (x, z) in [(c, o), (o, c)] {
                self.chars[x].relations.retain(|r| r.0 != z);
                self.chars[x].relations.push((z, true));
            }
            self.life(c, "heart", format!("Becomes the friend of {on}."));
            self.life(o, "heart", format!("Becomes the friend of {cn}."));
            Ok(format!("{cn} wins the friendship of {}.", self.who(o)))
        } else {
            self.remember(o, c, "pressed their company on me", -5.0, 1.0);
            Ok(format!("{cn} seeks the friendship of {}, who keeps them at arm's length.", self.who(o)))
        }
    }

    fn act_declare_rival(&mut self, c: usize, a: &Map<String, Value>) -> Result<String, String> {
        let o = self.arg_person(c, a, "whom")?;
        if self.chars[c].relations.iter().any(|r| r.0 == o && !r.1) { return Err(format!("{} is a rival already", self.chars[o].name)); }
        for (x, z) in [(c, o), (o, c)] {
            self.chars[x].relations.retain(|r| r.0 != z);
            self.chars[x].relations.push((z, false));
        }
        let (cn, on) = (self.chars[c].name.clone(), self.chars[o].name.clone());
        self.life(c, "heart", format!("Declares {on} a rival."));
        self.life(o, "heart", format!("{cn} declares them a rival."));
        Ok(format!("{cn} declares {} a rival.", self.who(o)))
    }

    fn act_reconcile(&mut self, c: usize, a: &Map<String, Value>) -> Result<String, String> {
        let o = self.arg_person(c, a, "whom")?;
        if !self.chars[c].relations.iter().any(|r| r.0 == o && !r.1) { return Err(format!("{} is no rival", self.chars[o].name)); }
        let y = self.year;
        let p = (0.2 + (self.chars[c].attr(0, y) - 8.0) * 0.03 + (self.opinion(o, c) + 60.0) / 200.0).clamp(0.05, 0.8);
        let (cn, on) = (self.chars[c].name.clone(), self.chars[o].name.clone());
        if self.rng.random() < p {
            for (x, z) in [(c, o), (o, c)] { self.chars[x].relations.retain(|r| r.0 != z); }
            self.life(c, "heart", format!("Makes peace with {on}."));
            self.life(o, "heart", format!("Makes peace with {cn}."));
            Ok(format!("{cn} makes peace with {}; they are rivals no more.", self.who(o)))
        } else {
            Ok(format!("{cn} offers {} their hand, and it is refused.", self.who(o)))
        }
    }

    fn act_court_someone(&mut self, c: usize, a: &Map<String, Value>) -> Result<String, String> {
        let o = self.arg_person(c, a, "whom")?;
        let y = self.year;
        let (cc, oc) = (&self.chars[c], &self.chars[o]);
        if !cc.adult(y) || !oc.adult(y) { return Err("both must be grown".into()); }
        if self.close_kin(c, o) || [cc.father, cc.mother].contains(&o) || cc.children.contains(&o) { return Err(format!("{} is too near in blood", oc.name)); }
        if !self.attracted(c, o) { return Err(format!("{} and they could never be drawn to each other", oc.name)); }
        if cc.loves.iter().any(|l| l.0 == o && matches!(l.1, "lover" | "soulmate" | "spouse")) && oc.loves.iter().any(|l| l.0 == c && matches!(l.1, "lover" | "soulmate" | "spouse")) {
            return Err(format!("{} is their lover already", oc.name));
        }
        let comely = if cc.has(gene("comely")) { 0.1 } else { 0.0 };
        let wed = oc.spouse != NONE && self.chars[oc.spouse].alive && oc.spouse != c;
        let p = (0.15 + self.opinion(o, c) / 120.0 + cc.attributes[6] / 300.0 + comely).clamp(0.03, 0.85) * if wed { 0.5 } else { 1.0 };
        let (cn, on) = (cc.name.clone(), oc.name.clone());
        if self.rng.random() < p {
            let (s1, s2) = (self.rng.uniform(40.0, 80.0), self.rng.uniform(40.0, 80.0));
            self.love(c, o, "lover", s1);
            self.love(o, c, "lover", s2);
            self.life(c, "heart", format!("Takes {on} as a lover."));
            self.life(o, "heart", format!("Takes {cn} as a lover."));
            // a spouse betrayed may learn of it
            let mut told = String::new();
            for (x, other) in [(c, o), (o, c)] {
                let sp = self.chars[x].spouse;
                if sp != NONE && sp != other && self.chars[sp].alive && self.rng.random() < 0.25 {
                    self.remember(sp, x, "was unfaithful to me", -50.0, 0.5);
                    self.remember(sp, other, "lay with my spouse", -40.0, 0.5);
                    let n = self.chars[x].name.clone();
                    self.life(sp, "heart", format!("Learns that {n} has taken a lover."));
                    told = format!(" {} learns of it.", self.chars[sp].name);
                }
            }
            Ok(format!("{cn} courts {}, and they become lovers.{told}", self.who(o)))
        } else {
            self.remember(o, c, "made unwanted advances", -8.0, 1.0);
            Ok(format!("{cn} courts {}, who does not return their feeling.", self.who(o)))
        }
    }

    fn act_ask_to_marry(&mut self, c: usize, a: &Map<String, Value>) -> Result<String, String> {
        let o = self.arg_person(c, a, "whom")?;
        let y = self.year;
        let (cc, oc) = (&self.chars[c], &self.chars[o]);
        if !cc.adult(y) || !oc.adult(y) { return Err("both must be grown".into()); }
        if cc.spouse != NONE && self.chars[cc.spouse].alive { return Err(format!("{} is wed already", cc.name)); }
        if oc.spouse != NONE && self.chars[oc.spouse].alive { return Err(format!("{} is wed to {}", oc.name, self.chars[oc.spouse].name)); }
        if self.close_kin(c, o) || [cc.father, cc.mother].contains(&o) || cc.children.contains(&o) { return Err(format!("{} is too near in blood", oc.name)); }
        let lovers = oc.loves.iter().any(|l| l.0 == c && matches!(l.1, "lover" | "soulmate"));
        let ruler = self.realm_ruled_by(c).is_some() as u8 as f64;
        let p = if lovers { 0.9 } else { (0.25 + self.opinion(o, c) / 100.0 + (cc.renown - oc.renown) / 2000.0 + 0.2 * ruler - if self.attracted(c, o) { 0.0 } else { 0.2 }).clamp(0.02, 0.95) };
        let cn = cc.name.clone();
        if self.rng.random() < p {
            self.marry(c, o);
            Ok(format!("{cn} asks {} to marry them, and they are wed.", self.who(o)))
        } else {
            self.remember(o, c, "presumed to ask for my hand", -5.0, 1.0);
            Ok(format!("{cn} asks {} to marry them, and is refused.", self.who(o)))
        }
    }

    fn act_gift(&mut self, c: usize, a: &Map<String, Value>) -> Result<String, String> {
        let o = self.arg_person(c, a, "whom")?;
        let g = number(a, "gold")?;
        if g > self.chars[c].gold { return Err(format!("{} has only {:.0} gold", self.chars[c].name, self.chars[c].gold.max(0.0))); }
        let worth = (10.0 + 60.0 * g / (g + self.chars[o].gold.max(0.0) + 20.0)).min(50.0);
        self.chars[c].gold -= g;
        self.chars[o].gold += g;
        self.remember(o, c, "gave me gifts", worth, 1.0);
        let cn = self.chars[c].name.clone();
        self.life(o, "lives", format!("Is given {g:.0} gold by {cn}."));
        Ok(format!("{cn} gives {} {g:.0} gold.", self.who(o)))
    }

    fn act_give_thing(&mut self, c: usize, a: &Map<String, Value>) -> Result<String, String> {
        let it = self.arg_carried(c, a)?;
        let o = self.arg_person(c, a, "whom")?;
        self.chars[c].items.retain(|&i| i != it);
        let lb = self.items[it].label();
        self.give_item(o, it, true);
        let worth = 15.0 + 8.0 * self.items[it].rarity as f64;
        self.remember(o, c, "gave me a treasure", worth, 0.5);
        let cn = self.chars[c].name.clone();
        Ok(format!("{cn} gives {lb} to {}.", self.who(o)))
    }

    fn act_teach(&mut self, c: usize, a: &Map<String, Value>) -> Result<String, String> {
        let o = self.arg_person(c, a, "whom")?;
        let y = self.year;
        let (cc, oc) = (&self.chars[c], &self.chars[o]);
        if (oc.age(y) as f64) < ADULT[oc.people] * 0.5 { return Err(format!("{} is too young to be taught", oc.name)); }
        if oc.level >= cc.level { return Err(format!("{} is no less skilled than their would-be teacher", oc.name)); }
        let mut top: Vec<usize> = (0..cc.skills.len()).collect();
        top.sort_by(|&x, &z| cc.skills[z].total_cmp(&cc.skills[x]));
        let gain = 40.0 + 3.0 * cc.level as f64;
        let mut learnt = vec![];
        for &s in top.iter().take(3) {
            let (mine, theirs) = (self.chars[c].skills[s], self.chars[o].skills[s]);
            if mine > theirs { self.chars[o].skills[s] = theirs + (mine - theirs) * 0.08; learnt.push(SKILLS[s].to_lowercase()); }
        }
        self.gain_xp(o, gain);
        self.chars[o].tutored += 1.0;
        self.remember(o, c, "taught me", 25.0, 0.3);
        let cn = self.chars[c].name.clone();
        self.life(o, "lives", format!("Is taught by {cn}."));
        let what = if learnt.is_empty() { String::new() } else { format!(" in {}", crate::prose::list(&learnt)) };
        Ok(format!("{cn} teaches {}{what}.", self.who(o)))
    }

    fn act_slander(&mut self, c: usize, a: &Map<String, Value>) -> Result<String, String> {
        let o = self.arg_person(c, a, "whom")?;
        let y = self.year;
        let mine = self.chars[c].attr(3, y) + self.skill_val(&self.chars[c], skill_ix("Speech")) / 10.0 + 5.0;
        let theirs = self.chars[o].attr(3, y) + 5.0;
        let cn = self.chars[c].name.clone();
        if self.rng.random() < mine / (mine + theirs) {
            self.chars[o].renown = (self.chars[o].renown * 0.85 - 10.0).max(0.0);
            let k = self.chars[o].realm;
            let r = if k < self.realms.len() { self.realms[k].ruler } else { NONE };
            if r != NONE && r != o && r != c && self.chars[r].alive { self.remember(r, o, "is spoken ill of", -15.0, 0.5); }
            if let Some(l) = self.chars[o].legitimacy.as_mut() { *l = (*l - 5.0).max(0.0); }
            self.life(o, "lives", "Ill is spoken of them, and their name suffers.".to_string());
            Ok(format!("{cn} spreads ill words of {}, and their name suffers for it.", self.who(o)))
        } else if self.rng.random() < 0.5 {
            self.remember(o, c, "slandered me", -50.0, 0.5);
            self.chars[c].renown = (self.chars[c].renown - 10.0).max(0.0);
            self.life(o, "lives", format!("Learns that {cn} has been speaking ill of them."));
            Ok(format!("{cn} spreads ill words of {}; the words are traced back, and {} knows who spoke them.", self.who(o), self.chars[o].name))
        } else {
            Ok(format!("{cn} spreads ill words of {}, but no one believes them.", self.who(o)))
        }
    }

    fn act_duel(&mut self, c: usize, a: &Map<String, Value>) -> Result<String, String> {
        let o = self.arg_person(c, a, "whom")?;
        let y = self.year;
        if !self.chars[o].adult(y) { return Err(format!("{} is a child", self.chars[o].name)); }
        let to_death = a.get("to_the_death").and_then(|v| v.as_bool()).unwrap_or(false);
        let (mc, mo) = (self.cr(&self.chars[c], true), self.cr(&self.chars[o], true));
        let cn = self.chars[c].name.clone();
        let theirs = odds(mo, mc);
        let oc = &self.chars[o];
        let accepts = !oc.has_trait("craven") && (theirs > 0.25 || oc.has_trait("brave") || oc.has_trait("wrathful") || oc.has_trait("arrogant"))
            || theirs > 0.6;
        if !accepts {
            self.chars[c].renown += 5.0;
            self.chars[o].renown = (self.chars[o].renown - 5.0).max(0.0);
            self.life(o, "lives", format!("Refuses a challenge from {cn}."));
            return Ok(format!("{cn} challenges {} to single combat; they refuse, and are thought less of for it.", self.who(o)));
        }
        let won = self.rng.random() < odds(mc, mo);
        let (w, l) = if won { (c, o) } else { (o, c) };
        let (wn, ln) = (self.who(w), self.who(l));
        let how = if to_death { "to the death" } else { "to first blood" };
        self.use_skill(c, skill_ix("Blade"), 1.0);
        self.chars[w].renown += 10.0 + self.chars[l].renown * 0.05;
        self.gain_fame(w, "Blade", 20.0);
        self.remember(l, w, "bested me", -30.0, 0.5);
        let text = format!("**A duel.** {} challenges {} {how}; {wn} wins.", self.who(c), self.who(o));
        self.say("lives", text, !to_death);
        if to_death {
            self.life(w, "lives", format!("Kills {} in a duel to the death.", self.chars[l].name));
            self.kill_by(l, format!("was killed in a duel by {}", self.chars[w].name), false, w);
        } else {
            let d = self.rng.uniform(15.0, 45.0);
            self.life(w, "lives", format!("Bests {} in a duel.", self.chars[l].name));
            self.life(l, "lives", format!("Is bested in a duel by {}.", self.chars[w].name));
            self.hurt(l, d, format!("died of a wound taken in a duel with {}", self.chars[w].name), NONE, w);
        }
        Ok(if won { format!("{cn} fights {ln} {how} and wins.") } else { format!("{cn} fights {wn} {how} and loses.") })
    }

    fn act_murder(&mut self, c: usize, a: &Map<String, Value>) -> Result<String, String> {
        let o = self.arg_person(c, a, "whom")?;
        let y = self.year;
        let cn = self.chars[c].name.clone();
        let target = self.who(o);
        let ko = self.chars[o].realm;
        let guard = if ko < self.realms.len() && (self.realms[ko].ruler == o || self.realms[ko].council.contains(&o)) { self.court_guard(ko, o) } else { 5.0 };
        let sneak = self.skill_val(&self.chars[c], skill_ix("Sneak"));
        let craft = sneak + 3.0 * self.chars[c].attr(3, y) + 30.0;
        let force = self.cr(&self.chars[c], true);
        let reached = self.rng.random() < craft / (craft + guard);
        let lives = !reached || self.attempt_on(o, force, "");
        if !lives {
            self.gain_fame(c, "assassin", 30.0);
            self.say("crime", format!("{target} is found dead, and no one can say by whose hand."), false);
            self.kill_by(o, "was murdered".into(), true, c);
        }
        // was it seen?
        let spy = if ko < self.realms.len() { self.realms[ko].council[2] } else { NONE };
        let watch = if spy != NONE && self.chars.has(spy) && self.chars[spy].alive && spy != c { self.chars[spy].attr(3, y) * 0.01 } else { 0.0 };
        let seen = self.rng.random() < (if lives { 0.5 } else { 0.2 } * (1.0 - sneak / 150.0).max(0.2) + watch).min(0.9);
        let mut told = if !reached { format!("{cn} sets out to kill {target}, but cannot get near them.") }
            else if lives { format!("{cn} makes an attempt on the life of {target}, who lives through it.") }
            else { format!("{cn} kills {target} in secret.") };
        if seen {
            self.chars[c].bounty += 100.0;
            if lives { self.remember(o, c, "tried to murder me", -100.0, 0.2); } else { self.remember_kin(o, c, "murdered my kin", -80.0); }
            let kc = self.chars[c].realm;
            told.push_str(" It is known whose hand it was.");
            self.say("crime", format!("It is known: {} {} {target}.", self.who(c), if lives { "tried to murder" } else { "murdered" }), false);
            if kc < self.realms.len() && self.realms[kc].ruler != c && self.realms[kc].ruler != NONE {
                let rn = self.realms[kc].name.clone();
                match self.come_for(c, kc, false) {
                    crate::fates::Fate::Dies => {
                        told += &format!(" The men of {rn} come for {cn}, and they are put to death.");
                        self.kill(c, format!("was put to death for the murder of {}", self.chars[o].name));
                    }
                    crate::fates::Fate::Fled(_) => told += &format!(" The men of {rn} come for {cn}, who flees into exile."),
                    crate::fates::Fate::FoughtFree => told += &format!(" The men of {rn} come for {cn}, who breaks them."),
                }
            }
        }
        Ok(told)
    }

    fn act_converse(&mut self, c: usize, a: &Map<String, Value>) -> Result<String, String> {
        let o = self.arg_person(c, a, "whom")?;
        if o == c { return Err("you cannot hold a conversation with yourself".into()); }
        if !self.chars[o].alive { return Err(format!("{} is dead", self.chars[o].name)); }
        if self.chars[c].home != self.chars[o].home && self.chars[c].realm != self.chars[o].realm {
            return Err(format!("{} is not near enough to speak with", self.chars[o].name));
        }
        let about = text(a, "about", ABOUT_CHARS).unwrap_or_else(|| "matters of the day".into());
        let cn = self.chars[c].name.clone();
        let on = self.chars[o].name.clone();
        let y = self.year;

        let dip_c = self.chars[c].attr(0, y);
        let dip_o = self.chars[o].attr(0, y);
        let shared_faith = self.chars[c].religion == self.chars[o].religion;
        let shift_base = (dip_c + dip_o) / 60.0 + if shared_faith { 0.3 } else { 0.0 };
        let shift = self.rng.normal(shift_base, 2.0).clamp(-5.0, 8.0);

        self.remember(c, o, "spoke well together", shift, 0.8);
        self.remember(o, c, "spoke well together", shift * 0.7, 0.8);

        let result = if shift > 2.0 { "a meeting of minds" } else if shift > 0.0 { "a civil exchange" } else if shift > -2.0 { "an awkward exchange" } else { "a falling-out" };
        let told = format!("{cn} speaks with {on} about {about}: {result}.");
        self.life(c, "heart", format!("Speaks with {on} about {about}."));
        self.life(o, "heart", format!("Speaks with {cn} about {about}."));
        self.say("lives", told.clone(), shift.abs() < 3.0);
        Ok(told)
    }

    // ---------------------------------------------------------------- speech checks

    fn speech_check_preamble(&mut self, c: usize, a: &Map<String, Value>) -> Result<(usize, String), String> {
        let o = self.arg_person(c, a, "whom")?;
        if o == c { return Err("you cannot do that to yourself".into()); }
        if !self.chars[o].alive { return Err(format!("{} is dead", self.chars[o].name)); }
        if self.chars[c].home != self.chars[o].home && self.chars[c].realm != self.chars[o].realm {
            return Err(format!("{} is not near enough to speak with", self.chars[o].name));
        }
        let about = text(a, "about", ABOUT_CHARS).unwrap_or_else(|| "a matter of importance".into());
        Ok((o, about))
    }

    fn act_persuade(&mut self, c: usize, a: &Map<String, Value>) -> Result<String, String> {
        let (o, about) = self.speech_check_preamble(c, a)?;
        let y = self.year;
        let cn = self.chars[c].name.clone();
        let on = self.chars[o].name.clone();
        let checks = crate::dialogue::speech_checks_for(&self.chars[c], &self.chars[o], y);
        let check = checks.iter().find(|ch| ch.name == "Diplomacy").unwrap();
        let roll = self.rng.normal(check.your_score, 3.0);
        let success = roll >= check.difficulty;

        if success {
            let margin = (roll - check.difficulty).min(10.0);
            let shift = 5.0 + margin;
            self.remember(o, c, "persuaded me", shift, 0.9);
            self.remember(c, o, "listened to my argument", shift * 0.5, 0.8);
            let told = format!("{cn} persuades {on} about {about}. [Diplomacy {:.0} vs {:.0}: success]", check.your_score, check.difficulty);
            self.life(c, "heart", format!("Persuades {on} about {about}."));
            self.life(o, "heart", format!("Persuaded by {cn} about {about}."));
            self.say("lives", told.clone(), true);
            Ok(told)
        } else {
            self.remember(o, c, "tried to manipulate me", -3.0, 0.8);
            let told = format!("{cn} tries to persuade {on} about {about} and fails. [Diplomacy {:.0} vs {:.0}: failed]", check.your_score, check.difficulty);
            self.life(c, "heart", format!("Fails to persuade {on}."));
            self.say("lives", told.clone(), true);
            Ok(told)
        }
    }

    fn act_intimidate(&mut self, c: usize, a: &Map<String, Value>) -> Result<String, String> {
        let (o, about) = self.speech_check_preamble(c, a)?;
        let y = self.year;
        let cn = self.chars[c].name.clone();
        let on = self.chars[o].name.clone();
        let checks = crate::dialogue::speech_checks_for(&self.chars[c], &self.chars[o], y);
        let check = checks.iter().find(|ch| ch.name == "Intimidation").unwrap();
        let roll = self.rng.normal(check.your_score, 3.0);
        let success = roll >= check.difficulty;

        if success {
            let margin = (roll - check.difficulty).min(10.0);
            self.remember(o, c, "frightened me", -(5.0 + margin), 1.2);
            self.chars[o].stress += margin * 2.0;
            let told = format!("{cn} intimidates {on} about {about}. [Intimidation {:.0} vs {:.0}: success]", check.your_score, check.difficulty);
            self.life(c, "heart", format!("Intimidates {on} about {about}."));
            self.life(o, "heart", format!("Cowed by {cn} about {about}."));
            self.say("lives", told.clone(), true);
            Ok(told)
        } else {
            self.remember(o, c, "tried to threaten me", -6.0, 1.0);
            self.remember(o, c, "is not as frightening as they think", 2.0, 0.5);
            let told = format!("{cn} tries to intimidate {on} about {about} but {on} is unshaken. [Intimidation {:.0} vs {:.0}: failed]", check.your_score, check.difficulty);
            self.life(c, "heart", format!("Fails to cow {on}."));
            self.say("lives", told.clone(), true);
            Ok(told)
        }
    }

    fn act_deceive(&mut self, c: usize, a: &Map<String, Value>) -> Result<String, String> {
        let (o, about) = self.speech_check_preamble(c, a)?;
        let y = self.year;
        let cn = self.chars[c].name.clone();
        let on = self.chars[o].name.clone();
        let checks = crate::dialogue::speech_checks_for(&self.chars[c], &self.chars[o], y);
        let check = checks.iter().find(|ch| ch.name == "Deception").unwrap();
        let roll = self.rng.normal(check.your_score, 3.0);
        let success = roll >= check.difficulty;

        if success {
            let margin = (roll - check.difficulty).min(10.0);
            self.remember(o, c, "shared a valuable secret", 3.0 + margin * 0.5, 0.6);
            let told = format!("{cn} deceives {on} about {about}. {on} believes the lie. [Deception {:.0} vs {:.0}: success]", check.your_score, check.difficulty);
            self.life(c, "heart", format!("Deceives {on} about {about}."));
            self.say("lives", format!("{cn} speaks with {on} about {about}."), true);
            Ok(told)
        } else {
            self.remember(o, c, "lied to my face", -15.0, 1.5);
            if self.chars[c].has_trait("deceitful") {
                self.remember(o, c, "is a known liar", -5.0, 2.0);
            }
            let told = format!("{cn} tries to deceive {on} about {about} but is caught in the lie. [Deception {:.0} vs {:.0}: failed]", check.your_score, check.difficulty);
            self.life(c, "heart", format!("Caught lying to {on}."));
            self.life(o, "heart", format!("Catches {cn} in a lie."));
            self.say("lives", format!("{on} catches {cn} in a lie."), true);
            Ok(told)
        }
    }

    fn act_inspire(&mut self, c: usize, a: &Map<String, Value>) -> Result<String, String> {
        let (o, about) = self.speech_check_preamble(c, a)?;
        let y = self.year;
        let cn = self.chars[c].name.clone();
        let on = self.chars[o].name.clone();
        let checks = crate::dialogue::speech_checks_for(&self.chars[c], &self.chars[o], y);
        let check = checks.iter().find(|ch| ch.name == "Inspiration").unwrap();
        let roll = self.rng.normal(check.your_score, 3.0);
        let success = roll >= check.difficulty;

        if success {
            let margin = (roll - check.difficulty).min(10.0);
            let shift = 8.0 + margin;
            self.remember(o, c, "inspired me deeply", shift, 1.5);
            self.remember(c, o, "was moved by my words", shift * 0.3, 0.8);
            self.chars[o].stress = (self.chars[o].stress - margin * 1.5).max(0.0);
            let xp = margin * 2.0;
            self.chars[o].xp += xp;
            let told = format!("{cn} inspires {on} about {about}. A bond is forged. [Inspiration {:.0} vs {:.0}: success]", check.your_score, check.difficulty);
            self.life(c, "heart", format!("Inspires {on} about {about}."));
            self.life(o, "heart", format!("Inspired by {cn} about {about}."));
            self.say("lives", told.clone(), false);
            Ok(told)
        } else {
            self.remember(o, c, "tried too hard to impress me", -2.0, 0.5);
            let told = format!("{cn} tries to inspire {on} about {about} but {on} is unmoved. [Inspiration {:.0} vs {:.0}: failed]", check.your_score, check.difficulty);
            self.life(c, "heart", format!("Fails to inspire {on}."));
            self.say("lives", told.clone(), true);
            Ok(told)
        }
    }

    // ---------------------------------------------------------------- place and wealth

    fn act_travel(&mut self, c: usize, a: &Map<String, Value>) -> Result<String, String> {
        let t = self.arg_town(c, a, "to")?.ok_or("travel where? name a town")?;
        let ch = &self.chars[c];
        if ch.home == t { return Err(format!("{} lives in {} already", ch.name, self.towns[t].name)); }
        let to = self.towns[t].realm;
        if to != ch.realm && self.realm_ruled_by(c).is_some() { return Err(format!("{} rules a realm and cannot leave it to live in another", ch.name)); }
        let from = if ch.home != NONE && ch.home < self.towns.len() && self.towns[ch.home].alive { Some(ch.home) } else { None };
        let far = from.map(|f| crate::monsters::mdist(self.towns[f].pos, self.towns[t].pos)).unwrap_or(0.0);
        if let Some(f) = from {
            if self.towns[f].landmass != self.towns[t].landmass && !(self.towns[f].port && self.towns[t].port) {
                return Err(format!("{} lies over the sea, and neither town has a harbour to sail between them", self.towns[t].name));
            }
        }
        let cost = (far * 0.3).min(self.chars[c].gold.max(0.0));
        self.chars[c].gold -= cost;
        let cn = self.chars[c].name.clone();
        let (tn, rn) = (self.towns[t].name.clone(), self.realms[to].name.clone());
        let old = self.chars[c].realm;
        if to != old {
            self.leave_court(c, old);
            self.chars[c].realm = to;
            self.life(c, "lives", format!("Leaves {} to live in {tn}, in {rn}.", self.realms[old].name));
        } else {
            self.life(c, "lives", format!("Moves to {tn}."));
        }
        self.chars[c].home = t;
        Ok(if to != old { format!("{cn} goes to live in {tn}, and becomes a subject of {rn}.") } else { format!("{cn} goes to live in {tn}.") })
    }

    fn act_donate(&mut self, c: usize, a: &Map<String, Value>) -> Result<String, String> {
        let g = number(a, "gold")?;
        let t = self.arg_town(c, a, "town")?.or(Some(self.chars[c].home).filter(|&h| h != NONE && h < self.towns.len() && self.towns[h].alive)).ok_or("give to which town?")?;
        if g > self.chars[c].gold { return Err(format!("{} has only {:.0} gold", self.chars[c].name, self.chars[c].gold.max(0.0))); }
        self.chars[c].gold -= g;
        self.towns[t].wealth += g;
        // bread in a hungry year
        if self.towns[t].famine > 0.0 { self.towns[t].food += g * 20.0; }
        self.chars[c].renown += g / 4.0;
        let k = self.towns[t].realm;
        for r in [self.towns[t].lord, if k < self.realms.len() { self.realms[k].ruler } else { NONE }] {
            if r != NONE && r != c && self.chars[r].alive { self.remember(r, c, "gave to my people", (g / 5.0).min(30.0), 1.0); }
        }
        let (cn, tn) = (self.chars[c].name.clone(), self.towns[t].name.clone());
        if g >= 100.0 { let w = self.who(c); self.say("economy", format!("{w} gives {} gold to the people of {tn}.", crate::economy::thousands(g)), true); }
        Ok(format!("{cn} gives {g:.0} gold to the people of {tn}."))
    }

    fn act_build_for(&mut self, c: usize, a: &Map<String, Value>) -> Result<String, String> {
        let name = text(a, "building", 60).ok_or("build what? name a building")?;
        let b = building_named(&name).ok_or_else(|| format!("unknown building {name}; the buildings are {}", BUILDINGS.iter().map(|b| b.0.to_lowercase()).collect::<Vec<_>>().join(", ")))?;
        let t = self.arg_town(c, a, "town")?.or(Some(self.chars[c].home).filter(|&h| h != NONE && h < self.towns.len() && self.towns[h].alive)).ok_or("build in which town?")?;
        let k = self.towns[t].realm;
        let s = &self.towns[t];
        if s.bld[b] >= 5 { return Err(format!("{} has as great {} as a town can hold", s.name, BUILDINGS[b].0.to_lowercase())); }
        if b == crate::stewardship::B_HARBOUR && !s.port { return Err(format!("{} is not on the sea", s.name)); }
        if b == crate::stewardship::B_MINE && s.jobs[1] <= 0.0 { return Err(format!("there is nothing to mine at {}", s.name)); }
        if let Some(need) = BUILDINGS[b].3 { if !self.cultures[self.realms[k].people].innovations.contains(need) { return Err(format!("the people of {} do not yet know how to build it (it needs {need})", s.name)); } }
        let cost = BUILDINGS[b].1 * 2.0;
        if cost > self.chars[c].gold { return Err(format!("it costs {cost:.0} gold, and {} has {:.0}", self.chars[c].name, self.chars[c].gold.max(0.0))); }
        self.chars[c].gold -= cost;
        self.towns[t].bld[b] += 1;
        if b == crate::stewardship::B_HOUSING { let s = &mut self.towns[t]; s.housing = Some(s.housing.unwrap_or(s.pop) + 300.0); }
        self.chars[c].built += 1;
        self.chars[c].renown += cost / 2.0;
        let r = if k < self.realms.len() { self.realms[k].ruler } else { NONE };
        if r != NONE && r != c && self.chars[r].alive { self.remember(r, c, "built for my people", 15.0, 0.5); }
        let (cn, tn, bn) = (self.chars[c].name.clone(), self.towns[t].name.clone(), BUILDINGS[b].0.to_lowercase());
        let lv = self.towns[t].bld[b];
        self.life(c, "lives", format!("Pays for the building of {bn} at {tn}."));
        if lv >= 3 { let w = self.who(c); self.say("economy", format!("{w} pays for {bn} at {tn} (level {lv})."), true); }
        Ok(format!("{cn} pays {cost:.0} gold for {bn} at {tn}; it stands at level {lv}."))
    }

    fn act_fund(&mut self, c: usize, a: &Map<String, Value>) -> Result<String, String> {
        let g = number(a, "gold")?;
        if g > self.chars[c].gold { return Err(format!("{} has only {:.0} gold", self.chars[c].name, self.chars[c].gold.max(0.0))); }
        let k = self.chars[c].realm;
        if k >= self.realms.len() || self.realms[k].extinct { return Err("they belong to no realm".into()); }
        self.chars[c].gold -= g;
        self.realms[k].gold += g;
        let r = self.realms[k].ruler;
        if r != NONE && r != c && self.chars[r].alive { self.remember(r, c, "filled my coffers", (g / 3.0).min(40.0), 0.5); }
        let cn = self.chars[c].name.clone();
        Ok(format!("{cn} gives {g:.0} gold to the treasury of {}.", self.realms[k].name))
    }

    // ---------------------------------------------------------------- power

    fn seat_arg(a: &Map<String, Value>) -> Result<usize, String> {
        let s = text(a, "seat", 40).ok_or("which seat? marshal, steward, spymaster, court mage, loremaster or admiral")?;
        seat_named(&s).ok_or_else(|| format!("there is no seat {s}; the seats are {}", crate::agency::COUNCIL_SEATS.join(", ")))
    }

    fn act_petition(&mut self, c: usize, a: &Map<String, Value>) -> Result<String, String> {
        let i = Self::seat_arg(a)?;
        let y = self.year;
        let k = self.chars[c].realm;
        if k >= self.realms.len() || !self.active(k) { return Err("they belong to no realm".into()); }
        let r = self.realms[k].ruler;
        if r == NONE || !self.chars[r].alive { return Err(format!("{} has no ruler to ask", self.realms[k].name)); }
        if r == c { return Err("a ruler seats whom they will; the council is chosen each year".into()); }
        if !self.chars[c].adult(y) { return Err("a child sits on no council".into()); }
        if self.realms[k].council[i] == c { return Err(format!("{} is {} already", self.chars[c].name, crate::agency::COUNCIL_SEATS[i])); }
        let skill = |st: &State, x: usize| -> f64 {
            let ch = &st.chars[x];
            match i { 0 | 5 => ch.attr(1, y), 1 => ch.attr(2, y), 2 => ch.attr(3, y), 3 => 2.0 * st.tier(ch).max(0) as f64 + ch.attr(4, y) / 2.0, _ => ch.attr(5, y) }
        };
        let holder = self.realms[k].council[i];
        let held = holder != NONE && self.chars.has(holder) && self.chars[holder].alive;
        let theirs = if held { skill(self, holder) } else { 0.0 };
        let p = (0.2 + self.opinion(r, c) / 100.0 + (skill(self, c) - theirs) / 20.0 + if held { 0.0 } else { 0.2 }).clamp(0.02, 0.9);
        let (cn, rn) = (self.chars[c].name.clone(), self.who(r));
        let seat = crate::agency::COUNCIL_SEATS[i];
        if self.rng.random() < p {
            for s in self.realms[k].council.iter_mut() { if *s == c { *s = NONE; } }
            self.realms[k].council[i] = c;
            let t = format!("{} of {} from year {}", SEAT_TITLES[i], self.realms[k].name, y);
            self.chars[c].titles.push(t);
            self.remember(c, r, "appointed me to the council", 15.0, 0.5);
            if held {
                self.remember(holder, r, "removed me from the council", -20.0, 1.0);
                self.remember(holder, c, "took my seat on the council", -30.0, 0.5);
                let hn = self.chars[holder].name.clone();
                self.life(holder, "politics", format!("Loses the seat of {seat} to {cn}."));
                Ok(format!("{cn} asks {rn} for the seat of {seat}, and is given it in place of {hn}."))
            } else {
                Ok(format!("{cn} asks {rn} for the seat of {seat}, and is given it."))
            }
        } else {
            Ok(format!("{cn} asks {rn} for the seat of {seat}, and is refused."))
        }
    }

    fn act_resign(&mut self, c: usize, a: &Map<String, Value>) -> Result<String, String> {
        let i = Self::seat_arg(a)?;
        let k = (0..self.realms.len()).find(|&k| self.active(k) && self.realms[k].council[i] == c)
            .ok_or_else(|| format!("{} holds no seat of {}", self.chars[c].name, crate::agency::COUNCIL_SEATS[i]))?;
        self.realms[k].council[i] = NONE;
        let r = self.realms[k].ruler;
        if r != NONE && self.chars[r].alive { self.remember(r, c, "left my council", -10.0, 1.0); }
        let cn = self.chars[c].name.clone();
        Ok(format!("{cn} gives up the seat of {} of {}.", crate::agency::COUNCIL_SEATS[i], self.realms[k].name))
    }

    /// The strength a person can bring to a fight for a town or a throne: their own, and half of each friend's who
    /// lives where they do.
    fn following(&self, c: usize) -> f64 {
        let home = self.chars[c].home;
        let friends: f64 = self.chars[c].relations.iter().filter(|r| r.1 && self.chars.has(r.0) && self.chars[r.0].alive && self.chars[r.0].home == home)
            .map(|r| self.cr(&self.chars[r.0], true) * 0.5).sum();
        self.cr(&self.chars[c], true) + friends
    }

    fn act_seize(&mut self, c: usize, a: &Map<String, Value>) -> Result<String, String> {
        let y = self.year;
        let t = self.arg_town(c, a, "town")?.or(Some(self.chars[c].home).filter(|&h| h != NONE && h < self.towns.len() && self.towns[h].alive)).ok_or("seize which town?")?;
        if self.chars[c].home != t { return Err(format!("{} does not live in {}: go there first", self.chars[c].name, self.towns[t].name)); }
        if !self.chars[c].adult(y) { return Err("a child takes no town".into()); }
        if self.realm_ruled_by(c).is_some() { return Err("a ruler takes towns by war".into()); }
        let k = self.towns[t].realm;
        if k >= self.realms.len() || self.realms[k].extinct { return Err("the town belongs to no realm".into()); }
        if self.capital_of(k) == t || self.towns[t].capital { return Err(format!("{} is the seat of {}: to take it is to take the throne (usurp)", self.towns[t].name, self.realms[k].name)); }
        // a town taken is a realm made: refused before anything is drawn in a world that holds as many as it may. Both
        // numbers are told, because a world founded with more realms than its cap keeps them
        if !self.realm_room() {
            return Err(format!("the world already holds as many realms as it may at once: {} stand, and the most it may hold is {}: {} cannot be made a realm of its own, and nothing was done",
                               self.realms_standing(), self.limits.max_realms, self.towns[t].name));
        }
        let lord = self.towns[t].lord;
        let lord_cr = if lord != NONE && lord != c && self.chars[lord].alive { self.cr(&self.chars[lord], true) } else { 0.0 };
        let defence = 100.0 * self.towns[t].walls as f64 + 0.3 * self.crown_force(k) + lord_cr + self.towns[t].pop / 20.0;
        let force = self.following(c);
        let (cn, tn, kn) = (self.chars[c].name.clone(), self.towns[t].name.clone(), self.realms[k].name.clone());
        if self.rng.random() < odds(force, defence) {
            let name = text(a, "as", 60).map(|s| if s.to_lowercase().starts_with("the ") { s } else { format!("the {s}") })
                .unwrap_or_else(|| format!("the Free Lordship of {tn}"));
            let rank = if matches!(self.realms[k].rank, "kingdom" | "empire") { "duchy" } else { "chiefdom" };
            let gov = self.realms[k].gov;
            let nid = self.new_realm(self.towns[t].culture, name.clone(), format!("the folk of {tn}"), rank, gov, [200, 170, 90], tn.clone());
            self.realms[nid].law = self.realms[k].law;
            self.realms[nid].faith = self.chars[c].religion;
            self.realms[nid].parent = k;
            self.realms[nid].home_land = self.towns[t].landmass;
            self.realms[nid].known = self.realms[k].known.clone();
            self.lose_lordship(t);
            self.set_town_realm(t, nid);
            self.towns[t].capital = true;
            self.leave_court(c, k);
            self.chars[c].realm = nid;
            self.crown(nid, c, "seizing the town by force");
            // the crown that lost it will want it back
            self.relation[k][nid] = -80.0; self.relation[nid][k] = -80.0;
            self.breakaways.push((y, nid, k, c));
            let r = self.realms[k].ruler;
            if r != NONE && self.chars[r].alive { self.remember(r, c, "stole my town", -80.0, 0.2); }
            self.say("politics", format!("**A town is seized.** {} takes {tn} from {kn} by force, and rules it as {name}.", self.who(c)), false);
            Ok(format!("{cn} takes {tn} from {kn} by force, and rules it as {name}."))
        } else {
            self.say("politics", format!("{} tries to take {tn} from {kn} by force, and fails.", self.who(c)), false);
            let mut told = format!("{cn} tries to take {tn} by force, and fails.");
            match self.come_for(c, k, false) {
                crate::fates::Fate::Dies => {
                    told += &format!(" The men of {kn} take {cn}, and they are put to death.");
                    self.kill(c, format!("was put to death for rising against {kn}"));
                }
                crate::fates::Fate::Fled(_) => told += " They flee into exile.",
                crate::fates::Fate::FoughtFree => told += &format!(" The men of {kn} who come for them are broken."),
            }
            Ok(told)
        }
    }

    fn act_usurp(&mut self, c: usize) -> Result<String, String> {
        let y = self.year;
        let k = self.chars[c].realm;
        if k >= self.realms.len() || !self.active(k) { return Err("they belong to no realm".into()); }
        let r = self.realms[k].ruler;
        if r == NONE || !self.chars[r].alive { return Err(format!("{} has no ruler to overthrow", self.realms[k].name)); }
        if r == c { return Err("they rule it already".into()); }
        if !self.chars[c].adult(y) { return Err("a child raises no banner".into()); }
        let (cn, kn, rn) = (self.chars[c].name.clone(), self.realms[k].name.clone(), self.who(r));
        self.say("politics", format!("**A banner is raised.** {} rises against {rn} for the throne of {kn}.", self.who(c)), false);
        let win = self.civil_war_of(k, r, c);
        if win == c {
            if self.chars[r].alive && self.come_for(r, k, true) == crate::fates::Fate::Dies { self.kill_by(r, format!("was overthrown by {cn}"), true, c); }
            self.end_reign(k, "overthrown");
            self.leave_court(c, k);
            self.crown(k, c, "seizing the throne by force");
            let l = self.chars[c].legitimacy.unwrap_or(50.0);
            self.chars[c].legitimacy = Some((l - 25.0).max(5.0));
            Ok(format!("{cn} rises against {rn}, wins the war for the throne, and is crowned in {kn}."))
        } else if self.chars[c].alive {
            Ok(format!("{cn} rises against {rn}, loses the war for the throne, and flees into exile."))
        } else {
            Ok(format!("{cn} rises against {rn}, and is slain in the war for the throne."))
        }
    }

    // ---------------------------------------------------------------- works and study

    fn act_begin_writing(&mut self, c: usize, a: &Map<String, Value>) -> Result<String, String> {
        let form = text(a, "form", 20).map(|s| s.to_lowercase()).ok_or_else(|| format!("write what? the forms are {}", FORMS.iter().map(|f| f.0).collect::<Vec<_>>().join(", ")))?;
        let (form, years) = *FORMS.iter().find(|f| f.0 == form).ok_or_else(|| format!("unknown form {form}; the forms are {}", FORMS.iter().map(|f| f.0).collect::<Vec<_>>().join(", ")))?;
        if BOOKS.contains(&form) && self.cultures[self.chars[c].people].era < 1 { return Err("their people have no writing yet".into()); }
        let field = if form == "philosophy" {
            match text(a, "field", 20).map(|s| s.to_lowercase()) {
                Some(f) => FIELDS.iter().find(|x| **x == f).ok_or_else(|| format!("unknown field {f}; the fields are {}", FIELDS.join(", ")))?.to_string(),
                None => String::new(),
            }
        } else { String::new() };
        let title = text(a, "title", TITLE_CHARS).unwrap_or_default();
        let about = text(a, "about", ABOUT_CHARS).unwrap_or_default();
        let ch = &self.chars[c];
        let pace = if ch.has(gene("genius")) { 0.75 } else { 1.0 };
        let p = Pursuit { kind: "write".into(), form: form.into(), title: title.clone(), about, field, started: self.year, progress: 0.0, need: years * pace };
        let was = self.hands.get_mut(&c).unwrap().pursuit.replace(p);
        let cn = self.chars[c].name.clone();
        let named = if title.is_empty() { String::new() } else { format!(", {title}") };
        let set = match was { Some(w) => format!(" (setting aside {})", if w.title.is_empty() { format!("the {}", w.form) } else { w.title }), None => String::new() };
        Ok(format!("{cn} begins {}{named}{set}.", crate::prose::a(form)))
    }

    fn act_begin_research(&mut self, c: usize, a: &Map<String, Value>) -> Result<String, String> {
        if self.school(&self.chars[c]).is_none() { return Err(format!("{} works no magic", self.chars[c].name)); }
        let aim = text(a, "aim", TITLE_CHARS).unwrap_or_else(|| "the deeper workings of the art".into());
        let tier = self.tier(&self.chars[c]).max(0) as f64;
        let p = Pursuit { kind: "research".into(), form: String::new(), title: aim.clone(), about: String::new(), field: String::new(), started: self.year, progress: 0.0, need: 2.0 + 0.5 * tier };
        self.hands.get_mut(&c).unwrap().pursuit = Some(p);
        let cn = self.chars[c].name.clone();
        Ok(format!("{cn} begins a course of study: {aim}."))
    }

    fn act_abandon(&mut self, c: usize) -> Result<String, String> {
        let p = self.hands.get_mut(&c).unwrap().pursuit.take().ok_or("they are engaged in no work")?;
        let cn = self.chars[c].name.clone();
        Ok(format!("{cn} sets aside {}.", if p.kind == "research" { format!("their study of {}", p.title) } else if p.title.is_empty() { format!("the {} they were making", p.form) } else { p.title }))
    }

    /// The year's work on every played person's undertaking (after the world's own works are made). Draws nothing for a
    /// world with no undertakings.
    pub fn hands_year(&mut self) {
        let y = self.year;
        let working: Vec<usize> = self.hands.iter().filter(|(_, h)| h.pursuit.is_some()).map(|(&c, _)| c).collect();
        for c in working {
            if !self.chars.has(c) || !self.chars[c].alive { continue; }
            if self.chars[c].jailed_until > y { self.hand_note(c, "Could do no work in irons.".into()); continue; }
            let ch = &self.chars[c];
            let pace = if ch.has_trait("diligent") { 1.25 } else if ch.has_trait("lazy") { 0.7 } else { 1.0 } * if ch.stress > 60.0 { 0.7 } else { 1.0 };
            let p = self.hands[&c].pursuit.clone().unwrap();
            let step = if p.kind == "research" {
                let home = ch.home;
                let college = if home != NONE && home < self.towns.len() { self.towns[home].bld[7] as f64 } else { 0.0 };
                ((ch.attr(4, y) + ch.attr(5, y)) / 30.0).clamp(0.3, 2.0) * (1.0 + 0.1 * college)
            } else { 1.0 };
            let done = p.progress + step * pace;
            if done < p.need {
                self.hands.get_mut(&c).unwrap().pursuit.as_mut().unwrap().progress = done;
                continue;
            }
            self.hands.get_mut(&c).unwrap().pursuit = None;
            if p.kind == "research" { self.finish_research(c, &p); } else { self.finish_work(c, &p); }
        }
    }

    fn finish_work(&mut self, c: usize, p: &Pursuit) {
        let y = self.year;
        let form: &'static str = FORMS.iter().find(|f| f.0 == p.form).map(|f| f.0).unwrap_or("song");
        let mut q = self.quality_of(c);
        let ch = &self.chars[c];
        if !BOOKS.contains(&form) && !ch.has(gene("artistic")) { q -= 25.0; }
        if BOOKS.contains(&form) && ch.attr(4, y) < 10.0 { q -= 15.0; }
        let q = q.clamp(1.0, 100.0);
        let cn = ch.name.clone();
        if q < 30.0 {
            let what = if p.title.is_empty() { format!("the {form}") } else { p.title.clone() };
            self.life(c, "culture", format!("Finishes {what}, and burns it: it is not good enough to keep."));
            self.hand_note(c, format!("{cn} finishes {what}, but it is poor work, and they burn it."));
            return;
        }
        let k = self.chars[c].realm;
        let field: &'static str = if form == "philosophy" {
            FIELDS.iter().copied().find(|f| *f == p.field).unwrap_or_else(|| {
                let sk = &self.chars[c].skills;
                let top = (0..sk.len()).max_by(|&a, &b| sk[a].total_cmp(&sk[b])).unwrap_or(0);
                match SKILLS[top] { "Restoration" => "medicine", "Alchemy" | "Enchanting" => "alchemy", "Navigation" | "Seamanship" => "astronomy", "Smithing" => "engineering", "Mercantile" => "mathematics", "Beast Taming" => "agronomy", _ => "alchemy" }
            })
        } else { "" };
        let rn = if k < self.realms.len() { self.realms[k].name.clone() } else { "the world".into() };
        let about = if !p.about.is_empty() { p.about.clone() } else {
            match form { "philosophy" => format!("{field}, as its author reasoned it out"), "treatise" => "the craft its author mastered".into(),
                         "chronicle" => format!("the history of {rn} up to year {y}"), "theology" => format!("the teachings of {}", self.religions[self.chars[c].religion.min(self.religions.len() - 1)].name),
                         _ => format!("what {cn} saw of the world") }
        };
        let title = if !p.title.is_empty() { p.title.clone() } else {
            match form { "philosophy" => format!("On {}", crate::prose::title_case(field)), "treatise" => "On the Craft".into(), "chronicle" => format!("The Chronicle of {}", crate::prose::title_case(&rn)),
                         "epic" => format!("The Lay of {cn}"), "theology" => "Sermons".into(), _ => format!("A {} by {cn}", crate::prose::title_case(form)) }
        };
        let title = if self.works.iter().any(|w| w.title == title) { format!("{title} of {cn}") } else { title };
        let home = self.chars[c].home;
        let town = if home != NONE && home < self.towns.len() && self.towns[home].alive { home } else if k < self.realms.len() { self.capital_of(k) } else { NONE };
        let w = self.add_work(form, title.clone(), c, about, q, k, town);
        self.works[w].field = field;
        if form == "philosophy" { self.works[w].sector = match field { "alchemy" => 6, "engineering" => 2, "mathematics" => 3, "medicine" => 4, _ => usize::MAX }; }
        if form == "theology" { self.works[w].faith = self.chars[c].religion; }
        if form == "treatise" {
            let sk = &self.chars[c].skills;
            let best = (0..sk.len()).max_by(|&a, &b| sk[a].total_cmp(&sk[b])).unwrap_or(14);
            self.works[w].sector = match SKILLS[best] { "Smithing" | "Enchanting" | "Alchemy" => 2, "Mercantile" | "Speech" => 3, "Restoration" => 4,
                "Destruction" | "Conjuration" | "Illusion" | "Alteration" => 6, "Seamanship" | "Navigation" => 3, "Beast Taming" => 0, _ => 5 };
        }
        if BOOKS.contains(&form) && town != NONE { self.works[w].copies.push(town); }
        self.note(w, format!("made by {cn} of their own will, after {} of work", crate::prose::count((y - p.started).max(1), "year")));
        self.gain_fame(c, if form == "philosophy" { "scholar" } else if form == "theology" { "prophet" } else { "artist" }, q);
        self.life(c, "culture", format!("Finishes {title}, {}.", crate::prose::a(form)));
        if q >= 85.0 {
            let t = format!("**A masterwork.** {} finishes {title}, {} of {}.", self.who(c), crate::prose::a(form), self.works[w].subject);
            self.say("culture", t, false);
        } else if q >= 60.0 {
            let t = format!("{} finishes {title} ({form}).", self.who(c));
            self.say("culture", t, true);
        }
        let grade = if q >= 85.0 { "a masterwork" } else if q >= 60.0 { "a fine work" } else { "a modest work" };
        self.hand_note(c, format!("{cn} finishes {title}, {}: {grade}.", crate::prose::a(form)));
    }

    fn finish_research(&mut self, c: usize, p: &Pursuit) {
        let y = self.year;
        let cn = self.chars[c].name.clone();
        let ch = &self.chars[c];
        let years = crate::prose::count((y - p.started).max(1), "year");
        let p_break = (0.35 + ch.talent / 40.0 + ch.attr(4, y) / 100.0).min(0.85);
        let eff: f64 = ch.classes.iter().map(|&(k, lv)| lv as f64 * CLASSES[k].magic.min(1.0)).sum();
        let can_rise = eff / 9.0 > ch.talent.floor() && ch.talent < 10.0;
        if self.rng.random() >= p_break {
            self.life(c, "culture", format!("After {years} of study into {}, finds nothing they can use.", p.title));
            self.hand_note(c, format!("{cn}'s study of {} comes to nothing this time.", p.title));
            return;
        }
        let before = self.tier(&self.chars[c]);
        if can_rise {
            self.chars[c].talent = (self.chars[c].talent.floor() + 1.0).min(10.0);
        } else {
            let l = self.chars[c].level as f64;
            self.gain_xp(c, 200.0 + 20.0 * l);
        }
        self.deed(c, "study");
        self.gain_fame(c, "scholar", 30.0 + 10.0 * before.max(0) as f64);
        let after = self.tier(&self.chars[c]);
        self.life(c, "culture", format!("After {years} of study, masters {}.", p.title));
        if after > before {
            self.on_new_tier(c, after);
            self.renown(c, 10.0 * after as f64);
            let t = format!("{} masters {} after long study, and their sorcery reaches the {} circle.", self.who(c), p.title, TIER_WORDS[after as usize]);
            self.say("magic", t, after < 5);
            self.hand_note(c, format!("{cn} masters {}, and their sorcery reaches the {} circle.", p.title, TIER_WORDS[after as usize]));
        } else if can_rise {
            self.hand_note(c, format!("{cn} masters {}: their gift deepens, though their workings have yet to catch up with it.", p.title));
        } else {
            self.hand_note(c, format!("{cn} masters {}, and grows in their art.", p.title));
        }
    }

    fn act_read_work(&mut self, c: usize, a: &Map<String, Value>) -> Result<String, String> {
        let name = text(a, "thing", TITLE_CHARS).ok_or("read what? name a book or treatise")?;
        let want = name.to_lowercase();
        let home = self.chars[c].home;
        let found = self.works.ids().find(|&w| {
            let work = &self.works[w];
            if work.lost.is_some() { return false; }
            let title_match = work.title.to_lowercase().contains(&want) || want.contains(&work.title.to_lowercase());
            if !title_match { return false; }
            if work.copies.contains(&home) { return true; }
            if self.chars[c].items.iter().any(|&i| self.items[i].name.to_lowercase().contains(&work.title.to_lowercase())) { return true; }
            work.town == home || (work.realm == self.chars[c].realm && work.town == NONE)
            });
        let w = found.ok_or_else(|| format!("there is no book called {name} here"))?;
        let work = &self.works[w];
        if !matches!(work.kind, "epic" | "chronicle" | "treatise" | "theology" | "philosophy" | "scripture") {
            return Err(format!("{} is {}, not a book to be read", work.title, crate::prose::a(work.kind)));
        }
        let cn = self.chars[c].name.clone();
        let title = work.title.clone();
        let quality = work.quality;
        let field = work.field;
        let y = self.year;
        let learn = self.chars[c].attr(4, y);
        let gain = (quality / 100.0) * (1.0 + learn / 40.0);
        if !field.is_empty() {
            let idx = match field { "medicine" => 16, "agronomy" => 24, "astronomy" => 15, "engineering" => 18, "mathematics" => 14, "alchemy" => 17, _ => 14 };
            if idx < self.chars[c].skills.len() {
                self.chars[c].skills[idx] += gain * 0.5;
            }
        }
        self.gain_xp(c, gain * 50.0);
        let has_content = !self.works[w].content.is_empty();
        let told = if has_content {
            format!("{cn} reads {title} and takes its learning to heart. The book reads: {}", &self.works[w].content[..self.works[w].content.len().min(300)])
        } else {
            format!("{cn} reads {title} and takes its learning to heart.")
        };
        self.life(c, "culture", format!("Reads {title}."));
        Ok(told)
    }

    // ---------------------------------------------------------------- things

    fn arg_carried(&self, c: usize, a: &Map<String, Value>) -> Result<usize, String> {
        let v = a.get("thing").ok_or("missing argument thing")?;
        let it = match v {
            Value::Number(n) => n.as_u64().map(|x| x as usize).ok_or("no such thing")?,
            Value::String(s) => self.thing_named(c, s).ok_or_else(|| format!("there is no thing called {s}"))?,
            _ => return Err("thing: a thing, by name".into()),
        };
        if !self.chars[c].items.contains(&it) { return Err(format!("{} does not carry {}", self.chars[c].name, self.items.get(it).map(|i| i.name.clone()).unwrap_or_default())); }
        Ok(it)
    }

    fn act_forge_thing(&mut self, c: usize) -> Result<String, String> {
        let sk = self.skill_val(&self.chars[c], skill_ix("Smithing"));
        if sk < 15.0 { return Err(format!("{} has not the skill to forge anything worth keeping", self.chars[c].name)); }
        let k = self.chars[c].realm;
        if k >= self.realms.len() || self.realms[k].extinct { return Err("they have no realm's smithies to work in".into()); }
        let it = self.craft(c);
        let lb = self.items[it].label();
        self.give_item(c, it, false);
        let cn = self.chars[c].name.clone();
        Ok(format!("{cn} forges {lb}."))
    }

    fn act_enchant_thing(&mut self, c: usize, a: &Map<String, Value>) -> Result<String, String> {
        let it = self.arg_carried(c, a)?;
        if !matches!(self.items[it].kind, "weapon" | "armor") { return Err(format!("{} is no weapon or armour", self.items[it].name)); }
        let sk = self.skill_val(&self.chars[c], skill_ix("Enchanting"));
        if sk < 15.0 { return Err(format!("{} has not the skill to enchant", self.chars[c].name)); }
        if self.chars[c].realm >= self.realms.len() { return Err("they have no realm".into()); }
        self.enchant(c, it);
        let lb = self.items[it].label();
        let cn = self.chars[c].name.clone();
        Ok(format!("{cn} enchants it: {lb}."))
    }

    fn act_seek(&mut self, c: usize, a: &Map<String, Value>) -> Result<String, String> {
        let y = self.year;
        let v = a.get("thing").ok_or("missing argument thing")?;
        let it = match v {
            Value::Number(n) => n.as_u64().map(|x| x as usize).filter(|&i| self.items.has(i)).ok_or("no such thing")?,
            Value::String(s) => self.thing_named(c, s).ok_or_else(|| format!("no thing called {s} is known"))?,
            _ => return Err("thing: a thing, by name".into()),
        };
        if self.chars[c].items.contains(&it) { return Err("they carry it already".into()); }
        let how = text(a, "how", 20).map(|s| s.to_lowercase()).unwrap_or_else(|| "buy".into());
        let place = self.where_is(it);
        let lb = self.items[it].label();
        let cn = self.chars[c].name.clone();
        let value = self.items[it].value.max(20.0 * (self.items[it].rarity as f64).powi(2)).max(10.0);
        match (place, how.as_str()) {
            (Place::Beast(m), _) => Err(format!("{lb} lies in the hoard of {}: slay it to have it", self.monsters[m].name)),
            (Place::Ruin(r), _) => Err(format!("{lb} lies somewhere in {}: delve it to find it", self.ruins[r].name)),
            (Place::Lost, _) => Err(format!("{lb} is lost; no one knows where it lies")),
            (Place::Person(b), "buy") => {
                let op = self.opinion(b, c);
                let price = (value * (1.5 - op / 200.0).max(0.8)).round();
                if price > self.chars[c].gold { return Err(format!("{} would want some {price:.0} gold for it, and {cn} has {:.0}", self.chars[b].name, self.chars[c].gold.max(0.0))); }
                let greedy = if self.chars[b].has_trait("greedy") { 0.2 } else { 0.0 };
                let p = (0.5 + op / 150.0 - 0.1 * self.items[it].rarity as f64 + greedy).clamp(0.02, 0.95);
                if self.rng.random() < p {
                    self.chars[c].gold -= price;
                    self.chars[b].gold += price;
                    self.chars[b].items.retain(|&i| i != it);
                    self.give_item(c, it, false);
                    Ok(format!("{cn} buys {lb} from {} for {price:.0} gold.", self.who(b)))
                } else {
                    Ok(format!("{cn} offers {} {price:.0} gold for {lb}, and is refused.", self.who(b)))
                }
            }
            (Place::Market(k), "buy") => {
                if k != self.chars[c].realm { return Err(format!("{lb} is for sale in {}, not where {cn} lives", self.realms[k].name)); }
                let price = value.round();
                if price > self.chars[c].gold { return Err(format!("it costs {price:.0} gold, and {cn} has {:.0}", self.chars[c].gold.max(0.0))); }
                self.chars[c].gold -= price;
                self.realms[k].market.retain(|&i| i != it);
                self.realms[k].gold += price * 0.1;
                self.give_item(c, it, false);
                Ok(format!("{cn} buys {lb} in the market for {price:.0} gold."))
            }
            (Place::Treasury(k), "buy") => {
                let r = self.realms[k].ruler;
                if r == NONE || !self.chars[r].alive { return Err(format!("there is no one to sell from the treasury of {}", self.realms[k].name)); }
                let price = (2.0 * value).round();
                if price > self.chars[c].gold { return Err(format!("{} would want some {price:.0} gold for it, and {cn} has {:.0}", self.chars[r].name, self.chars[c].gold.max(0.0))); }
                let p = (0.3 + self.opinion(r, c) / 150.0).clamp(0.02, 0.9);
                if self.rng.random() < p {
                    self.chars[c].gold -= price;
                    self.realms[k].gold += price;
                    self.realms[k].treasury.retain(|&i| i != it);
                    self.give_item(c, it, false);
                    Ok(format!("{cn} buys {lb} from the treasury of {} for {price:.0} gold.", self.realms[k].name))
                } else {
                    Ok(format!("{cn} offers {} {price:.0} gold for {lb}, and is refused.", self.who(r)))
                }
            }
            (_, "steal") => {
                let cc = &self.chars[c];
                let sec = self.skill_val(cc, skill_ix("Security")) + self.skill_val(cc, skill_ix("Sneak")) / 2.0 + 2.0 * cc.attr(3, y);
                let (guard, k_of) = match place {
                    Place::Person(b) => (2.0 * self.chars[b].attr(3, y) + 20.0 + if self.realm_ruled_by(b).is_some() { self.court_guard(self.chars[b].realm, b) } else { 0.0 }, self.chars[b].realm),
                    Place::Treasury(k) | Place::Market(k) => (self.court_guard(k, NONE) + if matches!(place, Place::Market(_)) { 0.0 } else { 20.0 }, k),
                    _ => (50.0, NONE),
                };
                self.use_skill(c, skill_ix("Sneak"), 1.0);
                if self.rng.random() < sec / (sec + guard + 1.0) {
                    match place {
                        Place::Person(b) => { self.chars[b].items.retain(|&i| i != it); }
                        Place::Treasury(k) => self.realms[k].treasury.retain(|&i| i != it),
                        Place::Market(k) => self.realms[k].market.retain(|&i| i != it),
                        _ => {}
                    }
                    self.give_item(c, it, true);
                    let b = self.items[it].bonus;
                    self.chars[c].bounty += 10.0 + b * 40.0;
                    self.gain_fame(c, "Security", 40.0 + 100.0 * b);
                    if self.items[it].rarity >= 4 { self.say("crime", format!("**A theft.** {lb} is stolen, and no one knows by whom."), false); }
                    Ok(format!("{cn} steals {lb}."))
                } else if self.rng.random() < 0.6 {
                    if let Place::Person(b) = place { self.remember(b, c, "tried to rob me", -60.0, 0.5); }
                    self.chars[c].jailed_until = y + self.rng.integers(3, 10);
                    let kn = if k_of < self.realms.len() { self.realms[k_of].name.clone() } else { "the realm".into() };
                    self.say("crime", format!("{} is taken trying to steal {lb}, and thrown in irons by {kn}.", self.who(c)), true);
                    Ok(format!("{cn} tries to steal {lb}, and is taken and thrown in irons until year {}.", self.chars[c].jailed_until))
                } else {
                    Ok(format!("{cn} tries to steal {lb}, but cannot get at it."))
                }
            }
            (Place::Person(b), "challenge") => {
                let (mc, mb) = (self.cr(&self.chars[c], true), self.cr(&self.chars[b], true));
                let bc = &self.chars[b];
                if bc.has_trait("craven") && odds(mb, mc) < 0.5 {
                    return Ok(format!("{cn} challenges {} for {lb}; they will not fight for it.", self.who(b)));
                }
                let bn = self.who(b);
                if self.rng.random() < odds(mc, mb) {
                    self.chars[b].items.retain(|&i| i != it);
                    self.give_item(c, it, false);
                    self.chars[c].renown += 10.0;
                    self.remember(b, c, "took my treasure in combat", -50.0, 0.3);
                    let d = self.rng.uniform(10.0, 40.0);
                    self.hurt(b, d, format!("died of a wound taken fighting {cn}"), NONE, c);
                    Ok(format!("{cn} challenges {bn} for {lb}, wins, and takes it."))
                } else {
                    let d = self.rng.uniform(15.0, 50.0);
                    self.hurt(c, d, format!("died of a wound taken fighting {}", self.chars[b].name), NONE, b);
                    Ok(format!("{cn} challenges {bn} for {lb}, and is beaten."))
                }
            }
            (_, "challenge") => Err(format!("{lb} is {}: there is no one to challenge for it", self.place_words(place))),
            (_, h) => Err(format!("seek it how? buy, steal or challenge (not {h})")),
        }
    }

    fn act_learn(&mut self, c: usize, a: &Map<String, Value>) -> Result<String, String> {
        let name = text(a, "spell", 80).ok_or("learn which spell?")?;
        let sp = crate::spells::spell_named(&name).ok_or_else(|| format!("there is no spell called {name}"))?;
        if self.knows(c, sp.id) { return Err(format!("{} knows {} already", self.chars[c].name, sp.name)); }
        let tier = self.tier(&self.chars[c]);
        if tier < 0 { return Err(format!("{} works no magic", self.chars[c].name)); }
        if sp.tier as i64 > tier { return Err(format!("{} is of the {} circle, beyond their own", sp.name, crate::spells::tier_words(sp.tier))); }
        if !self.schools_of(c).contains(&(sp.school as usize)) && tier < 6 { return Err(format!("{} is of {}, a school they do not work in", sp.name, SCHOOLS[sp.school as usize])); }
        let y = self.year;
        let p = (0.4 + self.chars[c].attr(4, y) / 40.0 + self.chars[c].talent / 40.0 - sp.tier as f64 / 25.0).clamp(0.1, 0.95);
        let cn = self.chars[c].name.clone();
        if self.rng.random() < p {
            self.hands.get_mut(&c).unwrap().learned.push(sp.id as u32);
            self.life(c, "culture", format!("Learns {}.", sp.name));
            Ok(format!("{cn} studies {} and masters it.", sp.name))
        } else {
            Ok(format!("{cn} studies {}, but it will not come this year.", sp.name))
        }
    }

    // ---------------------------------------------------------------- the hero's quarry, and faith

    fn act_target(&mut self, c: usize, a: &Map<String, Value>, kind: u8) -> Result<String, String> {
        if !self.chars[c].hero { return Err(format!("{} is not a hero: take up the road first", self.chars[c].name)); }
        let cn = self.chars[c].name.clone();
        let key = if kind == 0 { "beast" } else { "ruin" };
        let v = a.get(key).ok_or_else(|| format!("missing argument {key}"))?;
        let here = self.place_of(c).ok_or("they have no home to set out from")?;
        let lid = self.map.landmass.at(here.0, here.1);
        let (id, name) = if kind == 0 {
            let m = match v { Value::Number(n) => n.as_u64().map(|x| x as usize).filter(|&m| m < self.monsters.len()).ok_or("no such beast")?,
                              Value::String(s) => self.beast_named(c, s).ok_or_else(|| format!("no beast called {s} is abroad"))?, _ => return Err("beast: a beast, by name".into()) };
            let mo = &self.monsters[m];
            if !mo.alive { return Err(format!("{} is dead", mo.name)); }
            if mo.landmass != lid && !mo.world { return Err(format!("{} is not on their land", mo.name)); }
            (m, mo.name.clone())
        } else {
            let r = match v { Value::Number(n) => n.as_u64().map(|x| x as usize).filter(|&r| self.ruins.has(r)).ok_or("no such ruin")?,
                              Value::String(s) => self.ruin_named(c, s).ok_or_else(|| format!("no ruin called {s} is known"))?, _ => return Err("ruin: a ruin, by name".into()) };
            let ru = &self.ruins[r];
            if self.map.landmass.at(ru.pos.0, ru.pos.1) != lid { return Err(format!("{} is not on their land", ru.name)); }
            if ru.loot.is_empty() && ru.conquered.is_some() { return Err(format!("{} is cleared and empty", ru.name)); }
            (r, ru.name.clone())
        };
        let h = self.hands.get_mut(&c).unwrap();
        h.target = Some((kind, id));
        h.deed = Some(DEEDS.iter().position(|d| *d == if kind == 0 { "hunt" } else { "delve" }).unwrap() as u8);
        Ok(if kind == 0 { format!("{cn} sets out after {name}.") } else { format!("{cn} sets out for {name}.") })
    }

    /// The quarry a played hero has named, if it is still there to be had: (0, beast) or (1, ruin).
    pub(crate) fn hand_target(&mut self, h: usize, kind: u8, home: usize) -> Option<usize> {
        let (k, id) = self.hands.get(&h)?.target?;
        if k != kind { return None; }
        let pos = self.towns[home].pos;
        let lid = self.map.landmass.at(pos.0, pos.1);
        let ok = if kind == 0 {
            let m = &self.monsters[id];
            m.alive && (m.landmass == lid || m.world)
        } else {
            self.ruins.has(id) && { let r = &self.ruins[id]; self.map.landmass.at(r.pos.0, r.pos.1) == lid && !(r.loot.is_empty() && r.conquered.is_some()) }
        };
        if !ok { if let Some(hd) = self.hands.get_mut(&h) { hd.target = None; } return None; }
        Some(id)
    }

    fn act_convert(&mut self, c: usize, a: &Map<String, Value>) -> Result<String, String> {
        let name = text(a, "faith", 60).ok_or("missing argument faith")?;
        let f = self.faith_named(&name).ok_or_else(|| format!("there is no living faith called {name}"))?;
        if self.chars[c].religion == f { return Err(format!("{} keeps that faith already", self.chars[c].name)); }
        let old = self.chars[c].religion;
        self.chars[c].religion = f;
        let k = self.chars[c].realm;
        if k < self.realms.len() && self.realms[k].faith == old {
            let r = self.realms[k].ruler;
            if r != NONE && r != c && self.chars[r].alive { self.remember(r, c, "forsook our faith", -20.0, 0.5); }
        }
        let (cn, fname) = (self.chars[c].name.clone(), self.religions[f].name.clone());
        self.life(c, "faith", format!("Turns from {} to {fname}.", self.religions[old.min(self.religions.len() - 1)].name));
        Ok(format!("{cn} takes up {fname}."))
    }

    // ---------------------------------------------------------------- what they see around them

    /// What person `c` knows of the people, beasts, ruins, things and places around them, and of their own work: the
    /// matter their acts are about.
    pub fn surroundings(&self, c: usize) -> Value {
        let y = self.year;
        let ch = &self.chars[c];
        let mine = self.cr(ch, true).max(1.0);
        let here = self.place_of(c);
        // people: those they have most to do with
        let mut cands: Vec<usize> = vec![];
        let mut add = |x: usize| if x != NONE && x != c && self.chars.has(x) && self.chars[x].alive && !cands.contains(&x) { cands.push(x); };
        for x in [ch.spouse, ch.father, ch.mother] { add(x); }
        for &x in &ch.children { add(x); }
        for r in &ch.relations { add(r.0); }
        for l in &ch.loves { add(l.0); }
        if ch.realm < self.realms.len() { add(self.realms[ch.realm].ruler); for &x in &self.realms[ch.realm].council { add(x); } }
        if ch.home != NONE && ch.home < self.towns.len() { add(self.towns[ch.home].lord); }
        for &x in self.hands.keys() { add(x); }
        let mut near: Vec<usize> = self.living.iter().copied().filter(|&x| x != c && self.chars.has(x) && self.chars[x].alive && self.chars[x].adult(y)
            && ((ch.home != NONE && self.chars[x].home == ch.home && (self.chars[x].renown > 50.0 || self.chars[x].house != NONE || self.chars[x].hero))
                || (self.chars[x].realm == ch.realm && self.chars[x].renown > 400.0))).collect();
        near.sort_by(|&a, &b| self.chars[b].renown.total_cmp(&self.chars[a].renown));
        for x in near.into_iter().take(24) { add(x); }
        let people: Vec<Value> = cands.iter().take(40).map(|&x| {
            let o = &self.chars[x];
            let mut ties: Vec<&str> = vec![];
            if ch.spouse == x { ties.push("spouse"); }
            if ch.father == x || ch.mother == x { ties.push("parent"); }
            if ch.children.contains(&x) { ties.push("child"); }
            if let Some(r) = ch.relations.iter().find(|r| r.0 == x) { ties.push(if r.1 { "friend" } else { "rival" }); }
            if let Some(l) = ch.loves.iter().find(|l| l.0 == x) { if matches!(l.1, "lover" | "soulmate") { ties.push("lover"); } }
            let mut roles: Vec<String> = vec![];
            if let Some(k) = self.realm_ruled_by(x) { roles.push(format!("ruler of {}", self.realms[k].name)); }
            for k in 0..self.realms.len() { if self.active(k) { for (i, &s) in self.realms[k].council.iter().enumerate() { if s == x { roles.push(format!("{} of {}", crate::agency::COUNCIL_SEATS[i], self.realms[k].name)); } } } }
            if !o.lordships.is_empty() { roles.push(format!("lord of {}", o.lordships.iter().filter(|&&t| t < self.towns.len()).map(|&t| self.towns[t].name.clone()).collect::<Vec<_>>().join(", "))); }
            if o.hero { roles.push("hero".into()); }
            let classes: Vec<String> = o.classes.iter().map(|(k, _)| CLASSES[*k].name.to_string()).collect();
            json!({"id": x, "name": self.who(x), "age": o.age(y), "people": PEOPLES[o.people.min(3)], "sex": if o.female { "woman" } else { "man" },
                   "realm": if o.realm < self.realms.len() { self.realms[o.realm].name.clone() } else { String::new() },
                   "home": if o.home != NONE && o.home < self.towns.len() { self.towns[o.home].name.clone() } else { String::new() },
                   "callings": classes, "ties": ties, "roles": roles, "renown": round1(o.renown),
                   "wed": o.spouse != NONE && self.chars[o.spouse].alive, "their_opinion_of_you": round1(self.opinion(x, c)), "your_opinion_of_them": round1(self.opinion(c, x)),
                   "strength_against_yours": round1(self.cr(o, true) / mine), "items": o.items.iter().filter(|&&i| self.items.has(i)).map(|&i| self.items[i].label()).collect::<Vec<_>>()})
        }).collect();
        // beasts and ruins near their home
        let (beasts, ruins) = match here {
            Some(pos) => {
                let lid = self.map.landmass.at(pos.0, pos.1);
                let mut bs: Vec<(f64, usize)> = self.beasts.iter().copied().filter(|&m| { let mo = &self.monsters[m]; mo.alive && !mo.sea && (mo.landmass == lid || mo.world) })
                    .map(|m| (crate::monsters::mdist(self.monsters[m].pos, pos), m)).filter(|b| b.0 <= 60.0 || self.monsters[b.1].kind == "calamity").collect();
                bs.sort_by(|a, b| a.0.total_cmp(&b.0));
                let beasts: Vec<Value> = bs.iter().take(12).map(|&(d, m)| { let mo = &self.monsters[m];
                    json!({"id": m, "name": mo.name, "kind": mo.kind, "distance": round1(d), "strength_against_yours": round1(mo.power * 0.6 / mine), "hoard": round1(mo.hoard)}) }).collect();
                let mut rs: Vec<(f64, usize)> = vec![];
                self.ruins_near(pos, 60.0, |r| { let ru = &self.ruins[r]; if self.map.landmass.at(ru.pos.0, ru.pos.1) == lid && !(ru.loot.is_empty() && ru.conquered.is_some()) { rs.push((crate::monsters::mdist(ru.pos, pos), r)); } });
                rs.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
                let ruins: Vec<Value> = rs.iter().take(8).map(|&(d, r)| { let ru = &self.ruins[r];
                    json!({"id": r, "name": ru.name, "kind": ru.kind, "distance": round1(d), "floors": ru.floors, "cleared": ru.conquered.is_some(), "guardian": ru.boss.0}) }).collect();
                (beasts, ruins)
            }
            None => (vec![], vec![]),
        };
        // things of note in the world, and for sale at home
        // the world's relics wherever they are, and its legendary things in the hands of someone
        let mut great: Vec<usize> = self.items.ids().filter(|&i| self.items[i].rarity >= 4).collect();
        great.sort_by_key(|&i| (std::cmp::Reverse(self.items[i].rarity), i));
        let relics: Vec<Value> = great.into_iter().filter_map(|i| { let p = self.where_is(i); if p == Place::Lost || (self.items[i].rarity < 5 && !matches!(p, Place::Person(_))) { None } else { Some((i, p)) } }).take(20)
            .map(|(i, p)| json!({"id": i, "name": self.items[i].label(), "where": self.place_words(p), "note": self.items[i].note})).collect();
        let market: Vec<Value> = if ch.realm < self.realms.len() { self.realms[ch.realm].market.iter().take(8).filter(|&&i| self.items.has(i))
            .map(|&i| json!({"id": i, "name": self.items[i].label(), "price": self.items[i].value.max(20.0 * (self.items[i].rarity as f64).powi(2)).max(10.0).round()})).collect() } else { vec![] };
        let carried: Vec<Value> = ch.items.iter().filter(|&&i| self.items.has(i)).map(|&i| json!({"id": i, "name": self.items[i].label(), "kind": self.items[i].kind})).collect();
        // towns: their realm's, and the seats of others on their land
        let mut towns: Vec<(bool, f64, usize)> = vec![];
        if let Some(pos) = here {
            let lid = self.map.landmass.at(pos.0, pos.1);
            for t in self.towns.iter().filter(|t| t.alive) {
                let own = t.realm == ch.realm;
                if !(own || (t.capital && t.landmass == lid) || (t.port && self.towns.get(ch.home).is_some_and(|h| h.port) && t.capital)) { continue; }
                towns.push((!own, crate::monsters::mdist(pos, t.pos), t.id));
            }
        }
        towns.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
        let towns: Vec<Value> = towns.iter().take(24).map(|&(_, d, t)| { let s = &self.towns[t];
            json!({"name": s.name, "realm": self.realms[s.realm].name, "people": s.pop.round(), "distance": round1(d), "port": s.port, "seat": s.capital,
                   "lord": if s.lord != NONE && self.chars.has(s.lord) { self.who(s.lord) } else { String::new() }, "buildings": BUILDINGS.iter().zip(s.bld.iter()).filter(|(_, &l)| l > 0).map(|(b, &l)| format!("{} {l}", b.0.to_lowercase())).collect::<Vec<_>>()}) }).collect();
        let faiths: Vec<Value> = { let mut f: Vec<&Religion> = self.religions.iter().filter(|r| !r.dead && (r.followers > 0.0 || r.id == ch.religion)).collect();
            f.sort_by(|a, b| b.followers.total_cmp(&a.followers)); f.iter().take(10).map(|r| json!({"name": r.name, "god": r.deity, "yours": r.id == ch.religion})).collect() };
        let council: Vec<Value> = if ch.realm < self.realms.len() { self.realms[ch.realm].council.iter().enumerate()
            .map(|(i, &s)| json!({"seat": crate::agency::COUNCIL_SEATS[i], "held_by": if s != NONE && self.chars.has(s) && self.chars[s].alive { self.who(s) } else { String::new() }})).collect() } else { vec![] };
        let works: Vec<Value> = self.works.iter().filter(|w| w.maker == c).map(|w| json!({"title": w.title, "form": w.kind, "year": w.year, "quality": round1(w.quality), "copies": w.copies.len(), "lost": w.lost.is_some()})).collect();
        let h = self.hands.get(&c);
        let pursuit = h.and_then(|h| h.pursuit.as_ref()).map(|p| json!({"kind": p.kind, "form": p.form, "title": p.title, "about": p.about, "field": p.field,
                                                                         "since": p.started, "progress": round1(p.progress), "need": round1(p.need)}));
        let target = h.and_then(|h| h.target).map(|(k, id)| if k == 0 { json!({"beast": self.monsters[id].name}) } else { json!({"ruin": self.ruins.get(id).map(|r| r.name.clone())}) });
        let mut sk: Vec<(usize, f64)> = ch.skills.iter().copied().enumerate().collect();
        sk.sort_by(|a, b| b.1.total_cmp(&a.1));
        let skills: Vec<Value> = sk.into_iter().take(6).map(|(i, v)| json!([SKILLS[i], round1(v)])).collect();
        json!({
            "people": people, "beasts": beasts, "ruins": ruins, "relics": relics, "market": market, "carried": carried, "towns": towns,
            "faiths": faiths, "council": council, "works": works, "pursuit": pursuit, "quarry": target,
            "gold": round1(ch.gold), "jailed_until": if ch.jailed_until > y { json!(ch.jailed_until) } else { Value::Null }, "bounty": round1(ch.bounty),
            "skills": skills,
            "strength": round1(mine), "acts_left": self.acts_left(c),
            "acts": ACTS.iter().map(|a| json!({"do": a.0, "takes": a.1, "what": a.2})).collect::<Vec<_>>(),
        })
    }
}
