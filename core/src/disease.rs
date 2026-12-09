//! Sickness (rules 34; research/2026-12-09-disease): what each kind of sickness is, how it goes from town to town and
//! whom it kills; the immunity a town keeps of the kinds whose survivors are immune; what towns and their people do
//! against it (flight, quarantine, physicians and healers, blame); and what a great pestilence leaves behind (fewer
//! hands, dearer wages, cheaper land, and lords who try to hold wages down). Until rules 34 this was `populace.rs`'s
//! plague: one sickness with a name, whose returns were drawn into their historical band rather than falling on
//! those born since it last came.

use crate::economy::thousands;
use crate::people::*;
use crate::prose::cap;
use crate::state::State;
use crate::tables::ADULT;
use crate::trade::Reads;

/// A kind of sickness: how it travels and whom it kills (`Epidemic::kind` names one).
pub struct Kind {
    /// Its name in the books, and the words its outbreaks are called by ("the Red Flux").
    pub name: &'static str,
    pub words: &'static [&'static str],
    /// How readily it goes along a busy road and over a sea leg, against the plague, which rode with the rats in the
    /// grain and the cloth (`BY_ROAD`, `BY_SEA`).
    pub road: f64,
    pub sea: f64,
    /// The most of those open to it in a town it reaches who sicken.
    pub sick: f64,
    /// The share of the sick who die, drawn for each outbreak: a grown person's, and `young` times it for a child.
    pub fatal: (f64, f64),
    pub young: f64,
    /// How much likelier a grown man is to die of it than a grown woman.
    pub men: f64,
    /// How much likelier the well-off who stay are to die of it than the poor: stone houses and clean water against
    /// the rats and the wells of the crowded streets, or a sickness that took the well-fed.
    pub rich: f64,
    /// Whether its survivors are immune for life: the town keeps their share (`Town::immune`, `Town::pox_immune`), and
    /// its returns fall on those born since it last came.
    pub lasting: bool,
    /// How many towns on it goes in a year: the plague went from Sicily (October 1347) to England (June 1348) and
    /// through Germany, Scotland and Scandinavia by 1350, three years over most of Europe, where the model's towns are a
    /// year's going apart for a sickness that goes town to town.
    pub pace: u32,
    /// Whether it burns out in the summer it broke out in, going as far as it will (`pace`) in that one season.
    pub season: bool,
}

pub const PLAGUE: usize = 0;
pub const FLUX: usize = 1;
pub const POX: usize = 2;
pub const SWEAT: usize = 3;
/// The kinds of sickness. The plague: along the roads and sea lanes with the rats, all ages alike, about half the sick
/// dying, its survivors immune (Gelman 1982: the victims after 1351 "especially those who had been born since the last
/// major outbreak"). The flux (dysentery): through water, in camps and sieges (Harfleur 1415: up to 5,000 of 11,300 lost
/// "principally to disease"), the young and the weak first, the well-fed least, no lasting immunity. The pox (smallpox):
/// about 30% of the sick died, children most (40-50% under a year), the survivors immune for life. The sweating sickness
/// (1485-1551): in summer, dead or mended within hours, "highest in males aged 30–40", the elite not spared, and "One
/// attack of the disease did not result in immunity".
pub const KINDS: [Kind; 4] = [
    Kind { name: "plague", words: &["Death", "Plague", "Pestilence", "Sickness"], road: 1.0, sea: 1.0, sick: 0.9, fatal: (0.4, 0.6), young: 1.0, men: 1.0,
           rich: 0.7, lasting: true, pace: 3, season: false },
    Kind { name: "flux", words: &["Flux", "Bloody Flux"], road: 0.5, sea: 0.25, sick: 0.5, fatal: (0.08, 0.2), young: 2.0, men: 1.0, rich: 0.5,
           lasting: false, pace: 1, season: false },
    Kind { name: "pox", words: &["Pox", "Spotted Fever"], road: 1.0, sea: 0.75, sick: 0.8, fatal: (0.2, 0.3), young: 1.5, men: 1.0, rich: 1.0,
           lasting: true, pace: 1, season: false },
    Kind { name: "sweating sickness", words: &["Sweat", "Sweating Sickness"], road: 1.5, sea: 0.5, sick: 0.3, fatal: (0.15, 0.35), young: 0.2, men: 1.5,
           rich: 1.5, lasting: false, pace: 3, season: true },
];
/// The share of small outbreaks of each kind (a great pestilence is always plague).
const SMALL_KINDS: [f64; 4] = [0.3, 0.3, 0.3, 0.1];
/// The first word of an outbreak's name.
const NAME_A: [&str; 9] = ["Grey", "Red", "Black", "Pale", "Weeping", "Burning", "Spotted", "Bone", "Blue"];

/// The kind an epidemic is, by its name (the plague for a name no kind has: a world saved before rules 34).
pub fn kind_of(name: &str) -> usize { KINDS.iter().position(|k| k.name == name).unwrap_or(PLAGUE) }

