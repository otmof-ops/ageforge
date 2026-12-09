//! Hosts and the wars they fight (rules 43; #75 part 5, #76 phase 6). What a host is made of (its levies, its realm's
//! paid regiments, the companies it hires, the nobles who ride with it and its siege train); how it is fed and paid
//! through the four seasons of a campaigning year; the nobles taken for ransom; the regiments a crown can pay, and
//! what its unpaid men do; the allies a war calls, the exhaustion that ends it and the terms of its peace.
//!
//! Until rules 43 a crown bought a regiment a year whenever its treasury held 120 gold and four times what it already
//! kept, so a windfall (a sacked town, a soulstone sold) raised a standing army its taxes could never pay: in the
//! largest-host realm of seven worlds in twelve the regiments' upkeep was 1.2 to 8 times the crown's taxes, and the
//! largest host ran to 1.2% of its people (up to 3.6%) against a record of 0.3 to 1. A coinless crown's debt was
//! floored, so its unpaid regiments stayed for ever. `research/2026-12-09-armies-and-wars/` holds the record each number
//! comes from, and says which numbers are design.

use crate::people::*;
use crate::state::State;
use crate::tables::*;
use crate::war::{MUSTER, REGIMENT};

/// The four seasons of a campaigning year, one march of the hosts each (`war::armies_year`).
pub const SEASONS: [&str; 4] = ["spring", "summer", "autumn", "winter"];
/// The season of the harvest, when the levies go home, and winter, when a host at home goes into quarters.
pub const HARVEST: usize = 2;
pub const WINTER: usize = 3;
/// A season's food for one man, in mouths fed for a year.
pub const SEASON_FOOD: f64 = 0.25;
/// The food a host takes from its realm's granaries at its muster, in seasons: an army "can only carry a couple of
/// weeks of supplies" on its men's backs (Devereaux), and a season's in its carts and on its pack beasts (the Black
/// Prince's raiders of 1355 marched with "a large supply train" and some 15,000 horses). Design.
pub const CARRIED: f64 = 1.0;
/// The share of a country's stores (its town's granary and the beasts in its fields) a host takes in a season: an army
/// on the march "can only actually pull in 5-15% of the available food in an area" (Devereaux). A host that sits
/// before a town strips twice as much.
pub const FORAGE: f64 = 0.1;
/// The share of the men a host cannot feed in a season who leave it or die. Design.
pub const HUNGER_LOSS: f64 = 0.5;
/// Sickness in the field: the share of a host lost to it in a season, by season (the flux of the summer and autumn
/// camps, the cold of winter), and how much worse before a town, where a host sits in its own filth: Harfleur (1415)
/// lost up to 5,000 men "principally to disease" in five weeks and sent 1,330 home sick, where Agincourt cost the
/// English 100 to 250 dead. Design, set so that over a world the hosts lose more to hunger and sickness than to battle.
pub const SICKNESS: [f64; 4] = [0.03, 0.04, 0.04, 0.06];
pub const SIEGE_SICKNESS: f64 = 1.5;
/// A host seeks battle only with a host it outmatches by this much (`war::pick_target`); against an equal it besieges
/// and harries instead, as Vegetius taught and the French did before the Black Prince in 1355. Design.
pub const BATTLE_EDGE: f64 = 1.2;
/// Harrying by a hostile country: the share of a host lost to ambush and stragglers in a season in enemy land.
pub const HOSTILE: f64 = 0.005;
/// A host past this many men (on the host's own scale) sickens faster: crowded camps.
pub const CROWDED: f64 = 20000.0 * MUSTER;
/// A man of a hired company is paid this much gold a season: twice what a regiment's man of the cheapest kind costs
/// (a regiment's upkeep is eight a year for each point of its `MAA` cost, ten men). Design.
pub const HIRE_WAGE: f64 = 0.4;
/// The free companies go home, settle or die at this share a year (the companies of the 1360s lasted a decade).
pub const COMPANIES_EBB: f64 = 0.2;
/// The siege train: a crown at war over land buys engines at a host's muster, at `ENGINE_COST` each, at most
/// `ENGINES_MOST` (Edward I came to Stirling in 1304 with twelve) and one for every `ENGINE_CREW` of its paid men,
/// spending no more than `TRAIN_SHARE` of its treasury. Each speeds a siege by `TRAIN_SPEED`; a host with a train
/// marches `TRAIN_SLOW` cells fewer a season.
pub const ENGINE_COST: f64 = 10.0;
pub const ENGINES_MOST: f64 = 12.0;
pub const ENGINE_CREW: f64 = 10.0;
pub const TRAIN_SHARE: f64 = 0.2;
pub const TRAIN_SPEED: f64 = 0.05;
pub const TRAIN_SLOW: usize = 2;
/// At most this many of a realm's landed nobles ride with its host.
pub const NOBLES_MOST: usize = 6;
/// The chance that a noble of a broken host is taken (scaled by how heavily it was beaten) and that one is killed
/// (scaled by `fates::peril`). Design: a rout took knights by the score, "to capture and ransom knights rather than kill
/// them" was the custom of the age.
pub const TAKEN_CHANCE: f64 = 0.3;
pub const SLAIN_CHANCE: f64 = 0.05;
/// The chance that a ruler is in their seat when it falls, and taken with it.
pub const SEAT_TAKEN: f64 = 0.3;
/// A ruler's ransom, in years of their crown's revenue: Richard I's 150,000 marks were "up to three times the annual
/// income for the English Crown"; a noble's is the same years of the revenue of the towns they hold, and at least
/// `RANSOM_LEAST`.
pub const RANSOM_YEARS: f64 = 2.0;
pub const RANSOM_LEAST: f64 = 5.0;
/// The dangers of a year in a captor's keep, scaled by `fates::peril` (design): John II died in captivity in 1364.
pub const CAPTIVE_DEATH: f64 = 0.03;
/// Of the unpaid regiments, the share that desert in a year (design); a crown that owes a year's wages faces a mutiny.
pub const DESERTING: f64 = 0.5;
/// A crown's ordinary revenue, as its books name it: its taxes, its customs, the tribute paid it and its mine royalties
/// (not loot, indemnities or a windfall sold). Edward III's ordinary income "averaged little over £10,000 a year"
/// against some £30,000 a year spent on war in the 1330s (Medievalists.net): wars were paid for with grants, loans and
/// plunder, a standing force only with the ordinary revenue.
pub const REVENUE: [&str; 4] = ["taxes", "customs", "tribute in", "mine royalties"];
/// The charges a crown pays out of it before its soldiers: the upkeep of its buildings and the interest on its debts.
pub const CHARGES: [&str; 2] = ["buildings upkeep", "interest"];
/// War exhaustion, 0 to 100 (design): so much for each year of war, for each part in a hundred of its people lost, for
/// each year of revenue it owes, and for the whole of its towns held by the enemy.
pub const EXHAUST_YEAR: f64 = 3.0;
pub const EXHAUST_LOSS: f64 = 3.0;
pub const EXHAUST_DEBT: f64 = 10.0;
pub const EXHAUST_HELD: f64 = 60.0;
/// A side this exhausted sues for peace; two this exhausted make a truce of mutual exhaustion, as England and France
/// did at Calais in 1347, both "financially and militarily exhausted".
pub const SUE: f64 = 70.0;
pub const BOTH_SUE: f64 = 50.0;
/// How far behind a side that sues must be for its enemy to win on terms, rather than to make a white peace.
pub const TERMS_SCORE: f64 = 20.0;
/// A broken truce: the legitimacy its breaker loses, as a man forsworn ("the failure of the treaty of Tours and the
/// renewal of hostilities brought down the English government of the day"), and the years no ally answers the call of
/// the realm that broke it.
pub const TRUCE_BROKEN: f64 = 15.0;
pub const FORSWORN_YEARS: i64 = 20;
/// Who breaks a truce (`war::ambitions_year`): a ruler owed vengeance on the other realm, or an ambitious one, wrathful
/// or arrogant, whose host is `BREAK_POWER` times the other's; and then on a draw of `BREAK_CHANCE` in a year their urge
/// to war is upon them. Design.
pub const BREAK_POWER: f64 = 2.0;
pub const BREAK_CHANCE: f64 = 0.1;
/// The years of a truce: after a war won, and the least after a peace of exhaustion, which runs to `TRUCE_WON` as both
/// sides are worn. The record's truces ran from two years (Bordeaux, 1357; Tours, 1444) to twenty-eight (Paris, 1396).
pub const TRUCE_WON: i64 = 15;
pub const TRUCE_LEAST: i64 = 5;
/// The chance that a peace of exhaustion is sealed by a marriage of the two ruling houses, where there is a match.
pub const PEACE_MARRIAGE: f64 = 0.5;
/// The war score a raid is worth to the side that rides it.
pub const RAID_SCORE: f64 = 3.0;
/// A raid's harm to the country it harries (the chevauchée): the share of its town's granary burned and of its wealth
/// carried off; the beasts it drives off it eats (`feed`).
pub const RAID_BURN: f64 = 0.3;
pub const RAID_LOOT: f64 = 0.1;
/// What an ally's bond to a side is worth to its answer: rulers wed or parent and child, brothers and sisters, a child
/// married into the other's family, a realm bound by tribute.
pub const BOND_WED: f64 = 1.0;
pub const BOND_KIN: f64 = 0.7;
pub const BOND_IN_LAW: f64 = 0.5;
pub const BOND_TRIBUTE: f64 = 0.6;
/// The chance an ally answers a call: this times its bond, more as its ruler thinks well of the caller.
pub const ANSWER: f64 = 0.6;

