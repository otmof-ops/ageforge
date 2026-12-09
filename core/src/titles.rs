//! Titles, vassals, factions and the birth of new realms (titles.py), with partition of tribal inheritances and
//! the union of two crowns on one head (dynasty.partition, dynasty.unite_crowns, civics.absorb).

use crate::people::*;
use crate::state::State;
use crate::tables::*;

const DUCHY: i32 = 24;
const KTITLE: i32 = 72;
const PARTITION: [f64; 4] = [0.35, 0.35, 0.35, 1.0];
/// A duke who would join a liberty faction is this much bolder for each town the realm lost this reign, up to
/// `LIBERTY_BOLD_TOWNS` towns (rules 26): a crown beaten abroad is feared less at home.
const LIBERTY_BOLD_PER_TOWN: f64 = 5.0;
const LIBERTY_BOLD_TOWNS: u32 = 5;

// Duchies as titles (rules 42, #76 phase 1): lands by right and a seat, a law of succession, holders through time,
// what the holder owes the crown and the privileges the crown grants, its people, and de jure drift
// (`research/2026-12-09-claims-and-duchies/`).
/// The laws of succession a duchy may have: the eldest son's line, then the daughters' where women inherit (the Golden
/// Bull's "the first born son shall succeed", 1356); the same, with the holder's lordships shared among the sons (the
/// Frankish custom of Verdun, 843; gavelkind in Kent); the eldest of the house; the one the great choose; the ablest of
/// the house's men (Gaelic tanistry).
pub const LAWS: [&str; 5] = ["primogeniture", "partible", "seniority", "elective", "tanistry"];
/// Each people's custom, until cultures have customs of their own (#76 phase 3): the law of the lands they hold, and
/// whether women inherit under it (after their brothers) and pass claims on. Design: humans as England, elves by the
/// eldest, dwarves as the Franks and the Salic law, orcs as the Gaelic kin.
pub const CUSTOM: [(&str, bool); 4] = [("primogeniture", true), ("seniority", true), ("partible", false), ("tanistry", false)];
/// How a holder came by a duchy (`Tenure::how`), and how their tenure ended (`Tenure::end`).
pub const GAINED: [&str; 4] = ["granted", "inherited", "held by the crown", "the house's by long holding"];
pub const G_GRANTED: u8 = 0;
pub const G_INHERITED: u8 = 1;
pub const G_CROWN: u8 = 2;
pub const G_HOUSE: u8 = 3;
pub const ENDED: [&str; 7] = ["died", "revoked", "parted from it", "bought out", "taken by the crown", "crowned", "gathered back"];
pub const E_DIED: u8 = 0;
pub const E_REVOKED: u8 = 1;
pub const E_PARTED: u8 = 2;
pub const E_BOUGHT: u8 = 3;
pub const E_CROWN: u8 = 4;
pub const E_CROWNED: u8 = 5;
pub const E_GATHERED: u8 = 6;
/// The privileges a duchy holds by charter (`Duchy::privileges`): exemption from a share of the crown's taxes, its
/// own courts (the palatines', where "the king's writs did not run"), and markets and fairs for its towns.
pub const EXEMPT: u8 = 1;
pub const COURTS: u8 = 2;
pub const MARKET: u8 = 4;
/// What an exemption and its own courts keep from the crown, as shares of the duchy's taxes: a quarter more of its
/// taxes, and the profits of justice, a tenth. With a charter's floor of autonomy (`war::CHARTER_FLOOR`) a chartered
/// duchy keeps "the most of its own taxes". Design.
pub const EXEMPT_TAX: f64 = 0.25;
pub const COURTS_TAX: f64 = 0.1;
/// A market charter is worth one market's trade to each of its towns (`economy.rs`: a market raises the value of the
/// town's trade work by this share), and costs the towns `MARKET_FEE` years of what the crown takes from them: "5 marks
/// for a charter" (Gazetteer of Markets and Fairs). A crown grants one on these odds a year, twice as readily with an
/// agenda of trade or in need of gold.
pub const MARKET_TRADE: f64 = 0.08;
pub const MARKET_FEE: f64 = 1.0;
pub const MARKET_ODDS: f64 = 0.03;
/// What a duke thinks the less of a crown when the people or the faith of their duchy is not the crown's.
pub const APART: f64 = 10.0;
/// Years of possession that make a right: the general prescription of Roman law from 424 (30 years). A claim by holding
/// is strong after it (`claims.rs`), and a house that has held a duchy this long keeps it when the holder's own line
/// fails (`house_heir`).
pub const PRESCRIPTION: i64 = 30;
/// The years one crown holds a duchy that lies in another kingdom title by right before it belongs to that crown's
/// kingdom title: a century, the canon law's longest prescription (against the Roman Church).
pub const DRIFT_YEARS: i64 = 100;
/// What a vassal duke adds to their weight for a seat on the council: the great owed counsel and were summoned to give
/// it (Magna Carta, clause 14).
pub const COUNSEL: f64 = 2.0;

/// The law a people's custom gives the lands they hold (`CUSTOM`): a theocracy's or a republic's are elective, as the
/// prince-bishoprics were.
pub fn custom_of(people: usize, gov: &str) -> (&'static str, bool) {
    let c = CUSTOM[people.min(3)];
    if matches!(gov, "theocracy" | "republic") { ("elective", c.1) } else { c }
}

pub fn style(people: usize, rank: &str, place: &str) -> String {
    let f = match rank {
        "empire" => ["the Empire of {}", "the High Court of {}", "the Deep Empire of {}", "the Great Horde of {}"][people],
        "kingdom" => REALM_STYLE[people],
        "hegemony" => "the Hegemony of {}",
        _ => ["the Duchy of {}", "the Elven March of {}", "the Hold of {}", "the Warband of {}"][people],
    };
    f.replace("{}", place)
}

pub fn style_for(people: usize, gov: &str, rank: &str, place: &str) -> String {
    match (gov, rank) {
        ("republic", _) => format!("the Republic of {place}"),
        ("theocracy", _) => format!("the Holy See of {place}"),
        (_, "tribe") => ["the {} Tribe", "the Kin of {}", "the {} Clans", "the {} Warband"][people].replace("{}", place),
        (_, "chiefdom") => format!("the Chiefdom of {place}"),
        _ => style(people, rank, place),
    }
}

/// What the ruler of a realm is called (rules 22): the realm's government, rank and people, as `style_for` names the
/// realm, in the ruler's own sex. The kingdom row is the old table (`RULER_TITLE_M/F`); each people keeps its own
/// voice up to empire and down to tribe, and a style every people shares (chiefdom, hegemony, republic, see) has one
/// title for all. Orcs use one form for both sexes, as Warchief always did.
pub fn ruler_title(people: usize, gov: &str, rank: &str, female: bool) -> &'static str {
    let p = people.min(3);
    let pair: (&'static str, &'static str) = match (gov, rank) {
        ("republic", _) => ("Consul", "Consul"),
        ("theocracy", _) => ("Pontiff", "Pontiff"),
        (_, "tribe") => [("Chieftain", "Chieftainess"), ("Elder", "Elder"), ("Clan-Father", "Clan-Mother"), ("Chieftain", "Chieftain")][p],
        (_, "chiefdom") => ("Chief", "Chief"),
        (_, "duchy") => [("Duke", "Duchess"), ("Marchlord", "Marchlady"), ("Thane", "Thane"), ("Warlord", "Warlord")][p],
        (_, "empire") => [("Emperor", "Empress"), ("Elf-Emperor", "Elf-Empress"), ("Under-Emperor", "Under-Empress"), ("Overlord", "Overlord")][p],
        (_, "hegemony") => ("Hegemon", "Hegemon"),
        _ => (RULER_TITLE_M[p], RULER_TITLE_F[p]),
    };
    if female { pair.1 } else { pair.0 }
}

/// The title of a realm's ruler as the world names it now. Three names are given outside `style_for`, whatever the
/// realm's government, and the title follows the name the realm carries: the dominion of the dark (`legends.rs`,
/// its rank kept underneath), the Great Empire of a continent and the Hegemony (`war.rs`). Every other realm's
/// ruler is styled by its rank and government.
pub fn realm_ruler_title(realm: &crate::people::Realm, female: bool) -> &'static str {
    let n = realm.name.as_str();
    if n.starts_with("the Dominion of ") { return if female { "Dark Lady" } else { "Dark Lord" }; }
    if n.starts_with("the Great Empire of ") { return ruler_title(realm.people, "", "empire", female); }
    if n.starts_with("the Hegemony of ") { return ruler_title(realm.people, "", "hegemony", female); }
    ruler_title(realm.people, realm.gov, realm.rank, female)
}