/// The strength a sickness is carried to a town with, in its first coming: a great pestilence and its returns (the same
/// sickness, come back) at `GREAT_LOAD`, a small outbreak at `SMALL_LOAD` (weakening by a fifth with each town it goes on
/// to). A town's share of those open to it who sicken is three times the load, more where its streets are crowded, up to
/// its kind's `sick`.
pub const GREAT_LOAD: f64 = 0.3;
pub const SMALL_LOAD: f64 = 0.1;
/// How far herbs supplied above the world's mean cut the share of a town that sickens in a pestilence, and so of those
/// who die of it, and how far going without them raises it (rules 15). Who catches it, and where it spreads, is not
/// theirs to change.
pub const HERBS_CURE: f64 = 0.2;
/// A sickness goes where people and goods go (rules 18): along the roads the markets used and the sea legs their
/// ships sailed that year, as well as between near neighbours on a road (`trade::Ways`). A way's busyness is
/// `loads / (loads + half)`, a half at `ROAD_HALF` loads of bulk 1 a year on a road (about the median of the roads
/// trade uses) and at `SEA_HALF` on a sea leg (a ship's hold, where the median leg carries well under one). At its
/// busiest a road carries a sickness `BY_ROAD` times as readily as the meeting of neighbours does, and a sea leg
/// `BY_SEA` times: a galley fleet took the Black Death from Caffa to Messina in 1347, and it went up the Italian and
/// Hanseatic routes from the ports it landed at, while a town whose roads and harbour were shut was spared longer.
/// Each kind goes by them as readily as its `road` and `sea` say.
pub const ROAD_HALF: f64 = 8.0;
pub const SEA_HALF: f64 = 1.0;
pub const BY_ROAD: f64 = 3.0;
pub const BY_SEA: f64 = 4.0;

/// Of each year's births, the share still alive in the years that follow (the human cohort's own: about a quarter die
/// in the first year and nearly half before fifteen). With a people's birth rate it gives the share of a town born in
/// the last `n` years, `1 - exp(-births * n)`: for humans about a quarter in ten years and a third in fifteen, as in a
/// people with a third of its number children. Immunity fades at that rate (`births`).
pub const LIVE: f64 = 0.7;

/// How far a town's immunity to a lasting sickness fades in a year: the immune die and children are born.
pub fn births(people: usize) -> f64 { crate::economy::VITAL[people.min(3)].0 * LIVE }

/// The share of a town's people who are children (younger than a grown person of their people).
pub fn children(people: usize) -> f64 { 1.0 - (-births(people) * ADULT[people.min(3)]).exp() }

/// Flight ("Cito, Longe, Tarde": leave quickly, go far, come back slowly). Where a sickness kills `FLEE_AT` of a town's
/// open people in a year, its well-off flee to the country: of them `FLED_SAFE` are spared, the town's shops and stalls
/// stand shut (it loses `FLED_WORK` of a year's income), and the sickness goes `FLED_CARRY` times as readily again to
/// its near neighbours with those who fled. Boccaccio's rich "deserted their city, their houses, their estates".
pub const FLEE_AT: f64 = 0.02;
pub const FLED_SAFE: f64 = 0.6;
pub const FLED_WORK: f64 = 0.25;
pub const FLED_CARRY: f64 = 1.0;

/// Quarantine (Ragusa, 27 July 1377: thirty days; Venice, 1448: forty, and its lazaretto of 1423). A town that knows the
/// plague, keeps a council (no tribe or clan) and is a port or a town of `QUARANTINE_MIN`, begins to keep one with
/// `QUARANTINE_LEARN` a year (more where its physicians have read the canon of healing): it stops `QUARANTINE` of the
/// sickness that would pass into it along a road or a sea leg, and its pest house keeps `ISOLATE` of its own from
/// sickening. Ragusa was struck again all the same: it slowed a sickness, it did not shut it out.
pub const QUARANTINE: f64 = 0.5;
pub const ISOLATE: f64 = 0.2;
pub const QUARANTINE_LEARN: f64 = 0.03;
pub const QUARANTINE_MIN: f64 = 2000.0;

/// Healers: each master of restoration keeps `HEAL_HOME` of the dying of their own town alive (`HEAL_MOST` at most), and
/// `HEAL_REALM` of the rest of their realm's (`HEAL_REALM_MOST` at most); the town's own arcane work and the physicians
/// who have read the canon of healing (`works.rs`) add theirs, up to `CARE_MOST` in all.
pub const HEAL_HOME: f64 = 0.1;
pub const HEAL_MOST: f64 = 0.4;
pub const HEAL_REALM: f64 = 0.01;
pub const HEAL_REALM_MOST: f64 = 0.1;
pub const CARE_MOST: f64 = 0.7;