/// The war counts (`State::war_counts`), by index.
pub const TAKEN: usize = 0;
pub const RANSOMED: usize = 1;
pub const DIED_CAPTIVE: usize = 2;
pub const HOSTAGES: usize = 3;
pub const TRUCES_BROKEN: usize = 4;
pub const MUTINIES: usize = 5;
pub const DESERTED: usize = 6;
pub const ALLIES: usize = 7;
pub const RAIDS: usize = 8;
pub const EXHAUSTED: usize = 9;
pub const PEACE_MARRIAGES: usize = 10;
pub const HIRED: usize = 11;
pub const COUNTS: usize = 12;
/// The kinds of a host's losses (`State::host_losses`).
pub const BATTLE: usize = 0;
pub const HUNGER: usize = 1;
pub const SICK: usize = 2;

impl State {
    // ------------------------------------------------------------ pay
    /// What a realm's regiments cost it a year (the `MAA` upkeep): eight gold for each point of a regiment's cost.
    pub fn wages(&self, k: usize) -> f64 { self.realms[k].maa.iter().map(|&(m, n)| MAA[m].2 * n as f64).sum::<f64>() * 8.0 }

    /// What the ordinary revenue of a crown left it last year once its standing charges were paid (`REVENUE` less
    /// `CHARGES`): what can pay a standing force year after year. It draws nothing.
    pub fn free_revenue(&self, k: usize) -> f64 {
        self.ledger.get(&(self.year - 1, k)).map(|row| row.iter().map(|x| if REVENUE.contains(&x.0) { x.1 } else if CHARGES.contains(&x.0) { x.1.min(0.0) } else { 0.0 }).sum::<f64>()).unwrap_or(0.0)
    }

    /// A crown's revenue a year, as its lenders reckon it (`stewardship::credit_line`). It draws nothing.
    pub fn revenue(&self, k: usize) -> f64 { let r = &self.realms[k]; (r.income * r.tax_now * r.collect).max(1.0) }

    /// The crown pays what it owes its regiments, and its unpaid men answer (rules 43). Arrears are paid first from
    /// what the treasury holds; of the regiments still unpaid, `DESERTING` of the share their wages are owed go home, their
    /// pay forfeit; and a crown that owes a full year's wages faces a mutiny: its regiments seize its richest town, take
    /// their pay from its people and go their own way, to the free companies. Nothing is drawn.
    pub fn arrears_year(&mut self, k: usize) {
        if self.realms[k].arrears <= 0.0 { return; }
        let wages = self.wages(k);
        if wages <= 0.0 { self.realms[k].arrears = 0.0; return; }
        let pay = self.realms[k].arrears.min(self.realms[k].gold.max(0.0));
        if pay > 0.0 {
            self.realms[k].gold -= pay;
            self.realms[k].arrears -= pay;
            self.books.push((k, "arrears paid", -pay, String::new(), NONE));
        }
        let owed = self.realms[k].arrears;
        if owed <= 1e-9 { self.realms[k].arrears = 0.0; return; }
        if owed >= wages { self.regiments_mutiny(k); return; }
        let regs: u32 = self.realms[k].maa.iter().map(|x| x.1).sum();
        let go = (regs as f64 * owed / wages * DESERTING).round() as u32;
        if go == 0 { return; }
        let gone = self.let_go(k, go, false);
        if gone == 0 { return; }
        self.realms[k].arrears *= 1.0 - gone as f64 / regs as f64;
        self.war_counts[DESERTED] += gone as u64;
        let r = self.realms[k].ruler;
        let text = format!("{} of {} {} home unpaid; {} owes them {} gold.", crate::prose::cap(&crate::prose::count(gone as i64, "regiment")), self.realms[k].name,
                           if gone == 1 { "goes" } else { "go" }, if r != NONE { self.who(r) } else { "the crown".into() }, crate::economy::thousands(owed));
        self.say("war", text, true);
    }

    /// A year unpaid, a crown's regiments mutiny (rules 43): they seize its richest town and take what they are owed
    /// from it (as the Spanish Army of Flanders took Hoogstraten in 1602), its people's mood sours, the crown is shamed,
    /// and the regiments go their own way to the free companies. Nothing is drawn.
    fn regiments_mutiny(&mut self, k: usize) {
        let owed = self.realms[k].arrears;
        self.realms[k].arrears = 0.0;
        let regs: u32 = self.realms[k].maa.iter().map(|x| x.1).sum();
        let towns = self.alive_towns_of(k);
        let Some(&t) = towns.iter().max_by(|&&a, &&b| self.towns[a].wealth.total_cmp(&self.towns[b].wealth).then(b.cmp(&a))) else { return };
        let take = owed.min(self.towns[t].wealth.max(0.0));
        self.towns[t].wealth -= take;
        if let Some(m) = self.towns[t].mood_p { self.towns[t].mood_p = Some(m - 10.0); }
        self.let_go(k, regs, true);
        self.war_counts[MUTINIES] += 1;
        let r = self.realms[k].ruler;
        if r != NONE { let l = self.chars[r].legitimacy.unwrap_or(50.0); self.chars[r].legitimacy = Some((l - 5.0).max(0.0)); }
        let text = format!("**Mutiny.** Unpaid for a year, the regiments of {} seize {} and take {} gold from its people as their pay, then go their own way as free companies.",
                           self.realms[k].name, self.towns[t].name, crate::economy::thousands(take));
        self.say("war", text, false);
    }

