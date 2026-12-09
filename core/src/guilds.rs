//! Guilds belong to towns (#76 phase 5, rules 40): a chapter of a trade in each town with hands enough of it, keeping
//! a hall, a warden, its masters, journeymen and apprentices, dues and a purse; privileges bought from the town's lord
//! or its crown and taken away; apprenticeship as the way into a trade; the chapters in their towns' politics; and
//! their rivals. The history and the figures are in `research/2026-12-09-guilds/`.
//!
//! **Who is in a chapter.** Its rank and file are the town's hands of the trade, counted and not named (`hands`): the
//! weavers and fullers its looms keep (`trade::looms`), the metalworkers among its craftsmen, the merchants among its
//! traders. Its named roll is the world's people of the trade who live there (its masters), and those bound to it: the
//! journeymen who served their term and the apprentices serving it. No one is made for it. An apprentice is a child of
//! the town who already lives (a master's child first), a journeyman an apprentice grown, a master whoever took up the
//! trade (`crafts.rs` `spawn_specialists`, which finds a journeyman before anyone else from outside the trade's own
//! families, and leaves the post empty when there is no one).
//!
//! **What a chapter decides** is a rule today, each in one place that reads what a guild would weigh (`Reads`): whom
//! to take as apprentices and how many, which privilege to ask for, whether to strike, whether its town refuses a tax,
//! whom to back in a war for a throne. #79 section 3.2's guild mind is to choose these from the same reads.

use crate::goods::{ARMS, CLOTH};
use crate::people::*;
use crate::power::skill_ix;
use crate::state::State;
use crate::tables::*;

/// The crafts that keep chapters: (kind, the professions of its named masters, the good it makes and guards, the
/// name of its hall). The merchants guard no one good: their monopoly is of the selling of what comes into the town.
/// The weavers and fullers have no one among the world's named who works their looms: theirs is a chapter of hands.
pub const CRAFTS: [(&str, &[&str], usize, &str); 3] = [
    ("smiths", &["smith", "enchanter"], ARMS, "the Smiths' Guild of {}"),
    ("merchants", &["merchant"], usize::MAX, "the Merchants' Guild of {}"),
    ("weavers", &[], CLOTH, "the Weavers' Guild of {}"),
];

/// The share of a town's craftsmen (`Town.jobs[2]`) who work metal, smiths, armourers, cutlers and founders, and the
/// share of its traders (`jobs[3]`, less those its seat's grain feeds about the court) who are merchants (design).
pub const SMITHS: f64 = 0.2;
pub const MERCHANTS: f64 = 0.4;
/// A town keeps a chapter of a trade with this many hands of it, and loses it when they fall under `CLOSES` of that (a
/// town's hands swing with its harvests and its seat's grain from year to year; a hall outlasts a bad year). Design:
/// the 21 guilds of Fulda (8,500 people) averaged 13 members in 1784, the 21 of Florence about 350 in 1300 (Ogilvie
/// 2014). The weavers and fullers keep theirs at `trade::WEAVERS_GUILD`, as they have since rules 30.
pub const CHAPTER_HANDS: f64 = 20.0;
pub const CLOSES: f64 = 0.25;

/// The ways into a trade, as the guild books count them (`GuildBooks.entered`): an apprenticeship served; a master's
/// child taking up their parent's trade; the ambition of one who always meant to; one of the realm's people without
/// a trade, taken on (London knew them as freedom by servitude, by patrimony and by redemption); and one of the
/// townsfolk whose own work leads to it (`FOLK_ROUTE`), a commoner met with their household.
pub const WAYS: [&str; 5] = ["apprenticed", "born to it", "by choice", "from the realm", "from the townsfolk"];

/// The townsfolk's trades from which a post of the specialists' year is taken up when no master's child, journeyman or
/// ambition fills it (`townsperson_for`): a town's smith for the realm's smith, a peddler or a chandler for a merchant,
/// an acolyte for a priest, a herbalist for an alchemist, a carpenter of a port for a shipwright, a sailor for a
/// captain, a hunter or a drover for a tamer. The masters came mostly from the commons: of 12,137 London apprentices
/// whose disputes came before the Lord Mayor's Court in 1573-1723, 15% had a gentleman, an esquire or a knight for a
/// father, and the rest were the sons of citizens, yeomen, husbandmen and tradesmen (UK Data Archive study 8490, table
/// 1); and a house is founded in trade by a commoner grown rich in it. The enchanter's art and the criminal trades are
/// not learnt among the townsfolk.
pub const FOLK_ROUTE: [(&str, &[&str]); 7] = [("smith", &["smith"]), ("merchant", &["peddler", "chandler"]), ("priest", &["acolyte"]),
    ("alchemist", &["herbalist"]), ("shipwright", &["carpenter"]), ("captain", &["sailor"]), ("tamer", &["hunter", "drover"])];

/// The privileges a chapter may hold, as bits: the searchers' mark on its work (a smith's piece is surer, a cloth bears
/// the town's seal), the monopoly of its trade in the town (wares of the trade brought in pay the guild's fee; the
/// merchants take a cut of all that is brought in), and the price rule (its good sells for `PRICE_RULE` more than the
/// market alone would ask). History: the 1300 statute had wardens go "from shop to shop" to mark silver, and a maker's mark came in
/// 1363; guilds held "a monopoly over producing specific goods" and "set output prices above the competitive level"
/// (Ogilvie 2014, p.174).
pub const MARKS: u8 = 1;
pub const MONOPOLY: u8 = 2;
pub const PRICES: u8 = 4;
pub const PRIVILEGES: [(u8, &str); 3] = [(MARKS, "the searchers' mark"), (MONOPOLY, "the monopoly of its trade in the town"), (PRICES, "a price rule")];

/// Apprentices are taken from 12 to 14 (in human years: each people's years are scaled by its coming of age, `ADULT`
/// over 16) and serve seven: the custom of London, made the law of England by the Statute of Artificers in 1563.
/// History: London's apprentices were bound at 17.4 on average in the 1570s and 14.7 by the 1800s (22,156 bindings);
/// the issue's 12 to 14 is the design, the young end of the record.
pub const BOUND_FROM: f64 = 12.0;
pub const BOUND_TO: f64 = 15.0;
pub const TERM: f64 = 7.0;
/// A chapter takes an apprentice for each of its named masters and one more, and three at most: guild rules held a
/// master to "one or two" (Paris, the thirteenth century), or "two apprentices and one youth" (Lüneburg, 1525).
pub const PLACES_MOST: usize = 3;
/// What a year of the term teaches in each of the trade's skills (`PROFESSIONS`): 28 over a human term, what a master
/// who came in by another way is given on taking up the trade (20 to 40).
pub const TAUGHT: f64 = 4.0;

