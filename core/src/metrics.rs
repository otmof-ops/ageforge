//! A world's key numbers, read straight from the state: what a rule change is judged by. The books tell the same
//! world in prose; a harness that compares worlds reads these instead, so no number has to be dug out of a sentence.
//!
//! Reading them changes nothing and draws nothing.

use crate::state::State;

/// The levels and running totals of a world, by name, in a fixed order.
pub struct Metrics {
    /// Sizes and totals: (name, value). All are zero or more; a ratio between two worlds is meaningful for each.
    pub numbers: Vec<(&'static str, f64)>,
    /// How many chronicle entries of each kind were told (`prose::KINDS`), then the major and the minor ones.
    pub events: Vec<(&'static str, u64)>,
    /// The bestiary: for each kind of monster, how many there have been and are, how they died and by whose hand,
    /// and what they did. Dragons first (`State::dragon_bestiary`); every name begins with its kind.
    pub bestiary: Vec<(&'static str, f64)>,
}

impl State {
    pub fn metrics(&self) -> Metrics {
        let standing = || self.towns.iter().filter(|t| t.alive);
        let realms = || self.realms.iter().filter(|k| !k.extinct);
        let living = || self.chars.iter().filter(|c| c.alive);
        let n = |x: usize| x as f64;
        use crate::dynasty::{WED_ABROAD, WED_ALLIANCE, WED_DISPENSED, WED_HOME, WED_LESSER, WED_NONE};
        // the courts' marriages of every people, of the kinds given
        let wed = |kinds: &[usize]| self.court_weddings.iter().map(|w| kinds.iter().map(|&i| w[i]).sum::<u64>()).sum::<u64>() as f64;
        // the share of the world's want of some goods that was met this year, each good counted alike
        let supply = |which: &dyn Fn(usize) -> bool| {
            let met: Vec<f64> = (0..crate::goods::G).filter(|&g| which(g) && self.trade.want.0[g] > 0.0).map(|g| (self.trade.used.0[g] / self.trade.want.0[g]).min(1.0)).collect();
            if met.is_empty() { 0.0 } else { met.iter().sum::<f64>() / met.len() as f64 }
        };
        let numbers = vec![
            ("year", self.year as f64),
            ("population", standing().map(|t| t.pop).sum()),
            ("towns", n(standing().count())),
            ("towns_founded", n(self.towns.len()) + self.forgotten.of("towns") as f64),
            ("largest_town", standing().map(|t| t.pop).fold(0.0, f64::max)),
            ("town_wealth", standing().map(|t| t.wealth.max(0.0)).sum()),
            ("realms", n(realms().count())),
            ("realms_founded", n(self.realms.len()) + self.forgotten.of("realms") as f64),
            ("realm_gold", realms().map(|k| k.gold.max(0.0)).sum()),
            ("realm_debtors", n(realms().filter(|k| k.gold < 0.0).count())),
            ("people_alive", n(living().count())),
            ("people_born", n(self.chars.len())),
            ("people_gold", living().map(|c| c.gold.max(0.0)).sum()),
            ("heroes_alive", n(living().filter(|c| c.hero).count())),
            ("highest_level", living().map(|c| c.level as f64).fold(0.0, f64::max)),
            ("houses", n(self.houses.len())),
            ("houses_with_minds", n(self.houses.iter().filter(|h| h.mind.is_some()).count())),
            // the courts' marriages over the world's life (`dynasty::marriages`): all of them, those made with a house
            // of another realm, those of them into its royal family (alliances), the spouses made up for a match (a
            // child of the realm's townsfolk, the last resort), seekers who found no one in a year, and the marriages of
            // kin by dispensation
            ("court_marriages", wed(&[WED_HOME, WED_ALLIANCE, WED_ABROAD, WED_LESSER])),
            ("marriages_between_realms", wed(&[WED_ALLIANCE, WED_ABROAD])),
            ("alliance_marriages", wed(&[WED_ALLIANCE])),
            ("spouses_made_up", wed(&[WED_LESSER])),
            ("court_seekers_unwed", wed(&[WED_NONE])),
            ("court_marriages_dispensed", wed(&[WED_DISPENSED])),
            ("wars_declared", n(self.war_log.len()) + self.forgotten.of("wars") as f64),
            ("wars_open", n(self.wars.len())),
            ("battles", n(self.battles_fought.len()) + self.forgotten.of("battles") as f64),
            // the same clashes apart: both sides under `war::SKIRMISH` men is a skirmish, anything larger a battle
            ("pitched_battles", n(self.battles_fought.iter().filter(|b| !crate::war::is_skirmish(b.4, b.5)).count())
                + (self.forgotten.of("battles") - self.forgotten.of("skirmishes").min(self.forgotten.of("battles"))) as f64),
            ("skirmishes", n(self.battles_fought.iter().filter(|b| crate::war::is_skirmish(b.4, b.5)).count()) + self.forgotten.of("skirmishes") as f64),
            ("sieges_won", self.sieges_won as f64),
            ("naval_battles", n(self.naval_battles.len()) + self.forgotten.of("naval battles") as f64),
            ("risings", n(self.risings.len()) + self.forgotten.of("risings") as f64),
            ("bankruptcies", n(self.bankruptcies.len()) + self.forgotten.of("bankruptcies") as f64),
            ("famines", n(self.famines.len()) + self.forgotten.of("famines") as f64),
            ("epidemics", n(self.epidemics.len()) + self.forgotten.of("epidemics") as f64),
            ("calamities", n(self.calamity_log.len()) + self.forgotten.of("calamities") as f64),
            ("monsters_alive", n(self.monsters.iter().filter(|m| m.alive).count())),
            ("monsters_ever", n(self.monsters.len())),
            ("monsters_slain", self.slain as f64),
            ("dungeon_delves", n(self.dungeon_log.len()) + self.forgotten.of("delves") as f64),
            ("items", n(self.items.len())),
            ("works", n(self.works.len())),
            ("myths", n(self.myths.len()) + self.forgotten.of("myths") as f64),
            ("religions", n(self.religions.len())),
            ("pirates", n(self.pirates.len())),
            ("havens", n(self.havens.len())),
            ("world_tier", self.world_tier as f64),
            ("mined", self.mined),
            ("chronicle_entries", n(self.log.len()) + self.forgotten.entries as f64),
            // the markets (`trade`): this year's, since they keep no running totals
            ("markets", n(self.trade.markets.len())),
            ("trade_links", (self.trade.links[0] + self.trade.links[1] + self.trade.links[2]) as f64),
            ("trade_links_shut", self.trade.links[3] as f64),
            ("trade_value", self.trade.value),
            ("trade_loads_sold", self.trade.moved.sum()),
            ("trade_share_of_income", { let income: f64 = standing().map(|t| t.income.max(0.0)).sum(); if income > 0.0 { self.trade.value / income } else { 0.0 } }),
            ("trade_supply_strategic", supply(&|g| crate::goods::strategic(g))),
            ("trade_supply_comforts", supply(&|g| matches!(crate::goods::GOODS[g].class, crate::goods::Class::Luxury))),
            ("trade_supply_wares", supply(&|g| g == crate::goods::WARES)),
            // the herds, the fisheries and the cloth trade (rules 30): beasts in the towns' pastures, murrains over the
            // world's life, fish salted for sale this year, and wool and cloth made and sold between towns this year
            ("herds", standing().map(|t| t.herd.unwrap_or(0.0)).sum()),
            ("murrains", n(self.murrains.len()) + self.forgotten.of("murrains") as f64),
            ("fish_salted", self.trade.made.0[crate::goods::FISH]),
            ("wool_made", self.trade.made.0[crate::goods::WOOL]),
            ("wool_sold", self.trade.moved.0[crate::goods::WOOL]),
            ("cloth_made", self.trade.made.0[crate::goods::CLOTH]),
            ("cloth_sold", self.trade.moved.0[crate::goods::CLOTH]),
        ];
        let mut events: Vec<(&'static str, u64)> = crate::prose::KINDS.iter().map(|&k| (k, 0)).collect();
        for kind in &self.log_kind {
            if let Some(e) = events.iter_mut().find(|e| e.0 == *kind) { e.1 += 1; }
        }
        for (e, n) in events.iter_mut().zip(&self.forgotten.kinds) { e.1 += n; }
        let major = self.log.iter().filter(|e| !e.1).count() as u64;
        events.push(("major", major + self.forgotten.entries - self.forgotten.minor));
        events.push(("minor", self.log.len() as u64 - major + self.forgotten.minor));
        Metrics { numbers, events, bestiary: self.dragon_bestiary() }
    }
}