/// Blame. Where a sickness kills `BLAME_AT` of a town in a year and a faith other than the town's and the crown's lives
/// in it, the town sets on that faith's followers with `BLAME` (twice as readily under a crown that persecutes or a
/// zealous ruler, half under a tolerant one), killing or driving out `BLAME_CUT` of them (`society.rs` `persecute`). By
/// 1351 there had been 350 massacres of Jews in the Empire; Strasbourg's, on 14 February 1349, took about two thousand.
pub const BLAME_AT: f64 = 0.05;
pub const BLAME: f64 = 0.25;
pub const BLAME_CUT: f64 = 0.5;

/// The flux in the camps: a host sitting before a town catches it with `CAMP_FLUX` a year; it sickens a share of the
/// host between `CAMP_SICK`, of whom the flux's share die and half the rest go home, and it goes into the town.
pub const CAMP_FLUX: f64 = 0.03;
pub const CAMP_SICK: (f64, f64) = (0.1, 0.3);

/// Fewer hands. A town's houses stand empty where its people are fewer than it built for: in an ordinary year about
/// `VACANT` of them (the old falling in, the young gone to the towns that draw them), measured on the worlds of rules
/// 33; after a great pestilence a third and more. Holdings empty beyond that are hands wanting (`want_of_hands`): lords
/// must take less rent to keep their tenants and pay more to have their land worked, so the rent a town's land bears
/// falls by `RENT_FALL` of that share (`economy.rs` `labour_year`), the labourers' share rising with it ("rents fell,
/// wages rose": Gelman 1982; farm wages doubled between 1350 and 1450, Clark 2007).
pub const VACANT: f64 = 0.1;
pub const HOUSED: f64 = 1.15;
pub const RENT_FALL: f64 = 1.0;
/// Labour laws. A crown with a council of lords (no tribe or clan) that a pestilence (a great one or its return) has
/// struck in the last `LAW_YEARS`, and whose towns want `LAW_AT` of their hands, binds its labourers to the old wages
/// with `LAW_CHANCE` a year (twice as readily under a greedy ruler, half under a kind or a
/// just one), as England's Ordinance of 1349 and Statute of 1351 bound them to the wages of 1346: while the law stands
/// it holds back `LAW_HOLD` of the fall in rent (it "was poorly enforced in most areas"), and its hands resent it,
/// `LAW_MOOD` for each share of hands wanting. It lapses when the hands wanted fall under `LAW_END`. It was "a
/// contributing factor" to the revolt of 1381 (`populace.rs` `rise`).
pub const LAW_AT: f64 = 0.15;
pub const LAW_YEARS: i64 = 3;
pub const LAW_END: f64 = 0.05;
pub const LAW_CHANCE: f64 = 0.3;
pub const LAW_HOLD: f64 = 0.5;
pub const LAW_MOOD: f64 = 30.0;

/// The share of a town's hands wanting: its houses standing empty beyond the ordinary (`VACANT`).
pub fn want_of_hands(t: &Town) -> f64 {
    match t.housing { Some(h) if h > 0.0 => ((1.0 - HOUSED * t.pop / h) - VACANT).clamp(0.0, 1.0), _ => 0.0 }
}

/// A share in words, as a chronicler would round it.
fn share_words(x: f64) -> &'static str {
    match x { x if x < 0.175 => "a sixth", x if x < 0.225 => "a fifth", x if x < 0.29 => "a quarter", x if x < 0.37 => "a third", x if x < 0.45 => "two fifths", _ => "half and more" }
}

/// Whether a person is of station: a ruler, a lord, one of a house, or a merchant (the well-off, who flee a sickness).
fn of_station(c: &Character) -> bool { c.ruled.is_some() || !c.lordships.is_empty() || c.house != NONE || c.profession == Some("merchant") }

/// How a town's people stand to a sickness: the shares of all its people who are open to it as children and as grown
/// people, and the share open of those born since it last passed (`new`) and of those alive then (`old`). Of a lasting
/// kind, all born since are open to it, and of those alive then all but the town's immune share; a town it never reached
/// is open to it whole. Immunity fades only as the immune die and children are born (`births`), so the immune are never
/// more than those alive when it came; a working of the gods (`spells.rs`) may set it higher, and the born-since are
/// then immune in part. Every one is open to a sickness that leaves no immunity.
pub struct Open { pub kids: f64, pub grown: f64, pub new: f64, pub old: f64 }

