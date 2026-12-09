//! A world's key numbers, read straight from the state: what a rule change is judged by. The books tell the same
//! world in prose; a harness that compares worlds reads these instead, so no number has to be dug out of a sentence.
//!
//! Reading them changes nothing and draws nothing.

use crate::people::NONE;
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

/// How many ways a house can have begun (`BEGAN`).
pub const BEGAN_N: usize = 9;
/// How a house began, as its record shows it (`State::house_began`), in the order the calibration book prints them
/// (#74): the houses of year 0; branches of another house; consorts made up for a marriage at court (a founder with
/// no parents); houses made at a crowning for a ruler who had none; merchant houses risen on a market; and the houses
/// founded on land (rules 32): by a hero knighted for their deeds, by a merchant who bought a lordship, or by anyone
/// else with no house who was granted a lordship or a duchy, or inherited one; and any other.
pub const BEGAN: [&str; BEGAN_N] = ["founding", "branch", "consort", "crowned", "merchant", "knighted", "bought", "granted", "other"];
/// The same, as the calibration book names them.
pub const BEGAN_NAMES: [&str; BEGAN_N] = ["Founding houses (year 0)", "Branches of other houses", "Consorts made up for marriages at court",
    "Made at a crowning, for a ruler with no house", "Merchant houses", "Founded on land granted to a hero, knighted for their deeds",
    "Founded on a lordship a merchant bought", "Founded on another granted (or inherited) title", "Other"];
const HOUSES_KEYS: [&str; BEGAN_N] = ["houses_founding", "houses_branch", "houses_consort", "houses_crowned", "houses_merchant",
    "houses_knighted", "houses_bought", "houses_granted", "houses_other"];
const THRONES_KEYS: [&str; BEGAN_N] = ["thrones_founding", "thrones_branch", "thrones_consort", "thrones_crowned", "thrones_merchant",
    "thrones_knighted", "thrones_bought", "thrones_granted", "thrones_other"];
const ROUTE_KEYS: [&str; crate::governance::ROUTES_N] = ["lordships_granted", "lordships_knighted", "lordships_bought", "lordships_inherited",
    "lordships_escheated", "lordships_forfeit", "lordships_revoked"];
/// The war counts as `metrics` names them, by `hosts::TAKEN` ... (rules 43).
const WAR_COUNT_KEYS: [&str; crate::hosts::COUNTS] = ["nobles_taken", "nobles_ransomed", "nobles_died_captive", "hostages_given", "truces_broken",
    "mutinies", "regiments_deserted", "allies_called", "raids", "peaces_of_exhaustion", "peace_marriages", "men_hired"];
const THRONE_YEARS_KEYS: [&str; BEGAN_N] = ["throne_years_pct_founding", "throne_years_pct_branch", "throne_years_pct_consort",
    "throne_years_pct_crowned", "throne_years_pct_merchant", "throne_years_pct_knighted", "throne_years_pct_bought", "throne_years_pct_granted",
    "throne_years_pct_other"];

/// What the chronicle says of a forged claim brought out, of one uncovered, and of a duchy that drifts to another
/// kingdom title (rules 42): `metrics` counts them by these words.
pub const FORGED_TOLD: &str = "brings out old charters that give them a claim on";
pub const UNCOVERED_TOLD: &str = "**A forgery uncovered.**";
pub const DRIFT_TOLD: &str = "**The old right gives way.**";

/// The claims of the living and the duchies' holders through time, counted (rules 42): the calibration book's table of
/// claims and the numbers `metrics` keeps of it.
#[derive(Default)]
pub struct ClaimsTable {
    /// Claims by road (`claims::HOW`) and by title (lordship, duchy, kingdom title), and how many are strong.
    pub by_how: [usize; 5],
    pub by_rank: [usize; 3],
    pub strong: usize,
    /// Claimants with as many claims as anyone keeps (`claims::CLAIMS_MOST`).
    pub full: usize,
    /// Duchy tenures ever recorded; those that were not the crown's own (a vassal's), and of them those that came by
    /// inheritance (by the duchy's law or the house's long holding).
    pub tenures: usize,
    pub vassal_tenures: usize,
    pub inherited: usize,
    /// Duchies by law (`titles::LAWS`), and those where women inherit.
    pub laws: [usize; 5],
    pub women: usize,
}

