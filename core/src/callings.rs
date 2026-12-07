//! Callings: the classes beyond the world's first twenty, and the racial lines of beings from beyond the world.
//!
//! The world's own people are born to its first ten classes and rise into its first ten prestige classes by
//! themselves (`state::gain_xp`, `power::prestige_options`); nothing here changes that. The callings
//! (`callings_table::MORE_CLASSES`) are taken up by choice: by a person made by hand with a design of classes, or by a
//! played person who meets what the calling asks (`train`). Each has a rank (basic, advanced, rare) that bounds the
//! levels it can hold (15, 10, 5), branches of perks and a capstone like every class, and conditions drawn from the
//! world's own facts: classes held, level, circle of magic, talent, learning, skill, deeds, temperament, people,
//! renown.
//!
//! **Racial lines** (`callings_table::RACES`) belong to beings from beyond the world: the restless dead, the
//! night-blooded, fiends, angels, oozes, hive-folk, elementals, dragon-kin, the fae and living engines. A being's
//! line is written on them (`Character::marks`, as `RACE_MARK` and the line), its callings are open to them alone and
//! in order of evolution, and it makes them immune to some workings and open to others (`race_immune`,
//! `race_weak`). The restless dead are undead in every rule that knows the word.

use serde_json::{json, Map, Value};

use crate::callings_table::{CALLING_INFO, RACES};
use crate::state::State;
use crate::tables::*;

/// The mark a being from beyond the world carries before its line's name (`Character::marks`).
pub const RACE_MARK: &str = "race";