impl State {
    pub fn open_to(&self, t: usize, k: usize) -> Open {
        let s = &self.towns[t];
        let young = children(s.culture);
        let kind = &KINDS[k];
        if !kind.lasting { return Open { kids: young, grown: 1.0 - young, new: 1.0, old: 1.0 }; }
        let (immune, struck) = if k == PLAGUE { (s.immune, s.struck[0]) } else { (s.pox_immune, s.struck[1]) };
        let open = (1.0 - immune).clamp(0.0, 1.0);
        let since = if struck <= 0 { 1.0 } else { 1.0 - (-births(s.culture) * (self.year - struck).max(0) as f64).exp() };
        let new = since.min(open);
        let rest = open - new;
        // of the born-since, the children; of those alive then, the children they were not yet grown out of
        let kids = if since > 0.0 { new * since.min(young) / since } else { 0.0 } + if since < 1.0 { rest * (young - since.min(young)) / (1.0 - since) } else { 0.0 };
        Open { kids, grown: open - kids, new: if since > 0.0 { new / since } else { 1.0 }, old: if since < 1.0 { rest / (1.0 - since) } else { 1.0 } }
    }

    /// The year's sickness: immunity fades, towns learn quarantine, the flux breaks out in the camps, a great pestilence
    /// comes back or a new sickness breaks out, every sickness abroad strikes the towns before it and goes on along the
    /// year's ways, and the crowns answer the hands a pestilence left wanting.
    pub fn plague_year(&mut self) {
        let y = self.year;
        let towns: Vec<usize> = (0..self.towns.len()).filter(|&t| self.towns[t].alive).collect();
        if towns.is_empty() { return; }
        for &t in &towns {
            let s = &mut self.towns[t];
            let keep = (-births(s.culture)).exp();
            s.immune *= keep;
            s.pox_immune *= keep;
            s.sick_now = 0.0;
        }
        let learning = self.learning_in();
        self.learn_quarantine(&towns, &learning);
        self.camp_flux();
        // a great pestilence comes back: every six to thirteen years for a century and a half after its first coming
        // (England after 1348: 1361, 1369, 1375 and on to the 1480s), the same sickness, to fall on those born since. It
        // breaks out again among the towns it last struck, where it lay in the rats (anywhere, if none of them stands)
        let due: Vec<usize> = (0..self.epidemics.len()).filter(|&e| self.epidemics[e].again == y).collect();
        for e in due {
            let mut haunts: Vec<usize> = self.epidemics[e].towns.iter().copied().filter(|&t| self.towns[t].alive).collect();
            haunts.sort_unstable();
            let from = if haunts.is_empty() { &towns[..] } else { &haunts[..] };
            let src = from[self.rng.integers(0, from.len() as i64) as usize];
            let gap = self.rng.integers(6, 14);
            let ep = &mut self.epidemics[e];
            ep.again = 0;
            let (name, spread, first, fatality, kind, wave) = (ep.name.clone(), ep.spread, ep.first, ep.fatality, ep.kind, ep.wave + 1);
            let mut back = Epidemic::new(name.clone(), kind, y, fatality, spread, false, src, GREAT_LOAD);
            (back.wave, back.first, back.again) = (wave, first, if y + gap - first <= 150 { y + gap } else { 0 });
            self.epidemics.push(back);
            let text = format!("{} comes again, {} after it first came: it breaks out in {}.", cap(&name), crate::prose::count(y - first, "year"), self.towns[src].name);
            self.say("people", text, wave > 1);
            self.last_plague = y;
        }
        let great = self.rng.random() < 0.004 && y - self.last_pandemic > 300;
        if great || self.rng.random() < 0.025 {
            let k = if great { PLAGUE } else { self.small_kind() };
            let src = self.outbreak_town(k, &towns);
            let words = KINDS[k].words;
            let name = format!("the {} {}", NAME_A[self.rng.integers(0, NAME_A.len() as i64) as usize], words[self.rng.integers(0, words.len() as i64) as usize]);
            let fatality = if great { self.rng.uniform(0.42, 0.6) } else { self.rng.uniform(KINDS[k].fatal.0, KINDS[k].fatal.1) };
            let spread = if great { self.rng.uniform(0.5, 0.8) } else { self.rng.uniform(0.2, 0.45) };
            self.epidemics.push(Epidemic::new(name.clone(), KINDS[k].name, y, fatality, spread, great, src, if great { GREAT_LOAD } else { SMALL_LOAD }));
            if great {
                self.last_pandemic = y;
                let land = self.towns[src].landmass;
                let ln = if land >= 0 { self.map.lands[land as usize].name.clone() } else { "the open sea".into() };
                let text = format!("**A great pestilence.** {} breaks out in {} on {ln}.", cap(&name), self.towns[src].name);
                self.say("people", text, false);
            }
            self.last_plague = y;
        }
        self.spread_year(&towns, &learning);
        self.labour_law_year();
    }

    /// The kind of a small outbreak (`SMALL_KINDS`).
    fn small_kind(&mut self) -> usize {
        let r = self.rng.random();
        let mut acc = 0.0;
        for (k, &w) in SMALL_KINDS.iter().enumerate() { acc += w; if r < acc { return k; } }
        PLAGUE
    }