/// The houses by how they began (`BEGAN`), and their part in the world's thrones: the calibration book's table of
/// houses, and the numbers `metrics` keeps of it (#74's "Judging it").
#[derive(Default)]
pub struct HouseTable {
    /// For each way of beginning: the houses, those that ever ruled, their years on thrones (over the world's whole
    /// history, and in its last hundred years) and the thrones they hold now.
    pub houses: [usize; BEGAN_N],
    pub ruled: [usize; BEGAN_N],
    pub years: [f64; BEGAN_N],
    pub recent: [f64; BEGAN_N],
    pub thrones: [usize; BEGAN_N],
    /// Houses founded by a hero (knighted for their deeds, or crowned after doing a hero's deed), and how many of them
    /// came to rule; the same for merchant houses (risen on a market, or founded on a lordship bought).
    pub heroes: (usize, usize),
    pub merchants: (usize, usize),
}

impl State {
    /// How house `h` began (an index into `BEGAN`), read from its record: when it was founded, the house it branched
    /// from, what its origin says, and its founder (no parents, or crowned the year it was founded). Reads the world
    /// and draws nothing.
    pub fn house_began(&self, h: usize) -> usize {
        let Some(hs) = self.houses.get(h) else { return 8 };
        if hs.founded <= 0 { return 0; }
        if hs.parent != NONE { return 1; }
        let o = hs.origin.as_str();
        if o.contains(crate::crafts::MERCHANT_ORIGIN) { return 4; }
        if o.contains(crate::governance::KNIGHTED_ORIGIN) { return 5; }
        if o.contains(crate::governance::BOUGHT_ORIGIN) { return 6; }
        if o.contains(crate::governance::LANDED_ORIGIN) || o.contains(crate::governance::HEIR_ORIGIN) { return 7; }
        match self.chars.get(hs.founder) {
            Some(f) if f.ruled.is_some_and(|r| r.1 == hs.founded) => 3,
            Some(f) if f.father == NONE && f.mother == NONE => 2,
            _ => 8,
        }
    }

    /// The houses by how they began, with their years on thrones and the thrones they hold (`HouseTable`). A reign is
    /// counted to the house its ruler belongs to, and runs to its end, the fall of its realm, or this year.
    pub fn house_table(&self) -> HouseTable {
        let y = self.year;
        let mut t = HouseTable::default();
        let began: Vec<usize> = (0..self.houses.len()).map(|h| self.house_began(h)).collect();
        for h in self.houses.ids() {
            let (b, hs) = (began[h], &self.houses[h]);
            t.houses[b] += 1;
            let ruled = hs.rulers > 0;
            if ruled { t.ruled[b] += 1; }
            let hero = b == 5 || (b == 3 && self.chars.get(hs.founder).is_some_and(|f| f.hero || f.last_deed.is_some()));
            if hero { t.heroes.0 += 1; t.heroes.1 += ruled as usize; }
            if b == 4 || b == 6 { t.merchants.0 += 1; t.merchants.1 += ruled as usize; }
        }
        for k in self.realms.iter() {
            for r in &k.reigns {
                let Some(c) = self.chars.get(r.id) else { continue };
                if c.house >= began.len() { continue; }
                let fell = if k.extinct { match (k.ended, c.died) { (Some(a), Some(b)) => Some(a.min(b)), (a, b) => a.or(b) } } else { None };
                let end = r.end.or(fell).unwrap_or(y).max(r.start);
                let b = began[c.house];
                t.years[b] += (end - r.start) as f64;
                t.recent[b] += (end - r.start.max(y - 100)).max(0) as f64;
            }
        }
        for k in 0..self.realms.len() {
            let r = self.realms[k].ruler;
            if !self.active(k) || r == NONE { continue; }
            let h = self.chars[r].house;
            if h < began.len() { t.thrones[began[h]] += 1; }
        }
        t
    }

