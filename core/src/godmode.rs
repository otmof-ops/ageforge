//! God mode (godmode.py): every act the player can take on the world, each written into the chronicle as an act of
//! the gods. One dispatcher, so a world's history of acts can be replayed exactly.

use serde::de::DeserializeOwned;

use crate::people::*;

use crate::state::State;
use crate::tables::*;

/// The arguments of an act, as JSON: what the record of a world stores, and what any front end can build.
pub type Args = serde_json::Map<String, serde_json::Value>;

fn get<T: DeserializeOwned>(a: &Args, k: &str) -> Result<T, String> {
    let v = a.get(k).ok_or_else(|| format!("missing argument {k}"))?;
    serde_json::from_value(v.clone()).map_err(|e| format!("argument {k}: {e}"))
}
fn opt<T: DeserializeOwned>(a: &Args, k: &str) -> Result<Option<T>, String> {
    match a.get(k) { Some(v) if !v.is_null() => serde_json::from_value(v.clone()).map(Some).map_err(|e| format!("argument {k}: {e}")), _ => Ok(None) }
}
fn ptrait(name: &str) -> Option<usize> { PERSONALITY.iter().position(|p| *p == name) }

impl State {
    fn god_say(&mut self, text: String) -> String { self.say("god", format!("**God.** {text}"), false); text }

    fn full(&self, c: usize) -> String {
        let cc = &self.chars[c];
        let mut n = cc.name.clone();
        if let Some(r) = &cc.regnal { n += &format!(" {r}"); }
        if let Some(e) = &cc.epithet { n += &format!(" {e}"); }
        n
    }

    fn set_trait(&mut self, c: usize, trait_: &str, on: bool) -> Result<String, String> {
        if let Some(t) = ptrait(trait_) {
            let opp = t ^ 1;
            let p = &mut self.chars[c].personality;
            if on { p.retain(|&x| x != opp); if !p.contains(&t) { p.push(t); } } else { p.retain(|&x| x != t); }
        } else if let Some(g) = GENETIC.iter().position(|x| *x == trait_) {
            let fx = GENETIC_FX[g];
            let ch = &mut self.chars[c];
            if on && !ch.has(g) {
                ch.genetic.push(g); ch.latent.retain(|&x| x != g);
                for i in 0..6 { ch.attrs[i] += fx[i]; }
                ch.prowess += fx[6]; ch.talent = (ch.talent + fx[7]).min(10.0); ch.life *= fx[8];
            } else if !on && ch.has(g) {
                ch.genetic.retain(|&x| x != g);
                for i in 0..6 { ch.attrs[i] -= fx[i]; }
                ch.prowess -= fx[6]; ch.talent = (ch.talent - fx[7]).max(0.0); ch.life /= fx[8];
            }
        } else { return Err(format!("unknown trait {trait_}")); }
        let t = format!("{} {} the trait {trait_}.", self.full(c), if on { "gains" } else { "loses" });
        Ok(self.god_say(t))
    }

    fn raise_level(&mut self, c: usize, target: u32) {
        while self.chars[c].level < target.min(self.chars[c].level_cap()) {
            let need = crate::people::xp_needed(self.chars[c].level) + 1.0;
            let before = self.chars[c].level;
            self.gain_xp(c, need);
            if self.chars[c].level == before { break; }
        }
    }

    /// Every id an act names must exist before the act touches the world, so a bad or hand-edited record fails
    /// cleanly instead of panicking half way through.
    fn check_ids(&self, act: &str, a: &Args) -> Result<(), String> {
        let realm_pair = matches!(act, "declare_war" | "impose_peace");
        let bounds: [(&str, usize); 11] = [
            ("c", self.chars.len()), ("kid", self.realms.len()), ("realm", self.realms.len()), ("on", self.realms.len()), ("hid", self.houses.len()),
            ("culture", self.cultures.len()), ("town", self.towns.len()), ("home", self.towns.len()), ("people", PEOPLES.len()),
            ("a", if realm_pair { self.realms.len() } else { self.chars.len() }), ("b", if realm_pair { self.realms.len() } else { self.chars.len() }),
        ];
        for (k, len) in bounds {
            // `on` names a realm only for an embargo; elsewhere it is a yes or no (`track`, `make_immortal`, `set_trait`)
            if k == "on" && act != "embargo" { continue; }
            match a.get(k) {
                Some(v) if v.is_null() => {}
                Some(v) => match v.as_u64() {
                    Some(n) if (n as usize) < len => {}
                    _ => return Err(format!("argument {k}: {v} is not a known id")),
                },
                None => {}
            }
        }
        Ok(())
    }