    /// Where an outbreak of kind `k` begins: the plague in a port (it came by ship), the flux in a hungry town (bad
    /// water and hunger) and the pox in the greater of two towns (it lives where people crowd); anywhere when there is
    /// no such town, and the sweat anywhere.
    fn outbreak_town(&mut self, k: usize, towns: &[usize]) -> usize {
        let pick = |st: &mut State, from: &[usize]| from[st.rng.integers(0, from.len() as i64) as usize];
        match k {
            PLAGUE | FLUX => {
                let some: Vec<usize> = towns.iter().copied().filter(|&t| if k == PLAGUE { self.towns[t].port } else { self.towns[t].famine > 0.0 }).collect();
                if some.is_empty() { pick(self, towns) } else { pick(self, &some) }
            }
            POX => { let (a, b) = (pick(self, towns), pick(self, towns)); if self.towns[b].pop > self.towns[a].pop { b } else { a } }
            _ => pick(self, towns),
        }
    }

    /// Towns learn quarantine (`QUARANTINE`): one that knows the plague and has a council, a port or a town of
    /// `QUARANTINE_MIN`, begins to keep it with `QUARANTINE_LEARN` a year, more where its physicians have read the canon.
    fn learn_quarantine(&mut self, towns: &[usize], learning: &[[f64; 4]]) {
        let y = self.year;
        for &t in towns {
            let s = &self.towns[t];
            if s.quarantine > 0 || s.struck[0] <= 0 || !(s.port || s.pop >= QUARANTINE_MIN) || matches!(self.realms[s.realm].gov, "tribal" | "clan") { continue; }
            if self.rng.random() >= QUARANTINE_LEARN * (1.0 + learning[t][0]) { continue; }
            self.towns[t].quarantine = y;
            let s = &self.towns[t];
            let how = if s.port { "holds every ship from a sick place forty days apart" } else { "holds every traveller from a sick place forty days apart" };
            let text = format!("{} {how}, and builds a pest house for its own sick.", s.name);
            let minor = s.pop < 5000.0;
            self.say("people", text, minor);
        }
    }

    /// The flux in the camps (`CAMP_FLUX`): a host besieging a town sickens, its dead and its sent-home leave it, its
    /// commander may die of it, and the flux goes into the town.
    fn camp_flux(&mut self) {
        let y = self.year;
        for ai in 0..self.armies.len() {
            let (siege, men, pos, who) = { let a = &self.armies[ai]; (a.siege, a.men, a.pos, a.commander) };
            if siege <= 0.0 || men <= 0.0 { continue; }
            let d = |t: &Town| (t.pos.0 as f64 - pos.0 as f64).hypot(t.pos.1 as f64 - pos.1 as f64);
            let Some(t) = (0..self.towns.len()).filter(|&t| self.towns[t].alive && d(&self.towns[t]) <= 2.0)
                .min_by(|&a, &b| d(&self.towns[a]).total_cmp(&d(&self.towns[b]))) else { continue };
            if self.rng.random() >= CAMP_FLUX { continue; }
            let sick = self.rng.uniform(CAMP_SICK.0, CAMP_SICK.1);
            let fat = self.rng.uniform(KINDS[FLUX].fatal.0, KINDS[FLUX].fatal.1);
            let dead = men * sick * fat;
            // the dead and the sent-home leave the host's levies, regiments and companies alike (`hosts::thin`), are
            // counted among the hosts' losses to sickness, and weigh on its war (rules 43)
            let lost = dead + 0.5 * (men * sick - dead);
            self.thin(ai, lost);
            self.host_losses[crate::hosts::SICK] += lost;
            let (k, foe) = (self.armies[ai].realm, self.towns[t].realm);
            if k != NONE && foe < self.realms.len() && self.war_of(k, foe).is_some() { self.war_loss(k, foe, lost); }
            let name = format!("the {} Flux", NAME_A[self.rng.integers(0, NAME_A.len() as i64) as usize]);
            let host = self.armies[ai].name.clone();
            let text = format!("The flux breaks out in the camp of {host} before {}: some {} of the host die of it, and more are sent home sick.",
                               self.towns[t].name, thousands(dead));
            self.say("war", text, true);
            if who != NONE && self.chars[who].alive && !self.chars[who].undead && !self.race_immune(who, "disease") && self.rng.random() < sick * fat {
                self.kill(who, format!("died of the flux before {}", self.towns[t].name));
            }
            let mut e = Epidemic::new(name, KINDS[FLUX].name, y, fat, self.rng.uniform(0.2, 0.45), false, t, SMALL_LOAD);
            e.deaths += dead;
            e.men += dead;
            self.epidemics.push(e);
        }
    }