    /// Lets `n` of a realm's regiments go, the cheapest first (the common soldiers desert first): to the free companies
    /// of its seat's land when `companies`, home otherwise. Its host in the field loses their men. How many went. Draws
    /// nothing.
    pub fn let_go(&mut self, k: usize, n: u32, companies: bool) -> u32 {
        let mut gone = 0;
        while gone < n && !self.realms[k].maa.is_empty() {
            let realm = &mut self.realms[k];
            let j = (0..realm.maa.len()).min_by(|&a, &b| MAA[realm.maa[a].0].2.total_cmp(&MAA[realm.maa[b].0].2).then(a.cmp(&b))).unwrap();
            realm.maa[j].1 -= 1;
            if realm.maa[j].1 == 0 { realm.maa.remove(j); }
            gone += 1;
        }
        if gone == 0 { return 0; }
        let men = gone as f64 * REGIMENT;
        if companies { self.paid_off(k, men); } else { self.shed(k, men); }
        gone
    }

    /// A realm's host in the field loses `men` of its paid regiments, which have gone (deserted, paid off or mutinied).
    /// Draws nothing.
    pub fn shed(&mut self, k: usize, men: f64) {
        if let Some(ai) = self.armies.iter().position(|a| a.realm == k && !a.rebel && a.men > 0.0) {
            let a = &mut self.armies[ai];
            let paid = (a.men - a.levies - a.hired).max(0.0);
            let off = men.min(paid);
            a.men -= off;
            a.paid0 = (a.paid0 - off).max(0.0);
        }
    }

    /// `men` of a realm's regiments are paid off (or turn their backs on it): they leave its host if it is in the field,
    /// and join the free companies of its seat's land. Draws nothing.
    pub fn paid_off(&mut self, k: usize, men: f64) {
        self.shed(k, men);
        let seat = self.capital_of(k);
        if seat != NONE { let land = self.towns[seat].landmass; self.add_companies(land, men); }
    }

    /// Men join the free companies of a landmass.
    pub fn add_companies(&mut self, land: i32, men: f64) {
        if men <= 0.0 { return; }
        match self.companies.iter_mut().find(|c| c.0 == land) { Some(c) => c.1 += men, None => self.companies.push((land, men)) }
    }

    /// The free companies dwindle as their men go home, settle and die (`COMPANIES_EBB`); a band of fewer than a man is
    /// gone. Draws nothing.
    pub fn companies_year(&mut self) {
        for c in self.companies.iter_mut() { c.1 *= 1.0 - COMPANIES_EBB; }
        self.companies.retain(|c| c.1 >= 1.0);
    }

    // ------------------------------------------------------------ the muster
    /// The nobles of realm `k` who could ride with its host: the holders of its duchies and the lords of its towns, grown,
    /// alive, of the realm, neither its ruler, nor undead, nor anyone's captive, in id order, at most `NOBLES_MOST`,
    /// `but` aside (the host's commander). Draws nothing.
    pub fn nobles_of(&self, k: usize, but: usize) -> Vec<usize> {
        let y = self.year;
        let r = self.realms[k].ruler;
        let mut v: Vec<usize> = self.duchies.values().filter(|d| d.ctrl == k).map(|d| d.holder).collect();
        v.extend(self.alive_towns_of(k).into_iter().map(|t| self.towns[t].lord));
        v.retain(|&c| c != NONE && c != r && c != but && self.chars.has(c) && { let cc = &self.chars[c]; cc.alive && cc.realm == k && cc.adult(y) && !cc.undead } && !self.is_captive(c));
        v.sort_unstable();
        v.dedup();
        v.truncate(NOBLES_MOST);
        v
    }

    /// A realm musters its host (rules 43; warfare.raise_army): its levies, as many as its granaries can send out with
    /// food for `CARRIED` seasons (a realm whose harvest failed sends fewer); all its paid regiments and the watch of its
    /// strongholds; the free companies of its seat's land its treasury can pay for a year beyond its reserve; its landed
    /// nobles; and for a war over land, a siege train. The food goes out of its towns' granaries. One host to a realm.
    pub fn muster(&mut self, k: usize) -> Option<usize> {
        if self.armies.iter().any(|a| a.realm == k && !a.rebel && a.men > 0.0) { return None; }
        let cap = self.capital_of(k);
        if cap == NONE { return None; }
        let y = self.year;
        let towns = self.alive_towns_of(k);
        let realm = &self.realms[k];
        let paid: f64 = realm.maa.iter().map(|&(_, n)| n as f64 * REGIMENT).sum();
        let paid_q: f64 = realm.maa.iter().map(|&(m, n)| MAA[m].1 * n as f64 * REGIMENT).sum();
        let watch: f64 = self.strongholds.iter().filter(|s| s.alive && s.realm == k).map(|s| s.garrison).sum::<f64>() * MUSTER;
        // the levy, as far as the granaries can feed it: the paid men's food goes out first
        let stores: f64 = towns.iter().map(|&t| self.towns[t].granary.unwrap_or(0.0).max(0.0)).sum();
        let per = SEASON_FOOD * CARRIED;
        let levies = (realm.levy * 0.6).min(((stores - (paid + watch) * per) / per).max(0.0));
        // the free companies its treasury can pay for a year, beyond a reserve of what its regiments cost it a year
        let land = self.towns[cap].landmass;
        let pool = self.companies.iter().find(|c| c.0 == land).map(|c| c.1).unwrap_or(0.0);
        let chest = realm.gold - 120.0 - self.wages(k);
        let hired = if pool >= 1.0 && chest > 0.0 { pool.min(chest / (4.0 * HIRE_WAGE)).floor() } else { 0.0 };
        let men = levies + paid + watch + hired;
        if men < 50.0 * MUSTER { return None; }
        if hired > 0.0 {
            if let Some(c) = self.companies.iter_mut().find(|c| c.0 == land) { c.1 -= hired; }
            self.companies.retain(|c| c.1 >= 1.0);
            self.war_counts[HIRED] += hired as u64;
        }
        // the food it carries, out of the granaries by what each holds
        let food = self.take_grain(&towns, men * per);
        let r = self.realms[k].ruler;
        let mar = self.realms[k].council[0];
        let free = |c: usize| c != NONE && !self.is_captive(c);
        let cmd = if free(r) && self.chars[r].has_trait("brave") && self.chars[r].adult(y) { r } else if free(mar) { mar } else if free(r) { r } else { NONE };
        let nobles = self.nobles_of(k, cmd);
        // a siege train for a war over land
        let land_war = self.wars.iter().any(|w| (w.attacker == k && w.goal_duchy.is_some()) || w.allies.iter().any(|a| a.0 == k && a.2.is_some()));
        let gold = self.realms[k].gold;
        let train = if land_war && gold > 0.0 { ENGINES_MOST.min((paid / ENGINE_CREW).floor()).min((TRAIN_SHARE * gold / ENGINE_COST).floor()).max(0.0) } else { 0.0 };
        if train > 0.0 {
            self.realms[k].gold -= train * ENGINE_COST;
            self.books.push((k, "siege train", -train * ENGINE_COST, format!("builds {} siege engines", train as i64), NONE));
        }
        let id = self.next_army;
        self.next_army += 1;
        let name = format!("the host of {}", self.realms[k].name);
        self.armies.push(Army { id, realm: k, pos: self.towns[cap].pos, men, quality: (levies + paid_q + 1.2 * hired) / men.max(1.0), commander: cmd, morale: 1.0,
                                siege: 0.0, rebel: false, rebel_of: NONE, home: NONE, name, why: "", done: false, levies, hired, paid0: paid + watch,
                                nobles, train, supply: food, owed: 0.0 });
        self.realms[k].gold -= men * 0.004 / MUSTER;
        self.books.push((k, "muster", -men * 0.004, format!("musters {} men", crate::economy::thousands(men)), NONE));
        if hired >= 1.0 {
            let text = format!("{} hires {} men of the free companies for the war.", self.realms[k].name, crate::economy::thousands(hired));
            self.say("war", text, true);
        }
        Some(id)
    }