impl State {
    /// How a ruler is styled: by the realm they rule (or last ruled), not by their own people. Every chronicle line
    /// and every book names a ruler through this.
    pub fn title_of(&self, cid: usize) -> &'static str {
        let c = &self.chars[cid];
        match c.ruled {
            Some((k, _, _)) if k < self.realms.len() => realm_ruler_title(&self.realms[k], c.female),
            _ => if c.female { RULER_TITLE_F[c.people.min(3)] } else { RULER_TITLE_M[c.people.min(3)] },
        }
    }

    pub fn capital_of(&self, k: usize) -> usize {
        let walk = || self.towns.iter().find(|t| t.alive && t.realm == k && t.capital).map(|t| t.id).unwrap_or(NONE);
        if self.realm_towns_partial { return walk(); }
        let out = self.realm_towns.get(k).and_then(|v| v.iter().map(|&t| &self.towns[t]).find(|t| t.alive && t.realm == k && t.capital)).map(|t| t.id).unwrap_or(NONE);
        debug_assert_eq!(out, walk(), "the towns-by-realm index missed a change of realm");
        out
    }

    pub fn land_name(&self, l: i32) -> String {
        if l >= 0 { self.map.lands[l as usize].name.clone() } else { "the open sea".into() }
    }

    /// Who gets what a person leaves (governance.heir_of): the eldest child of their people, the spouse, the
    /// eldest of the house.
    pub fn heir_of(&self, c: usize) -> usize {
        let cc = &self.chars[c];
        let mut kids: Vec<usize> = cc.children.iter().copied().filter(|&i| self.chars[i].alive && self.chars[i].people == cc.people).collect();
        kids.sort_by_key(|&i| self.chars[i].born);
        if let Some(&k) = kids.first() { return k; }
        if cc.spouse != NONE && self.chars[cc.spouse].alive { return cc.spouse; }
        if cc.house != NONE {
            return self.living.iter().map(|&i| &self.chars[i]).filter(|x| x.alive && x.house == cc.house).min_by_key(|x| x.born).map(|x| x.id).unwrap_or(NONE);
        }
        NONE
    }

    pub fn ensure_titles(&mut self) {
        for t in 0..self.towns.len() {
            if !self.towns[t].alive { continue; }
            let (l, r, c) = (self.towns[t].landmass, self.towns[t].pos.0 as i32, self.towns[t].pos.1 as i32);
            let dk = (l, r / DUCHY, c / DUCHY);
            let kt = (l, r / KTITLE, c / KTITLE);
            if !self.duchies.contains_key(&dk) {
                let name = format!("the Duchy of {}", self.towns[t].name);
                // the town it is named for is its seat, and its law is the custom of that town's people
                let (people, k) = (self.towns[t].culture, self.towns[t].realm);
                let (law, women) = custom_of(people, if k < self.realms.len() { self.realms[k].gov } else { "" });
                let faith = if k < self.realms.len() { self.realms[k].faith } else { people };
                self.duchies.insert(dk, Duchy { name, holder: NONE, kt, since: self.year, land: l, ctrl: NONE, autonomy: 0.0, charter: NONE, reunited: -99,
                                                seat: t, law, women, holders: vec![], privileges: 0, drift: (NONE, 0), people, faith });
            }
            if !self.ktitles.contains_key(&kt) {
                let small = l >= 0 && self.map.lands[l as usize].size < 3000;
                let name = if small { format!("the Kingdom of {}", self.land_name(l)) } else { format!("the Kingdom of {}", self.towns[t].name) };
                self.ktitles.insert(kt, KTitle { name, ctrl: NONE });
            }
            self.towns[t].duchy = Some(dk);
        }
    }

    /// Who controls each duchy (most of its towns) and each kingdom title (most of its duchies), this year.
    pub fn control(&mut self) {
        let mut counts: std::collections::BTreeMap<DKey, Vec<(usize, u32)>> = Default::default();
        for t in self.towns.iter().filter(|t| t.alive) {
            let v = counts.entry(t.duchy.unwrap()).or_default();
            match v.iter_mut().find(|x| x.0 == t.realm) { Some(x) => x.1 += 1, None => v.push((t.realm, 1)) }
        }
        let mut kc: std::collections::BTreeMap<DKey, Vec<(usize, u32)>> = Default::default();
        for (dk, d) in self.duchies.iter_mut() {
            d.ctrl = counts.get(dk).and_then(|c| c.iter().max_by_key(|x| x.1).map(|x| x.0)).unwrap_or(NONE);
            if d.ctrl != NONE {
                let v = kc.entry(d.kt).or_default();
                match v.iter_mut().find(|x| x.0 == d.ctrl) { Some(x) => x.1 += 1, None => v.push((d.ctrl, 1)) }
            }
        }
        for (kt, kd) in self.ktitles.iter_mut() {
            kd.ctrl = kc.get(kt).and_then(|c| c.iter().max_by_key(|x| x.1).map(|x| x.0)).unwrap_or(NONE);
        }
    }

    /// A realm's rank follows the kingdom titles it holds.
    pub fn rank_names(&mut self) {
        let mut held = vec![0u32; self.realms.len()];
        for kd in self.ktitles.values() { if kd.ctrl != NONE { held[kd.ctrl] += 1; } }
        for k in 0..self.realms.len() {
            if self.realms[k].extinct { continue; }
            let n = held[k];
            let rank = if n >= 3 { "empire" } else if n >= 1 { "kingdom" } else { "duchy" };
            if rank == self.realms[k].rank { continue; }
            let cap = self.capital_of(k);
            if self.realms[k].place.is_empty() { self.realms[k].place = if cap != NONE { self.towns[cap].name.clone() } else { self.realms[k].short.clone() }; }
            let old = self.realms[k].name.clone();
            // a republic or a see keeps its own name whatever its rank (it was "the Kingdom of" once it held a crown)
            let new = style_for(self.realms[k].people, self.realms[k].gov, rank, &self.realms[k].place);
            let was = self.realms[k].rank;
            let r = self.realms[k].ruler;
            // the ruler's title before and after, told where it changes (rules 22)
            let fem = r != NONE && self.chars[r].female;
            let t0 = realm_ruler_title(&self.realms[k], fem);
            self.realms[k].name = new.clone();
            self.realms[k].rank = rank;
            let t1 = realm_ruler_title(&self.realms[k], fem);
            let styled = if r != NONE && t0 != t1 { format!(", and its {t0} is styled {t1}") } else { String::new() };
            if rank == "empire" {
                self.say("politics", format!("**An empire.** Holding {n} kingdom titles, {old} proclaims itself {new}{styled}."), false);
            } else if was == "empire" {
                self.say("politics", format!("{old} has lost its kingdoms; it is {new} now{styled}."), false);
            } else if rank == "kingdom" && was == "duchy" {
                self.say("politics", format!("{old} raises itself to a kingdom: {new}{styled}."), true);
            } else if was == "kingdom" {
                // the fall from a kingdom was not told (rules 22): its ruler's title changes with it
                self.say("politics", format!("{old} holds no kingdom title now; it is {new}{styled}."), true);
            }
        }
    }

    /// Duchy `dk` passes to `who` (NONE: it falls vacant), who came by it as `how` (`GAINED`), and the tenure of
    /// whoever held it ends as `end` (`ENDED`). Every change of a duchy's holder comes through here, so its holders
    /// through time and each holder's own list of duchies stay in step with it; the crown holds its seat's duchy as its
    /// own (`G_CROWN`) without counting it among the ruler's duchies. Draws nothing.
    pub fn hold_duchy(&mut self, dk: DKey, who: usize, how: u8, end: u8) {
        let y = self.year;
        let Some(d) = self.duchies.get_mut(&dk) else { return };
        let old = d.holder;
        if old == who { return; }
        if let Some(t) = d.holders.last_mut().filter(|t| t.to.is_none()) { t.to = Some(y); t.end = end; }
        d.holder = who;
        if who != NONE { d.holders.push(Tenure { who, from: y, to: None, how, end: 0 }); }
        if old != NONE && self.chars.has(old) { self.chars[old].duchies.retain(|&x| x != dk); }
        if who != NONE && how != G_CROWN && !self.chars[who].duchies.contains(&dk) { self.chars[who].duchies.push(dk); }
    }

    /// How the tenure of `h`, holder of duchy `dk` of realm `k`, ends when another takes it: they died; a crown that held
    /// it as its seat parted from it; they were crowned (they rule now); they are no longer of the realm that holds it;
    /// or the crown takes it for its own.
    fn end_of(&self, dk: DKey, h: usize, k: usize) -> u8 {
        let crown = self.duchies.get(&dk).and_then(|d| d.holders.last()).is_some_and(|t| t.to.is_none() && t.how == G_CROWN);
        if h == NONE || !self.chars.has(h) || !self.chars[h].alive { E_DIED }
        else if crown { E_PARTED }
        else if self.chars[h].ruled.is_some_and(|r| r.2.is_none()) { E_CROWNED }
        else if self.chars[h].realm != k { E_PARTED } else { E_CROWN }
    }

    fn grant_duchies(&mut self) {
        let y = self.year;
        let keys: Vec<DKey> = self.duchies.keys().copied().collect();
        for k in 0..self.realms.len() {
            if !self.active(k) { continue; }
            let r = self.realms[k].ruler;
            let cap = self.capital_of(k);
            let cap_duchy = if cap != NONE { self.towns[cap].duchy } else { None };
            for &dk in &keys {
                if self.duchies[&dk].ctrl != k { continue; }
                let h = self.duchies[&dk].holder;
                if Some(dk) == cap_duchy { let e = self.end_of(dk, h, k); self.hold_duchy(dk, r, G_CROWN, e); continue; }
                if h != NONE && self.chars[h].alive && self.chars[h].realm == k && h != r {
                    // one who held it as a crown and rules no more holds it as a duke now, and counts it
                    if !self.chars[h].duchies.contains(&dk) { self.chars[h].duchies.push(dk); }
                    continue;
                }
                if h != NONE && !self.chars[h].alive {
                    // the dead holder's heir by the duchy's law; failing one, a house that has held it long keeps it (rules 42)
                    let heir = self.duchy_heir(h, dk, k);
                    if heir != NONE { self.give_duchy(heir, dk, k, G_INHERITED); continue; }
                    let kin = self.house_heir(h, dk, k);
                    if kin != NONE { self.give_duchy(kin, dk, k, G_HOUSE); continue; }
                }
                let cands: Vec<usize> = self.living.iter().map(|&i| &self.chars[i]).filter(|c| c.alive && c.realm == k && c.adult(y) && c.id != r && !c.undead
                    && c.disgraced_until <= y && c.duchies.len() < 2 && (c.house != NONE || c.renown >= 200.0)).map(|c| c.id).collect();
                if cands.is_empty() { let e = self.end_of(dk, h, k); self.hold_duchy(dk, NONE, 0, e); continue; }
                // the lord of its seat first (rules 42), then the lords of its other towns, then anyone deserving
                let seat = self.duchies[&dk].seat;
                let seat_lord = if seat < self.towns.len() && self.towns[seat].alive && self.towns[seat].duchy == Some(dk) { self.towns[seat].lord } else { NONE };
                let near: Vec<usize> = if seat_lord != NONE && cands.contains(&seat_lord) { vec![seat_lord] } else {
                    cands.iter().copied().filter(|&c| self.chars[c].lordships.iter().any(|&s| self.towns[s].alive && self.towns[s].duchy == Some(dk))).collect()
                };
                let pool = if near.is_empty() { cands } else { near };
                let rh = self.chars[r].house;
                let mut best = (f64::MIN, NONE);
                for c in pool {
                    let cc = &self.chars[c];
                    let s = cc.renown / 50.0 + if cc.house != NONE { self.houses[cc.house].prestige / 200.0 } else { 0.0 }
                        + if cc.house == rh { 8.0 } else { 0.0 } + self.rng.random() * 5.0;
                    if s > best.0 { best = (s, c); }
                }
                self.give_duchy(best.1, dk, k, G_GRANTED);
            }
        }
    }

    /// Who takes duchy `dk` of realm `k` from its dead holder `h` by its law (`heir_by_law`): of the realm, living, and
    /// not its ruler. NONE when the law finds no one. Reads the world and draws nothing.
    pub fn duchy_heir(&self, h: usize, dk: DKey, k: usize) -> usize {
        let Some(d) = self.duchies.get(&dk) else { return NONE };
        let r = self.realms[k].ruler;
        let can = |x: usize| x != NONE && x != h && x != r && self.chars.has(x) && self.chars[x].alive && self.chars[x].realm == k;
        self.heir_by_law(h, d.law, d.women, &can)
    }

    /// Who inherits title land from `c` by a law of succession (`LAWS`), of those `can` takes (#76 phase 1). By
    /// primogeniture (and the partible law, for the title itself) their line of descent: sons before daughters, each in
    /// order of birth, a child's own line before the next child's (`law_line`), then their brothers' and sisters' lines;
    /// where women do not inherit (`!women`) neither a daughter nor anyone through one. By seniority the eldest grown
    /// member of their house; by tanistry its ablest (martial, diplomacy and renown); by election the one the great
    /// would choose (renown and diplomacy). NONE when there is no one. Reads the world and draws nothing.
    pub fn heir_by_law(&self, c: usize, law: &str, women: bool, can: &dyn Fn(usize) -> bool) -> usize {
        let y = self.year;
        let ok = |x: usize| (women || !self.chars[x].female) && can(x);
        let p = self.chars[c].people;
        match law {
            "seniority" | "tanistry" | "elective" => {
                let h = self.chars[c].house;
                if h == NONE { return NONE; }
                let kin = self.living.iter().copied().filter(|&x| self.chars[x].alive && self.chars[x].house == h && self.chars[x].adult(y) && ok(x));
                let able = |x: usize| { let cc = &self.chars[x]; cc.attr(1, y) + cc.attr(0, y) + cc.renown / 50.0 };
                let esteem = |x: usize| { let cc = &self.chars[x]; cc.renown / 20.0 + cc.attr(0, y) };
                match law {
                    "seniority" => kin.min_by_key(|&x| (self.chars[x].born, x)),
                    "tanistry" => kin.max_by(|&a, &b| able(a).total_cmp(&able(b)).then(b.cmp(&a))),
                    _ => kin.max_by(|&a, &b| esteem(a).total_cmp(&esteem(b)).then(b.cmp(&a))),
                }.unwrap_or(NONE)
            }
            _ => {
                let got = self.law_line(c, NONE, p, women, &ok, 4);
                if got != NONE { return got; }
                for parent in [self.chars[c].father, self.chars[c].mother] {
                    if parent == NONE || !self.chars.has(parent) || (!women && self.chars[parent].female) { continue; }
                    let got = self.law_line(parent, c, p, women, &ok, 3);
                    if got != NONE { return got; }
                }
                NONE
            }
        }
    }

    /// The first of `c`'s descendants of people `p`, down `depth` generations, whom `ok` takes: the sons in order of
    /// birth, each before their own line, then the daughters where women inherit; passing over `skip` and their line,
    /// and under an agnatic law never down a daughter's line. Draws nothing.
    fn law_line(&self, c: usize, skip: usize, p: usize, women: bool, ok: &dyn Fn(usize) -> bool, depth: u32) -> usize {
        if depth == 0 { return NONE; }
        let mut kids: Vec<usize> = self.chars[c].children.iter().copied()
            .filter(|&x| x != skip && self.chars.has(x) && self.chars[x].people == p && (women || !self.chars[x].female)).collect();
        kids.sort_by_key(|&x| (self.chars[x].female, self.chars[x].born, x));
        for kid in kids {
            if ok(kid) { return kid; }
            let got = self.law_line(kid, skip, p, women, ok, depth - 1);
            if got != NONE { return got; }
        }
        NONE
    }

    /// How many years the house of a duchy's last holder has held it without a break, to the end of that holder's
    /// tenure (or to this year while it lasts). 0 for a duchy no one of a house has held. Draws nothing.
    pub fn house_tenure(&self, dk: DKey) -> i64 {
        let Some(last) = self.duchies.get(&dk).and_then(|d| d.holders.last()) else { return 0 };
        let house = |c: usize| self.chars.get(c).map(|x| x.house).unwrap_or(NONE);
        let h = house(last.who);
        if h == NONE { return 0; }
        let mut from = last.from;
        for t in self.duchies[&dk].holders.iter().rev().skip(1) {
            if t.to != Some(from) || house(t.who) != h { break; }
            from = t.from;
        }
        last.to.unwrap_or(self.year) - from
    }

    /// When a duchy's dead holder `h` leaves no heir by its law, but their house has held it for `PRESCRIPTION` years or
    /// more: the eldest grown member of the house in realm `k` (a man, where women do not inherit), not its ruler, who
    /// holds fewer than two duchies. Long holding had made it the house's by right. NONE otherwise. Draws nothing.
    fn house_heir(&self, h: usize, dk: DKey, k: usize) -> usize {
        let house = self.chars[h].house;
        if house == NONE || self.house_tenure(dk) < PRESCRIPTION { return NONE; }
        let (y, r, women) = (self.year, self.realms[k].ruler, self.duchies[&dk].women);
        self.living.iter().copied().filter(|&x| { let c = &self.chars[x];
            c.alive && x != r && x != h && c.house == house && c.realm == k && c.adult(y) && !c.undead && (women || !c.female) && c.duchies.len() < 2 })
            .min_by_key(|&x| (self.chars[x].born, x)).unwrap_or(NONE)
    }

    pub fn give_duchy_of(&mut self, c: usize, dk: DKey, k: usize) { self.give_duchy(c, dk, k, G_GRANTED); }

    fn give_duchy(&mut self, c: usize, dk: DKey, k: usize, how: u8) {
        let inherited = how != G_GRANTED;
        let end = self.end_of(dk, self.duchies[&dk].holder, k);
        self.hold_duchy(dk, c, how, end);
        let gov = self.realms[k].gov;
        let d = self.duchies.get_mut(&dk).unwrap();
        // an heir keeps what their house held; a new grant owes the crown, and keeps a charter (and the privileges it
        // gave) only of this crown (rules 31), and brings the law of the duchy's people (rules 42): the custom went with
        // the land
        if !inherited {
            d.autonomy *= 0.5;
            if d.charter != k { d.charter = NONE; d.privileges &= MARKET; }
            (d.law, d.women) = custom_of(d.people, gov);
        }
        let r = self.realms[k].ruler;
        if !inherited && r != NONE { self.remember(c, r, "granted me a title", 25.0, 0.5); }
        let place = self.duchies[&dk].name.replace("the Duchy of ", "");
        let t = format!("{} of {place} from year {}", if self.chars[c].female { "Duchess" } else { "Duke" }, self.year);
        self.chars[c].titles.push(t);
        if self.chars[c].legitimacy.is_none() { self.chars[c].legitimacy = Some(55.0); }
        // one of no house founds a house of land on the duchy, and a house of one's own gains its prestige (rules 32)
        let houseless = self.chars[c].house == NONE;
        self.hold_land(c, &place, true, if inherited { crate::governance::INHERITED } else { crate::governance::GRANTED });
        if houseless { return; }
        let cc = &self.chars[c];
        if !inherited && cc.house != NONE && r != NONE && self.rng.random() < 0.3 && self.houses[cc.house].founder != c
            && cc.father != NONE && self.houses[cc.house].rulers > 0 {
            let parent = cc.house;
            let name = HOUSE_STYLE[cc.people].replace("{}", &place);
            if self.houses.iter().any(|h| h.name == name) { return; }
            let track = self.houses[parent].track.clone();
            let h = self.new_house(c, Some(place.clone()));
            self.mind_on_branch(parent, h);
            let pname = self.houses[parent].name.clone();
            let full = self.chars[c].name.clone();
            let ttl = if self.chars[c].female { "Duchess" } else { "Duke" };
            let pp = self.houses[parent].prestige;
            let ph = &mut self.houses[h];
            ph.track = track;
            ph.origin = format!("a cadet branch of {pname}, founded in year {} by {full}, {ttl} of {place}", self.year);
            ph.prestige = pp * 0.1;
            ph.landed = Some(self.year);
            let text = format!("{} founds {}, a cadet branch of {pname}.", self.who(c), self.houses[h].name);
            self.say("politics", text, true);
        }
    }

    /// A duke's opinion of their liege: the full opinion, the pull of distance and of their own power.
    fn duke_opinion(&mut self, duke: usize, k: usize, r: usize, dk: DKey) -> f64 {
        if self.chars[duke].op_bias.is_none() { self.chars[duke].op_bias = Some(self.rng.normal(0.0, 10.0)); }
        let d = &self.duchies[&dk];
        let cap = self.capital_of(k);
        let mut op = self.opinion(duke, r) + 15.0;
        if cap != NONE && d.land != self.towns[cap].landmass { op -= 35.0 + 10.0 * ((self.year - d.since) / 100).min(5) as f64; }
        op -= self.duchies.values().filter(|x| x.ctrl == k).count() as f64 / 8.0;
        op -= 2.0 * self.alive_towns_of(k).iter().filter(|&&t| self.towns[t].duchy == Some(dk)).count() as f64;
        // a duke who rules his duchy as his own thinks the less of the crown (rules 31), unless it gave him a charter
        let d = &self.duchies[&dk];
        op -= d.autonomy / 4.0;
        if d.charter == k { op += 15.0; }
        // a duchy whose people or faith is not the crown's is a land apart, and its duke stands the further from the crown
        // (rules 42)
        if d.people != self.realms[k].people || d.faith != self.realms[k].faith { op -= APART; }
        let dc = &self.chars[duke];
        if dc.has_trait("ambitious") { op -= 10.0; }
        if dc.has_trait("content") { op += 10.0; }
        op
    }

    fn factions_year(&mut self) {
        let y = self.year;
        for k in 0..self.realms.len() {
            if !self.active(k) { continue; }
            let r = self.realms[k].ruler;
            if !self.chars[r].adult(y) { continue; }
            let cap = self.capital_of(k);
            if cap == NONE { continue; }
            let cap_land = self.towns[cap].landmass;
            let mut groups: Vec<((&'static str, i32), Vec<(usize, DKey)>)> = vec![];
            // the dukes of the crown's own land and people under a tyrant: a charter would bind the crown for all of
            // them, so those who do not rise for it stand aside, and the crown fights with its own (rules 29)
            let mut aside: Vec<DKey> = vec![];
            let keys: Vec<DKey> = self.duchies.iter().filter(|(_, d)| d.ctrl == k && d.holder != NONE && d.holder != r).map(|(k, _)| *k).collect();
            for dk in keys {
                let duke = self.duchies[&dk].holder;
                if !self.chars[duke].alive || self.chars[duke].realm != k { continue; }
                let op = self.duke_opinion(duke, k, r, dk);
                let land = self.duchies[&dk].land;
                // tribal custom unseats a tyrant rather than binding one (rules 29): no liberty faction, so no charter.
                // A restless duchy seeks independence even on the crown's land and of its people (rules 31); one gathered
                // back lately, or held under a charter the crown keeps, does not
                let other = land != cap_land || self.chars[duke].people != self.chars[r].people;
                let free = self.year - self.duchies[&dk].reunited >= crate::war::REUNION_PEACE
                    && !(self.duchies[&dk].charter == k && self.felt_tyranny(k) < crate::war::CHARTER_BROKEN);
                let key = if (other && free) || self.restless(k, dk) { ("independence", land) }
                          else if self.felt_tyranny(k) >= 40.0 && self.realms[k].gov != "tribal" { ("liberty", -1) } else { ("claimant", -1) };
                if key.0 == "liberty" { aside.push(dk); }
                // defeat emboldens (rules 26): against a tyrant, each town the realm lost this reign makes a duke bolder
                let bold = self.boldness(duke) + if key.0 == "liberty" { LIBERTY_BOLD_PER_TOWN * self.realms[k].lost.min(LIBERTY_BOLD_TOWNS) as f64 } else { 0.0 };
                if self.dread(r) > bold || self.chars[r].hooks.iter().any(|h| h.0 == duke) { continue; }
                let dc = &self.chars[duke];
                let unhappy = dc.happy < -30.0;
                if op >= 0.0 && !(op < 20.0 && (dc.has_trait("ambitious") || unhappy)) && !dc.vendettas.iter().any(|v| v.0 == r) { continue; }
                match groups.iter_mut().find(|g| g.0 == key) { Some(g) => g.1.push((duke, dk)), None => groups.push((key, vec![(duke, dk)])) }
            }
            self.realms[k].factions.clear();
            let keys: Vec<(&str, i32)> = groups.iter().map(|g| g.0).collect();
            self.realms[k].faction_since.retain(|f| keys.contains(&f.0));
            let at_war = self.war[k].iter().any(|&w| w);
            for ((kind, land), members) in groups {
                let dks: Vec<DKey> = members.iter().map(|m| m.1).collect();
                let strength = |t: &Town| t.pop * MARTIAL[t.culture];
                let fp0: f64 = self.towns.iter().filter(|t| t.alive && t.duchy.is_some_and(|d| dks.contains(&d))).map(strength).sum();
                let rest: Vec<usize> = self.alive_towns_of(k).into_iter().filter(|&t| !self.towns[t].duchy.is_some_and(|d| dks.contains(&d))).collect();
                let bm = self.realms[k].battle_mult.min(2.0);
                // restless dukes who are not of the faction stand aside from an independence war (rules 31): their men
                // answer neither side
                let loyal = |t: usize| kind != "independence" || !self.towns[t].duchy.is_some_and(|d| self.restless(k, d));
                let lp = if kind == "independence" {
                    let local: f64 = rest.iter().filter(|&&t| self.towns[t].landmass == land && loyal(t)).map(|&t| strength(&self.towns[t])).sum();
                    let carried: f64 = rest.iter().filter(|&&t| self.towns[t].landmass != land && loyal(t)).map(|&t| strength(&self.towns[t])).sum::<f64>()
                        * (0.05 * (1.0 + self.realms[k].ship_tier as f64) * self.realms[k].warships.max(1.0).sqrt()).min(0.5);
                    (local + carried) * bm
                } else if kind == "liberty" {
                    // a tyrant's side against a charter: the crown's own towns and the dukes of other lands and peoples
                    rest.iter().filter(|&&t| !self.towns[t].duchy.is_some_and(|d| aside.contains(&d))).map(|&t| strength(&self.towns[t])).sum::<f64>() * bm
                } else {
                    rest.iter().map(|&t| strength(&self.towns[t])).sum::<f64>() * bm
                };
                let mut uniq: Vec<usize> = members.iter().map(|m| m.0).collect();
                uniq.sort();
                uniq.dedup();
                let leader = *uniq.iter().max_by(|&&a, &&b| {
                    let s = |c: usize| self.chars[c].renown + self.chars[c].attr(1, y) * 10.0;
                    s(a).total_cmp(&s(b))
                }).unwrap();
                // a war leader worth following, and grievances that harden with the years, both before the ratio; a
                // liberty faction also carries the realm's pressure for reform (rules 29): grievance, money taken, wars
                // and towns lost, the burghers' anger stand behind the dukes, doubling them at `REFORM_AT`
                let since = self.realms[k].faction_since.iter().find(|f| f.0 == (kind, land)).map(|f| f.1).unwrap_or(y);
                // an independence faction's dukes bring the men of duchies they rule as their own (rules 31)
                let auto = if kind == "independence" { dks.iter().map(|d| self.duchies[d].autonomy).sum::<f64>() / dks.len() as f64 / 100.0 } else { 0.0 };
                let fp0 = fp0 * (1.0 + self.chars[leader].attr(1, y) / 30.0) * (1.0 + ((y - since) as f64 / 30.0).min(1.0))
                    * if kind == "liberty" { 1.0 + self.realms[k].reform / crate::civics::REFORM_AT } else { 1.0 } * (1.0 + auto);
                let mut ratio = fp0 / lp.max(1.0);
                if at_war { ratio *= 1.25; }
                if !self.realms[k].faction_since.iter().any(|f| f.0 == (kind, land)) { self.realms[k].faction_since.push(((kind, land), y)); }
                self.realms[k].factions.push((kind, land, uniq.clone(), leader, ratio));
                // a liberty faction also waits out the last charter, however it was won (rules 26)
                let cool = self.realms[k].cooldown(kind).max(if kind == "liberty" { self.realms[k].cooldown("charter") } else { 0 });
                if ratio < 0.7 || y < cool { continue; }
                // independence is pressed only at a moment of weakness, and not again soon after a fray (rules 31), nor
                // in a world that holds as many realms as it may (`State::realm_room`)
                if kind == "independence" && (self.may_fray(k).is_none() || !self.realm_room()) { continue; }
                self.realms[k].set_cooldown(kind, y + 15);
                self.ultimatum(k, r, kind, land, &members, &uniq, leader, ratio);
                break;
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn ultimatum(&mut self, k: usize, r: usize, kind: &'static str, land: i32, members: &[(usize, DKey)], uniq: &[usize], leader: usize, ratio: f64) {
        let cap = self.capital_of(k);
        let own = cap != NONE && land == self.towns[cap].landmass;
        let demand = match kind {
            // on the crown's own land it is their duchies they would have free (rules 31)
            "independence" if own => format!("the freedom of {}", members.iter().map(|m| self.duchies[&m.1].name.clone()).collect::<Vec<_>>().join(" and ")),
            "independence" => if land >= 0 { format!("the freedom of {}", self.land_name(land)) } else { "independence".into() },
            "liberty" => "an end to tyranny".into(),
            _ => "a new ruler".into(),
        };
        let rc = &self.chars[r];
        let accept = ratio > 1.6 || (rc.has_trait("content") && kind != "claimant") || (kind == "liberty" && rc.has_trait("kind"));
        let mut names = uniq.iter().take(4).map(|&d| self.who(d)).collect::<Vec<_>>().join(", ");
        if uniq.len() > 4 { names += &format!(" and {} more", uniq.len() - 4); }
        if accept {
            let text = format!("**An ultimatum.** {names} {} {demand} of {}, who yields.", if uniq.len() == 1 { "demands" } else { "demand" }, self.who(r));
            self.say("politics", text, false);
            self.resolve(k, r, kind, members, leader, true, 0);
            return;
        }
        let yrs = self.rng.integers(1, 6);
        let fp = ratio * self.rng.uniform(0.6, 1.4);
        let lp = self.rng.uniform(0.6, 1.4) * (1.0 + 0.1 * self.realms[k].allies.len() as f64);
        let won = fp > lp;
        for t in self.alive_towns_of(k) { let f = 1.0 - self.rng.uniform(0.03, 0.12); self.towns[t].pop *= f; }
        let text = format!("**{} war.** {names} {} {demand}; {} refuses. After {} of war the faction {}.", crate::prose::cap(&crate::prose::a(kind)),
                           if uniq.len() == 1 { "demands" } else { "demand" }, self.who(r), crate::prose::count(yrs, "year"), if won { "wins" } else { "is crushed" });
        self.say("politics", text, false);
        self.resolve(k, r, kind, members, leader, won, yrs);
    }

    #[allow(clippy::too_many_arguments)]
    fn resolve(&mut self, k: usize, r: usize, kind: &str, members: &[(usize, DKey)], leader: usize, won: bool, war_years: i64) {
        if !won {
            // every duchy of the faction is taken, but each duke answers once (rules 26: "each duke stripped of a title
            // after a failed faction +10"): a duke who held two of its duchies is one revocation, one grudge and one
            // trial. Until rules 46 the act was weighed for each duchy and a leader holding several was tried for each,
            // so a crown that crushed three dukes holding five duchies took 50 tyranny, not 30
            let mut seen: Vec<usize> = Vec::with_capacity(members.len());
            for &(d, dk) in members {
                let du = self.duchies.get_mut(&dk).unwrap();
                // a rising crushed takes the duchy's freedoms with it (rules 31)
                if kind == "independence" { du.autonomy = 0.0; }
                self.hold_duchy(dk, NONE, 0, E_REVOKED);
                if seen.contains(&d) { continue; }
                seen.push(d);
                self.remember(d, r, "revoked my title", -40.0, 0.5);
                self.tyrant_act(r, crate::governance::ACT_REVOCATION, "taking the dukes' titles");
                if d == leader && self.chars[d].alive && self.rng.random() < 0.6 && self.come_for(d, k, false) == crate::fates::Fate::Dies {
                    self.remember_kin(d, r, "executed my kin", -60.0);
                    self.reluct(r, "execute", "an execution");
                    let why = format!("was executed for leading {} faction against {} {}", crate::prose::a(kind), self.chars[r].name, self.chars[r].regnal.clone().unwrap_or_default());
                    // a traitor's lands go to the crown, not to their heir (rules 32)
                    self.forfeit(d, &format!("leading {} faction against the crown", crate::prose::a(kind)));
                    self.kill_by(d, why, true, r);
                    self.add_tyranny(r, crate::governance::ACT_EXECUTION, "the executions");
                } else {
                    self.chars[d].disgraced_until = self.year + 30;
                }
            }
            let l = self.chars[r].legitimacy.unwrap_or(50.0);
            self.chars[r].legitimacy = Some((l + 5.0).min(100.0));
            return;
        }
        match kind {
            "independence" => {
                let dks: Vec<DKey> = members.iter().map(|m| m.1).collect();
                // the crown's own land and people going their own way is the realm fraying (rules 31)
                let cap = self.capital_of(k);
                let own = cap != NONE && dks.iter().all(|d| self.duchies[d].land == self.towns[cap].landmass) && self.chars[leader].people == self.realms[k].people;
                if own {
                    let names = dks.iter().map(|d| self.duchies[d].name.clone()).collect::<Vec<_>>().join(" and ");
                    // the moment of weakness it came in (`war::weakness`) is told with it
                    let moment = self.weakness(k).map(|w| format!(", and {} has weakened it", w.0)).unwrap_or_default();
                    let text = format!("**The realm frays.** {} has grown past what {} can hold{moment}: {} takes {names} and goes their own way.", self.realms[k].name, self.who(r), self.who(leader));
                    self.say("politics", text, false);
                }
                self.secede(k, &dks, leader, war_years, if own { "fray" } else { "independence" });
            }
            "liberty" => {
                for &(d, _) in members { let b = self.chars[d].op_bias.unwrap_or(0.0); self.chars[d].op_bias = Some(b + 15.0); }
                self.grant_charter(k, r, "binds the crown");
            }
            _ => {
                let cands: Vec<usize> = self.pool_of(k).into_iter().filter(|&c| c != r).collect();
                let claimant = if cands.is_empty() { leader } else {
                    let mut best = (f64::MIN, NONE);
                    for c in cands { let s = self.claim_of(c); if s > best.0 { best = (s, c); } }
                    best.1
                };
                if self.come_for(r, k, true) == crate::fates::Fate::Dies { self.kill_by(r, "was deposed by a faction of the great and did not survive it".into(), true, NONE); }
                self.end_reign(k, "deposed by a faction");
                self.crown(k, claimant, "raised up when the line failed");
            }
        }
    }

    /// A charter of liberties (rules 26): one outcome for a liberty faction that wins and for the great's reform
    /// (`civics.rs` `reform_year`). The crown's authority comes down a level (to no lower than the first), the ruler
    /// loses 35 of tyranny and 10 of legitimacy, the pressure for reform is spent, and no charter is sought again for
    /// `CHARTER_COOLDOWN` years. `how` is what the ruler does, told before the charter.
    pub fn grant_charter(&mut self, k: usize, r: usize, how: &str) {
        let y = self.year;
        let realm = &mut self.realms[k];
        realm.crown_law = realm.crown_law.saturating_sub(1).max(1);
        realm.reform = 0.0;
        realm.set_cooldown("charter", y + crate::civics::CHARTER_COOLDOWN);
        // the charter binds the hand that rules (`ruling_hand`): under a regency the regent's tyranny is what it lowers
        let h = self.ruling_hand(r);
        self.chars[h].tyranny = (self.chars[h].tyranny - 35.0).max(0.0);
        let rc = &mut self.chars[r];
        rc.legitimacy = Some((rc.legitimacy.unwrap_or(50.0) - 10.0).max(0.0));
        let text = format!("{} {how}: a charter of liberties for the great of {}.", self.who(r), self.realms[k].name);
        self.say("politics", text, false);
    }

    /// Give duchies a realm of their own, with a leader on the throne. `cause` says why: "fray" (overstretch: a horde
    /// breaking, or the crown's own land won free), "independence" (another land or people won free), "let go" (released
    /// in peace), "partition" (an inheritance divided) or "god". The first three are frays of the realm they leave
    /// (`Realm::frayed`, `Realm::frays`); a realm let go parts in friendship.
    pub fn secede(&mut self, k: usize, dks: &[DKey], leader: usize, war_years: i64, cause: &'static str) {
        let towns: Vec<usize> = (0..self.towns.len()).filter(|&t| self.towns[t].alive && self.towns[t].duchy.is_some_and(|d| dks.contains(&d))).collect();
        if towns.is_empty() { return; }
        // several duchies going in one year (a horde breaking) are one fray of the realm
        if matches!(cause, "fray" | "independence" | "let go") {
            if self.realms[k].frayed != self.year { self.realms[k].frays += 1; }
            self.realms[k].frayed = self.year;
        }
        let cap = *towns.iter().max_by(|&&a, &&b| self.towns[a].pop.total_cmp(&self.towns[b].pop)).unwrap();
        let mut by_culture = [0.0; 4];
        for &t in &towns { by_culture[self.towns[t].culture] += self.towns[t].pop; }
        let culture = (0..4).max_by(|&a, &b| by_culture[a].total_cmp(&by_culture[b])).unwrap();
        let place = self.towns[cap].name.clone();
        let mut color = COLORS[culture];
        for v in color.iter_mut() { *v = (*v as f64 * self.rng.uniform(0.55, 1.25)).clamp(30.0, 255.0) as u8; }
        let gov = self.realms[k].gov;
        let rank = if towns.len() >= 12 { "duchy" } else { "chiefdom" };
        let name = style_for(culture, gov, rank, &place);
        let nid = self.new_realm(culture, name, format!("{} of {place}", PEOPLES[culture]), rank, gov, color, place.clone());
        let law = self.realms[k].law;
        let crown_law = self.realms[k].crown_law;
        let (hl, known) = (self.towns[cap].landmass, self.realms[k].known.clone());
        let pf = self.realms[k].faith;
        let nk = &mut self.realms[nid];
        nk.faith = pf;
        nk.home_land = hl;
        nk.known = known;
        nk.parent = k;
        nk.founded_year = self.year;
        nk.law = law;
        nk.crown_law = crown_law;
        for &t in &towns { self.towns[t].capital = false; self.set_town_realm(t, nid); }
        self.towns[cap].capital = true;
        for i in self.living.clone() {
            let c = &self.chars[i];
            if !c.alive || c.realm != k { continue; }
            let home_here = c.home != NONE && self.towns[c.home].realm == nid;
            if home_here || i == leader || c.duchies.iter().any(|d| dks.contains(d)) || c.spouse == leader || self.chars[leader].children.contains(&i) {
                self.chars[i].realm = nid;
            }
        }
        let (rel, truce) = if cause == "let go" { (20.0, 40) } else { (-40.0, 20) };
        self.relation[k][nid] = rel;
        self.relation[nid][k] = rel;
        self.truce[k][nid] = self.year + truce;
        self.truce[nid][k] = self.year + truce;
        // the duchies of the new realm are its own: their old crown's grants and freedoms are gone (a market charter stays
        // with the towns)
        for dk in dks { if let Some(d) = self.duchies.get_mut(dk) { d.autonomy = 0.0; d.charter = NONE; d.privileges &= MARKET; } }
        let lname = self.land_name(self.towns[cap].landmass);
        let (old, new, lead) = (self.realms[k].name.clone(), self.realms[nid].name.clone(), self.chars[leader].name.clone());
        let after = if war_years > 0 { format!(" after {} of war", crate::prose::count(war_years, "year")) } else { String::new() };
        let n = crate::prose::count_words(towns.len() as i64, "town");
        let text = match crate::prose::pick(self.year, nid, k, 3) {
            0 => format!("**A new realm.** {new} breaks from {old}{after}: {n} on {lname}, with {lead} on its throne."),
            1 => format!("**A new realm.** {lead} leads {n} of {lname} out of {old}{after} and founds {new}."),
            _ => format!("**A new realm.** {old} {} {n} on {lname}{after}; they are {new} now, and {lead} rules them.", crate::prose::agree(&old, "loses", "lose")),
        };
        self.say("politics", text, false);
        self.breakaways.push((self.year, nid, k, leader));
        self.crown(nid, leader, "leading the war of independence");
    }

    #[allow(clippy::too_many_arguments)]
    pub fn new_realm(&mut self, people: usize, name: String, short: String, rank: &'static str, gov: &'static str, color: [u8; 3], place: String) -> usize {
        // a new realm takes the place on the roll of one long gone, if there is one (`memory.rs`)
        if let Some(id) = self.free_realm() {
            self.realms[id] = Realm::new(id, people, name, short, rank, gov, color, place, self.year);
            self.clear_realm_place(id);
            return id;
        }
        let id = self.realms.len();
        self.realms.push(Realm::new(id, people, name, short, rank, gov, color, place, self.year));
        self.grow_tables();
        id
    }

    /// A realm folds into another: its towns and people change allegiance (civics.absorb). `how` is how it ends
    /// ("union" by an oath, a confederacy or a crown inherited; "conquest" by a war won); a realm gathered back by the
    /// realm it broke from is a reunion whatever the way (rules 31): its duchies are the crown's to grant again (to its
    /// demesne or a loyal holder, `grant_duchies`), and do not break away again for `war::REUNION_PEACE` years.
    pub fn absorb(&mut self, k: usize, o: usize, how: &'static str) {
        let reunion = self.realms[o].parent == k;
        let duchies: Vec<DKey> = if reunion {
            let mut v: Vec<DKey> = self.alive_towns_of(o).iter().filter_map(|&t| self.towns[t].duchy).collect();
            v.sort();
            v.dedup();
            v
        } else { vec![] };
        for t in 0..self.towns.len() { if self.towns[t].alive && self.towns[t].realm == o { self.set_town_realm(t, k); self.towns[t].capital = false; } }
        for c in self.chars.iter_mut() { if c.alive && c.realm == o { c.realm = k; } }
        if self.realms[o].ruler != NONE {
            let n = if how == "conquest" { format!("was beaten into {}", self.realms[k].name) } else { format!("swore fealty to {}", self.realms[k].name) };
            self.end_reign(o, &n);
        }
        let y = self.year;
        // the reunited duchies are the crown's to grant again (`grant_duchies`): those who led them away hold them no more
        for dk in duchies {
            let Some(d) = self.duchies.get_mut(&dk) else { continue };
            d.reunited = y;
            d.autonomy = 0.0;
            d.charter = NONE;
            d.privileges &= MARKET;
            self.hold_duchy(dk, NONE, 0, E_GATHERED);
        }
        self.realms[o].extinct = true;
        for i in 0..self.realms.len() { self.war[o][i] = false; self.war[i][o] = false; }
        self.realms[o].ended = Some(y);
        self.realms[o].ended_by = if reunion { "reunion" } else { how };
    }

    /// A ruler who comes into a second crown holds both titles in one realm (dynasty.unite_crowns).
    pub fn unite_crowns(&mut self, mine: usize, other: usize, c: usize, reason: &str) {
        let old = self.realms[other].ruler;
        if old != NONE && old != c && self.chars[old].ruled.is_some_and(|r| r.2.is_none()) { self.end_reign(other, "the crowns were united"); }
        let name = self.realms[other].name.clone();
        self.absorb(mine, other, "union");
        self.ensure_titles();
        self.control();
        self.rank_names();
        let text = format!("**Two crowns, one head.** {}, already ruling {}, comes into the crown of {name} ({reason}); both titles are held now by {}.",
                           self.who(c), self.realms[mine].name, self.realms[mine].name);
        self.say("politics", text, false);
    }

    /// Tribal and clan custom divides a dead ruler's lands among the grown children (dynasty.partition).
    pub fn partition(&mut self, k: usize, old: usize, heir: usize) {
        let y = self.year;
        if self.realms[k].extinct || !matches!(self.realms[k].gov, "tribal" | "clan") || self.rng.random() > PARTITION[self.realms[k].people] { return; }
        let kids: Vec<usize> = self.chars[old].children.iter().copied().filter(|&c| {
            let cc = &self.chars[c];
            cc.alive && c != heir && cc.adult(y) && cc.realm == k && cc.ruled.is_none()
        }).collect();
        if kids.is_empty() { return; }
        // the draw against PARTITION above is made whatever the cap; a world at its most realms divides nothing, and one
        // near it gives out no more lands than it has room for (`State::realm_room_left`)
        let room = self.realm_room_left();
        if room == 0 { return; }
        self.ensure_titles();
        self.control();
        let seat = self.capital_of(k);
        let seat_duchy = if seat != NONE { self.towns[seat].duchy } else { None };
        let seat_kt = seat_duchy.and_then(|d| self.duchies.get(&d)).map(|d| d.kt);
        let crowns: Vec<DKey> = self.ktitles.iter().filter(|(kt, kd)| kd.ctrl == k && Some(**kt) != seat_kt).map(|(kt, _)| *kt).collect();
        let old_name = self.chars[old].name.clone();
        if !crowns.is_empty() {
            let mut shares: Vec<(usize, Vec<DKey>, DKey)> = vec![];
            for (&c, &kt) in kids.iter().zip(crowns.iter()) {
                let dks: Vec<DKey> = self.duchies.iter().filter(|(_, d)| d.kt == kt && d.ctrl == k).map(|(dk, _)| *dk).collect();
                if !dks.is_empty() { shares.push((c, dks, kt)); }
            }
            shares.truncate(room);
            if !shares.is_empty() {
                let parts: Vec<String> = shares.iter().map(|(c, _, kt)| format!("{} takes {}", self.chars[*c].name, self.ktitles[kt].name)).collect();
                let text = format!("**The crowns are divided.** By the custom of {}, the kingdoms of {old_name} go to their children: {}.", self.realms[k].name, parts.join(", "));
                self.say("politics", text, false);
                for (c, dks, _) in shares { self.secede(k, &dks, c, 0, "partition"); }
                return;
            }
        }
        let towns = self.alive_towns_of(k);
        let mut dks: Vec<DKey> = towns.iter().filter_map(|&t| self.towns[t].duchy).filter(|d| Some(*d) != seat_duchy).collect();
        dks.sort();
        dks.dedup();
        dks.sort_by_key(|dk| std::cmp::Reverse(towns.iter().filter(|&&t| self.towns[t].duchy == Some(*dk)).count()));
        let shares: Vec<(usize, DKey)> = kids.into_iter().zip(dks).take(room).collect();
        if shares.is_empty() { return; }
        let text = if shares.len() > 1 {
            format!("**The inheritance is divided.** By the custom of {}, the lands of {old_name} are shared among their children: {} each take a land of their own.",
                    self.realms[k].name, shares.iter().map(|s| self.chars[s.0].name.clone()).collect::<Vec<_>>().join(", "))
        } else {
            format!("**The inheritance is divided.** By the custom of {}, the lands of {old_name} are divided: {} takes a land of their own.", self.realms[k].name, self.chars[shares[0].0].name)
        };
        self.say("politics", text, false);
        for (c, dk) in shares { self.secede(k, &[dk], c, 0, "partition"); }
    }

    /// The duchies' year (rules 42, #76 phase 1): each duchy's people and faith (those of most of its towns' people), its
    /// seat (when the town it was named for has fallen, its most peopled town), a law for a duchy that has none (a world
    /// saved before rules 42), de jure drift (`drift_year`), and the market charters the crowns grant (`markets_year`).
    pub fn duchies_year(&mut self) {
        let mut by: std::collections::BTreeMap<DKey, ([f64; 4], Vec<(usize, f64)>, (f64, usize))> = Default::default();
        for t in self.towns.iter().filter(|t| t.alive) {
            let Some(dk) = t.duchy else { continue };
            let e = by.entry(dk).or_insert(([0.0; 4], vec![], (f64::MIN, NONE)));
            e.0[t.culture.min(3)] += t.pop;
            for &(f, share) in &t.faith { match e.1.iter_mut().find(|x| x.0 == f) { Some(x) => x.1 += t.pop * share, None => e.1.push((f, t.pop * share)) } }
            if t.pop > e.2 .0 { e.2 = (t.pop, t.id); }
        }
        let y = self.year;
        // each realm's seat duchy, which its crown holds as the crown (`G_CROWN`) and does not count among a duke's
        let seats: Vec<Option<DKey>> = (0..self.realms.len()).map(|k| { let c = self.capital_of(k); if c != NONE { self.towns[c].duchy } else { None } }).collect();
        for (dk, d) in self.duchies.iter_mut() {
            // a duchy held before its holders were kept (a world saved before rules 42) begins its record with its holder:
            // a crown's seat as the crown's, any other as a grant its holder counts among their duchies
            if d.holder != NONE && d.holders.last().is_none_or(|t| t.to.is_some()) {
                let h = d.holder;
                let crown = d.ctrl < self.realms.len() && self.realms[d.ctrl].ruler == h && seats[d.ctrl] == Some(*dk);
                d.holders.push(Tenure { who: h, from: y, to: None, how: if crown { G_CROWN } else { G_GRANTED }, end: 0 });
                if !crown && self.chars.has(h) && !self.chars[h].duchies.contains(dk) { self.chars[h].duchies.push(*dk); }
            }
            let Some((people, faiths, (_, biggest))) = by.get(dk) else { continue };
            d.people = (0..4).max_by(|&a, &b| people[a].total_cmp(&people[b]).then(b.cmp(&a))).unwrap();
            if let Some(f) = faiths.iter().max_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0))) { d.faith = f.0; }
            let seat = d.seat;
            if seat >= self.towns.len() || !self.towns[seat].alive || self.towns[seat].duchy != Some(*dk) { d.seat = *biggest; }
            if d.law.is_empty() { (d.law, d.women) = custom_of(d.people, if d.ctrl < self.realms.len() { self.realms[d.ctrl].gov } else { "" }); }
        }
        self.drift_year();
        self.markets_year();
    }

    /// The kingdom title a realm's crown is: that of its seat's duchy, when the realm holds it. Draws nothing.
    fn crown_kt(&self, k: usize) -> Option<DKey> {
        if k >= self.realms.len() || !self.active(k) { return None; }
        let cap = self.capital_of(k);
        let kt = self.towns.get(cap).and_then(|t| t.duchy).and_then(|d| self.duchies.get(&d)).map(|d| d.kt)?;
        (self.ktitles.get(&kt).is_some_and(|x| x.ctrl == k)).then_some(kt)
    }

    /// De jure drift (rules 42): a duchy held by a crown that does not hold the kingdom title it lies in by right, and
    /// whose own kingdom title is another, counts the years of that crown's unbroken hold (`Duchy::drift`); after
    /// `DRIFT_YEARS` of them it belongs to that crown's kingdom title by right, which is told, and the kingdom titles'
    /// holders are worked out again. A change of crown, or the crown losing it, its own kingdom title or the duchy's
    /// gaining it, starts the count again. Draws nothing.
    fn drift_year(&mut self) {
        let y = self.year;
        let crowns: Vec<Option<DKey>> = (0..self.realms.len()).map(|k| self.crown_kt(k)).collect();
        let mut drifted: Vec<(DKey, DKey, DKey, usize)> = vec![];
        let held: Vec<(DKey, usize)> = self.ktitles.iter().map(|(kt, x)| (*kt, x.ctrl)).collect();
        for (dk, d) in self.duchies.iter_mut() {
            // a crown that holds the kingdom title the duchy lies in holds it by right already
            let own = held.binary_search_by(|x| x.0.cmp(&d.kt)).is_ok_and(|i| held[i].1 == d.ctrl);
            match crowns.get(d.ctrl).copied().flatten() {
                Some(kt) if kt != d.kt && !own => {
                    if d.drift.0 != d.ctrl { d.drift = (d.ctrl, y); }
                    else if y - d.drift.1 >= DRIFT_YEARS { drifted.push((*dk, d.kt, kt, d.ctrl)); d.kt = kt; d.drift = (NONE, 0); }
                }
                _ => d.drift = (NONE, 0),
            }
        }
        if drifted.is_empty() { return; }
        for &(dk, old, new, k) in &drifted {
            let text = format!("**The old right gives way.** A hundred years under the crown of {}, and {} is reckoned part of {} by right, no longer of {}.",
                               self.realms[k].name, self.duchies[&dk].name, self.ktitles[&new].name, self.ktitles[&old].name);
            self.say("politics", text, false);
        }
        self.control();
    }

    /// The crowns' market charters (rules 42). Each crown may grant the wealthiest of its vassals' duchies that has none
    /// a charter for markets and fairs, on `MARKET_ODDS` a year (twice as readily with an agenda of trade, or in need of
    /// gold), when its towns can pay `MARKET_FEE` years of what the crown takes from them: they pay it by their wealth, to
    /// the crown, which books it. The duke remembers the favour, and the towns trade the better for it (`economy.rs`).
    fn markets_year(&mut self) {
        for k in 0..self.realms.len() {
            if !self.active(k) { continue; }
            let r = self.realms[k].ruler;
            let mut best: Option<(f64, DKey)> = None;
            for (dk, d) in &self.duchies {
                let h = d.holder;
                if d.ctrl != k || h == NONE || h == r || d.privileges & MARKET != 0 || !self.chars[h].alive || self.chars[h].realm != k { continue; }
                let w: f64 = self.alive_towns_of(k).iter().filter(|&&t| self.towns[t].duchy == Some(*dk)).map(|&t| self.towns[t].wealth.max(0.0)).sum();
                if best.is_none_or(|b| w > b.0) { best = Some((w, *dk)); }
            }
            let Some((wealth, dk)) = best else { continue };
            let realm = &self.realms[k];
            let towns: Vec<usize> = self.alive_towns_of(k).into_iter().filter(|&t| self.towns[t].duchy == Some(dk)).collect();
            let fee = MARKET_FEE * towns.iter().map(|&t| self.towns[t].income).sum::<f64>() * realm.tax_now * realm.collect;
            if fee <= 0.0 || wealth < 2.0 * fee { continue; }
            let need = match self.credit_line(k) { Some(line) => -realm.gold > line, None => realm.gold < 0.0 };
            let odds = MARKET_ODDS * if realm.agenda == "trade" || need { 2.0 } else { 1.0 };
            if self.rng.random() >= odds { continue; }
            for &t in &towns { let w = self.towns[t].wealth.max(0.0); self.towns[t].wealth -= fee * w / wealth; }
            self.realms[k].gold += fee;
            let (duke, name) = (self.duchies[&dk].holder, self.duchies[&dk].name.clone());
            self.books.push((k, "charters sold", fee, format!("a market charter for {name}"), duke));
            self.duchies.get_mut(&dk).unwrap().privileges |= MARKET;
            self.remember(duke, r, "granted my towns a market", 10.0, 0.5);
            let text = format!("{} grants the towns of {name} a charter for markets and fairs, for {} gold.", self.who(r), crate::economy::thousands(fee));
            self.say("economy", text, true);
        }
    }

    pub fn titles_year(&mut self) {
        self.ensure_titles();
        self.control();
        let t = std::time::Instant::now(); self.duchies_year(); self.sub_tick("titles: duchies", t);
        let t = std::time::Instant::now(); self.grant_duchies(); self.sub_tick("titles: grants", t);
        let t = std::time::Instant::now(); self.factions_year(); self.sub_tick("titles: factions", t);
        let t = std::time::Instant::now(); self.claims_year(); self.sub_tick("titles: claims", t);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn world(seed: u64, years: i64) -> State {
        let (s, i) = crate::engine::seed_state(seed);
        let mut st = State::new_world(240, 135, s, i);
        st.run_years(years);
        st
    }

    /// The duchies a liberty faction is drawn from: held by a living duke of the realm, of the ruler's people, on the
    /// capital's land (as `factions_year` keys them under a tyrant).
    fn liberty_duchies(st: &State, k: usize) -> Vec<DKey> {
        let r = st.realms[k].ruler;
        let land = st.towns[st.capital_of(k)].landmass;
        let mut v: Vec<DKey> = st.duchies.iter().filter(|(_, d)| d.ctrl == k && d.holder != NONE && d.holder != r && d.land == land && {
            let dc = &st.chars[d.holder];
            dc.alive && dc.realm == k && dc.people == st.chars[r].people
        }).map(|(dk, _)| *dk).collect();
        v.sort();
        v
    }

    /// A world and a standing realm with a grown living ruler, a capital, and a would-be liberty duke whose duchy has
    /// a living town, searched over seeds: the realm and that duke.
    fn realm_with_a_liberty_duke() -> (State, usize, usize) {
        (1..=12).find_map(|seed| {
            let st = world(seed, 60);
            let y = st.year;
            let (k, duke) = (0..st.realms.len()).find_map(|k| {
                if !st.active(k) || st.capital_of(k) == NONE { return None; }
                let rc = &st.chars[st.realms[k].ruler];
                if !rc.alive || rc.undead || !rc.adult(y) { return None; }
                liberty_duchies(&st, k).into_iter().find(|&dk| st.towns.iter().any(|t| t.alive && t.duchy == Some(dk)))
                    .map(|dk| (k, st.duchies[&dk].holder))
            })?;
            Some((st, k, duke))
        }).expect("a realm with a would-be liberty duke in twelve worlds")
    }

    /// Ready a realm under a tyrant at 60: the ruler neither cruel, kind nor content, no schemer, and holding no hooks; the chosen
    /// duke brave and sworn against the ruler, every other duke of the realm well content with the crown, and no duchy
    /// of the realm restless; no realm presses any demand but this one (other realms wait out their cooldowns). The ruler.
    fn prime(st: &mut State, k: usize, duke: usize, gov: &'static str) -> usize {
        let y = st.year;
        let r = st.realms[k].ruler;
        let ix = |t: &str| PERSONALITY.iter().position(|p| *p == t).unwrap();
        let drop = ["cruel", "kind", "content"].map(ix);
        st.chars[r].personality.retain(|p| !drop.contains(p));
        st.chars[r].tyranny = 60.0;
        st.chars[r].legitimacy = Some(80.0);
        st.chars[r].hooks.clear();
        st.chars[r].attrs[3] = 0.0;
        st.chars[r].extra[3] = 0.0;
        let realm = &mut st.realms[k];
        realm.gov = gov;
        realm.crown_law = 2;
        realm.reform = 0.0;
        realm.lost = 5;
        realm.ultimatum_cooldown.clear();
        realm.faction_since.clear();
        // no duchy of the realm is restless: a tyrant at 60 has broken whatever charter held one, and a restless duchy
        // seeks independence even on the crown's land and of its people (rules 31), where this duke is to rise for
        // liberty or for the throne. The test that wants a restless duchy makes it so
        for d in st.duchies.values_mut().filter(|d| d.ctrl == k) { d.autonomy = 0.0; }
        for kk in 0..st.realms.len() {
            if kk == k { continue; }
            for kind in ["independence", "liberty", "claimant"] { st.realms[kk].set_cooldown(kind, y + 1000); }
        }
        let held: Vec<usize> = st.duchies.values().filter(|d| d.ctrl == k && d.holder != NONE && d.holder != r).map(|d| d.holder).collect();
        for d in held {
            st.chars[d].vendettas.retain(|v| v.0 != r);
            if d != duke { st.chars[d].memories.push((r, "granted me a title", 1000.0, 0.0, y)); }
        }
        let dc = &mut st.chars[duke];
        dc.personality.retain(|&p| p != ix("craven"));
        if !dc.personality.contains(&ix("brave")) { dc.personality.push(ix("brave")); }
        dc.vendettas.push((r, y, "my kin".into()));
        assert!(st.boldness(duke) > st.dread(r), "the duke does not dare, even with no defeat behind him");
        r
    }

    fn faction<'a>(st: &'a State, k: usize, kind: &str) -> Option<&'a (&'static str, i32, Vec<usize>, usize, f64)> {
        st.realms[k].factions.iter().find(|f| f.0 == kind)
    }

    /// A liberty faction can win a charter (rules 29). Against a tyrant past tribal custom the duke of the crown's own
    /// land and people who dares rise is a liberty faction; it carries the realm's pressure for reform (doubled at
    /// `REFORM_AT`, three times at twice it); the crown's side is its own towns and the dukes of other lands and
    /// peoples, the rest of its land's dukes standing aside. Strong enough, the faction makes the ruler bind the crown:
    /// a charter of liberties (crown law 2 -> 1, tyranny 60 -> 25, legitimacy -10, pressure spent, a 30-year cooldown
    /// that stops a second). Under tribal custom the same duke would unseat the ruler instead: a claimant, never a charter.
    #[test]
    fn a_liberty_faction_can_win_a_charter() {
        let (mut st, k, duke) = realm_with_a_liberty_duke();
        let y = st.year;
        let r = prime(&mut st, k, duke, "feudal");
        // measured with the liberty cooldown set, so the faction forms but presses nothing
        let ratio_at = |st: &mut State, reform: f64| {
            st.realms[k].reform = reform;
            st.realms[k].set_cooldown("liberty", y + 1000);
            st.factions_year();
            let f = faction(st, k, "liberty").expect("no liberty faction formed").clone();
            assert!(f.2.contains(&duke), "{f:?}");
            assert!(faction(st, k, "claimant").is_none());
            f.4
        };
        let plain = ratio_at(&mut st, 0.0);
        assert!(plain > 0.0);
        assert!((ratio_at(&mut st, crate::civics::REFORM_AT) / plain - 2.0).abs() < 1e-9, "pressure at REFORM_AT doubles the faction");
        assert!((ratio_at(&mut st, 2.0 * crate::civics::REFORM_AT) / plain - 3.0).abs() < 1e-9);
        // the ratio by hand: the members' towns against the crown's own and other lands' and peoples' dukes
        let aside = liberty_duchies(&st, k);
        let members: Vec<DKey> = aside.iter().copied().filter(|dk| st.duchies[dk].holder == duke).collect();
        let strength = |t: &Town| t.pop * MARTIAL[t.culture];
        let fp: f64 = st.towns.iter().filter(|t| t.alive && t.duchy.is_some_and(|d| members.contains(&d))).map(strength).sum();
        let lp: f64 = st.alive_towns_of(k).into_iter().map(|t| &st.towns[t]).filter(|t| !t.duchy.is_some_and(|d| aside.contains(&d)))
            .map(strength).sum::<f64>() * st.realms[k].battle_mult.min(2.0);
        let war = if st.war[k].iter().any(|&w| w) { 1.25 } else { 1.0 };
        let by_hand = fp * (1.0 + st.chars[duke].attr(1, y) / 30.0) / lp.max(1.0) * war;
        assert!((plain / by_hand - 1.0).abs() < 1e-9, "ratio {plain} against {by_hand} by hand");
        // pressure enough to make the faction too strong to refuse: the ruler yields and binds the crown
        st.realms[k].ultimatum_cooldown.clear();
        st.realms[k].reform = 4.0 * crate::civics::REFORM_AT * (1.6 / plain).max(1.0);
        let legit = st.chars[r].legitimacy.unwrap();
        let n0 = st.log.len();
        st.factions_year();
        let name = st.realms[k].name.clone();
        let told: Vec<&String> = st.log[n0..].iter().map(|e| &e.2).collect();
        let charter: Vec<&&String> = told.iter().filter(|t| t.contains("binds the crown: a charter of liberties for the great of") && t.contains(&name)).collect();
        assert_eq!(charter.len(), 1, "{told:?}");
        assert!(told.iter().any(|t| t.contains("**An ultimatum.**") && t.contains("an end to tyranny") && t.contains("who yields")), "{told:?}");
        assert_eq!(st.realms[k].crown_law, 1);
        assert_eq!(st.chars[r].tyranny, 25.0);
        assert_eq!(st.chars[r].legitimacy, Some(legit - 10.0));
        assert_eq!(st.realms[k].reform, 0.0);
        assert!(st.realms[k].cooldown("charter") >= y + crate::civics::CHARTER_COOLDOWN);
        // a second year of the same grievance wins nothing more: the charter's cooldown holds
        st.chars[r].tyranny = 60.0;
        st.realms[k].reform = 100.0;
        let n1 = st.log.len();
        st.factions_year();
        assert!(!st.log[n1..].iter().any(|e| e.2.contains("a charter of liberties")));
        // under tribal custom the same duke would unseat the ruler: a claimant faction, no liberty one, no charter
        let (mut st, k, duke) = realm_with_a_liberty_duke();
        prime(&mut st, k, duke, "tribal");
        st.realms[k].set_cooldown("claimant", y + 1000);
        st.realms[k].reform = 100.0;
        let n0 = st.log.len();
        st.factions_year();
        assert!(faction(&st, k, "liberty").is_none());
        assert!(faction(&st, k, "claimant").is_some_and(|f| f.2.contains(&duke)));
        assert!(!st.log[n0..].iter().any(|e| e.2.contains("a charter of liberties")));
    }

    /// A restless duchy on the crown's own land and of its own people seeks independence (rules 31), but its duke
    /// presses the demand only at a moment of weakness: in an ordinary year the faction forms and waits. Pressed, the
    /// demand names the duchy; won, the realm frays (told as such, counted once); crushed, the duchy's freedoms go
    /// with its duke's title.
    #[test]
    fn independence_is_pressed_only_at_a_moment_of_weakness() {
        let (mut st, k, duke) = realm_with_a_liberty_duke();
        let y = st.year;
        let r = prime(&mut st, k, duke, "feudal");
        st.chars[r].tyranny = 0.0;
        st.chars[duke].attrs[1] = 40.0;
        // every vassal duchy restless; the other dukes content with the crown, so they stand aside
        for dk in st.duchies.iter().filter(|(_, d)| d.ctrl == k && d.holder != NONE && d.holder != r).map(|(dk, _)| *dk).collect::<Vec<_>>() {
            let d = st.duchies.get_mut(&dk).unwrap();
            d.autonomy = 80.0;
            d.charter = NONE;
            d.reunited = -99;
        }
        let realm = &mut st.realms[k];
        realm.regent = NONE;
        realm.defeat = -99;
        realm.frayed = -99;
        if let Some(rg) = realm.reigns.last_mut() { rg.start = y - 40; }
        for t in st.alive_towns_of(k) { st.towns[t].hunger_dead = 0.0; }
        // and no weakness of its own kind: a free ruler, and where the realm is a warband a chief renowned enough to
        // hold all he holds (`war::strong_warchief`: under rules 46 the realm found is one, and its chief was not)
        st.captives.retain(|c| c.who != r);
        let strong = crate::war::STRONG_RENOWN * (st.alive_towns_of(k).len() as f64 / st.hold_cap(k)).max(1.0);
        st.chars[r].renown = st.chars[r].renown.max(strong);
        // the crown's own towns thinned, so the faction would be strong enough to press, and weakness alone decides
        let mine: Vec<DKey> = st.chars[duke].duchies.clone();
        for t in st.alive_towns_of(k) { if !st.towns[t].duchy.is_some_and(|d| mine.contains(&d)) { st.towns[t].pop *= 0.05; } }
        assert_eq!(st.weakness(k), None);
        let n0 = st.log.len();
        st.factions_year();
        let f = faction(&st, k, "independence").expect("no independence faction formed").clone();
        assert!(f.2.contains(&duke), "{f:?}");
        assert!(f.4 >= 0.7, "the faction is too weak to press at all: {}", f.4);
        let pressed = |st: &State, n: usize| st.log[n..].iter().any(|e| e.2.starts_with("**An ultimatum.**") || e.2.starts_with("**An independence war.**"));
        assert!(!pressed(&st, n0), "pressed in an ordinary year: {:?}", &st.log[n0..]);
        // a lost war: the demand is pressed
        st.realms[k].defeat = y;
        let (frays, n0) = (st.realms[k].frays, st.log.len());
        let held: Vec<DKey> = st.chars[duke].duchies.clone();
        st.factions_year();
        assert!(pressed(&st, n0), "{:?}", &st.log[n0..]);
        let told: Vec<&String> = st.log[n0..].iter().map(|e| &e.2).collect();
        assert!(told.iter().any(|t| t.contains("the freedom of the Duchy of")), "{told:?}");
        if told.iter().any(|t| t.ends_with("is crushed.")) {
            assert!(held.iter().all(|dk| st.duchies[dk].holder != duke && st.duchies[dk].autonomy == 0.0));
            assert_eq!(st.realms[k].frays, frays);
        } else {
            assert!(told.iter().any(|t| t.starts_with("**The realm frays.**")), "{told:?}");
            assert_eq!(st.realms[k].frays, frays + 1);
            assert_eq!(st.realms[k].frayed, y);
        }
    }

    // ------------------------------------------------------------ duchies as titles (rules 42, #76 phase 1)

    /// An active realm with a grown ruler and a duchy it holds that is not its seat's: (realm, duchy).
    fn realm_and_vassal_duchy(st: &State) -> (usize, DKey) {
        (0..st.realms.len()).filter(|&k| st.active(k) && st.chars[st.realms[k].ruler].adult(st.year)).find_map(|k| {
            let cap = st.capital_of(k);
            let cd = if cap != NONE { st.towns[cap].duchy } else { None };
            st.duchies.iter().find(|(dk, d)| d.ctrl == k && Some(**dk) != cd && st.alive_towns_of(k).iter().any(|&t| st.towns[t].duchy == Some(**dk))).map(|(dk, _)| (k, *dk))
        }).expect("a realm with a duchy besides its seat's")
    }

    /// A grown person of realm `k` born `age` years ago, of house `h` (or none), the child of `father`.
    fn someone(st: &mut State, k: usize, age: i64, female: bool, father: usize, h: usize) -> usize {
        let y = st.year;
        let c = st.make_character(k, y - age, Some(female), father, NONE, h);
        st.chars[c].realm = k;
        c
    }

    /// A dead duke's duchy passes by its law: under primogeniture the eldest son before an elder daughter, and the
    /// daughter only where women inherit; by seniority the eldest of the house; by tanistry its ablest man; by election
    /// the one the great esteem. `grant_duchies` gives it to that heir, and the tenures record it.
    #[test]
    fn a_duchy_passes_by_its_law() {
        let mut st = world(3, 60);
        let (k, dk) = realm_and_vassal_duchy(&st);
        // ages from the people's coming of age, so the grown are grown whatever the people
        let a = ADULT[st.realms[k].people] as i64;
        let duke = someone(&mut st, k, a + 40, false, NONE, NONE);
        let house = st.new_house(duke, Some("Testmark".into()));
        let uncle = someone(&mut st, k, a + 55, false, NONE, house);
        let daughter = someone(&mut st, k, a + 20, true, duke, house);
        let son = someone(&mut st, k, a + 15, false, duke, house);
        let younger = someone(&mut st, k, a + 10, false, duke, house);
        st.hold_duchy(dk, duke, G_GRANTED, E_DIED);
        st.kill(duke, "died of illness".into());
        let set = |st: &mut State, law: &'static str, women: bool| { let d = st.duchies.get_mut(&dk).unwrap(); d.law = law; d.women = women; };
        set(&mut st, "primogeniture", true);
        assert_eq!(st.duchy_heir(duke, dk, k), son, "the eldest son");
        st.kill(son, "died of illness".into());
        assert_eq!(st.duchy_heir(duke, dk, k), younger);
        st.kill(younger, "died of illness".into());
        assert_eq!(st.duchy_heir(duke, dk, k), daughter, "the daughter, failing sons");
        set(&mut st, "primogeniture", false);
        assert_eq!(st.duchy_heir(duke, dk, k), NONE, "a daughter under an agnatic law");
        set(&mut st, "seniority", true);
        assert_eq!(st.duchy_heir(duke, dk, k), uncle, "the eldest of the house");
        set(&mut st, "tanistry", false);
        let strong = someone(&mut st, k, a + 5, false, uncle, house);
        st.chars[strong].attrs[1] = 30.0;
        assert_eq!(st.duchy_heir(duke, dk, k), strong, "the ablest man of the house");
        set(&mut st, "elective", true);
        st.chars[daughter].renown = 5000.0;
        assert_eq!(st.duchy_heir(duke, dk, k), daughter, "the one the great esteem");
        // the grant follows the law, and the record keeps who held it and how
        set(&mut st, "seniority", true);
        st.grant_duchies();
        let d = &st.duchies[&dk];
        assert_eq!(d.holder, uncle);
        let n = d.holders.len();
        assert!(n >= 2 && d.holders[n - 2].who == duke && d.holders[n - 2].end == E_DIED && d.holders[n - 2].to == Some(st.year));
        assert_eq!((d.holders[n - 1].who, d.holders[n - 1].how, d.holders[n - 1].to), (uncle, G_INHERITED, None));
        assert!(st.chars[uncle].duchies.contains(&dk));
    }

    /// A house that has held a duchy for `PRESCRIPTION` years keeps it when the holder's own line fails: their kinsman
    /// takes it. A house that held it a shorter time does not.
    #[test]
    fn a_house_that_held_a_duchy_long_keeps_it() {
        let mut st = world(4, 60);
        let (k, dk) = realm_and_vassal_duchy(&st);
        st.duchies.get_mut(&dk).unwrap().law = "primogeniture";
        let y = st.year;
        let a = ADULT[st.realms[k].people] as i64;
        let duke = someone(&mut st, k, a + 40, false, NONE, NONE);
        let house = st.new_house(duke, Some("Testmark".into()));
        let cousin = someone(&mut st, k, a + 20, false, NONE, house);
        for (years, keeps) in [(PRESCRIPTION - 5, false), (PRESCRIPTION + 5, true)] {
            // the duke's tenure began `years` ago, with no one of his house before him
            st.hold_duchy(dk, NONE, 0, E_DIED);
            st.duchies.get_mut(&dk).unwrap().holders.clear();
            st.year = y - years;
            st.hold_duchy(dk, duke, G_GRANTED, E_DIED);
            st.year = y;
            assert_eq!(st.house_tenure(dk), years);
            assert_eq!(st.house_heir(duke, dk, k) == cousin, keeps, "held {years} years");
        }
        st.kill(duke, "died of illness".into());
        st.grant_duchies();
        assert_eq!(st.duchies[&dk].holder, cousin);
        assert_eq!(st.duchies[&dk].holders.last().unwrap().how, G_HOUSE);
    }

    /// Under a partible law the dead lord's sons share their lordships: each goes to the son who holds fewest.
    #[test]
    fn a_partible_law_shares_the_lordships_among_the_sons() {
        let mut st = world(5, 60);
        let (k, dk) = realm_and_vassal_duchy(&st);
        let towns: Vec<usize> = st.alive_towns_of(k).into_iter().filter(|&t| !st.towns[t].capital).take(2).collect();
        assert_eq!(towns.len(), 2, "a realm of three towns");
        for &t in &towns { st.towns[t].duchy = Some(dk); st.lose_lordship(t); }
        { let d = st.duchies.get_mut(&dk).unwrap(); d.law = "partible"; d.women = false; }
        let lord = someone(&mut st, k, 60, false, NONE, NONE);
        let a = someone(&mut st, k, 30, false, lord, NONE);
        let b = someone(&mut st, k, 25, false, lord, NONE);
        for &t in &towns { st.grant_lordship(lord, t, "", crate::governance::GRANTED); }
        st.kill(lord, "died of illness".into());
        let first = st.lord_heir(lord, towns[0]);
        assert_eq!(first, a, "the elder son first");
        st.lose_lordship(towns[0]);
        st.grant_lordship(first, towns[0], "", crate::governance::INHERITED);
        assert_eq!(st.lord_heir(lord, towns[1]), b, "the second lordship to the son who holds none");
    }

    /// De jure drift: a duchy held by a crown that does not hold the kingdom title it lies in belongs to that crown's
    /// kingdom title only after `DRIFT_YEARS` of its unbroken hold, which is told.
    #[test]
    fn de_jure_drift_comes_only_after_its_years() {
        let mut st = world(6, 80);
        let (k, dk, crown) = (0..st.realms.len()).filter(|&k| st.active(k)).find_map(|k| {
            let crown = st.crown_kt(k)?;
            let cap = st.capital_of(k);
            let cd = st.towns[cap].duchy;
            st.duchies.iter().find(|(dk, d)| d.ctrl == k && Some(**dk) != cd).map(|(dk, _)| (k, *dk, crown))
        }).expect("a crown with a kingdom title and a second duchy");
        let away: DKey = (-9, 0, 0);
        st.ktitles.insert(away, KTitle { name: "the Kingdom of Elsewhere".into(), ctrl: NONE });
        { let d = st.duchies.get_mut(&dk).unwrap(); d.kt = away; d.drift = (NONE, 0); }
        // no other duchy drifts meanwhile (the rest of the world stands still, so its own counts would all come due)
        let calm = |st: &mut State| for (x, d) in st.duchies.iter_mut() { if *x != dk { d.drift = (NONE, 0); } };
        let y0 = st.year;
        calm(&mut st);
        st.drift_year();
        assert_eq!(st.duchies[&dk].drift, (k, y0));
        for _ in 1..DRIFT_YEARS {
            st.year += 1;
            calm(&mut st);
            st.drift_year();
            assert_eq!(st.duchies[&dk].kt, away, "drifted after {} years", st.year - y0);
        }
        let n0 = st.log.len();
        st.year += 1;
        calm(&mut st);
        st.drift_year();
        assert_eq!(st.duchies[&dk].kt, crown);
        assert!(st.log[n0..].iter().any(|e| e.2.starts_with("**The old right gives way.**") && e.2.contains(&st.duchies[&dk].name)));
        // a crown that loses its hold starts the count again
        { let d = st.duchies.get_mut(&dk).unwrap(); d.kt = away; d.drift = (k, st.year - DRIFT_YEARS + 1); d.ctrl = NONE; }
        st.drift_year();
        assert_eq!(st.duchies[&dk].drift, (NONE, 0));
    }

    /// A duchy's lands by right, its holder and the holder's own list of duchies stay in step through a secession (as
    /// a partition makes) and a reunion, and the record of its holders says how each tenure ended.
    #[test]
    fn a_duchys_lands_and_holder_hold_through_secession_and_reunion() {
        let mut st = world(7, 80);
        let (k, dk) = realm_and_vassal_duchy(&st);
        let duke = someone(&mut st, k, 40, false, NONE, NONE);
        st.give_duchy_of(duke, dk, k);
        let lands = |st: &State| -> Vec<usize> { st.towns.iter().filter(|t| t.alive && t.duchy == Some(dk)).map(|t| t.id).collect() };
        let before = lands(&st);
        st.check_invariants().unwrap();
        for cause in ["partition", "independence"] {
            let n = st.breakaways.len();
            st.secede(k, &[dk], duke, 0, cause);
            assert_eq!(st.breakaways.len(), n + 1, "{cause}: no new realm");
            let nid = st.breakaways[n].1;
            assert_eq!(lands(&st), before, "{cause}: the duchy's lands changed");
            assert!(st.duchies[&dk].holder == duke && st.chars[duke].duchies.contains(&dk) && st.chars[duke].realm == nid, "{cause}");
            st.check_invariants().unwrap();
            // gathered back: the duchy is the crown's to grant again, and the tenure ends so
            st.absorb(k, nid, "conquest");
            assert_eq!(lands(&st), before);
            let d = &st.duchies[&dk];
            assert_eq!(d.holder, NONE);
            assert!(!st.chars[duke].duchies.contains(&dk));
            assert_eq!(d.holders.last().map(|t| (t.who, t.end, t.to)), Some((duke, E_GATHERED, Some(st.year))));
            st.check_invariants().unwrap();
            st.give_duchy_of(duke, dk, k);
        }
    }

    /// The crowns' market charters: the duchy's towns pay the fee from their wealth to the crown, which books it, and
    /// the duchy holds the privilege after.
    #[test]
    fn a_market_charter_is_bought_by_the_towns() {
        let mut st = world(8, 80);
        let (k, dk) = realm_and_vassal_duchy(&st);
        let a = ADULT[st.realms[k].people] as i64;
        let duke = someone(&mut st, k, a + 20, false, NONE, NONE);
        st.give_duchy_of(duke, dk, k);
        st.realms[k].agenda = "trade";
        for d in st.duchies.values_mut() { d.privileges &= !MARKET; }
        for _ in 0..3000 {
            st.year += 1;
            let before: Vec<(DKey, bool, f64)> = st.duchies.iter().filter(|(_, d)| d.ctrl == k).map(|(dk, d)| {
                (*dk, d.privileges & MARKET != 0, st.towns.iter().filter(|t| t.alive && t.realm == k && t.duchy == Some(*dk)).map(|t| t.wealth).sum())
            }).collect();
            let (gold, n0) = (st.realms[k].gold, st.log.len());
            st.markets_year();
            let Some((dk, _, w0)) = before.into_iter().find(|(dk, had, _)| !had && st.duchies[dk].privileges & MARKET != 0) else { continue };
            let paid = st.realms[k].gold - gold;
            let w1: f64 = st.towns.iter().filter(|t| t.alive && t.realm == k && t.duchy == Some(dk)).map(|t| t.wealth).sum();
            assert!(paid > 0.0 && (w0 - w1 - paid).abs() < 1e-6 * paid.max(1.0), "the crown took {paid}, the towns paid {}", w0 - w1);
            assert!(st.books.iter().any(|b| b.0 == k && b.1 == "charters sold" && (b.2 - paid).abs() < 1e-9));
            assert!(st.log[n0..].iter().any(|e| e.2.contains("a charter for markets and fairs") && e.2.contains(&st.duchies[&dk].name)));
            return;
        }
        panic!("no market charter in three thousand years");
    }

    /// The realm's vassal dukes owe counsel and are called to give it: a duke a little less able than the best of the
    /// rest takes the council's seat for it, and the same person holding no duchy does not.
    #[test]
    fn a_vassal_duke_is_called_to_counsel() {
        let mut st = world(9, 60);
        let (k, dk) = realm_and_vassal_duchy(&st);
        let y = st.year;
        let r = st.realms[k].ruler;
        let rh = st.chars[r].house;
        if rh != NONE { st.houses[rh].mind = None; }
        let duke = someone(&mut st, k, 40, false, NONE, NONE);
        st.chars[duke].attrs[1] = -50.0;
        st.give_duchy_of(duke, dk, k);
        let dukes: Vec<usize> = st.duchies.values().filter(|d| d.ctrl == k && d.holder != NONE && d.holder != r && d.holder != duke && st.chars[d.holder].alive
            && st.chars[d.holder].realm == k).map(|d| d.holder).collect();
        let bonus = |c: usize| if dukes.contains(&c) { COUNSEL } else { 0.0 };
        let cands: Vec<usize> = st.living.iter().copied().filter(|&c| c != duke && c != r && st.chars[c].alive && st.chars[c].realm == k && st.chars[c].adult(y)
            && st.chars[c].disgraced_until <= y).collect();
        // the marshal's seat is filled first, by martial skill (the duke has none); the steward's by stewardship
        let marshal = cands.iter().copied().max_by(|&a, &b| (st.chars[a].attr(1, y) + bonus(a)).total_cmp(&(st.chars[b].attr(1, y) + bonus(b))).then(b.cmp(&a)));
        let skill = |st: &State, c: usize| st.chars[c].attr(2, y) + st.chars[c].skills[crate::power::skill_ix("Mercantile")] / 25.0;
        let best = cands.iter().copied().filter(|&c| Some(c) != marshal).map(|c| skill(&st, c) + bonus(c)).fold(f64::MIN, f64::max);
        let gap = best - 1.0 - skill(&st, duke);
        st.chars[duke].attrs[2] += gap;
        for (is_duke, seated) in [(true, true), (false, false)] {
            if !is_duke { st.hold_duchy(dk, NONE, 0, E_PARTED); }
            st.realms[k].council_for = NONE;
            st.realms[k].council = [NONE; 6];
            st.councils();
            assert_eq!(st.realms[k].council[1] == duke, seated, "a duke: {is_duke}");
        }
    }

    /// A crushed faction costs the crown one revocation for each duke, however many of its duchies the duke held
    /// (rules 26's "each duke stripped of a title"): a duke holding two duchies is stripped of both, remembers it once,
    /// and the crown's tyranny rises by one act's weight, not two.
    #[test]
    fn a_crushed_faction_weighs_each_duke_once() {
        let mut st = world(3, 60);
        let (k, a, b) = (0..st.realms.len()).filter(|&k| st.active(k)).find_map(|k| {
            let dks: Vec<DKey> = st.duchies.iter().filter(|(_, d)| d.ctrl == k).map(|(dk, _)| *dk).collect();
            (dks.len() >= 2).then(|| (k, dks[0], dks[1]))
        }).expect("a realm with two duchies");
        let r = st.realms[k].ruler;
        let duke = someone(&mut st, k, 40, false, NONE, NONE);
        let ix = |t: &str| PERSONALITY.iter().position(|p| *p == t).unwrap();
        let drop = ["cruel", "paranoid"].map(ix);
        st.chars[r].personality.retain(|p| !drop.contains(p));
        st.chars[r].tyranny = 0.0;
        for dk in [a, b] { st.hold_duchy(dk, duke, G_GRANTED, E_PARTED); }
        assert_eq!(st.chars[duke].duchies, vec![a, b]);
        st.resolve(k, r, "claimant", &[(duke, a), (duke, b)], NONE, false, 1);
        assert!(st.duchies[&a].holder == NONE && st.duchies[&b].holder == NONE && st.chars[duke].duchies.is_empty());
        assert_eq!(st.chars[r].tyranny, crate::governance::ACT_REVOCATION, "one duke, one revocation");
        assert_eq!(st.chars[duke].memories.iter().filter(|m| m.0 == r && m.1 == "revoked my title").count(), 1);
    }
}