/// A calling's (rank, level cap, conditions), or None for the first twenty classes.
pub fn calling(k: usize) -> Option<(&'static str, u32, &'static [&'static str])> {
    if k < 20 { return None; }
    CALLING_INFO.iter().find(|x| x.0 == CLASSES[k].name).map(|x| (x.1, x.2, x.3))
}

/// A racial line by its name, as `RACES` holds it.
pub fn race_named(name: &str) -> Option<usize> {
    let n = name.trim().to_lowercase();
    let n = n.trim_start_matches("the ");
    RACES.iter().position(|r| r.0.trim_start_matches("the ") == n || r.1.iter().any(|c| c.to_lowercase() == n))
}

impl State {
    /// The racial line person `c` belongs to, if they are a being from beyond the world.
    pub fn race_of(&self, c: usize) -> Option<usize> {
        let m = &self.chars[c].marks;
        let i = m.iter().position(|x| *x == RACE_MARK)?;
        m.get(i + 1).and_then(|line| RACES.iter().position(|r| r.0 == *line))
    }

    /// Whether person `c`'s line makes them immune to `what` (an element, or "mind", "death", "disease", "poison").
    pub fn race_immune(&self, c: usize, what: &str) -> bool { self.race_of(c).is_some_and(|r| RACES[r].2.contains(&what)) }

    /// Whether person `c`'s line is harmed more by `element`.
    pub fn race_weak(&self, c: usize, element: &str) -> bool { self.race_of(c).is_some_and(|r| RACES[r].3.contains(&element)) }

    /// Set person `c` down as a being of racial line `r` (when they are made: `godmode::create_character`).
    pub(crate) fn set_race(&mut self, c: usize, r: usize) {
        let ch = &mut self.chars[c];
        ch.marks.retain(|m| *m != RACE_MARK && !RACES.iter().any(|x| x.0 == *m));
        ch.marks.push(RACE_MARK);
        ch.marks.push(RACES[r].0);
        if RACES[r].0 == "the restless dead" { ch.undead = true; }
        ch.life = if RACES[r].4 > 0.0 { RACES[r].4 } else { 1.0e6 };
    }

    /// Whether person `c` may take up calling `k`, and if not, why.
    pub fn calling_open(&self, c: usize, k: usize) -> Result<(), String> {
        let ch = &self.chars[c];
        let y = self.year;
        let Some((rank, _cap, needs)) = calling(k) else { return Err(format!("{} is not a calling one takes up", CLASSES[k].name)) };
        if ch.classes.iter().any(|x| x.0 == k) { return Err(format!("{} is {} already", ch.name, CLASSES[k].name)); }
        let have = |n: &str| ch.classes.iter().any(|x| CLASSES[x.0].name == n);
        for need in needs.iter() {
            let (what, rest) = need.split_once(':').unwrap_or((need, ""));
            let ok = match what {
                "race" => {
                    let line = self.race_of(c);
                    line.is_some_and(|r| RACES[r].1.contains(&CLASSES[k].name))
                }
                "class" => rest.split('|').any(have),
                "level" => ch.level >= rest.parse().unwrap_or(0),
                "tier" => self.tier(ch) >= rest.parse().unwrap_or(0),
                "talent" => ch.talent >= rest.parse().unwrap_or(0.0),
                "renown" => ch.renown >= rest.parse().unwrap_or(0.0),
                "trait" => rest.split('|').any(|t| ch.has_trait(t)),
                "people" => rest.split('|').any(|p| p.parse::<usize>().is_ok_and(|p| p == ch.people)),
                "attr" => { let (a, v) = rest.split_once(':').unwrap_or(("", "0")); ATTRS.iter().position(|x| *x == a).is_some_and(|i| ch.attr(i, y) >= v.parse().unwrap_or(0.0)) }
                "skill" => { let (s, v) = rest.split_once(':').unwrap_or(("", "0")); SKILLS.iter().position(|x| *x == s).is_some_and(|i| ch.skills[i] >= v.parse().unwrap_or(0.0)) }
                "deed" => { let (d, v) = rest.split_once(':').unwrap_or(("", "0")); ch.deed(d) >= v.parse().unwrap_or(0.0) }
                _ => false,
            };
            if !ok { return Err(format!("{} asks {}", CLASSES[k].name, need_words(need))); }
        }
        // a racial calling is open only to its line, in order: the one before it in the line must be held first
        if rank == "racial" {
            let r = self.race_of(c).ok_or_else(|| format!("{} is a calling of beings from beyond the world", CLASSES[k].name))?;
            let chain = RACES[r].1;
            let at = chain.iter().position(|x| *x == CLASSES[k].name).ok_or_else(|| format!("{} is not of their line", CLASSES[k].name))?;
            if at > 0 && !have(chain[at - 1]) { return Err(format!("{} must first become {}", ch.name, chain[at - 1])); }
        } else if self.race_of(c).is_none() && ch.level < 20 && rank != "basic" {
            return Err(format!("{} asks more than a beginner's training", CLASSES[k].name));
        }
        Ok(())
    }

    /// What callings person `c` could take up now, with what each asks.
    pub fn callings_view(&self, c: usize) -> Value {
        let mut open = vec![];
        let mut closed = vec![];
        for k in 20..CLASSES.len() {
            let Some((rank, cap, needs)) = calling(k) else { continue };
            if rank == "racial" && self.race_of(c).is_none_or(|r| !RACES[r].1.contains(&CLASSES[k].name)) { continue; }
            let entry = json!({"calling": CLASSES[k].name, "rank": rank, "levels": cap, "asks": needs.iter().map(|n| need_words(n)).collect::<Vec<_>>(),
                               "branches": CLASSES[k].branches.iter().map(|b| b.0).collect::<Vec<_>>(), "capstone": CLASSES[k].capstone});
            match self.calling_open(c, k) { Ok(()) => open.push(entry), Err(e) if !e.contains("already") => closed.push(json!({"calling": CLASSES[k].name, "why_not": e})), _ => {} }
        }
        json!({"open": open, "not_yet": closed, "race": self.race_of(c).map(|r| json!({"line": RACES[r].0, "what": RACES[r].5, "immune": RACES[r].2, "weak": RACES[r].3}))})
    }

    /// A played person takes up a calling (`acts::train`): it becomes the class their next levels go to.
    pub(crate) fn train(&mut self, c: usize, a: &Map<String, Value>) -> Result<String, String> {
        let name = a.get("calling").and_then(|v| v.as_str()).ok_or("take up which calling?")?;
        let k = CLASSES.iter().position(|x| x.name.eq_ignore_ascii_case(name.trim())).ok_or_else(|| format!("there is no calling called {name}"))?;
        self.calling_open(c, k)?;
        self.chars[c].classes.push((k, 0));
        let cn = self.chars[c].name.clone();
        let cl = CLASSES[k].name;
        self.life(c, "heroes", format!("Takes up the calling of {cl}."));
        if calling(k).is_some_and(|x| x.0 == "rare" || x.0 == "racial") { let w = self.who(c); self.say("heroes", format!("{w} takes up the calling of {cl}."), false); }
        Ok(format!("{cn} takes up the calling of {cl}; their training goes to it from now on."))
    }
}

/// A condition of a calling, in words.
pub fn need_words(n: &str) -> String {
    let (what, rest) = n.split_once(':').unwrap_or((n, ""));
    let or = |s: &str| s.split('|').collect::<Vec<_>>().join(" or ");
    match what {
        "race" => "being of its line, from beyond the world".into(),
        "class" => format!("training as {}", or(rest)),
        "level" => format!("level {rest}"),
        "tier" => format!("magic of the {} circle", TIER_WORDS[rest.parse::<usize>().unwrap_or(0).min(10)]),
        "talent" => format!("a talent of {rest}"),
        "renown" => format!("renown of {rest}"),
        "trait" => format!("a nature that is {}", or(rest)),
        "people" => format!("being of the {}", rest.split('|').filter_map(|p| p.parse::<usize>().ok()).map(|p| PEOPLES[p.min(3)]).collect::<Vec<_>>().join(" or ")),
        "attr" => { let (a, v) = rest.split_once(':').unwrap_or(("", "")); format!("{} of {v}", match a { "lrn" => "learning", "lore" => "lore", "mar" => "martial skill", "dip" => "diplomacy", "ste" => "stewardship", _ => "intrigue" }) }
        "skill" => { let (s, v) = rest.split_once(':').unwrap_or(("", "")); format!("{} of {v}", s.to_lowercase()) }
        "deed" => { let (d, v) = rest.split_once(':').unwrap_or(("", "")); format!("{v} deeds of {d}") }
        _ => n.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_calling_is_described_and_every_line_names_real_callings() {
        assert_eq!(CLASSES.len(), 20 + crate::callings_table::MORE_CLASSES.len());
        for k in 20..CLASSES.len() {
            let (rank, cap, _) = calling(k).unwrap_or_else(|| panic!("{} has no description", CLASSES[k].name));
            assert!(matches!((rank, cap), ("basic", 15) | ("advanced", 10) | ("rare", 5) | ("racial", 5..=10)), "{} {rank} {cap}", CLASSES[k].name);
            assert!(CLASSES[k].branches.iter().all(|b| !b.0.is_empty() && b.2.iter().all(|p| !p.is_empty())));
        }
        for r in RACES { for c in r.1 { assert!(CLASSES.iter().any(|k| k.name == *c && calling(CLASSES.iter().position(|x| x.name == *c).unwrap()).unwrap().0 == "racial"), "{c}"); } }
        let names: std::collections::HashSet<&str> = CLASSES.iter().map(|c| c.name).collect();
        assert_eq!(names.len(), CLASSES.len(), "two classes share a name");
    }
}