    /// Every sickness abroad strikes the towns before it and goes on along the year's ways (`trade::Ways`).
    fn spread_year(&mut self, towns: &[usize], learning: &[[f64; 4]]) {
        let y = self.year;
        let live: Vec<usize> = (0..self.epidemics.len()).filter(|&e| self.epidemics[e].end.is_none()).collect();
        if live.is_empty() { return; }
        // healers by town: masters of restoration keep the dying of their own town alive, and a little their realm's
        let resto = crate::stewardship::skill("Restoration");
        let (mut heal, mut heal_realm) = (vec![0.0; self.towns.len()], vec![0.0; self.realms.len()]);
        // the named people at home in each town, in id order
        let mut home: Vec<Vec<usize>> = vec![vec![]; self.towns.len()];
        for &i in &self.living {
            let c = &self.chars[i];
            if !c.alive { continue; }
            if c.skills[resto] >= 70.0 {
                if c.home < heal.len() { heal[c.home] += HEAL_HOME; }
                if c.realm < heal_realm.len() { heal_realm[c.realm] += HEAL_REALM; }
            }
            if c.home < home.len() && !c.undead { home[c.home].push(i); }
        }
        // herbs: the share of each town that sickens, against the mean town, by people
        let mut cure = vec![1.0; self.towns.len()];
        for (&t, h) in towns.iter().zip(self.above_mean(towns, Reads::Herbs, true)) { cure[t] = 1.0 - HERBS_CURE * h; }
        // the year's ways between the towns, drawn by the markets (or, while they sleep, the roads between neighbours)
        let ways = if self.scratch.ways.year == y { std::mem::take(&mut self.scratch.ways) } else { self.ways_now() };
        let busy = |loads: f64, half: f64| loads / (loads + half);
        for e in live {
            let (fat, spread, great, wave) = (self.epidemics[e].fatality, self.epidemics[e].spread, self.epidemics[e].great, self.epidemics[e].wave);
            let k = kind_of(self.epidemics[e].kind);
            let kind = &KINDS[k];
            // a small outbreak weakens as it travels; a great pestilence and its returns do not (a third to a half died
            // wherever the Black Death reached)
            let carry = if great || wave > 0 { 1.0 } else { 0.8 };
            // a great pestilence in its first coming is told when a ship first brings it to a land it had not reached
            let told = great && wave == 0;
            let mut lands: Vec<i32> = vec![];
            if told {
                lands = self.epidemics[e].towns.iter().chain(self.epidemics[e].front.iter().map(|f| &f.0)).map(|&t| self.towns[t].landmass).collect();
                lands.sort_unstable();
                lands.dedup();
            }
            let mut ashore: Vec<(usize, usize)> = vec![];
            let mut fled_told = false;
            // it goes as many towns on in a year as its pace (`Kind::pace`)
            let mut front = std::mem::take(&mut self.epidemics[e].front);
            let mut new: Vec<(usize, f64)> = vec![];
            for hop in 0..kind.pace {
                if hop > 0 { front = std::mem::take(&mut new); }
                for (tid, load) in front.drain(..) {
                    if !self.towns[tid].alive { continue; }
                    let (sick, fled) = self.strike(e, k, tid, load, fat, cure[tid], &heal, &heal_realm, learning[tid][0], &home[tid]);
                    // told of the first town they flee in a year, and kept to the details but in the year it first came
                    if fled && !fled_told && (great || wave > 0) {
                        fled_told = true;
                        let text = format!("The well-to-do of {} flee {} for the country; the shops and the stalls stand shut behind them.", self.towns[tid].name, self.epidemics[e].name);
                        let minor = !(great && self.epidemics[e].start == y);
                        self.say("people", text, minor);
                    }
                    if sick < 0.02 { continue; }
                    for c in ways.of(tid) {
                        let o = ways.towns[c.to as usize];
                        if !self.towns[o].alive { continue; }
                        // those who flee carry it to the near towns they flee to
                        let near = c.near * if fled { 1.0 + FLED_CARRY } else { 1.0 };
                        let way = if c.by_sea { BY_SEA * kind.sea * busy(c.loads, SEA_HALF) } else { near + BY_ROAD * kind.road * busy(c.loads, ROAD_HALF) };
                        let p = spread * sick * way;
                        let r = self.rng.random();
                        if r >= p || (self.epidemics[e].towns.contains(&o) && self.rng.random() >= 0.1) { continue; }
                        // a town that keeps quarantine holds most who come from a sick place apart
                        if self.towns[o].quarantine > 0 && r >= p * (1.0 - QUARANTINE) { self.epidemics[e].held += 1; continue; }
                        match new.iter_mut().find(|x| x.0 == o) { Some(x) => x.1 = x.1.max(load * carry), None => new.push((o, load * carry)) }
                        if told && c.by_sea {
                            let land = self.towns[o].landmass;
                            if let Err(at) = lands.binary_search(&land) { lands.insert(at, land); ashore.push((o, tid)); }
                        }
                    }
                }
                if new.is_empty() { break; }
            }
            for (o, from) in ashore {
                let land = self.towns[o].landmass;
                let ln = if land >= 0 { self.map.lands[land as usize].name.clone() } else { "the open sea".into() };
                let text = format!("{} comes ashore at {} on {ln}, carried by ship from {}.", cap(&self.epidemics[e].name), self.towns[o].name, self.towns[from].name);
                self.say("people", text, false);
            }
            let ended = new.is_empty() || kind.season;
            self.epidemics[e].front = if kind.season { vec![] } else { new };
            if ended {
                let gap = if great { self.rng.integers(6, 14) } else { 0 };
                let ep = &mut self.epidemics[e];
                ep.end = Some(y);
                if ep.great { ep.again = y + gap; }
                if ep.deaths > 2000.0 || ep.great {
                    let b = if ep.great { "**" } else { "" };
                    // a return that fell on the children born since it last came is remembered for it, and so is one that
                    // came to towns it had never reached and killed there as it first had
                    let known = (ep.deaths - ep.fresh[0], ep.young - ep.fresh[2]);
                    let young = if ep.wave > 0 && known.1 > 0.5 * known.0 { ", most of them children born since it last came" } else { "" };
                    let fresh = if ep.wave > 0 && ep.fresh[0] > 0.5 * ep.deaths { "; in towns it had never reached before, it killed as it had when it first came" } else { "" };
                    let text = format!("{b}{} burns out after {}: {}, some {} dead{young}{fresh}.{b}", cap(&ep.name), crate::prose::count(y - ep.start + 1, "year"),
                                       crate::prose::count(ep.towns.len() as i64, "town"), thousands(ep.deaths));
                    let minor = !ep.great && ep.deaths < 20000.0;
                    self.say("people", text, minor);
                }
            }
        }
        self.scratch.ways = ways;
    }