    /// Spring (rules 43): a realm at war takes the field again. One with no host in the field musters a new one, unless
    /// it is too worn to (`SUE`); a host whose levies went home at the harvest calls them back, as many as the
    /// granaries can feed. Nothing is drawn.
    pub fn spring_muster(&mut self) {
        for k in 0..self.realms.len() {
            if !self.active(k) || !self.war[k].iter().any(|&w| w) { continue; }
            let worn = self.wars.iter().any(|w| (w.attacker == k && w.exhaustion[0] >= SUE) || (w.defender == k && w.exhaustion[1] >= SUE));
            match self.armies.iter().position(|a| a.realm == k && !a.rebel && a.men > 0.0) {
                None => { if !worn { self.muster(k); } }
                Some(ai) if self.armies[ai].levies < 1e-9 && !worn => {
                    let towns = self.alive_towns_of(k);
                    let stores: f64 = towns.iter().map(|&t| self.towns[t].granary.unwrap_or(0.0).max(0.0)).sum();
                    let per = SEASON_FOOD * CARRIED;
                    let levies = (self.realms[k].levy * 0.6).min(stores / per).max(0.0);
                    if levies <= 0.0 { continue; }
                    let food = self.take_grain(&towns, levies * per);
                    let a = &mut self.armies[ai];
                    a.quality = (a.quality * a.men + levies) / (a.men + levies);
                    a.men += levies;
                    a.levies = levies;
                    a.supply += food;
                }
                _ => {}
            }
        }
    }

    /// Takes up to `want` mouths' food from the granaries of `towns`, from each by what it holds (purveyance), and never
    /// leaves one below nothing: what was taken. Draws nothing.
    pub fn take_grain(&mut self, towns: &[usize], want: f64) -> f64 {
        let stores: f64 = towns.iter().map(|&t| self.towns[t].granary.unwrap_or(0.0).max(0.0)).sum();
        let take = want.max(0.0).min(stores);
        if take <= 0.0 { return 0.0; }
        for &t in towns { if let Some(g) = self.towns[t].granary { self.towns[t].granary = Some((g - take * g.max(0.0) / stores).max(0.0)); } }
        take
    }

    // ------------------------------------------------------------ the seasons in the field
    /// Takes `lost` men from a host, from its levies, hired and paid men alike. Draws nothing.
    pub fn thin(&mut self, ai: usize, lost: f64) {
        let a = &mut self.armies[ai];
        if a.men <= 0.0 { return; }
        let keep = ((a.men - lost) / a.men).clamp(0.0, 1.0);
        a.men *= keep;
        a.levies *= keep;
        a.hired *= keep;
    }

    /// The harvest (rules 43): a host's levies go home to bring it in, unless the crown keeps them: before a town it is
    /// besieging, in a last stand, or with an enemy host on its own land. Kept men are the next harvest's missing hands
    /// (`Realm::kept`). A host of none but levies goes home with them. Nothing is drawn.
    pub fn harvest_home(&mut self, ai: usize) {
        let (k, levies) = (self.armies[ai].realm, self.armies[ai].levies);
        if k == NONE || levies <= 0.0 { return; }
        let pos = self.armies[ai].pos;
        let o = self.owner.at(pos.0, pos.1);
        let at_home = o >= 0 && self.towns[o as usize].realm == k;
        let invaded = at_home && self.armies.iter().any(|b| b.men > 0.0 && !b.rebel && b.realm != NONE && b.realm != k && self.war[b.realm][k]
            && (b.pos.0 as f64 - pos.0 as f64).hypot(b.pos.1 as f64 - pos.1 as f64) < 30.0);
        if self.armies[ai].siege > 0.0 || self.realms[k].last_stand || invaded {
            self.realms[k].kept += levies;
            let text = format!("{} keeps its levies in the field past the harvest.", self.realms[k].name);
            self.say("war", text, true);
            return;
        }
        let a = &mut self.armies[ai];
        a.quality = if a.men - levies > 1e-9 { ((a.quality * a.men - levies) / (a.men - levies)).max(0.5) } else { a.quality };
        a.men -= levies;
        a.levies = 0.0;
        if a.men < 1e-9 { a.men = 0.0; }
    }