    /// The claims of the living and the duchies' tenures and laws, counted (`ClaimsTable`). Reads the world and draws
    /// nothing.
    pub fn claims_table(&self) -> ClaimsTable {
        let mut t = ClaimsTable::default();
        for v in self.claims.values() {
            if v.len() >= crate::claims::CLAIMS_MOST { t.full += 1; }
            for c in v {
                t.by_how[(c.how as usize).min(4)] += 1;
                t.by_rank[c.title.rank() as usize] += 1;
                t.strong += c.strong as usize;
            }
        }
        for d in self.duchies.values() {
            if let Some(i) = crate::titles::LAWS.iter().position(|l| *l == d.law) { t.laws[i] += 1; }
            t.women += d.women as usize;
            for h in &d.holders {
                t.tenures += 1;
                if h.how == crate::titles::G_CROWN { continue; }
                t.vassal_tenures += 1;
                t.inherited += matches!(h.how, crate::titles::G_INHERITED | crate::titles::G_HOUSE) as usize;
            }
        }
        t
    }

    /// How many times the chronicle has said something: the reader of #74 counts its crownings this way ("a new
    /// dynasty", "a nobody raised up"). The chronicle forgets past `memory::HORIZON`, so this counts within memory.
    pub fn times_told(&self, words: &str) -> usize { self.log.iter().filter(|e| e.2.contains(words)).count() }

    /// The houses of land (`House::landed`) and their lines: (houses that first held land at least `span` years ago, those
    /// of them with no one living `span` years after). A line ended when its last member died; one with a member alive
    /// now has not. Reads the world and draws nothing.
    pub fn landed_lines(&self, span: i64) -> (usize, usize) {
        let n = self.houses.len();
        let (mut alive, mut last) = (vec![false; n], vec![i64::MIN; n]);
        for c in self.chars.iter() {
            if c.house >= n { continue; }
            if c.alive { alive[c.house] = true; } else if let Some(d) = c.died { last[c.house] = last[c.house].max(d); }
        }
        let since = self.year - span;
        let old: Vec<usize> = self.houses.ids().filter(|&h| self.houses[h].landed.is_some_and(|y| y <= since)).collect();
        let ended = old.iter().filter(|&&h| !alive[h] && last[h] <= self.houses[h].landed.unwrap() + span).count();
        (old.len(), ended)
    }