    /// A sickness of kind `k` strikes town `t`, carried there with strength `load`: those open to it sicken, as many of
    /// them die as its fatality, the town's care and their age, sex and station give, the survivors of a lasting kind are
    /// immune, its well-off may flee, its named people at home take their chance, and it may look for someone to blame.
    /// Returns the share of the town sick, which carries it on, and whether its well-off fled.
    fn strike(&mut self, e: usize, k: usize, t: usize, load: f64, fat: f64, cure: f64, heal: &[f64], heal_realm: &[f64], canon: f64, home: &[usize]) -> (f64, bool) {
        let y = self.year;
        let kind = &KINDS[k];
        let open = self.open_to(t, k);
        let s = &self.towns[t];
        let isolate = if s.quarantine > 0 { 1.0 - ISOLATE } else { 1.0 };
        // the share of those open to it who sicken, and of the sick (grown) who die, after the town's healers
        let catch = (load * 3.0 * (1.0 + s.crowded.min(1.0))).min(kind.sick) * isolate * cure;
        let care = (heal[t].min(HEAL_MOST) + heal_realm.get(s.realm).copied().unwrap_or(0.0).min(HEAL_REALM_MOST) + (20.0 * s.arcane).min(0.3) + 0.05 * canon).min(CARE_MOST);
        let rate = catch * fat * (1.0 - care);
        // its well-off flee a sickness that kills enough of the open
        let fled = rate * (open.kids * kind.young + open.grown) >= FLEE_AT;
        let well = (s.cls[2].0 / s.pop.max(1.0)).clamp(0.0, 1.0);
        let rich = kind.rich * if fled { 1.0 - FLED_SAFE } else { 1.0 };
        let station = 1.0 - well + well * rich;
        let (kids, grown) = (s.pop * open.kids * rate * kind.young * station, s.pop * open.grown * rate * station);
        let dead = kids + grown;
        let sick = s.pop * catch * (open.kids + open.grown);
        let (pop, first) = (s.pop, !self.epidemics[e].towns.contains(&t));
        // when it last passed here, before this passage
        let last = if !kind.lasting { 0 } else { s.struck[if k == PLAGUE { 0 } else { 1 }] };
        let ep = &mut self.epidemics[e];
        if first { ep.at_risk += pop; }
        ep.deaths += dead;
        ep.young += kids;
        ep.men += grown * kind.men / (kind.men + 1.0);
        ep.rich += dead * well * rich / station.max(1e-9);
        ep.towns.insert(t);
        // a return in a town this pestilence never reached is its first coming there
        if k == PLAGUE && ep.wave > 0 && last < ep.first {
            ep.fresh[0] += dead;
            ep.fresh[2] += kids;
            if first { ep.fresh[1] += pop; }
        }
        let s = &mut self.towns[t];
        s.pop -= dead;
        s.sick_now = s.sick_now.max(catch * (open.kids + open.grown));
        if fled { s.wealth -= FLED_WORK * s.income.max(0.0); }
        // the sick who lived are immune to a lasting sickness, and those born from now on are not
        if kind.lasting {
            let i = if k == PLAGUE { 0 } else { 1 };
            let had = if k == PLAGUE { s.immune } else { s.pox_immune };
            let now = ((had * pop + (sick - dead).max(0.0)) / s.pop.max(1.0)).clamp(0.0, 1.0);
            if k == PLAGUE { s.immune = now; } else { s.pox_immune = now; }
            s.struck[i] = y;
        }
        // the named at home: those open to it (born since it last came here, or alive then and not left immune) take
        // their chance by age, sex and station
        let name = self.epidemics[e].name.clone();
        for &c in home {
            let ch = &self.chars[c];
            if !ch.alive || self.race_immune(c, "disease") { continue; }
            let is_open = if last <= 0 || ch.born >= last { open.new } else { open.old };
            let age = if ((y - ch.born) as f64) < ADULT[ch.people.min(3)] { kind.young } else if ch.female { 2.0 / (kind.men + 1.0) } else { 2.0 * kind.men / (kind.men + 1.0) };
            let p = is_open * rate * age * if of_station(ch) { rich } else { 1.0 };
            if self.rng.random() < p { self.kill(c, format!("died of {name}")); }
        }
        // blame: a town that loses enough looks for someone to blame, and finds a faith not its own
        if dead >= BLAME_AT * pop { self.blame(e, t); }
        (catch * (open.kids + open.grown), fled)
    }