    /// A host's season in the field (rules 43): it eats, and sickens. Outside enemy land its realm's purveyors feed it
    /// from the granary of the town whose land it stands on; in enemy land it forages that town's stores and beasts (`FORAGE`,
    /// twice as much before a town); what it cannot find it eats from what it carries, and its unfed men leave it or
    /// die (`HUNGER_LOSS`). Sickness takes its share by the season, before a town, in a hostile country and in a
    /// crowded camp. The losses are counted (`State::host_losses`) and set against its side in its war. Draws nothing.
    pub fn feed(&mut self, ai: usize, tick: usize, sieging: bool) {
        let (k, men, pos) = (self.armies[ai].realm, self.armies[ai].men, self.armies[ai].pos);
        if men <= 0.0 { return; }
        let o = self.owner.at(pos.0, pos.1);
        let town = if o >= 0 { o as usize } else { NONE };
        let tk = if town != NONE { self.towns[town].realm } else { NONE };
        let hostile = k != NONE && tk != NONE && tk != k && self.war[k][tk];
        let mut hunger = 0.0;
        if k != NONE {
            let need = men * SEASON_FOOD;
            let mut got = 0.0;
            if tk == k {
                // at home the crown's purveyors take what it eats from its towns' granaries on the land it stands on, by
                // what each holds (purveyance: "a compulsory sale of provisions to royal officials", Krug)
                let land = self.map.landmass.at(pos.0, pos.1);
                let towns: Vec<usize> = self.alive_towns_of(k).into_iter().filter(|&t| self.towns[t].landmass == land).collect();
                got = self.take_grain(&towns, need);
            } else if town != NONE && !hostile {
                // among allies, or passing through a country at peace with it, it buys from the town whose land it is on
                let g = self.towns[town].granary.unwrap_or(0.0).max(0.0);
                got = need.min(g);
                self.towns[town].granary = Some(g - got);
            } else if hostile {
                let share = FORAGE * if sieging { 2.0 } else { 1.0 };
                let cap = need + (men * SEASON_FOOD * CARRIED - self.armies[ai].supply).max(0.0);
                let g = self.towns[town].granary.unwrap_or(0.0).max(0.0);
                let grain = (g * share).min(cap);
                self.towns[town].granary = Some(g - grain);
                got = grain;
                if got < cap {
                    if let Some(h) = self.towns[town].herd {
                        let beasts = (h * share).min((cap - got) / crate::economy::FLESH_A_HEAD);
                        self.towns[town].herd = Some(h - beasts);
                        got += beasts * crate::economy::FLESH_A_HEAD;
                    }
                }
            }
            let a = &mut self.armies[ai];
            if got >= need { a.supply += got - need; }
            else {
                let from = (need - got).min(a.supply);
                a.supply -= from;
                hunger = (need - got - from) / SEASON_FOOD * HUNGER_LOSS;
            }
            // what the men left can carry: the carts of the dead are not kept full
            a.supply = a.supply.min((men - hunger).max(0.0) * SEASON_FOOD * CARRIED);
        }
        let terrain = match self.map.terrain.at(pos.0, pos.1) { SWAMP => 1.5, MOUNTAIN | crate::tables::DESERT => 1.3, _ => 1.0 };
        let sick = men * (SICKNESS[tick] * terrain * if sieging { SIEGE_SICKNESS } else { 1.0 } + 0.004 * (men / CROWDED - 1.0).max(0.0))
            + if hostile { men * HOSTILE } else { 0.0 };
        let hunger = hunger.min(men);
        let sick = sick.min(men - hunger);
        self.thin(ai, hunger + sick);
        self.host_losses[HUNGER] += hunger;
        self.host_losses[SICK] += sick;
        // set to its war: against the realm whose land it stands on, or else the first foe it has a war with
        if k != NONE {
            let foe = if hostile && self.war_of(k, tk).is_some() { Some(tk) } else { (0..self.realms.len()).find(|&f| self.war[k][f] && self.war_of(k, f).is_some()) };
            if let Some(f) = foe { self.war_loss(k, f, hunger + sick); }
        }
    }

    /// A host's hired companies are paid for the season from its crown's treasury, into debt as far as its lenders
    /// carry it (rules 43). Unpaid, half of them desert back to the free companies, and companies owed two seasons
    /// plunder the country they stand in to pay themselves and are gone. Nothing is drawn.
    pub fn pay_companies(&mut self, ai: usize) {
        let (k, hired) = (self.armies[ai].realm, self.armies[ai].hired);
        if k == NONE || hired < 1e-9 { return; }
        let wage = hired * HIRE_WAGE;
        let can = self.can_raise(k).unwrap_or(self.realms[k].gold.max(0.0));
        if can >= wage {
            self.realms[k].gold -= wage;
            self.books.push((k, "companies", -wage, String::new(), NONE));
            self.armies[ai].owed = 0.0;
            return;
        }
        self.armies[ai].owed += wage;
        let pos = self.armies[ai].pos;
        let land = self.map.landmass.at(pos.0, pos.1);
        if self.armies[ai].owed >= 2.0 * wage {
            // they take their pay from the country they stand in, and are gone
            let o = self.owner.at(pos.0, pos.1);
            let place = if o >= 0 { let t = o as usize; let take = self.armies[ai].owed.min(self.towns[t].wealth.max(0.0)); self.towns[t].wealth -= take; self.towns[t].name.clone() } else { "the country".into() };
            let a = &mut self.armies[ai];
            a.men -= a.hired;
            a.hired = 0.0;
            a.owed = 0.0;
            self.add_companies(land, hired);
            let text = format!("The unpaid companies of {} plunder {place} to pay themselves, and leave its service.", self.realms[k].name);
            self.say("war", text, true);
        } else {
            let go = hired * 0.5;
            let a = &mut self.armies[ai];
            a.men -= go;
            a.hired -= go;
            self.add_companies(land, go);
        }
    }

    /// The chevauchée (rules 43): a host in enemy land that neither fought nor sat before a town this season harries the
    /// country of the town whose land it stands on, burning `RAID_BURN` of its granary and carrying off `RAID_LOOT` of its
    /// wealth, which pays the host's hired companies first and then its crown. The beasts it drives off are what it eats,
    /// counted in its forage (`feed`): a raid that drove them off as well took a war-torn country's herds twice a season,
    /// and the meat of a small world's towns fell to under 2% of their food. A country is harried once a year, by a host
    /// or a beast. The raid scores for the raider's side. Nothing is drawn.
    pub fn raid(&mut self, ai: usize) {
        let (k, pos) = (self.armies[ai].realm, self.armies[ai].pos);
        if k == NONE || self.armies[ai].rebel { return; }
        let o = self.owner.at(pos.0, pos.1);
        if o < 0 { return; }
        let t = o as usize;
        let tk = self.towns[t].realm;
        let y = self.year;
        if !self.towns[t].alive || tk == k || !self.war[k][tk] || self.towns[t].raided_year == y { return; }
        let s = &mut self.towns[t];
        if let Some(g) = s.granary { s.granary = Some(g * (1.0 - RAID_BURN)); }
        let loot = (s.wealth * RAID_LOOT).max(0.0);
        s.wealth -= loot;
        if let Some(m) = s.mood_p { s.mood_p = Some(m - 3.0); }
        s.raided = Some("harried");
        s.raided_by = NONE;
        s.raided_year = y;
        let owed = self.armies[ai].owed.min(loot);
        self.armies[ai].owed -= owed;
        self.realms[k].gold += loot - owed;
        self.books.push((k, "loot", loot - owed, String::new(), NONE));
        self.war_counts[RAIDS] += 1;
        self.war_score(k, tk, RAID_SCORE, 2);
        if self.towns[t].capital {
            let text = format!("{} harries the country around {}, seat of {}, and burns what it cannot carry.", crate::prose::cap(&self.armies[ai].name), self.towns[t].name, self.realms[tk].name);
            self.say("war", text, true);
        }
    }

    /// A host goes home (rules 43): its levies to their fields, its hired companies paid off to the free companies of
    /// the land it stands on, and its paid regiments to their realm as many as are left: the realm keeps the share of
    /// each kind of regiment that came home. Draws nothing.
    pub fn disband(&mut self, ai: usize) {
        let a = &self.armies[ai];
        let (k, rebel, men, pos) = (a.realm, a.rebel, a.men, a.pos);
        let (hired, paid, paid0) = (a.hired, (a.men - a.levies - a.hired).max(0.0), a.paid0);
        if !rebel && k != NONE {
            let land = self.map.landmass.at(pos.0, pos.1);
            if men > 0.0 { self.add_companies(land, hired); }
            if paid0 > 0.0 && paid < paid0 && !self.realms[k].extinct {
                let back = paid / paid0;
                for m in self.realms[k].maa.iter_mut() { m.1 = (m.1 as f64 * back).round() as u32; }
                self.realms[k].maa.retain(|m| m.1 > 0);
            }
        }
        let a = &mut self.armies[ai];
        a.men = 0.0;
        a.levies = 0.0;
        a.hired = 0.0;
        a.paid0 = 0.0;
    }

    // ------------------------------------------------------------ prisoners and ransom
    /// Whether person `c` is held by another realm. Draws nothing.
    pub fn is_captive(&self, c: usize) -> bool { self.captives.iter().any(|x| x.who == c) }