/// The dues a master pays each year, of the gold they hold (the rate the people-wide guilds took before rules 40), and
/// the quarterage of each hand of the trade in the town (design: at Lüneburg in 1525 each master gave 2 pence a week to
/// the guild's fund).
pub const DUES: f64 = 0.05;
pub const QUARTERAGE: f64 = 0.5;
/// The share of its purse a chapter spends a year on its hall, its feasts, its altar and masses, and alms (design:
/// guilds spent on "prayers, processions, banquets, masses", Richardson). It is spent in the town.
pub const HALL: f64 = 0.1;
/// What a privilege costs a chapter, paid to whoever grants it (`pay_grantor`), and the half of it a new lord or crown asks to confirm
/// what a chapter holds (design: the weavers of London paid 16 pounds in 1130, and King John took the citizens' 20
/// marks a year to abolish their guild in 1202).
pub const GRANT_PRICE: f64 = 150.0;
pub const CONFIRM: f64 = 0.5;
/// The yearly chance that a lord or a crown asked for a privilege grants it, more for a greedy one and less for a just
/// or honest one (design).
pub const GRANTS: f64 = 0.4;

/// The guild's fee on wares of its trade brought into a town where it holds the monopoly, as a share of their landed
/// cost, and the merchants' cut on all wares brought in where theirs holds it (design: Ogilvie gives no mark-up). The
/// town's people pay it (`trade.rs` reads it in what they buy and use), and it is the guild's rent.
pub const MONOPOLY_FEE: f64 = 0.25;
pub const GUILD_CUT: f64 = 0.02;
/// What a price rule adds to the price its good would fetch in its town (design, as above).
pub const PRICE_RULE: f64 = 0.2;
/// What the searchers' mark adds to a smith's work (`crafts.rs` `craft`): the worth of a perk in Smithing.
pub const MARK_ROLL: f64 = 0.3;

/// A chapter whose good sells in its town under this share of its usual price, whose privileges were taken in the last
/// `GRIEVANCE` years, or whose crown levies a surtax, has a grievance; it strikes on `STRIKE` a year where it can pay its
/// hands a year's quarterage, and not again within `GRIEVANCE` years of its last strike (a strike broken leaves its
/// leaders fined, banished or cowed). A strike halves its trade's making in the town the next year (`STRUCK`). History:
/// Douai fined and banished the weavers' combinations in 1244; Ghent shut its weavers out for a decade after 1349.
pub const HARD_TIMES: f64 = 2.0 / 3.0;
/// The years a harsh lord jails the warden of a strike he breaks (design: Douai banished the combination's men for a
/// year).
pub const JAILED: i64 = 2;
pub const GRIEVANCE: i64 = 10;
pub const STRIKE: f64 = 0.05;
pub const STRUCK: f64 = 0.5;
/// The yearly chance that a town whose chapters hold two privileges or more refuses its crown's surtax: its taxes are
/// not paid that year (`civics.rs` `treasury_year`). History: Ghent refused Charles V's subsidy in 1539, and lost the
/// privileges of all its guilds but two in 1540.
pub const REFUSE: f64 = 0.25;
/// A town of `CHARTER_TOWN` people or more whose chapters hold three privileges or more buys a charter from a crown
/// in debt that rules by written law on `CHARTERS` a year, for `CHARTER_PRICE` of its wealth, paid into the crown's
/// treasury; it then pays its taxes at `CHARTER_FARM` of them (design: English towns bought their charters of the
/// crown, and paid a fixed farm, the firma burgi; no tribal or clan crown grants one, as for a duchy's).
pub const CHARTERS: f64 = 0.1;
pub const CHARTER_TOWN: f64 = 2000.0;
pub const CHARTER_PRICE: f64 = 0.25;
pub const CHARTER_FARM: f64 = 0.8;
/// The burghers' share a charter adds to its town (its guildsmen on the council: `populace.rs` `moods_year`), what a
/// town whose guilds lost their privileges in the last `GRIEVANCE` years takes off its burghers' mood, and the chance a
/// chartered town whose rising has won becomes a free commune, against 0.4 for any other (`war.rs` `rebels_win`).
/// Design; Cologne's council was chosen by its 22 Gaffeln from 1396, and after 1302 the guilds of Bruges and Ghent
/// had "a far-reaching say in local government".
pub const COUNCIL: f64 = 0.02;
pub const WRONGED_MOOD: f64 = 10.0;
pub const COMMUNE_CHARTERED: f64 = 0.6;
/// What each chapter that backs a claimant adds to their strength in a war for a throne (`dynasty.rs` `civil_war`, where
/// a claimant's is some 30 to 60).
pub const BACKING: f64 = 3.0;
/// The yearly chance that the drapers (the merchants) and the weavers of a town, each holding a monopoly, quarrel over
/// the selling of cloth: the lord finds for the fuller purse, and the other loses its monopoly (design: guilds fought
/// "constant demarcation conflicts", Ogilvie 2014, p.175).
pub const RIVALS: f64 = 0.1;

/// What a guild weighs, read from the world for one chapter (`State::reads`): what #79's guild mind is to choose from.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Reads {
    /// Its good's price in its town against its base, and against the price it is used to (`Market.norm`): 1 where it
    /// has none or the market sleeps.
    pub price: f64,
    pub slump: f64,
    /// Its hands, and the gold in its purse.
    pub hands: f64,
    pub purse: f64,
    /// The realm's tax this year, and its surtax.
    pub tax: f64,
    pub surtax: f64,
    /// Whether it holds privileges, and whether it lost some in the last `GRIEVANCE` years.
    pub held: u8,
    pub lost: bool,
    /// The other chapters of its town holding a monopoly.
    pub rivals: usize,
}

/// The kind's row of `CRAFTS`.
pub fn craft(kind: &str) -> Option<&'static (&'static str, &'static [&'static str], usize, &'static str)> { CRAFTS.iter().find(|c| c.0 == kind) }

/// The chapter kind a profession's masters belong to.
pub fn kind_of(profession: &str) -> Option<&'static str> { CRAFTS.iter().find(|c| c.1.contains(&profession)).map(|c| c.0) }