    /// Every number an act carries must be one the world can hold. A player can type any number into the god screen
    /// and a record can be edited by hand; a prowess of 1e18 or a harvest of 1e308 does not crash the year, it turns
    /// populations, purses and hoards into infinities and NaN that then spread. Refused like a bad id, before the act
    /// touches anything, so the record replays the same way.
    fn check_numbers(&self, a: &Args) -> Result<(), String> {
        const LIMITS: [(&str, f64, f64); 10] = [("age", 0.0, 100_000.0), ("years", 1.0, 10_000.0), ("mult", 0.0, 100.0), ("amount", -1e12, 1e12),
            ("gold", -1e12, 1e12), ("prowess", 0.0, 10_000.0), ("talent", 0.0, 10.0), ("value", -1e12, 1e12), ("rarity", 0.0, 6.0), ("loads", 0.0, 1e9)];
        let within = |k: &str, v: &serde_json::Value, lo: f64, hi: f64| -> Result<(), String> {
            match v.as_f64() {
                Some(x) if x >= lo && x <= hi => Ok(()),
                Some(_) => Err(format!("argument {k}: {v} is outside {lo} to {hi}")),
                None => Ok(()),   // not a number at all: the act's own reading of it says so
            }
        };
        for (k, lo, hi) in LIMITS { if let Some(v) = a.get(k) { within(k, v, lo, hi)?; } }
        for (k, lo, hi) in [("attrs", -1000.0, 1000.0), ("skills", 0.0, 120.0)] {
            if let Some(m) = a.get(k).and_then(|v| v.as_object()) { for (name, v) in m { within(&format!("{k}.{name}"), v, lo, hi)?; } }
        }
        // a land is named by its place in the list of lands
        if let Some(v) = a.get("lid") {
            if !v.as_u64().is_some_and(|n| (n as usize) < self.map.lands.len()) { return Err(format!("argument lid: {v} is not a known land")); }
        }
        // a sea by the id the map names it by
        if let Some(v) = a.get("sea") {
            if !v.as_u64().is_some_and(|n| self.map.sea_names.iter().any(|s| s.0 as u64 == n)) { return Err(format!("argument sea: {v} is not a known sea")); }
        }
        Ok(())
    }

    /// A living town named by an act, or why not.
    fn standing_town(&self, t: usize) -> Result<(), String> {
        if self.towns[t].alive { Ok(()) } else { Err(format!("{} has fallen", self.towns[t].name)) }
    }

    /// A good named by an act, by its name in the table of goods.
    fn good_named(name: &str) -> Result<usize, String> {
        crate::goods::GOODS.iter().position(|d| d.name == name).ok_or_else(|| format!("unknown good {name}"))
    }

    fn two_standing_realms(&self, x: usize, z: usize) -> Result<(), String> {
        if x == z { return Err("war and peace are between two realms".into()); }
        for k in [x, z] { if self.realms[k].extinct { return Err(format!("{} is no more", self.realms[k].name)); } }
        Ok(())
    }

    /// The living an act is done to. Edit (god) opens on anyone the People tab lists, the dead included (`dead:`), and a
    /// crown, a marriage, a love, the hero's calling, a relic or the Concord given to the dead went through: the
    /// chronicle crowned a man dead for years and a successor took the throne the next year. Raising the dead is the
    /// act for them; the rest of the edits (stats, traits, tracking) stay open to the dead as to the living.
    fn living_subjects(&self, act: &str, a: &Args) -> Result<(), String> {
        let keys: &[&str] = match act {
            "crown_character" | "make_hero" | "give_item" | "name_concord" | "strike_down" => &["c"],
            "marry" | "make_love" => &["a", "b"],
            _ => &[],
        };
        for k in keys {
            if let Some(c) = a.get(*k).and_then(|v| v.as_u64()).map(|n| n as usize) {
                if !self.chars[c].alive { return Err(format!("{} is dead; raise them from the dead first", self.chars[c].name)); }
            }
        }
        // a person is set down in a realm that stands (the god screen offers no other; a seat file's design can name any)
        if act == "create_character" {
            if let Some(k) = a.get("realm").and_then(|v| v.as_u64()).map(|n| n as usize) {
                if self.realms[k].extinct { return Err(format!("{} is no more", self.realms[k].name)); }
            }
        }
        Ok(())
    }