    /// What person `c`'s ransom is (rules 43): a ruler's, `RANSOM_YEARS` of their crown's revenue; a noble's, as many
    /// years of the revenue of the towns of the duchies and lordships they hold; at least `RANSOM_LEAST`. Draws nothing.
    pub fn ransom_of(&self, c: usize) -> f64 {
        let k = self.chars[c].realm;
        if k >= self.realms.len() { return RANSOM_LEAST; }
        if self.realms[k].ruler == c { return (RANSOM_YEARS * self.revenue(k)).max(RANSOM_LEAST); }
        let towns = self.alive_towns_of(k);
        let held = towns.iter().filter(|&&t| self.towns[t].lord == c || self.towns[t].duchy.and_then(|d| self.duchies.get(&d)).is_some_and(|d| d.holder == c)).count();
        if towns.is_empty() { return RANSOM_LEAST; }
        (RANSOM_YEARS * self.revenue(k) * held as f64 / towns.len() as f64).max(RANSOM_LEAST)
    }

    /// Person `c` is taken by realm `by` and held for ransom (rules 43), told as `how`. Draws nothing.
    pub fn take_captive(&mut self, c: usize, by: usize, how: String) {
        if self.is_captive(c) || !self.chars[c].alive { return; }
        let of = self.chars[c].realm;
        let ransom = self.ransom_of(c);
        self.captives.push(Captive { who: c, by, of, since: self.year, ransom, until: 0 });
        self.war_counts[TAKEN] += 1;
        for a in self.armies.iter_mut() { a.nobles.retain(|&n| n != c); if a.commander == c { a.commander = NONE; } }
        let ruler = of < self.realms.len() && self.realms[of].ruler == c;
        let text = format!("{} {how}, and is held by {} for a ransom of {} gold.", self.who(c), self.realms[by].name, crate::economy::thousands(ransom));
        self.say("war", text, !ruler);
        self.life(c, "lives", format!("Taken prisoner by {}.", self.realms[by].name));
    }

    /// The nobles of a host broken in a pitched battle (rules 43): each of its commander and the nobles riding with it may
    /// be taken by the victor (`TAKEN_CHANCE`, by how heavily the host was beaten, `rout` from a half to one) or, less
    /// often, killed. A skirmish takes no one. Two draws for each.
    pub fn take_nobles(&mut self, lose: usize, by: usize, rout: f64, place: &str) {
        let mut who: Vec<usize> = self.armies[lose].nobles.clone();
        let cmd = self.armies[lose].commander;
        if cmd != NONE && !who.contains(&cmd) { who.insert(0, cmd); }
        let at = format!("at the Battle of {place}");
        for c in who {
            if !self.chars[c].alive || self.is_captive(c) { continue; }
            let (taken, slain) = (self.rng.random(), self.rng.random());
            if taken < TAKEN_CHANCE * (2.0 * rout - 1.0).max(0.0) {
                self.take_captive(c, by, format!("is taken {at}"));
            } else if slain < self.peril(c, SLAIN_CHANCE) && c != cmd {
                let by_c = self.armies.iter().find(|a| a.realm == by && !a.rebel).map(|a| a.commander).unwrap_or(NONE);
                self.kill_by(c, format!("fell {at}"), false, by_c);
            }
        }
    }

    /// The year of the captives (rules 43). A prisoner's ransom is paid as their own purse and their realm's can: their
    /// own gold first; then, for a ruler, all their crown can raise, into debt as far as its lenders go (a king's
    /// ransom can break a crown, as John II's could not be paid "on schedule"); for anyone else, half of what the
    /// treasury holds. Paid in full, they go home. A captive may die in the keep (`CAPTIVE_DEATH`, by `fates::peril`);
    /// a hostage goes home when the truce they stood surety for ends. A captive whose captor or whose realm has ended is
    /// free. Draws one number for each captive.
    pub fn captives_year(&mut self) {
        let y = self.year;
        let mut i = 0;
        while i < self.captives.len() {
            let Captive { who, by, of, ransom, until, .. } = self.captives[i];
            let gone = !self.chars[who].alive || by >= self.realms.len() || self.realms[by].extinct || of >= self.realms.len() || self.realms[of].extinct;
            if gone { self.captives.remove(i); continue; }
            let d = self.rng.random();
            if d < self.peril(who, CAPTIVE_DEATH) {
                self.captives.remove(i);
                if until == 0 { self.war_counts[DIED_CAPTIVE] += 1; }
                let why = format!("died in captivity in {}", self.realms[by].name);
                let r = self.realms[by].ruler;
                self.kill_by(who, why, false, r);
                continue;
            }
            if until > 0 {
                if y >= until {
                    self.captives.remove(i);
                    let text = format!("The truce kept, {} goes home from {} to {}.", self.who(who), self.realms[by].name, self.realms[of].name);
                    self.say("war", text, true);
                    continue;
                }
                i += 1;
                continue;
            }
            // the ransom: their own purse, then their realm's
            let own = self.chars[who].gold.max(0.0).min(ransom);
            self.chars[who].gold -= own;
            let left = ransom - own;
            let ruler = self.realms[of].ruler == who;
            let can = if ruler { self.can_raise(of).unwrap_or(self.realms[of].gold.max(0.0)) } else { 0.5 * self.realms[of].gold.max(0.0) };
            let crown = left.min(can.max(0.0));
            self.realms[of].gold -= crown;
            let paid = own + crown;
            if paid > 0.0 {
                self.realms[by].gold += paid;
                self.books.push((by, "ransom in", paid, String::new(), who));
                if crown > 0.0 { self.books.push((of, "ransom out", -crown, String::new(), who)); }
                if let Some(wi) = self.war_of(by, of).map(|x| x.0) { self.wars[wi].ransoms += paid; }
            }
            self.captives[i].ransom = left - crown;
            if self.captives[i].ransom <= 1e-6 {
                self.captives.remove(i);
                self.war_counts[RANSOMED] += 1;
                let text = format!("{} is ransomed from {} for {} gold, and goes home.", self.who(who), self.realms[by].name, crate::economy::thousands(ransom));
                self.say("war", text, !ruler);
                self.life(who, "lives", format!("Ransomed from {}.", self.realms[by].name));
                continue;
            }
            i += 1;
        }
    }

    // ------------------------------------------------------------ allies, score, exhaustion and peace
    /// Which war realms `x` and `y` fight each other in, and on which side `x` stands (0 the attacker's, 1 the
    /// defender's), counting the allies of each side. Draws nothing.
    pub fn war_of(&self, x: usize, y: usize) -> Option<(usize, usize)> {
        let side = |w: &War, k: usize| -> Option<usize> {
            if w.attacker == k { return Some(0); }
            if w.defender == k { return Some(1); }
            w.allies.iter().find(|a| a.0 == k).map(|a| if a.1 { 0 } else { 1 })
        };
        self.wars.iter().enumerate().find_map(|(i, w)| match (side(w, x), side(w, y)) { (Some(a), Some(b)) if a != b => Some((i, a)), _ => None })
    }