/// The privileges a chapter of a kind may hold: the merchants have no good of their own to mark or to price.
pub fn grantable(kind: &str) -> u8 { if kind == "merchants" { MONOPOLY } else { MARKS | MONOPOLY | PRICES } }

/// The skills an apprentice of a kind learns: those of its first profession (`PROFESSIONS`).
fn taught(kind: &str) -> &'static [usize] {
    craft(kind).and_then(|c| c.1.first()).and_then(|p| PROFESSIONS.iter().find(|x| x.0 == *p)).map(|x| x.2).unwrap_or(&[])
}

/// A people's years for a human's: `ADULT` over 16.
fn years(people: usize, human: f64) -> f64 { human * ADULT[people.min(3)] / 16.0 }

/// The words for a set of privileges.
pub fn privilege_words(bits: u8) -> String {
    let v: Vec<&str> = PRIVILEGES.iter().filter(|p| bits & p.0 != 0).map(|p| p.1).collect();
    match v.len() { 0 => "none".into(), 1 => v[0].into(), _ => format!("{} and {}", v[..v.len() - 1].join(", "), v[v.len() - 1]) }
}

impl State {
    /// The hands of a trade in a town: its rank and file, counted and not named. Draws nothing.
    pub fn hands(&self, t: usize, kind: &str) -> f64 {
        let s = &self.towns[t];
        match kind {
            "smiths" => SMITHS * s.jobs[2].max(0.0),
            "merchants" => MERCHANTS * (s.jobs[3] - crate::economy::COURT_TRADE * crate::economy::WORKING * s.seat_grain.min(0.9 * s.pop)).max(0.0),
            "weavers" => crate::trade::looms(s).0,
            _ => 0.0,
        }
    }

    /// The hands at which a town keeps a chapter of a kind.
    pub fn chapter_hands(kind: &str) -> f64 { if kind == "weavers" { crate::trade::WEAVERS_GUILD } else { CHAPTER_HANDS } }

    /// The chapter of a kind in a town, if it keeps one.
    pub fn chapter_at(&self, t: usize, kind: &str) -> Option<usize> { self.chapters.iter().position(|c| c.town == t && c.kind == kind) }

    /// A chapter's name: "the Smiths' Guild of Varn".
    pub fn chapter_name(&self, ch: usize) -> String {
        let c = &self.chapters[ch];
        craft(c.kind).map_or("a guild".into(), |k| k.3.replace("{}", &self.towns[c.town].name))
    }

    /// The chapter a person is on the roll of, and how: "warden", "master", "journeyman" or "apprentice". Draws nothing.
    pub fn chapter_of(&self, c: usize) -> Option<(usize, &'static str)> {
        for (i, ch) in self.chapters.iter().enumerate() {
            if ch.warden == c { return Some((i, "warden")); }
            if ch.masters.contains(&c) { return Some((i, "master")); }
            if ch.journeymen.contains(&c) { return Some((i, "journeyman")); }
            if ch.apprentices.iter().any(|a| a.0 == c) { return Some((i, "apprentice")); }
        }
        None
    }

    /// Who grants a chapter its privileges: its town's lord, or else its crown's ruler.
    pub fn grantor_of(&self, t: usize) -> usize {
        let s = &self.towns[t];
        if s.lord != NONE && s.lord < self.chars.len() && self.chars[s.lord].alive { return s.lord; }
        if s.realm < self.realms.len() { self.realms[s.realm].ruler } else { NONE }
    }

    /// What a guild weighs this year (`Reads`). Draws nothing.
    pub fn reads(&self, ch: usize) -> Reads {
        let c = &self.chapters[ch];
        let s = &self.towns[c.town];
        let g = craft(c.kind).map_or(usize::MAX, |k| k.2);
        let m = if g == usize::MAX { None } else { self.market_of(c.town).filter(|m| m.price.0[g] > 0.0) };
        let price = m.map_or(1.0, |m| m.price.0[g] / crate::goods::GOODS[g].base);
        let slump = m.filter(|m| m.norm.0[g] > 0.0).map_or(1.0, |m| m.price.0[g] / m.norm.0[g]);
        let k = &self.realms[s.realm];
        let rivals = self.chapters.iter().filter(|o| o.town == c.town && o.kind != c.kind && o.privileges & MONOPOLY != 0).count();
        Reads { price, slump, hands: self.hands(c.town, c.kind), purse: c.purse, tax: k.tax_now, surtax: k.surtax, held: c.privileges,
                lost: c.lost > 0 && self.year - c.lost <= GRIEVANCE, rivals }
    }

    /// Whether a ruler or lord answers a guild harshly: one who is cruel, wrathful or arbitrary, or a tyrant.
    fn harsh(&self, p: usize) -> bool {
        p != NONE && { let c = &self.chars[p]; c.has_trait("cruel") || c.has_trait("wrathful") || c.has_trait("arbitrary") || c.tyranny >= crate::war::CHARTER_BROKEN }
    }

    /// The guilds' year in the towns, after the specialists' (`engine.rs`): chapters founded and dropped; their named
    /// rolls; apprentices bound, taught and made journeymen; dues, quarterage and rents in, the hall out; privileges
    /// confirmed, sought, granted and lost; strikes; charters bought and broken; and rivals.
    pub fn chapters_year(&mut self) {
        self.chapters_found();
        self.chapters_rolls();
        self.apprentices_year();
        self.purses_year();
        self.privileges_year();
        self.strikes_year();
        self.charters_year();
        self.guild_rivals_year();
    }

    /// A chapter is founded in a town whose hands of the trade reach its mark, and dropped when they fall under `CLOSES`
    /// of it or the town falls. Draws nothing.
    fn chapters_found(&mut self) {
        let y = self.year;
        let gone: Vec<usize> = (0..self.chapters.len()).rev().filter(|&i| {
            let c = &self.chapters[i];
            !self.towns[c.town].alive || self.hands(c.town, c.kind) < CLOSES * Self::chapter_hands(c.kind)
        }).collect();
        for i in gone {
            let name = self.chapter_name(i);
            let t = self.chapters[i].town;
            if self.towns[t].alive {
                let text = format!("{} closes its hall: too few in {} work the trade now.", crate::prose::cap(&name), self.towns[t].name);
                self.say("economy", text, true);
            }
            self.chapters.remove(i);
        }
        for t in 0..self.towns.len() {
            if !self.towns[t].alive || self.towns[t].realm >= self.realms.len() { continue; }
            for &(kind, ..) in CRAFTS.iter() {
                if self.hands(t, kind) < Self::chapter_hands(kind) || self.chapter_at(t, kind).is_some() { continue; }
                self.chapters.push(Chapter { kind, town: t, founded: y, warden: NONE, masters: vec![], journeymen: vec![], apprentices: vec![], purse: 0.0,
                                             privileges: 0, grantor: NONE, struck: 0, refused: 0, lost: 0 });
                let name = self.chapter_name(self.chapters.len() - 1);
                let text = format!("The {kind} of {} keep a hall of their own: {name} is founded.", self.towns[t].name);
                self.say("economy", text, true);
            }
        }
    }