    pub fn god_act(&mut self, act: &str, a: &Args) -> Result<String, String> {
        self.check_ids(act, a)?;
        self.check_numbers(a)?;
        self.living_subjects(act, a)?;
        let y = self.year;
        Ok(match act {
            "create_character" => {
                let (name, people, female, age, realm): (String, usize, bool, i64, usize) = (get(a, "name")?, get(a, "people")?, get(a, "female")?, get(a, "age")?, get(a, "realm")?);
                // the classes as designed, if given: checked before anyone is made, set once they have their levels
                let designed: Option<Vec<(usize, u32)>> = match opt::<Vec<(String, u32)>>(a, "classes")? {
                    None => None,
                    Some(list) => {
                        let level: u32 = opt(a, "level")?.unwrap_or(1);
                        let mut v = vec![];
                        for (n, l) in list {
                            let k = CLASSES.iter().position(|x| x.name == n).ok_or_else(|| format!("unknown class {n}"))?;
                            if l == 0 { return Err(format!("{n} with no levels")); }
                            // a calling holds no more levels than its rank allows, and a racial one only for its own line
                            if let Some((rank, cap, _)) = crate::callings::calling(k) {
                                if l > cap { return Err(format!("{n} holds at most {cap} levels")); }
                                if rank == "racial" {
                                    let line = opt::<String>(a, "race")?.and_then(|r| crate::callings::race_named(&r));
                                    if line.is_none_or(|r| !crate::callings_table::RACES[r].1.contains(&n.as_str())) { return Err(format!("{n} is a calling of the line of beings it belongs to (give their race)")); }
                                }
                            }
                            v.push((k, l));
                        }
                        let total: u32 = v.iter().map(|x| x.1).sum();
                        if v.is_empty() || total != level { return Err(format!("the classes' levels come to {total}, and their level is {level}")); }
                        Some(v)
                    }
                };
                let c = self.make_character(realm, y - age, Some(female), NONE, NONE, NONE);
                if self.chars[c].people != people {
                    let (l, p, t) = (LIFESPAN[people] * self.rng.uniform(0.9, 1.1), PROWESS_BASE[people] + self.rng.normal(0.0, 3.0), TALENT_BASE[people] + self.rng.normal(0.0, 1.1));
                    let ch = &mut self.chars[c];
                    ch.people = people; ch.life = l; ch.prowess = p; ch.talent = t.clamp(0.0, 10.0);
                    for &g in &ch.genetic.clone() { ch.life *= GENETIC_FX[g][8]; ch.prowess += GENETIC_FX[g][6]; }
                }
                self.chars[c].name = name;
                self.chars[c].custom = true;
                if let Some(ps) = opt::<Vec<String>>(a, "personality")? { self.chars[c].personality = ps.iter().filter_map(|p| ptrait(p)).collect(); }
                for g in opt::<Vec<String>>(a, "genetic")?.unwrap_or_default() { self.set_trait(c, &g, true)?; }
                for g in opt::<Vec<String>>(a, "latent")?.unwrap_or_default() { if let Some(i) = GENETIC.iter().position(|x| *x == g) { if BLOODLINES.contains(&i) && !self.chars[c].latent.contains(&i) { self.chars[c].latent.push(i); } } }
                if let Some(at) = opt::<std::collections::HashMap<String, f64>>(a, "attrs")? { for (k, v) in at { if let Some(i) = ATTRS.iter().position(|x| *x == k) { self.chars[c].attrs[i] = v.floor(); } } }
                if let Some(p) = opt::<f64>(a, "prowess")? { self.chars[c].prowess = p; }
                if let Some(t) = opt::<f64>(a, "talent")? { self.chars[c].talent = t.clamp(0.0, 10.0); }
                if let Some(cls) = opt::<String>(a, "cls")? { if let Some(k) = CLASSES.iter().position(|x| x.name == cls && !x.prestige) { self.chars[c].classes = vec![(k, 1)]; } }
                if let Some(sk) = opt::<std::collections::HashMap<String, f64>>(a, "skills")? { for (s, v) in sk { if let Some(i) = SKILLS.iter().position(|x| *x == s) { self.chars[c].skills[i] = v.clamp(0.0, 120.0); } } }
                let level: u32 = opt(a, "level")?.unwrap_or(1);
                self.raise_level(c, level);
                // levels taken where they were designed to be, not in the classes chance gave at the thirtieth and
                // thirty-sixth (a mage of a hundred levels could otherwise be two-thirds a rogue)
                if let Some(v) = designed {
                    if self.chars[c].level == level {
                        // and none of the branches or capstones of classes chance gave on the way up stay with them
                        let held: Vec<usize> = v.iter().map(|x| x.0).collect();
                        let ch = &mut self.chars[c];
                        ch.branch.retain(|b| held.contains(&b.0 .0));
                        ch.capstones.retain(|k| held.contains(k));
                        ch.classes = v;
                    }
                }
                // a being from beyond the world: its racial line (`callings`)
                if let Some(r) = opt::<String>(a, "race")? {
                    let line = crate::callings::race_named(&r).ok_or_else(|| format!("unknown race {r}"))?;
                    self.set_race(c, line);
                }
                // a being set down has lived its years (rules 46): its span is no shorter than the age it is made at. A
                // span is drawn as a newborn's, with whatever chance gave the body (a sickly one lives three quarters as
                // long), and nothing asked whether the being could have reached its age: a king designed at 65 was made
                // with 52 years to live and a long-lived mage of 250 with 236, and past their span they died of old age
                // within a year or two of being seated
                if age as f64 > self.chars[c].life { self.chars[c].life = age as f64; }
                self.chars[c].gold = opt(a, "gold")?.unwrap_or(0.0);
                let home: Option<usize> = opt(a, "home")?;
                self.chars[c].home = home.unwrap_or_else(|| self.alive_towns_of(realm).into_iter().max_by(|&x, &z| self.towns[x].pop.total_cmp(&self.towns[z].pop)).unwrap_or(NONE));
                if opt::<bool>(a, "hero")?.unwrap_or(false) { self.start_hero(c, None); }
                // where they come from and what they want, as the player wrote them (lives.rs)
                if let Some(o) = opt::<String>(a, "origin")? { if let Some(k) = crate::lives::ORIGINS.iter().find(|x| **x == o) { self.chars[c].origin = k; } }
                if self.chars[c].origin.is_empty() { self.chars[c].origin = "wanderer"; }
                let home_name = if self.chars[c].home != NONE { self.towns[self.chars[c].home].name.clone() } else { self.realms[realm].name.clone() };
                self.chars[c].origin_story = match opt::<String>(a, "origin_story")? {
                    Some(t) if !t.trim().is_empty() => t.trim().to_string(),
                    _ => format!("Set down in {home_name} in year {y} by the gods' hand, aged {age}; {}.", crate::lives::origin_words(self.chars[c].origin)),
                };
                if let Some(am) = opt::<String>(a, "ambition")? { if let Some(x) = crate::lives::AMBITIONS.iter().find(|x| x.0 == am) { self.chars[c].ambition = x.0; } }
                // starting items: each is {name, rarity?, kind?, desc?, enchants?: [[effect, tier]], special?}
                if let Some(items) = opt::<Vec<serde_json::Value>>(a, "items")? {
                    for iv in items.into_iter().take(4) {
                        let iname = iv.get("name").and_then(|n| n.as_str()).ok_or("each item needs a name")?.to_string();
                        let irarity = iv.get("rarity").and_then(|r| r.as_u64()).unwrap_or(5) as usize;
                        let mut it = Item::new(iname, irarity.min(6), y, "another world".into());
                        it.bonus = RARITY_BONUS[irarity.min(6)];
                        if let Some(k) = iv.get("kind").and_then(|k| k.as_str()) { match k { "weapon" | "armor" | "relic" => it.kind = match k { "weapon" => "weapon", "armor" => "armor", _ => "relic" }, _ => {} } }
                        if let Some(d) = iv.get("desc").and_then(|d| d.as_str()) { it.desc = Some(d.to_string()); }
                        if let Some(sp) = iv.get("special").and_then(|s| s.as_str()) { for &(_, key, _) in &WORLDFORGED { if key == sp { it.special = Some(key); break; } } }
                        if let Some(encs) = iv.get("enchants").and_then(|e| e.as_array()) {
                            for enc in encs { if let (Some(fx), Some(tier)) = (enc.get(0).and_then(|e| e.as_str()), enc.get(1).and_then(|t| t.as_str())) {
                                let valid_fx = ENCHANT_WEAPON.contains(&fx) || ENCHANT_ARMOR.contains(&fx);
                                if valid_fx {
                                    let fx_ref = ENCHANT_WEAPON.iter().chain(ENCHANT_ARMOR.iter()).find(|&&k| k == fx).unwrap();
                                    let tier_ref = match tier { "Minor" => "Minor", "Lesser" => "Lesser", "Greater" => "Greater", "Grand" => "Grand", "Mythic" => "Mythic", _ => "Lesser" };
                                    it.enchants.push((fx_ref, tier_ref));
                                    it.bonus += match tier_ref { "Minor" => 0.05, "Lesser" => 0.1, "Greater" => 0.2, "Grand" => 0.35, "Mythic" => 0.6, _ => 0.1 };
                                }
                            }}
                        }
                        let id = self.new_item(it);
                        self.give_item(c, id, true);
                    }
                }
                if let Some(spell_names) = opt::<Vec<String>>(a, "spells")? {
                    let mut learned: Vec<u32> = vec![];
                    for sn in &spell_names {
                        if let Some(sp) = crate::spells::spell_named(sn) { learned.push(sp.id as u32); }
                    }
                    if !learned.is_empty() {
                        let hand = self.hands.entry(c).or_insert_with(|| crate::agency::Hand::new("preset", self.year));
                        for id in learned { if !hand.learned.contains(&id) { hand.learned.push(id); } }
                    }
                }
                let t = format!("{}, a {} {} of {age}, is set down in {} by the gods' hand.", self.full(c), ADJ[people], if female { "woman" } else { "man" }, self.realms[realm].name);
                self.god_say(t);
                if opt::<bool>(a, "track")?.unwrap_or(false) { self.begin_life_log(c); }
                c.to_string()
            }
            "set_stat" => {
                let (c, key, v): (usize, String, f64) = (get(a, "c")?, get(a, "key")?, get(a, "value")?);
                // each stat has a size past which it is no stat but a fault waiting in next year's sums
                let cap = match key.as_str() { "prowess" => 1e4, "renown" => 1e9, "stress" | "happy" | "health" => 1e6, "life" => 1e7,
                                               k if ATTRS.contains(&k) => 1000.0, _ => 1e12 };
                if v.abs() > cap { return Err(format!("argument value: {v} is outside -{cap} to {cap} for {key}")); }
                if let Some(i) = ATTRS.iter().position(|x| *x == key) { self.chars[c].attrs[i] = v.floor(); }
                else if let Some(i) = SKILLS.iter().position(|x| *x == key) { self.chars[c].skills[i] = v.clamp(0.0, 120.0); }
                else {
                    let ch = &mut self.chars[c];
                    match key.as_str() {
                        "prowess" => ch.prowess = v, "talent" => ch.talent = v.clamp(0.0, 10.0), "renown" => ch.renown = v, "gold" => ch.gold = v,
                        "stress" => ch.stress = v, "happy" => ch.happy = v, "health" => ch.health = v, "life" => ch.life = v,
                        "level" => { let target = v as u32; if target > ch.level { self.raise_level(c, target); } else { let d = ch.level - target.max(1); ch.level = target.max(1); if let Some(last) = ch.classes.last_mut() { last.1 = last.1.saturating_sub(d).max(1); } } }
                        _ => return Err(format!("unknown stat {key}")),
                    }
                }
                let t = format!("{}'s {key} is now {v}.", self.full(c));
                self.god_say(t)
            }
            "set_trait" => { let (c, t, on): (usize, String, bool) = (get(a, "c")?, get(a, "trait")?, get(a, "on")?); self.set_trait(c, &t, on)? }
            "set_class" => {
                let (c, cls): (usize, String) = (get(a, "c")?, get(a, "cls")?);
                let k = CLASSES.iter().position(|x| x.name == cls).ok_or_else(|| format!("unknown class {cls}"))?;
                self.chars[c].classes.push((k, 1));
                let t = format!("{} takes up the class {cls}.", self.full(c));
                self.god_say(t)
            }
            "make_hero" => { let c: usize = get(a, "c")?; if !self.chars[c].hero { self.start_hero(c, Some("is called to the road by a dream sent from above".into())); } format!("{} is a hero now.", self.full(c)) }
            "crown_character" => {
                let c: usize = get(a, "c")?;
                let k = self.chars[c].realm;
                let old = self.realms[k].ruler;
                if old != NONE && old != c { self.end_reign(k, "set aside by the gods"); }
                self.crown(k, c, "raised up when the line failed");
                let t = format!("The gods set {} on the throne of {}.", self.full(c), self.realms[k].name);
                self.god_say(t)
            }
            "marry" => {
                let (x, z): (usize, usize) = (get(a, "a")?, get(a, "b")?);
                if x == z { return Err("nobody can be wed to themself".into()); }
                for p in [x, z] { let s = self.chars[p].spouse; if s != NONE && self.chars[s].alive { self.chars[s].spouse = NONE; } }
                self.wed(x, z);
                self.heart_on_marriage(x, z);
                let t = format!("{} and {} are wed by divine decree.", self.full(x), self.full(z));
                self.god_say(t)
            }
            "make_love" => {
                let (x, z): (usize, usize) = (get(a, "a")?, get(a, "b")?);
                if x == z { return Err("love needs two people".into()); }
                self.love(x, z, "soulmate", 100.0); self.love(z, x, "soulmate", 100.0);
                let t = format!("{} and {} fall in love, as the gods intend.", self.full(x), self.full(z));
                self.god_say(t)
            }
            "give_item" => {
                let (c, name, rarity): (usize, String, usize) = (get(a, "c")?, get(a, "name")?, opt(a, "rarity")?.unwrap_or(5));
                let mut it = Item::new(name, rarity.min(6), y, "the hands of the gods".into());
                it.bonus = RARITY_BONUS[rarity.min(6)];
                let id = self.new_item(it);
                self.give_item(c, id, true);
                let t = format!("{} finds {} at their bedside one morning.", self.full(c), self.items[id].label());
                self.god_say(t)
            }
            "make_immortal" => {
                let (c, on): (usize, bool) = (get(a, "c")?, get(a, "on")?);
                if on { self.chars[c].life = 1e6; self.chars[c].undead = true; }
                let t = format!("{} {}.", self.full(c), if on { "will not die of age" } else { "is mortal again" });
                self.god_say(t)
            }
            "make_custom" => {
                let (c, on): (usize, bool) = (get(a, "c")?, get(a, "on")?);
                self.chars[c].custom = on;
                let t = format!("{} is {}.", self.full(c), if on { "set apart by the gods" } else { "an ordinary mortal again" });
                self.god_say(t)
            }
            "strike_down" => { let c: usize = get(a, "c")?; self.kill(c, "was struck down by the gods".into()); let t = format!("{} is struck down from the sky.", self.full(c)); self.god_say(t) }
            "raise_dead" => {
                let c: usize = get(a, "c")?;
                if self.chars[c].alive { return Ok(format!("{} is not dead.", self.full(c))); }
                let ch = &mut self.chars[c];
                ch.alive = true; ch.died = None; ch.cause = None; ch.hp = 100.0; ch.health = 6.0;
                // a spouse who has wed again since is an earlier spouse now, and the risen are free to wed
                let sp = ch.spouse;
                if sp != NONE && self.chars[sp].spouse != c { self.chars[c].former.push(sp); self.chars[c].spouse = NONE; }
                // back on the living list in id order: `rebuild_living` adds only those entered after the last of the
                // living, and the dead are dropped from the list, so someone long dead would be left off it
                if let Err(at) = self.living.binary_search(&c) { self.living.insert(at, c); }
                self.rebuild_living();
                let t = format!("{} walks out of the grave.", self.full(c));
                self.god_say(t)
            }
            "wake_calamity" => {
                let (lid, world): (i32, bool) = (get(a, "lid")?, opt(a, "world")?.unwrap_or(false));
                let terrain = self.map.terrain.clone();
                let lm = self.map.landmass.clone();
                let cells = self.remote_cells(&|r, c| terrain.at(r, c) != OCEAN && lm.at(r, c) == lid);
                if cells.is_empty() { return Ok("No wild land there to wake anything in.".into()); }
                let pos = cells[self.rng.integers(0, cells.len() as i64) as usize];
                let p = self.rng.uniform(8000.0, 22000.0) * if world { 2.0 } else { 1.0 };
                let m = self.new_monster("calamity", pos, p, None, &[], false, world);
                let t = format!("The gods wake {} beneath {}.", self.monsters[m].name, self.map.lands[lid as usize].name);
                self.god_say(t)
            }
            "loose_monster" => {
                let (kind, kid): (String, usize) = (get(a, "kind")?, get(a, "kid")?);
                let kind: &'static str = ["troll", "wraith", "demon", "dragon"].into_iter().find(|k| *k == kind).unwrap_or("troll");
                let cap = self.capital_of(kid);
                if cap == NONE { return Ok("That realm has no seat.".into()); }
                let cp = self.towns[cap].pos;
                let (dr, dc) = (self.rng.integers(-8, 9), self.rng.integers(-8, 9));
                let mut pos = ((cp.0 as i64 + dr).clamp(0, self.map.h as i64 - 1) as usize, (cp.1 as i64 + dc).clamp(0, self.map.w as i64 - 1) as usize);
                if self.map.terrain.at(pos.0, pos.1) == OCEAN { pos = cp; }
                let pr = MONSTER.iter().find(|m| m.0 == kind).unwrap().2;
                let p = self.rng.uniform(pr.0, pr.1) * 1.5;
                let m = self.new_monster(kind, pos, p, None, &[], false, false);
                let t = format!("The gods loose {} upon {}.", self.monsters[m].name, self.realms[kid].name);
                self.god_say(t)
            }
            "smite_town" => { let t: usize = get(a, "town")?; self.destroy(t); let tx = format!("Fire falls on {}; nothing is left of it.", self.towns[t].name); self.god_say(tx) }
            "send_plague" => {
                let (kid, great): (usize, bool) = (get(a, "kid")?, opt(a, "great")?.unwrap_or(true));
                let towns = self.alive_towns_of(kid);
                let Some(&src) = towns.iter().max_by(|&&x, &&z| self.towns[x].pop.total_cmp(&self.towns[z].pop)) else { return Ok("No towns there.".into()) };
                self.epidemics.push(Epidemic::new(format!("the Gods' {}", if great { "Scourge" } else { "Fever" }), crate::disease::KINDS[crate::disease::PLAGUE].name, y,
                    if great { 0.5 } else { 0.15 }, if great { 0.75 } else { 0.4 }, great, src, 0.3));
                let t = format!("A plague is sent upon {}, starting in {}.", self.realms[kid].name, self.towns[src].name);
                self.god_say(t)
            }
            "set_harvest" => {
                let (kid, mult, years): (usize, f64, i64) = (get(a, "kid")?, get(a, "mult")?, opt(a, "years")?.unwrap_or(3));
                self.god_harvest.retain(|g| g.0 != kid);
                self.god_harvest.push((kid, mult, y + years));
                let t = format!("The gods send {} upon {} for {years} years.", if mult > 1.0 { "a blessed harvest" } else { "famine" }, self.realms[kid].name);
                self.god_say(t)
            }
            "grant_gold" => {
                let (kid, amount): (usize, f64) = (get(a, "kid")?, get(a, "amount")?);
                self.realms[kid].gold += amount;
                self.books.push((kid, "divine gift", amount, "gold from the gods".into(), NONE));
                let t = format!("{} gold appears in the treasury of {}.", crate::economy::thousands(amount), self.realms[kid].name);
                self.god_say(t)
            }
            "declare_war" => {
                let (x, z): (usize, usize) = (get(a, "a")?, get(a, "b")?);
                self.two_standing_realms(x, z)?;
                // the declaration is made in the ruler's name (start_war reads them): an empty throne declares nothing
                if self.realms[x].ruler == NONE { return Err(format!("{} has no ruler to declare a war", self.realms[x].name)); }
                self.god_war(x, z);
                let t = format!("The gods set {} against {}.", self.realms[x].name, self.realms[z].name);
                self.god_say(t)
            }
            "impose_peace" => {
                let (x, z): (usize, usize) = (get(a, "a")?, get(a, "b")?);
                self.two_standing_realms(x, z)?;
                self.god_peace(x, z);
                let t = format!("The gods impose peace between {} and {}.", self.realms[x].name, self.realms[z].name);
                self.god_say(t)
            }
            "change_government" => {
                let (kid, gov): (usize, String) = (get(a, "kid")?, get(a, "gov")?);
                self.change_gov(kid, &gov, "By the will of the gods");
                format!("{} is under {gov} rule.", self.realms[kid].name)
            }
            "raise_era" => {
                let cu: usize = get(a, "culture")?;
                let era = self.cultures[cu].era;
                if era >= ERAS.len() - 1 { return Ok("That people already stands at the last era.".into()); }
                for i in INNOVATIONS.iter().filter(|i| i.era == era) { if self.cultures[cu].innovations.insert(i.name) { self.cultures[cu].learned.push((i.name, y)); } }
                self.cultures[cu].era += 1;
                let t = format!("The gods teach the {}; they enter the {} age.", PEOPLES[cu], ERAS[era + 1]);
                self.god_say(t)
            }
            "golden_age" => { let cu: usize = get(a, "culture")?; self.cultures[cu].golden = y + 40; self.god_say(format!("A golden age is granted to the {}.", PEOPLES[cu])) }
            "break_realm" => {
                let (kid, lid): (usize, i32) = (get(a, "kid")?, get(a, "lid")?);
                let cap = self.capital_of(kid);
                let cd = if cap != NONE { self.towns[cap].duchy } else { None };
                let mut dks: Vec<DKey> = self.alive_towns_of(kid).into_iter().filter(|&t| self.towns[t].landmass == lid).filter_map(|t| self.towns[t].duchy).filter(|d| Some(*d) != cd).collect();
                dks.sort(); dks.dedup();
                if dks.is_empty() { return Ok("Nothing there to break away.".into()); }
                let leader = dks.iter().filter_map(|d| self.duchies.get(d)).map(|d| d.holder).filter(|&h| h != NONE).max_by(|&x, &z| self.chars[x].renown.total_cmp(&self.chars[z].renown));
                let leader = match leader { Some(l) => l, None => self.make_character(kid, y - 35, None, NONE, NONE, NONE) };
                // the gods are not held to the world's most realms (`Limits::max_realms`): they may break a realm past it
                self.secede(kid, &dks, leader, 0, "god");
                let t = format!("The gods tear {} from {}.", self.map.lands[lid as usize].name, self.realms[kid].name);
                self.god_say(t)
            }
            "curse_house" => { let h: usize = get(a, "hid")?; self.curse_house(h, "the gods", "divine displeasure"); format!("{} is cursed.", self.houses[h].name) }
            "name_concord" => {
                let c: usize = get(a, "c")?;
                if self.chars[c].element.is_none() { self.chars[c].element = Some(ELEMENTS[0]); self.chars[c].tongues = vec![(0, 25.0)]; }
                self.chars[c].concord = true;
                self.concord = c;
                let e = ELEMENTS.iter().position(|x| Some(*x) == self.chars[c].element).unwrap_or(0);
                let born = self.chars[c].born;
                self.concord_line.push(crate::tongues::ConcordLife { id: c, born, element: e, need: "the gods' choosing".into(), revealed: None, died: None, deeds: vec![] });
                let t = format!("The gods name {} the Concord.", self.full(c));
                self.god_say(t)
            }
            // the markets (`trade.rs`): the player's verbs for the loop of the trade design, cut a road and watch the price
            // answer. Each lasts to a year and is read by the markets' year.
            "embargo" => {
                let (x, z, years): (usize, usize, i64) = (get(a, "realm")?, get(a, "on")?, opt(a, "years")?.unwrap_or(10));
                if x == z { return Err("an embargo is laid between two realms".into()); }
                for k in [x, z] { if self.realms[k].extinct { return Err(format!("{} is no more", self.realms[k].name)); } }
                let cut = self.roads_cut(x, z);
                // one embargo between two realms: a new one replaces the old, and those run out are dropped
                for (k, other) in [(x, z), (z, x)] { self.realms[k].mods.retain(|m| m.0 != "embargo" || (m.2 >= y && m.1 as usize != other)); }
                self.realms[x].mods.push(("embargo", z as f64, y + years));
                let t = format!("The gods forbid all trade between {} and {} for {}: no load may pass from the one to the other.{cut}",
                                self.realms[x].name, self.realms[z].name, crate::prose::count_words(years, "year"));
                self.god_say(t)
            }
            "close_road" => {
                let (t, years): (usize, i64) = (get(a, "town")?, opt(a, "years")?.unwrap_or(5));
                self.standing_town(t)?;
                let cut = self.lanes_cut(&|p, q| p == t || q == t, false);
                self.trade.closed.retain(|c| c.0 != t);
                self.trade.closed.push((t, y + years));
                let tx = format!("A curse falls on the roads{} of {}: nothing comes or goes for {}.{cut}", if self.towns[t].port { " and the harbour" } else { "" },
                                 self.towns[t].name, crate::prose::count_words(years, "year"));
                self.god_say(tx)
            }
            "glut" => {
                let (t, good, loads): (usize, String, f64) = (get(a, "town")?, get(a, "good")?, get(a, "loads")?);
                let g = Self::good_named(&good)?;
                self.standing_town(t)?;
                let Ok(i) = self.trade.markets.binary_search_by(|m| m.town.cmp(&t)) else { return Err(format!("{} has no market yet", self.towns[t].name)) };
                // the one place goods are made from nothing: booked as the gods' gift, so the markets' books still balance
                self.trade.markets[i].stock.0[g] += loads;
                self.trade.given.0[g] += loads;
                let tx = format!("{} loads of {good} appear in the market of {}, a gift of the gods.", crate::economy::thousands(loads), self.towns[t].name);
                self.god_say(tx)
            }
            "blight" => {
                let (good, years): (String, i64) = (get(a, "good")?, opt(a, "years")?.unwrap_or(5));
                let g = Self::good_named(&good)?;
                let (land, sea, place) = match (opt::<i32>(a, "lid")?, opt::<i32>(a, "sea")?) {
                    (Some(l), None) => (l, -1, self.land_name(l)),
                    (None, Some(s)) => (-1, s, format!("the shores of {}", self.sea_named(s))),
                    _ => return Err("a blight falls on one land (lid) or one sea (sea)".into()),
                };
                self.trade.blights.retain(|b| !(b.good as usize == g && b.land == land && b.sea == sea));
                self.trade.blights.push(crate::trade::Blight { good: g as u8, land, sea, until: y + years });
                let t = format!("A blight falls on the {good} of {place} for {}: half as much comes to market.", crate::prose::count_words(years, "year"));
                self.god_say(t)
            }
            "god_note" => { let t: String = get(a, "text")?; self.god_say(t) }
            "track" => {
                let (c, on): (usize, bool) = (get(a, "c")?, get(a, "on")?);
                if on { self.begin_life_log(c); } else { self.chars[c].tracked = false; }
                format!("{} {} tracked.", self.full(c), if on { "is now" } else { "is no longer" })
            }
            "create_stronghold" => {
                let name: String = get(a, "name")?;
                let realm: usize = get(a, "realm")?;
                if realm >= self.realms.len() || self.realms[realm].extinct { return Err("realm does not stand".into()); }
                let town = opt::<usize>(a, "town")?.unwrap_or(self.capital_of(realm));
                if town >= self.towns.len() || !self.towns[town].alive { return Err("town does not stand".into()); }
                let master = opt::<usize>(a, "master")?.unwrap_or(NONE);
                let defense: f64 = opt::<f64>(a, "defense")?.unwrap_or(100.0);
                let garrison: f64 = opt::<f64>(a, "garrison")?.unwrap_or(500.0);
                let npc_count: u32 = opt::<u32>(a, "npc_count")?.unwrap_or(100);
                let lore: String = opt::<String>(a, "lore")?.unwrap_or_default();
                let fame: f64 = opt::<f64>(a, "fame")?.unwrap_or(0.0);
                let pos = self.towns[town].pos;
                let mut sh = crate::people::Stronghold::new(name.clone(), realm, town, pos, y);
                sh.master = master;
                sh.defense = defense;
                sh.garrison = garrison;
                sh.npc_count = npc_count;
                sh.lore = lore;
                sh.fame = fame;
                if let Some(floors) = opt::<Vec<serde_json::Value>>(a, "floors")? {
                    for fv in floors {
                        let fname = fv.get("name").and_then(|n| n.as_str()).unwrap_or("unnamed floor").to_string();
                        let fdesc = fv.get("desc").and_then(|d| d.as_str()).unwrap_or("").to_string();
                        let fguardian = fv.get("guardian").and_then(|g| g.as_u64()).unwrap_or(NONE as u64) as usize;
                        let fdefense = fv.get("defense").and_then(|d| d.as_f64()).unwrap_or(10.0);
                        let ftrap = fv.get("trap_power").and_then(|t| t.as_f64()).unwrap_or(5.0);
                        sh.floors.push(crate::people::StrongholdFloor { name: fname, desc: fdesc, guardian: fguardian, defense: fdefense, trap_power: ftrap });
                    }
                }
                if let Some(history) = opt::<Vec<(i64, String)>>(a, "history")? {
                    sh.history = history;
                }
                if let Some(items) = opt::<Vec<serde_json::Value>>(a, "treasury_items")? {
                    for iv in items.into_iter() {
                        let iname = iv.get("name").and_then(|n| n.as_str()).ok_or("each treasury item needs a name")?.to_string();
                        let irarity = iv.get("rarity").and_then(|r| r.as_u64()).unwrap_or(5) as usize;
                        let mut it = Item::new(iname, irarity.min(6), y, "another world".into());
                        it.bonus = RARITY_BONUS[irarity.min(6)];
                        if let Some(k) = iv.get("kind").and_then(|k| k.as_str()) { match k { "weapon" | "armor" | "relic" => it.kind = match k { "weapon" => "weapon", "armor" => "armor", _ => "relic" }, _ => {} } }
                        if let Some(d) = iv.get("desc").and_then(|d| d.as_str()) { it.desc = Some(d.to_string()); }
                        if let Some(sp) = iv.get("special").and_then(|s| s.as_str()) { for &(_, key, _) in &WORLDFORGED { if key == sp { it.special = Some(key); break; } } }
                        let id = self.new_item(it);
                        sh.treasury.push(id);
                    }
                }
                let idx = self.strongholds.len();
                self.strongholds.push(sh);
                let t = format!("The stronghold **{}** rises at {} — {} floors, {} NPC defenders, defense rating {:.0}.", name, self.towns[town].name, self.strongholds[idx].floors.len(), npc_count, self.strongholds[idx].total_defense());
                self.god_say(t)
            }
            _ => return Err(format!("unknown act {act}")),
        })
    }
}