    /// Adds `pts` to the score of the war in which `winner` fought `loser`, for the winner's side, and counts the deed
    /// (`what`: 0 a pitched battle, 1 a siege, 2 a raid; anything else is not counted). Draws nothing.
    pub fn war_score(&mut self, winner: usize, loser: usize, pts: f64, what: usize) {
        let Some((wi, side)) = self.war_of(winner, loser) else { return };
        let w = &mut self.wars[wi];
        w.score += if side == 0 { pts } else { -pts };
        if what < 3 { w.won[side][what] += 1; }
    }

    /// Sets `men` lost by realm `k` against `foe` to its side in their war. Draws nothing.
    pub fn war_loss(&mut self, k: usize, foe: usize, men: f64) {
        if let Some((wi, side)) = self.war_of(k, foe) { self.wars[wi].lost[side] += men; }
    }

    /// How strongly realm `o` is bound to answer realm `k`'s call (rules 43): by marriage, their rulers wed or parent and
    /// child (`BOND_WED`); brothers and sisters or near kin (`BOND_KIN`); a child of one wed to the other or to a child of
    /// the other (`BOND_IN_LAW`); and by tribute, overlord or tributary (`BOND_TRIBUTE`). The strongest. Draws nothing.
    pub fn bond(&self, k: usize, o: usize) -> f64 {
        let (a, b) = (self.realms[k].ruler, self.realms[o].ruler);
        let mut best = if self.realms[k].allies.contains(&o) { BOND_TRIBUTE } else { 0.0 };
        if a == NONE || b == NONE { return best; }
        let (ca, cb) = (&self.chars[a], &self.chars[b]);
        if ca.spouse == b || ca.father == b || ca.mother == b || cb.father == a || cb.mother == a { return BOND_WED; }
        if self.close_kin(a, b) { best = best.max(BOND_KIN); }
        let wed_into = |x: &Character, y: usize, yc: &Character| x.children.iter().any(|&ch| self.chars.has(ch) && { let s = self.chars[ch].spouse; s != NONE && (s == y || yc.children.contains(&s)) });
        if wed_into(ca, b, cb) || wed_into(cb, a, ca) { best = best.max(BOND_IN_LAW); }
        best
    }

    /// A war's sides call their allies (rules 43): realms bound to a side by marriage or tribute (`bond`), at peace with
    /// it and not yet at war with its foe, under no truce with the foe, able to reach it, ruled by one who does not
    /// think ill of the caller, and not called by a realm forsworn within `FORSWORN_YEARS`. Each answers on a draw
    /// (`ANSWER` times its bond, more as its ruler thinks well of the caller) and fights for a duchy of the foe it has a
    /// claim to, or for its ally's sake. It raises its host, and makes peace when the war does. One draw each.
    pub fn call_allies(&mut self, wi: usize) {
        let y = self.year;
        let (a, b) = (self.wars[wi].attacker, self.wars[wi].defender);
        for (side, caller, foe) in [(true, a, b), (false, b, a)] {
            if y - self.realms[caller].forsworn < FORSWORN_YEARS { continue; }
            let rc = self.realms[caller].ruler;
            if rc == NONE { continue; }
            for o in 0..self.realms.len() {
                if o == a || o == b || !self.active(o) || self.war[o][caller] || self.war[o][foe] || y < self.truce[o][foe] || self.realms[o].overlord == foe { continue; }
                if self.wars[wi].allies.iter().any(|x| x.0 == o) { continue; }
                let bond = self.bond(caller, o);
                if bond <= 0.0 || !self.contact(o, foe) { continue; }
                let ro = self.realms[o].ruler;
                let op = self.opinion(ro, rc);
                if op < 0.0 { continue; }
                if self.rng.random() >= ANSWER * bond * (0.5 + op / 100.0).min(1.0) { continue; }
                let aim = self.cb_aim(o, foe);
                self.war[o][foe] = true; self.war[foe][o] = true;
                self.war_since[o][foe] = y; self.war_since[foe][o] = y;
                self.wars[wi].allies.push((o, side, aim));
                self.war_counts[ALLIES] += 1;
                let what = match aim.and_then(|d| self.duchies.get(&d)) { Some(d) => format!(", for {}", d.name), None => String::new() };
                let text = format!("{} of {} answers the call of {} and joins the war against {}{what}.", self.who(ro), self.realms[o].name, self.realms[caller].name, self.realms[foe].name);
                self.say("war", text, false);
                self.muster(o);
            }
        }
    }

    /// The duchy an ally fights for: the nearest duchy of the foe, if it has a claim of old right to it or shares a land
    /// with it. Draws nothing.
    fn cb_aim(&self, o: usize, foe: usize) -> Option<DKey> {
        let dk = self.nearest_duchy(o, foe)?;
        let kt = self.duchies.get(&dk)?.kt;
        let claim = self.ktitles.get(&kt).is_some_and(|t| t.ctrl == o);
        let land = self.duchies[&dk].land;
        let near = self.alive_towns_of(o).iter().any(|&t| self.towns[t].landmass == land);
        if claim || near { Some(dk) } else { None }
    }

    /// A side's war exhaustion (rules 43), 0 to 100: `EXHAUST_YEAR` for each year of the war, `EXHAUST_LOSS` for each part
    /// in a hundred of its people it has lost, `EXHAUST_DEBT` for each year of revenue its crown owes past what its
    /// lenders carry and owes its soldiers, and `EXHAUST_HELD` for the share of its towns the foe's side holds. Draws
    /// nothing.
    pub fn exhaustion(&self, wi: usize, side: usize) -> f64 {
        let w = &self.wars[wi];
        let (k, foe) = if side == 0 { (w.attacker, w.defender) } else { (w.defender, w.attacker) };
        let towns = self.alive_towns_of(k);
        let people: f64 = towns.iter().map(|&t| self.towns[t].pop).sum::<f64>().max(1.0);
        // what the crown owes that its lenders will not carry, and what it owes its soldiers (a coinless crown's debts
        // are its soldiers' arrears)
        let r = &self.realms[k];
        let carried = self.credit_line(k).unwrap_or((20.0f64).max(0.5 * r.income));
        let debt = ((-r.gold - carried).max(0.0) + r.arrears) / self.revenue(k);
        let foes: Vec<usize> = std::iter::once(foe).chain(w.allies.iter().filter(|a| a.1 == (side == 1)).map(|a| a.0)).collect();
        let held = if towns.is_empty() { 0.0 } else { towns.iter().filter(|&&t| foes.contains(&self.towns[t].occupied_by)).count() as f64 / towns.len() as f64 };
        (EXHAUST_YEAR * (self.year - w.start) as f64 + EXHAUST_LOSS * 100.0 * w.lost[side] / people + EXHAUST_DEBT * debt + EXHAUST_HELD * held).clamp(0.0, 100.0)
    }