    /// Each chapter's named masters (the people of its trade living in its town) and its warden, the most skilled of
    /// them; the dead and those gone to another calling leave its roll of journeymen and apprentices. Draws nothing.
    fn chapters_rolls(&mut self) {
        let y = self.year;
        let mut by_town: Vec<(usize, &'static str, usize)> = vec![];
        for &i in &self.living {
            let c = &self.chars[i];
            if !c.alive || c.home == NONE || c.home >= self.towns.len() { continue; }
            if let Some(kind) = c.profession.and_then(kind_of) { by_town.push((c.home, kind, i)); }
        }
        by_town.sort_unstable();
        for ch in 0..self.chapters.len() {
            let (t, kind) = (self.chapters[ch].town, self.chapters[ch].kind);
            let lo = by_town.partition_point(|x| (x.0, x.1) < (t, kind));
            let masters: Vec<usize> = by_town[lo..].iter().take_while(|x| x.0 == t && x.1 == kind).map(|x| x.2).collect();
            let skill = if kind == "merchants" { skill_ix("Mercantile") } else { skill_ix("Smithing") };
            let best = masters.iter().copied().max_by(|&a, &b| self.skill_val(&self.chars[a], skill).total_cmp(&self.skill_val(&self.chars[b], skill)).then(b.cmp(&a))).unwrap_or(NONE);
            let chars = &self.chars;
            let c = &mut self.chapters[ch];
            c.masters = masters;
            c.journeymen.retain(|&j| { let p = &chars[j]; p.alive && p.profession.is_none() && !p.hero && p.ruled.is_none() });
            // an apprentice who took up a trade before their term was out (a master's child of age, `take_up`) is bound no longer
            c.apprentices.retain(|a| { let p = &chars[a.0]; p.alive && !p.hero && p.profession.is_none() });
            let old = c.warden;
            if best == old { continue; }
            c.warden = best;
            if best == NONE { continue; }
            let name = self.chapter_name(ch);
            self.chars[best].titles.push(format!("Warden of {name} from year {y}"));
            let after = if old != NONE && old < self.chars.len() && self.chars[old].alive { format!(", after {}", self.chars[old].name) } else { String::new() };
            let text = format!("{} becomes warden of {name}{after}.", self.who(best));
            self.say("economy", text, true);
        }
    }

    /// Apprentices whose term is out are made journeymen; then each chapter of a trade the world's named work takes the
    /// children of its town at the age of binding into the places it has: a master's child first, then a craftsman's,
    /// then any other, eldest first. A child of a ruling court is not bound. Draws nothing.
    fn apprentices_year(&mut self) {
        let y = self.year;
        // the courts: the rulers and their close kin, sorted
        let mut court: Vec<usize> = (0..self.realms.len()).filter(|&k| self.active(k)).flat_map(|k| self.court(k)).collect();
        court.sort_unstable();
        let mut bound: Vec<usize> = self.chapters.iter().flat_map(|c| c.apprentices.iter().map(|a| a.0).chain(c.journeymen.iter().copied())).collect();
        bound.sort_unstable();
        // the children of age to be bound, by town
        let mut youths: Vec<(usize, usize)> = vec![];
        for &i in &self.living {
            let c = &self.chars[i];
            if !c.alive || c.hero || c.undead || c.adult(y) || c.home == NONE || c.home >= self.towns.len() || c.profession.is_some() { continue; }
            let age = c.age(y) as f64;
            if age < years(c.people, BOUND_FROM) || age >= years(c.people, BOUND_TO) { continue; }
            if court.binary_search(&i).is_ok() || bound.binary_search(&i).is_ok() { continue; }
            youths.push((c.home, i));
        }
        youths.sort_unstable();
        for ch in 0..self.chapters.len() {
            let kind = self.chapters[ch].kind;
            let skills = taught(kind);
            if skills.is_empty() { continue; }
            // the term: taught each year, and served out
            let mut served = vec![];
            for a in 0..self.chapters[ch].apprentices.len() {
                let (c, end) = self.chapters[ch].apprentices[a];
                for &s in skills { self.chars[c].skills[s] = (self.chars[c].skills[s] + TAUGHT).min(100.0); }
                if y >= end { served.push(c); }
            }
            if !served.is_empty() {
                let name = self.chapter_name(ch);
                for c in served {
                    self.chapters[ch].apprentices.retain(|a| a.0 != c);
                    self.chapters[ch].journeymen.push(c);
                    self.guild_books.served += 1;
                    self.life(c, "economy", format!("Serves out the apprenticeship, and is made a journeyman of {name}."));
                }
            }
            // the intake
            let t = self.chapters[ch].town;
            let places = (1 + self.chapters[ch].masters.len()).min(PLACES_MOST).saturating_sub(self.chapters[ch].apprentices.len());
            if places == 0 { continue; }
            let lo = youths.partition_point(|x| x.0 < t);
            let here: Vec<usize> = youths[lo..].iter().take_while(|x| x.0 == t).map(|x| x.1).filter(|i| bound.binary_search(i).is_err()).collect();
            if here.is_empty() { continue; }
            let trade = craft(kind).map_or(&[][..], |k| k.1);
            let of = |st: &State, c: usize, any: bool| [st.chars[c].father, st.chars[c].mother].iter().any(|&p| p != NONE && st.chars[p].profession.is_some_and(|x| any || trade.contains(&x)));
            let mut order: Vec<(u8, i64, usize)> = here.iter().map(|&c| (if of(self, c, false) { 0 } else if of(self, c, true) { 1 } else { 2 }, self.chars[c].born, c)).collect();
            order.sort_unstable();
            let name = self.chapter_name(ch);
            for &(_, _, c) in order.iter().take(places) {
                let end = y + years(self.chars[c].people, TERM).round() as i64;
                self.chapters[ch].apprentices.push((c, end));
                if let Err(at) = bound.binary_search(&c) { bound.insert(at, c); }
                self.guild_books.bound += 1;
                let term = end - y;
                self.life(c, "economy", format!("Is bound apprentice to {name} for {}.", crate::prose::count(term, "year")));
            }
        }
    }

    /// Dues from the named masters, quarterage from the hands and the year's rents of a monopoly into each purse; a
    /// share of it out on the hall, its feasts and alms, which the town's trades are paid for. Draws nothing.
    fn purses_year(&mut self) {
        let rents = std::mem::take(&mut self.scratch.guild_fees);
        for ch in 0..self.chapters.len() {
            let (t, kind) = (self.chapters[ch].town, self.chapters[ch].kind);
            let mut gold = QUARTERAGE * self.hands(t, kind);
            for m in self.chapters[ch].masters.clone() {
                let due = (self.chars[m].gold * DUES).max(0.0);
                self.chars[m].gold -= due;
                gold += due;
            }
            // the rents of its monopoly: what the town's people paid over what the wares cost
            let rent: f64 = rents.iter().filter(|r| r.0 == t && r.1 == kind).map(|r| r.2).sum();
            self.towns[t].wealth -= rent * crate::trade::TENTH_PAY / crate::trade::PURSE;
            gold += rent;
            let c = &mut self.chapters[ch];
            c.purse += gold;
            let spent = HALL * c.purse;
            c.purse -= spent;
            self.towns[t].wealth += spent * crate::trade::TENTH_PAY / crate::trade::PURSE;
        }
    }

    /// Each chapter's privileges are confirmed by a new lord or crown, for half their price (freely in a chartered
    /// town), or lapse; a league port's merchants hold no monopoly; and a chapter with the gold that has stood
    /// `GRIEVANCE` years asks for the next it lacks, which its lord or crown grants on `GRANTS` a year.
    fn privileges_year(&mut self) {
        let y = self.year;
        for ch in 0..self.chapters.len() {
            let t = self.chapters[ch].town;
            let by = self.grantor_of(t);
            if by == NONE { continue; }
            let name = self.chapter_name(ch);
            if self.chapters[ch].privileges != 0 && self.chapters[ch].grantor != by {
                let chartered = self.towns[t].charter.0 > 0;
                let price = if chartered { 0.0 } else { CONFIRM * GRANT_PRICE };
                if self.chapters[ch].purse >= price {
                    self.chapters[ch].purse -= price;
                    self.pay_grantor(by, t, price, "confirmed");
                    self.chapters[ch].grantor = by;
                } else {
                    let had = privilege_words(self.chapters[ch].privileges);
                    self.revoke(ch, y);
                    let text = format!("{} cannot pay {} to confirm its privileges, and loses {had}.", crate::prose::cap(&name), self.who(by));
                    self.say("economy", text, true);
                    continue;
                }
            }
            // a league's merchants trade in its ports by their own privileges (the Hanse's in London, Bruges and Bergen)
            if self.chapters[ch].kind == "merchants" && self.chapters[ch].privileges & MONOPOLY != 0 {
                if let Some(l) = self.trade.leagues.iter().find(|l| l.ended == 0 && l.members.contains(&t)) {
                    let league = l.name.clone();
                    self.chapters[ch].privileges &= !MONOPOLY;
                    self.chapters[ch].lost = y;
                    self.guild_books.revoked += 1;
                    let text = format!("{} loses its monopoly: the merchants of {league} trade in {} by their own privileges.", crate::prose::cap(&name), self.towns[t].name);
                    self.say("economy", text, true);
                    continue;
                }
            }
            let held = self.chapters[ch].privileges;
            let kind = self.chapters[ch].kind;
            // no monopoly for a league port's merchants, nor for a chapter that lost its privileges in the last
            // `GRIEVANCE` years (the lord who took them, or the rival it lost to, is not to be bought back so soon)
            let in_league = kind == "merchants" && self.trade.leagues.iter().any(|l| l.ended == 0 && l.members.contains(&t));
            let barred = in_league || (self.chapters[ch].lost > 0 && y - self.chapters[ch].lost <= GRIEVANCE);
            let Some(&(bit, what)) = PRIVILEGES.iter().find(|p| grantable(kind) & p.0 != 0 && held & p.0 == 0 && !(barred && p.0 == MONOPOLY)) else { continue };
            if self.chapters[ch].purse < GRANT_PRICE || y - self.chapters[ch].founded < GRIEVANCE { continue; }
            let g = &self.chars[by];
            let chance = GRANTS + if g.has_trait("greedy") { 0.3 } else { 0.0 } - if g.has_trait("just") || g.has_trait("honest") { 0.2 } else { 0.0 };
            if self.rng.random() >= chance { continue; }
            let c = &mut self.chapters[ch];
            c.purse -= GRANT_PRICE;
            c.privileges |= bit;
            c.grantor = by;
            self.pay_grantor(by, t, GRANT_PRICE, what);
            self.guild_books.granted += 1;
            let text = format!("{} grants {name} {what}.", self.who(by));
            self.say("economy", text, true);
        }
    }

    /// What a chapter pays whoever grants its privileges: a town's lord into their own purse; its crown into the realm's
    /// treasury, on the treasury's scale (`trade::TENTH_PAY` over `trade::PURSE`), as the weavers of London paid their
    /// £16 into the Exchequer in 1130. Booked as the guilds' in the realm's books.
    fn pay_grantor(&mut self, by: usize, t: usize, gold: f64, what: &str) {
        let k = self.towns[t].realm;
        if k < self.realms.len() && self.realms[k].ruler == by {
            let paid = gold * crate::trade::TENTH_PAY / crate::trade::PURSE;
            self.realms[k].gold += paid;
            let name = self.towns[t].name.clone();
            self.books.push((k, "guilds", paid, format!("{what}, of the guilds of {name}"), NONE));
        } else {
            self.chars[by].gold += gold;
        }
    }

    /// Take away all of a chapter's privileges.
    fn revoke(&mut self, ch: usize, y: i64) {
        if self.chapters[ch].privileges == 0 { return; }
        self.chapters[ch].privileges = 0;
        self.chapters[ch].lost = y;
        self.guild_books.revoked += 1;
    }

    /// A chapter of a trade that makes a good, with a grievance (`Reads`: its good fallen in price at home, its privileges
    /// lately taken, a surtax) and the purse to pay its hands, strikes on `STRIKE` a year. Its lord or crown breaks a
    /// strike harshly (`harsh`): every privilege taken and half the purse fined. Any other gives way: what was taken is
    /// given back, or a price rule given to a trade whose good has fallen.
    fn strikes_year(&mut self) {
        let y = self.year;
        for ch in 0..self.chapters.len() {
            let kind = self.chapters[ch].kind;
            if kind == "merchants" || (self.chapters[ch].struck > 0 && y - self.chapters[ch].struck <= GRIEVANCE) { continue; }
            let r = self.reads(ch);
            let slump = r.slump < HARD_TIMES && r.held & PRICES == 0;
            let why = if r.lost { "for the privileges taken from them" } else if r.surtax > 0.0 { "against the surtax" } else if slump { "for a fair price" } else { continue };
            if r.purse < QUARTERAGE * r.hands || self.rng.random() >= STRIKE { continue; }
            let t = self.chapters[ch].town;
            let by = self.grantor_of(t);
            self.chapters[ch].purse -= QUARTERAGE * r.hands;
            self.chapters[ch].struck = y;
            self.guild_books.strikes += 1;
            let town = self.towns[t].name.clone();
            let name = self.chapter_name(ch);
            let text = format!("**A strike.** The {kind} of {town} lay down their tools {why}.");
            self.say("people", text, true);
            if by == NONE { continue; }
            if self.harsh(by) {
                let fine = 0.5 * self.chapters[ch].purse;
                self.chapters[ch].purse -= fine;
                self.pay_grantor(by, t, fine, "a fine for a strike");
                self.revoke(ch, y);
                let warden = self.chapters[ch].warden;
                let jailed = if warden != NONE && self.chars[warden].alive {
                    self.chars[warden].jailed_until = self.chars[warden].jailed_until.max(y + JAILED);
                    self.life(warden, "economy", format!("Is thrown in irons for leading the strike of {name}."));
                    format!(", and its warden {} is thrown in irons", self.chars[warden].name)
                } else { String::new() };
                let text = format!("{} breaks the strike: {name} pays a fine and is stripped of its privileges{jailed}.", self.who(by));
                self.say("people", text, true);
            } else {
                let lack = grantable(kind) & !self.chapters[ch].privileges;
                let give = if r.lost { lack & (MARKS | MONOPOLY) } else if slump { lack & PRICES } else { 0 };
                let give = PRIVILEGES.iter().map(|p| p.0).find(|&b| give & b != 0).unwrap_or(0);
                if give == 0 { continue; }
                let c = &mut self.chapters[ch];
                c.privileges |= give;
                c.grantor = by;
                self.guild_books.granted += 1;
                let what = PRIVILEGES.iter().find(|p| p.0 == give).map_or("", |p| p.1);
                let text = format!("{} gives way to the {kind} of {town}, and grants {name} {what}.", self.who(by));
                self.say("people", text, true);
            }
        }
    }

    /// The towns that refuse their crown's surtax this year (`civics.rs` `treasury_year`): of realm `k`, those whose
    /// chapters hold two privileges or more, each on `REFUSE`. Each is marked and told; its crown answers in
    /// `charters_year`. Draws one number for each such town while the realm levies a surtax, and none otherwise.
    pub fn refusals(&mut self, k: usize) -> Vec<usize> {
        if self.realms[k].surtax <= 0.0 || self.chapters.is_empty() { return vec![]; }
        let y = self.year;
        let mut out = vec![];
        for t in self.alive_towns_of(k) {
            let held: u32 = self.chapters.iter().filter(|c| c.town == t).map(|c| c.privileges.count_ones()).sum();
            if held < 2 || self.rng.random() >= REFUSE { continue; }
            for c in self.chapters.iter_mut().filter(|c| c.town == t) { c.refused = y; }
            self.guild_books.refusals += 1;
            out.push(t);
            let text = format!("**A tax refused.** The guilds of {} will not pay the surtax of {}.", self.towns[t].name, self.realms[k].name);
            self.say("politics", text, false);
        }
        out
    }

    /// The crowns answer the towns that refused them this year: a harsh one strips every chapter of the town of its
    /// privileges (Ghent, 1540), any other lets it pass. A tyrant breaks the charters of his towns; a town under another
    /// crown than the one that chartered it holds no charter. A crown in debt sells a charter to a town whose chapters
    /// hold three privileges or more, on `CHARTERS` a year.
    fn charters_year(&mut self) {
        let y = self.year;
        for t in 0..self.towns.len() {
            if !self.towns[t].alive || self.towns[t].realm >= self.realms.len() { continue; }
            let k = self.towns[t].realm;
            let r = self.realms[k].ruler;
            if r == NONE { continue; }
            let refused = self.chapters.iter().any(|c| c.town == t && c.refused == y);
            if refused && self.harsh(r) {
                let here: Vec<usize> = (0..self.chapters.len()).filter(|&c| self.chapters[c].town == t && self.chapters[c].privileges != 0).collect();
                for &c in &here { self.revoke(c, y); }
                if !here.is_empty() {
                    let text = format!("{} punishes {} for the refused tax: its guilds lose their privileges.", self.who(r), self.towns[t].name);
                    self.say("politics", text, false);
                }
            }
            let (since, of) = self.towns[t].charter;
            if since > 0 && (of != k || self.felt_tyranny(k) >= crate::war::CHARTER_BROKEN) {
                self.towns[t].charter = (0, NONE);
                let text = if of != k { format!("{}'s charter dies with the crown that granted it.", self.towns[t].name) }
                           else { format!("{} breaks the charter of {}.", self.who(r), self.towns[t].name) };
                self.say("politics", text, true);
                continue;
            }
            if since > 0 || self.realms[k].gold >= 0.0 || matches!(self.realms[k].gov, "tribal" | "clan") || self.towns[t].pop < CHARTER_TOWN { continue; }
            let held: u32 = self.chapters.iter().filter(|c| c.town == t).map(|c| c.privileges.count_ones()).sum();
            if held < 3 || self.towns[t].wealth <= 0.0 || self.rng.random() >= CHARTERS { continue; }
            let price = CHARTER_PRICE * self.towns[t].wealth;
            self.towns[t].wealth -= price;
            self.realms[k].gold += price;
            self.books.push((k, "charters", price, format!("a charter for {}", self.towns[t].name), NONE));
            self.towns[t].charter = (y, k);
            self.guild_books.charters += 1;
            let text = format!("**A charter.** {} buys its charter of {}: its guildsmen sit on its council, and it pays its taxes by a fixed farm.", self.towns[t].name, self.who(r));
            self.say("politics", text, false);
        }
    }

    /// The drapers and the weavers of a town, both holding a monopoly, quarrel over the selling of cloth on `RIVALS` a
    /// year; the lord finds for the fuller purse, and the other loses its monopoly.
    fn guild_rivals_year(&mut self) {
        let y = self.year;
        for a in 0..self.chapters.len() {
            if self.chapters[a].kind != "merchants" || self.chapters[a].privileges & MONOPOLY == 0 { continue; }
            let t = self.chapters[a].town;
            let Some(b) = self.chapter_at(t, "weavers") else { continue };
            if self.chapters[b].privileges & MONOPOLY == 0 || self.rng.random() >= RIVALS { continue; }
            let (win, lose) = if self.chapters[a].purse >= self.chapters[b].purse { (a, b) } else { (b, a) };
            self.chapters[lose].privileges &= !MONOPOLY;
            self.chapters[lose].lost = y;
            self.guild_books.revoked += 1;
            let by = self.grantor_of(t);
            let judge = if by != NONE { self.who(by) } else { "the town's court".into() };
            let (wn, ln) = (self.chapters[win].kind, self.chapters[lose].kind);
            let (wn, ln) = (if wn == "merchants" { "drapers" } else { wn }, if ln == "merchants" { "drapers" } else { ln });
            let text = format!("The {wn} and the {ln} of {} quarrel over the selling of cloth; {judge} finds for the {wn}, and the {ln} lose their monopoly.", self.towns[t].name);
            self.say("economy", text, true);
        }
    }

    /// Whom a chapter backs between claimants `a` and `b`: whoever granted its privileges; else the one of the house
    /// that granted them (the line that confirmed them, a dead king's own); else its town's lord; else neither. Draws
    /// nothing.
    fn backs(&self, c: &Chapter, a: usize, b: usize) -> usize {
        if c.grantor == a || c.grantor == b { return c.grantor; }
        let house = self.chars.get(c.grantor).map_or(NONE, |g| g.house);
        if house != NONE {
            let (ha, hb) = (self.chars[a].house == house, self.chars[b].house == house);
            if ha != hb { return if ha { a } else { b }; }
        }
        let lord = self.towns[c.town].lord;
        if lord == a || lord == b { lord } else { NONE }
    }

    /// The chapters of realm `k` that back each claimant in a war for its throne (`backs`), and what their backing adds
    /// to each side (`BACKING` each). Draws nothing.
    pub fn guild_backing(&self, k: usize, a: usize, b: usize) -> (f64, f64) {
        let (mut x, mut z) = (0.0, 0.0);
        for c in self.chapters.iter().filter(|c| c.privileges != 0 && self.towns[c.town].realm == k) {
            let backs = self.backs(c, a, b);
            if backs == a { x += BACKING; } else if backs == b { z += BACKING; }
        }
        (x, z)
    }

    /// After a war for the throne of realm `k`: the chapters that backed the winner have their privileges confirmed by
    /// the new ruler, those that backed the loser lose theirs. The towns whose guilds backed each side are told.
    pub fn guilds_after_war(&mut self, k: usize, win: usize, lose: usize) {
        let y = self.year;
        let (mut with, mut against): (Vec<String>, Vec<String>) = (vec![], vec![]);
        for ch in 0..self.chapters.len() {
            let c = &self.chapters[ch];
            if c.privileges == 0 || self.towns[c.town].realm != k { continue; }
            let backs = self.backs(c, win, lose);
            let town = self.towns[c.town].name.clone();
            if backs == win {
                self.chapters[ch].grantor = win;
                if !with.contains(&town) { with.push(town); }
            } else if backs == lose {
                self.revoke(ch, y);
                if !against.contains(&town) { against.push(town); }
            }
        }
        if with.is_empty() && against.is_empty() { return; }
        let list = |v: &[String]| match v.len() { 1 => v[0].clone(), _ => format!("{} and {}", v[..v.len() - 1].join(", "), v[v.len() - 1]) };
        let mut text = String::new();
        if !with.is_empty() { text += &format!("The guilds of {} stood with {}, and keep their privileges.", list(&with), self.chars[win].name); }
        if !against.is_empty() { text += &format!("{}The guilds of {} backed {}, and lose theirs.", if text.is_empty() { "" } else { " " }, list(&against), self.chars[lose].name); }
        self.say("politics", text, true);
    }

    /// A realm's largest port town, or `NONE` for a realm with none: where its shipwrights and captains live.
    pub fn port_of(&self, k: usize) -> usize {
        self.alive_towns_of(k).into_iter().filter(|&t| self.towns[t].port).max_by(|&a, &b| self.towns[a].pop.total_cmp(&self.towns[b].pop).then(b.cmp(&a))).unwrap_or(NONE)
    }

    /// Whether a smith's work bears the searchers' mark: their town's smiths keep a chapter holding it. Draws nothing.
    pub fn hallmarked(&self, smith: usize) -> bool {
        let h = self.chars[smith].home;
        h != NONE && self.chapters.iter().any(|c| c.town == h && c.kind == "smiths" && c.privileges & MARKS != 0)
    }

    /// For the markets (`trade.rs`), by town: each good's guild fee on what is brought in, whether its price is held at
    /// its base, and the share of its making a strike of last year costs; and whether its cloth bears a weavers' seal.
    /// Each entry is (town, good, fee, held, struck). Draws nothing.
    pub fn guild_market(&self) -> (Vec<(usize, usize, f64, bool, f64)>, Vec<usize>) {
        let y = self.year;
        let mut rows = vec![];
        let mut sealed = vec![];
        for c in &self.chapters {
            if !self.towns[c.town].alive { continue; }
            let g = craft(c.kind).map_or(usize::MAX, |k| k.2);
            if c.kind == "weavers" && c.privileges & MARKS != 0 { sealed.push(c.town); }
            let struck = if c.struck == y - 1 { STRUCK } else { 0.0 };
            if g == usize::MAX {
                if c.privileges & MONOPOLY != 0 { rows.push((c.town, usize::MAX, GUILD_CUT, false, 0.0)); }
                continue;
            }
            let fee = if c.privileges & MONOPOLY != 0 { MONOPOLY_FEE } else { 0.0 };
            let held = c.privileges & PRICES != 0;
            if fee > 0.0 || held || struck > 0.0 { rows.push((c.town, g, fee, held, struck)); }
        }
        rows.sort_by_key(|a| (a.0, a.1));
        sealed.sort_unstable();
        (rows, sealed)
    }

    /// The posts of the specialists' year: who of the named takes up trade `pname` in realm `f` (`crafts.rs`
    /// `spawn_specialists`), and by which of `WAYS`. A master's child of the trade first (the old rule); then a
    /// journeyman of a chapter of the trade in the realm, the longest waiting; then one whose ambition it always was.
    /// Returns the person and the way, and the chapter for a journeyman. With none of them, the post goes to a
    /// townsperson of the trade (`townsperson_for`), and only then to one of the realm's people without a trade
    /// (`from_the_realm`). Draws nothing.
    pub fn take_up(&self, f: usize, members: &[usize], pname: &str, y: i64) -> Option<(usize, usize, usize)> {
        let kin = members.iter().copied().find(|&c| {
            let cc = &self.chars[c];
            cc.profession.is_none() && !cc.hero && cc.adult(y) && cc.ruled.is_none() && cc.father != NONE && self.chars[cc.father].profession == Some(pname)
        });
        if let Some(c) = kin { return Some((c, 1, NONE)); }
        // a realm's great merchant house takes up its new merchants from its own people: its factors
        if pname == "merchant" {
            if let Some(&h) = self.great_houses(f).first() {
                let factor = members.iter().copied().find(|&c| { let cc = &self.chars[c]; cc.house == h && cc.profession.is_none() && !cc.hero && cc.adult(y) && cc.ruled.is_none() });
                if let Some(c) = factor { return Some((c, 1, NONE)); }
            }
        }
        if let Some(kind) = kind_of(pname) {
            for (ch, c) in self.chapters.iter().enumerate() {
                if c.kind != kind || self.towns[c.town].realm != f { continue; }
                // the roll is cleaned in the chapters' year, after this one: a journeyman who died since, or took up a trade, a
                // hero's road or a crown, is still on it
                let fit = |j: usize| { let jc = &self.chars[j]; jc.alive && jc.adult(y) && jc.profession.is_none() && !jc.hero && jc.ruled.is_none() };
                if let Some(&j) = c.journeymen.iter().find(|&&j| fit(j)) { return Some((j, 0, ch)); }
            }
        }
        let mut bound: Vec<usize> = self.chapters.iter().flat_map(|c| c.journeymen.iter().copied().chain(c.apprentices.iter().map(|a| a.0))).collect();
        bound.sort_unstable();
        let free = |c: usize| bound.binary_search(&c).is_err();
        // the first of the free whose ambition it is (not the first of all, dropped when bound)
        let open: Vec<usize> = members.iter().copied().filter(|&c| free(c)).collect();
        self.chosen_trade(&open, pname, y).map(|c| (c, 2, NONE))
    }

    /// A townsperson of the realm not yet met whose own work leads to post `pname` (`FOLK_ROUTE`), among the settled
    /// townsfolk of its towns (`towns`) who have a household among the rest (`folk::household`), the most prosperous of
    /// them (in the first such town of `towns` where it is a tie); for a shipwright or a captain, of a port. Reads the
    /// world and draws nothing; `spawn_specialists` meets them with their household.
    pub fn townsperson_for(&self, pname: &str, towns: &[usize]) -> Option<crate::folk::Folk> {
        let from = FOLK_ROUTE.iter().find(|r| r.0 == pname)?.1;
        let sea = matches!(pname, "shipwright" | "captain");
        let mut best: Option<crate::folk::Folk> = None;
        // the names worn in each town, from one pass over the living: nothing changes between the towns
        let mut names = self.names_at_home(towns);
        for (i, &t) in towns.iter().enumerate() {
            if sea && !self.towns[t].port { continue; }
            let folk = self.folk_of_among(t, std::mem::take(&mut names[i]));
            for f in folk.iter().filter(|f| f.met.is_none() && f.slot < crate::folk::SETTLED && from.contains(&f.trade)) {
                if best.as_ref().is_some_and(|b| b.gold >= f.gold) || self.household(f, &folk) == (None, None, None) { continue; }
                best = Some(f.clone());
            }
        }
        best
    }

    /// One of realm `f`'s people without a trade who is fit for post `pname`, the most skilled at it: none of the court,
    /// no lord, hero, ruler or one bound to a chapter; a thief, an assassin or a bandit is one of a criminal bent (greedy,
    /// deceitful, cruel, callous, arbitrary or idle), a shipwright or a captain one of a realm with a port. The last way
    /// into a trade (`WAYS` "from the realm"). Draws nothing.
    pub fn from_the_realm(&self, f: usize, members: &[usize], pname: &str, y: i64) -> Option<usize> {
        let mut bound: Vec<usize> = self.chapters.iter().flat_map(|c| c.journeymen.iter().copied().chain(c.apprentices.iter().map(|a| a.0))).collect();
        bound.sort_unstable();
        let free = |c: usize| bound.binary_search(&c).is_err();
        let mut court: Vec<usize> = self.court(f);
        court.sort_unstable();
        let prim = PROFESSIONS.iter().find(|p| p.0 == pname).map_or(&[][..], |p| p.2);
        let sea = matches!(pname, "shipwright" | "captain");
        if sea && self.port_of(f) == NONE { return None; }
        let fit = |c: usize| {
            let cc = &self.chars[c];
            if cc.profession.is_some() || cc.hero || !cc.adult(y) || cc.ruled.is_some() || cc.undead || cc.jailed_until > y || !cc.lordships.is_empty()
                || !cc.duchies.is_empty() || court.binary_search(&c).is_ok() || !free(c) { return false; }
            match pname {
                "thief" | "assassin" | "bandit" => ["greedy", "deceitful", "cruel", "callous", "arbitrary", "lazy"].iter().any(|t| cc.has_trait(t)),
                "priest" => !cc.has_trait("cynical"),
                _ => true,
            }
        };
        members.iter().copied().filter(|&c| fit(c))
            .map(|c| (prim.iter().map(|&s| self.chars[c].skills[s]).sum::<f64>(), c))
            .max_by(|a, b| a.0.total_cmp(&b.0).then(b.1.cmp(&a.1)))
            .map(|(_, c)| c)
    }
}