    /// A town a sickness has struck hard (`BLAME_AT`) sets on the followers of a faith neither its own nor its crown's.
    fn blame(&mut self, e: usize, t: usize) {
        let k = self.towns[t].realm;
        // the crown's faith is its ruler's, or the realm's while it has none
        let r = if self.active(k) { self.realms[k].ruler } else { NONE };
        let (mine, crown) = (self.faith_of_town(t), if r != NONE { self.chars[r].religion } else { self.realms[k].faith });
        let Some(&(f, _)) = self.towns[t].faith.iter().filter(|x| x.0 != mine && x.0 != crown && x.1 >= 0.02).max_by(|a, b| a.1.total_cmp(&b.1)) else { return };
        let mut p = BLAME;
        if self.realms[k].persecuting || (r != NONE && self.chars[r].has_trait("zealous")) { p *= 2.0; }
        if self.realms[k].tolerant { p *= 0.5; }
        if self.rng.random() >= p { return; }
        let killed = self.persecute(t, f, BLAME_CUT);
        self.epidemics[e].blamed.push((t, f, killed));
        let text = format!("Blamed for {}, the followers of {} in {} are set upon: some {} are killed, and the rest are driven out.",
                           self.epidemics[e].name, self.religions[f].name, self.towns[t].name, thousands(killed));
        let minor = killed < 500.0;
        self.say("faith", text, minor);
    }

    /// The crowns answer the hands a pestilence left wanting (`LAW_AT`): a council of lords binds its labourers to the
    /// old wages, and the law lapses when the hands are no longer wanting (`LAW_END`).
    fn labour_law_year(&mut self) {
        let y = self.year;
        // the crowns a pestilence has struck lately: the Ordinance of 1349 was made because "a great part of the people,
        // and especially of workmen and servants, late died of the pestilence"
        let mut struck = vec![false; self.realms.len()];
        for e in self.epidemics.iter().filter(|e| (e.great || e.wave > 0) && e.end.is_none_or(|x| x >= y - LAW_YEARS)) {
            for &t in &e.towns { if self.towns[t].alive && self.towns[t].realm < struck.len() { struck[self.towns[t].realm] = true; } }
        }
        for k in 0..self.realms.len() {
            if !self.active(k) { continue; }
            let ts = self.alive_towns_of(k);
            let pop: f64 = ts.iter().map(|&t| self.towns[t].pop).sum();
            if pop <= 0.0 { continue; }
            let want = ts.iter().map(|&t| want_of_hands(&self.towns[t]) * self.towns[t].pop).sum::<f64>() / pop;
            if self.realms[k].labour_law > 0 {
                if want < LAW_END {
                    self.realms[k].labour_law = 0;
                    let text = format!("{}'s law binding its labourers to the old wages lapses: the work no longer wants for hands.", self.realms[k].name);
                    self.say("economy", text, true);
                }
                continue;
            }
            if want < LAW_AT || !struck[k] || matches!(self.realms[k].gov, "tribal" | "clan") { continue; }
            let r = self.realms[k].ruler;
            let mut p = LAW_CHANCE;
            if self.chars[r].has_trait("greedy") { p *= 2.0; }
            if self.chars[r].has_trait("kind") || self.chars[r].has_trait("just") { p *= 0.5; }
            if self.rng.random() >= p { continue; }
            self.realms[k].labour_law = y;
            self.labour_laws.push((y, k));
            let text = format!("**A law of labourers.** With {} of its holdings empty for want of hands, {} binds its labourers to the wages they had before the pestilence, on pain of the stocks.",
                               share_words(want), self.realms[k].name);
            self.say("economy", text, false);
        }
    }
}