    /// How an exhausted war ends (rules 43), or None while both sides will fight on: when both are past `BOTH_SUE`, a
    /// truce of mutual exhaustion; when one is past `SUE`, it sues, and its foe wins on terms if the score stands
    /// `TERMS_SCORE` its way, or else there is a white peace. Draws nothing.
    pub fn sues(&self, wi: usize) -> Option<&'static str> {
        let w = &self.wars[wi];
        let [ea, ed] = w.exhaustion;
        if ea >= BOTH_SUE && ed >= BOTH_SUE { return Some("white"); }
        if ea >= SUE && ea >= ed { return Some(if w.score <= -TERMS_SCORE { "defender" } else { "white" }); }
        if ed >= SUE { return Some(if w.score >= TERMS_SCORE { "attacker" } else { "white" }); }
        None
    }

    /// The terms of a peace beyond land and gold (rules 43), as the war book tells them: the truce of years (`TRUCE_WON`
    /// after a war won, a shorter one after a peace of exhaustion, by how worn both sides are), a hostage the loser
    /// gives for it, a marriage that seals a peace of exhaustion, and the prisoners a white peace sets free. The allies
    /// make peace too. Draws one number when there is a match for a marriage.
    pub fn peace_terms(&mut self, w: &War, outcome: &str, exhausted: bool) -> Vec<String> {
        let y = self.year;
        let (a, b) = (w.attacker, w.defender);
        let mut terms: Vec<String> = vec![];
        let worn = (w.exhaustion[0] + w.exhaustion[1]) / 200.0;
        let years = if exhausted || outcome == "white" { TRUCE_LEAST + ((TRUCE_WON - TRUCE_LEAST) as f64 * worn).round() as i64 } else { TRUCE_WON };
        self.truce[a][b] = y + years; self.truce[b][a] = y + years;
        terms.push(format!("a truce of {}", crate::prose::count(years, "year")));
        // the allies lay down their arms with the war
        for &(o, _, _) in &w.allies {
            if o >= self.realms.len() || self.realms[o].extinct { continue; }
            for f in [a, b] {
                if self.war[o][f] { self.war[o][f] = false; self.war[f][o] = false; self.truce[o][f] = y + years; self.truce[f][o] = y + years; }
            }
        }
        // a hostage for the truce, from the loser's ruling family
        let loser = match outcome { "attacker" => b, "defender" => a, _ => NONE };
        let winner = match outcome { "attacker" => a, "defender" => b, _ => NONE };
        if loser != NONE && !self.realms[loser].extinct && !self.realms[winner].extinct {
            if let Some(h) = self.hostage_of(loser) {
                self.captives.push(Captive { who: h, by: winner, of: loser, since: y, ransom: 0.0, until: y + years });
                self.war_counts[HOSTAGES] += 1;
                for ar in self.armies.iter_mut() { ar.nobles.retain(|&n| n != h); if ar.commander == h { ar.commander = NONE; } }
                terms.push(format!("{} as a hostage", self.chars[h].name));
                self.life(h, "lives", format!("Given as a hostage to {} for the truce.", self.realms[winner].name));
            }
        }
        if outcome == "white" {
            // prisoners go home without ransom
            let before = self.captives.len();
            self.captives.retain(|c| c.until > 0 || !((c.by == a && c.of == b) || (c.by == b && c.of == a)));
            if self.captives.len() < before { terms.push("the prisoners set free".into()); }
            if exhausted {
                if let Some((x, z)) = self.peace_match(a, b) {
                    if self.rng.random() < PEACE_MARRIAGE {
                        self.marry(x, z);
                        self.relation[a][b] += 20.0; self.relation[b][a] += 20.0;
                        self.war_counts[PEACE_MARRIAGES] += 1;
                        terms.push(format!("the marriage of {} and {}", self.chars[x].name, self.chars[z].name));
                    }
                }
            }
        }
        terms
    }

    /// The hostage a realm gives for a truce: the youngest living child of its ruler, else a brother or sister, who
    /// rules nothing and is no one's captive. Draws nothing.
    fn hostage_of(&self, k: usize) -> Option<usize> {
        let r = self.realms[k].ruler;
        if r == NONE { return None; }
        let ok = |c: usize| self.chars.has(c) && { let cc = &self.chars[c]; cc.alive && !cc.undead && cc.ruled.is_none_or(|x| x.2.is_some()) } && !self.is_captive(c);
        let rc = &self.chars[r];
        if let Some(&c) = rc.children.iter().filter(|&&c| ok(c)).max_by_key(|&&c| (self.chars[c].born, c)) { return Some(c); }
        let parent = if rc.father != NONE { rc.father } else { rc.mother };
        if parent == NONE || !self.chars.has(parent) { return None; }
        self.chars[parent].children.iter().copied().filter(|&c| c != r && ok(c)).max_by_key(|&c| (self.chars[c].born, c))
    }

    /// A match to seal a peace between two ruling families: an unwed grown child (or the ruler) of each, of the same
    /// people and opposite sexes, of different houses and not near kin, free and alive. Draws nothing.
    fn peace_match(&self, a: usize, b: usize) -> Option<(usize, usize)> {
        let y = self.year;
        let pool = |k: usize| -> Vec<usize> {
            let r = self.realms[k].ruler;
            if r == NONE { return vec![]; }
            let mut v: Vec<usize> = self.chars[r].children.clone();
            v.push(r);
            v.retain(|&c| self.chars.has(c) && { let cc = &self.chars[c]; cc.alive && cc.adult(y) && !cc.undead && (cc.spouse == NONE || !self.chars[cc.spouse].alive) } && !self.is_captive(c));
            v.sort_unstable();
            v
        };
        let (pa, pb) = (pool(a), pool(b));
        for &x in &pa {
            for &z in &pb {
                let (cx, cz) = (&self.chars[x], &self.chars[z]);
                if cx.female != cz.female && cx.people == cz.people && (cx.house == NONE || cx.house != cz.house) && !self.close_kin(x, z) { return Some((x, z)); }
            }
        }
        None
    }

    /// Realm `k` breaks its truce with realm `o` (rules 43): its ruler is forsworn and loses `TRUCE_BROKEN` legitimacy,
    /// every realm in touch with it thinks the worse of it, no ally answers its call for `FORSWORN_YEARS`, and the
    /// hostages it gave `o` for the truce are put to death. Nothing is drawn.
    pub fn break_truce(&mut self, k: usize, o: usize) {
        let y = self.year;
        let r = self.realms[k].ruler;
        self.realms[k].forsworn = y;
        self.war_counts[TRUCES_BROKEN] += 1;
        if r != NONE {
            let l = self.chars[r].legitimacy.unwrap_or(50.0);
            self.chars[r].legitimacy = Some((l - TRUCE_BROKEN).max(0.0));
            let ro = self.realms[o].ruler;
            if ro != NONE { self.remember(ro, r, "broke our truce", -40.0, 0.5); }
        }
        for j in 0..self.realms.len() {
            if j != k && self.active(j) && self.contact(k, j) { self.relation[j][k] -= 10.0; self.relation[k][j] -= 10.0; }
        }
        let until = self.truce[k][o];
        let text = format!("**A truce broken.** {} breaks the truce with {} that was to hold until year {until}, and is forsworn.",
                           if r != NONE { self.who(r) } else { self.realms[k].name.clone() }, self.realms[o].name);
        self.say("war", text, false);
        self.truce[k][o] = y; self.truce[o][k] = y;
        let held: Vec<usize> = self.captives.iter().filter(|c| c.until > 0 && c.by == o && c.of == k).map(|c| c.who).collect();
        self.captives.retain(|c| !(c.until > 0 && c.by == o && c.of == k));
        let ro = self.realms[o].ruler;
        for h in held {
            if !self.chars[h].alive { continue; }
            let why = format!("was put to death as a hostage when {} broke its truce", self.realms[k].name);
            self.kill_by(h, why, false, ro);
        }
    }
}