    /// The lordships of the world now: (towns with a lord, standing towns that are not a realm's seat, lords' towns
    /// whose lord is of a house).
    pub fn lordships_now(&self) -> (usize, usize, usize) {
        let towns = || self.towns.iter().filter(|t| t.alive);
        let held: Vec<usize> = towns().filter(|t| t.lord != NONE).map(|t| t.lord).collect();
        let housed = held.iter().filter(|&&c| self.chars.get(c).is_some_and(|c| c.house != NONE)).count();
        (held.len(), towns().filter(|t| !t.capital).count(), housed)
    }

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
            // who led them and how they ended, and what the commons asked short of rising (rules 35): of the risings
            // remembered, those led by one of their town's own who has kin (`populace::rising_leader` finds no one else),
            // those with no one at their head, each cause, and those crushed and won; the petitions granted, confirmed
            // and refused
            ("risings_led_with_kin", n(self.rising_leaders.iter().filter(|e| self.chars.get(e.2).is_some_and(|c| {
                c.father != crate::people::NONE || c.mother != crate::people::NONE || c.spouse != crate::people::NONE || !c.children.is_empty() || !c.former.is_empty()
            })).count())),
            ("risings_unled", n(self.rising_leaders.iter().filter(|e| e.2 == crate::people::NONE).count())),
            ("risings_over_bread", n(self.risings.iter().filter(|r| r.3 == "bread").count())),
            ("risings_over_plague", n(self.risings.iter().filter(|r| r.3 == "the plague").count())),
            ("risings_over_taxes", n(self.risings.iter().filter(|r| r.3 == "the taxes").count())),
            ("risings_over_tyrant", n(self.risings.iter().filter(|r| r.3 == "the tyrant").count())),
            ("risings_over_lord", n(self.risings.iter().filter(|r| r.3 == "their lord").count())),
            ("risings_against_occupiers", n(self.risings.iter().filter(|r| r.3 == "the occupiers").count())),
            // a town whose crown bound its labourers to the old wages rises over the labour laws (rules 34, `populace::rise`)
            ("risings_over_labour_laws", n(self.risings.iter().filter(|r| r.3 == "the labour laws").count())),
            ("risings_crushed", n(self.rising_leaders.iter().filter(|e| e.5 == "crushed").count())),
            ("risings_won", n(self.rising_leaders.iter().filter(|e| e.5 == "won").count())),
            ("petitions_relief", self.petitions[0] as f64),
            ("petitions_customs", self.petitions[1] as f64),
            ("petitions_refused", self.petitions[2] as f64),
            ("bankruptcies", n(self.bankruptcies.len()) + self.forgotten.of("bankruptcies") as f64),
            ("famines", n(self.famines.len()) + self.forgotten.of("famines") as f64),
            ("epidemics", n(self.epidemics.len()) + self.forgotten.of("epidemics") as f64),
            // the kinds of sickness (of those still remembered), the share of the towns' people immune to the plague and
            // to the pox, and what towns and crowns did against it and after it (rules 34)
            ("epidemics_flux", n(self.epidemics.iter().filter(|e| e.kind == "flux").count())),
            ("epidemics_pox", n(self.epidemics.iter().filter(|e| e.kind == "pox").count())),
            ("epidemics_sweat", n(self.epidemics.iter().filter(|e| e.kind == "sweating sickness").count())),
            ("plague_immune", { let p: f64 = standing().map(|t| t.pop).sum(); if p > 0.0 { standing().map(|t| t.immune * t.pop).sum::<f64>() / p } else { 0.0 } }),
            ("pox_immune", { let p: f64 = standing().map(|t| t.pop).sum(); if p > 0.0 { standing().map(|t| t.pox_immune * t.pop).sum::<f64>() / p } else { 0.0 } }),
            ("towns_quarantined", n(standing().filter(|t| t.quarantine > 0).count())),
            ("quarantine_held", self.epidemics.iter().map(|e| e.held as f64).sum()),
            ("towns_blamed", n(self.epidemics.iter().map(|e| e.blamed.len()).sum())),
            ("labour_laws", n(self.labour_laws.len()) + self.forgotten.of("labour laws") as f64),
            ("labour_laws_standing", n(realms().filter(|k| k.labour_law > 0).count())),
            ("hands_wanting", { let p: f64 = standing().map(|t| t.pop).sum(); if p > 0.0 { standing().map(|t| crate::disease::want_of_hands(t) * t.pop).sum::<f64>() / p } else { 0.0 } }),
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
            // the guilds' chapters in the towns (rules 40, `guilds.rs`): those standing, those holding privileges, their
            // named apprentices and journeymen now; and over the world's life, how masters came into their trades, the
            // posts that stayed empty, the strikes, the taxes refused and the charters bought
            ("chapters", n(self.chapters.len())),
            ("chapters_privileged", n(self.chapters.iter().filter(|c| c.privileges != 0).count())),
            ("apprentices", n(self.chapters.iter().map(|c| c.apprentices.len()).sum())),
            ("journeymen", n(self.chapters.iter().map(|c| c.journeymen.len()).sum())),
            ("masters_apprenticed", self.guild_books.entered[0] as f64),
            ("masters_born_to_it", self.guild_books.entered[1] as f64),
            ("masters_by_choice", self.guild_books.entered[2] as f64),
            ("masters_from_the_realm", self.guild_books.entered[3] as f64),
            ("masters_from_the_townsfolk", self.guild_books.entered[4] as f64),
            ("posts_empty", self.guild_books.empty as f64),
            ("guild_strikes", self.guild_books.strikes as f64),
            ("taxes_refused", self.guild_books.refusals as f64),
            ("charters_bought", self.guild_books.charters as f64),
        ];
        // the houses by how they began, their share of the years on thrones and the thrones they hold (#74)
        let ht = self.house_table();
        let all_years = ht.years.iter().sum::<f64>().max(1.0);
        let mut numbers = numbers;
        for b in 0..BEGAN_N {
            numbers.push((HOUSES_KEYS[b], n(ht.houses[b])));
            numbers.push((THRONES_KEYS[b], n(ht.thrones[b])));
            numbers.push((THRONE_YEARS_KEYS[b], 100.0 * ht.years[b] / all_years));
        }
        let (held, of, housed) = self.lordships_now();
        numbers.extend([
            ("hero_houses", n(ht.heroes.0)), ("hero_houses_ruled", n(ht.heroes.1)),
            ("merchant_houses", n(ht.merchants.0)), ("merchant_houses_ruled", n(ht.merchants.1)),
            ("new_dynasties", n(self.times_told("**A new dynasty.**"))), ("nobodies_raised", n(self.times_told("nobody raised up out of the ruin"))),
            ("lordships_held", n(held)), ("lordships_held_pct", if of > 0 { 100.0 * held as f64 / of as f64 } else { 0.0 }),
            ("lords_of_a_house_pct", if held > 0 { 100.0 * housed as f64 / held as f64 } else { 0.0 }),
            ("landed_houses", n(self.houses.iter().filter(|h| h.landed.is_some()).count())),
        ]);
        // how lordships have changed hands (`governance::ROUTES`)
        for (i, k) in ROUTE_KEYS.iter().enumerate() { numbers.push((k, self.lordship_routes[i] as f64)); }
        // the people made with no parents after year 0, in all and by why (#75 part 8, `State::from_nothing`)
        numbers.push(("parentless_made", self.from_nothing.iter().map(|x| x.1 as f64).sum()));
        for &(why, name) in crate::state::PARENTLESS.iter() {
            numbers.push((name, self.from_nothing.iter().find(|x| x.0 == why).map_or(0.0, |x| x.1 as f64)));
        }
        // claims and duchies as titles (rules 42)
        let c = self.claims_table();
        let (all, strong) = (c.by_how.iter().sum::<usize>(), c.strong);
        numbers.extend([
            ("claims", n(all)), ("claimants", n(self.claims.len())), ("claims_strong_pct", if all > 0 { 100.0 * strong as f64 / all as f64 } else { 0.0 }),
            ("claims_by_blood", n(c.by_how[0])), ("claims_by_marriage", n(c.by_how[1])), ("claims_by_holding", n(c.by_how[2])),
            ("claims_granted", n(c.by_how[3])), ("claims_forged", n(c.by_how[4])), ("claims_on_kingdoms", n(c.by_rank[2])),
            ("forgeries_made", n(self.times_told(FORGED_TOLD))), ("forgeries_uncovered", n(self.times_told(UNCOVERED_TOLD))),
            ("duchies_drifted", n(self.times_told(DRIFT_TOLD))),
            ("market_charters", n(self.duchies.values().filter(|d| d.privileges & crate::titles::MARKET != 0).count())),
            ("duchies_chartered", n(self.duchies.values().filter(|d| d.privileges & crate::titles::COURTS != 0).count())),
            ("duchy_tenures", n(c.tenures)), ("duchy_tenures_inherited_pct", if c.vassal_tenures > 0 { 100.0 * c.inherited as f64 / c.vassal_tenures as f64 } else { 0.0 }),
        ]);
        // hosts and wars (rules 43): their losses by cause, the war counts, and the wars that ended by how
        for (i, k) in WAR_COUNT_KEYS.iter().enumerate() { numbers.push((k, self.war_counts[i] as f64)); }
        numbers.extend([
            ("host_losses_battle", self.host_losses[crate::hosts::BATTLE]), ("host_losses_hunger", self.host_losses[crate::hosts::HUNGER]),
            ("host_losses_sickness", self.host_losses[crate::hosts::SICK]),
            ("captives_held", n(self.captives.iter().filter(|c| c.until == 0).count())), ("hostages_held", n(self.captives.iter().filter(|c| c.until > 0).count())),
            ("free_companies", self.companies.iter().map(|c| c.1).sum()),
            ("regiments", self.realms.iter().filter(|k| !k.extinct).map(|k| k.maa.iter().map(|m| m.1 as f64).sum::<f64>()).sum()),
            ("wars_won_attacker", n(self.war_book.iter().filter(|w| w.outcome == "attacker").count())),
            ("wars_won_defender", n(self.war_book.iter().filter(|w| w.outcome == "defender").count())),
            ("wars_white", n(self.war_book.iter().filter(|w| w.outcome == "white").count())),
            ("war_years_median", { let mut v: Vec<i64> = self.war_book.iter().map(|w| w.end - w.start).collect(); v.sort_unstable(); v.get(v.len() / 2).copied().unwrap_or(0) as f64 }),
            ("ransoms_paid", self.war_book.iter().map(|w| w.ransoms).sum::<f64>() + self.wars.iter().map(|w| w.ransoms).sum::<f64>()),
        ]);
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
