//! War and the limits of rule (statecraft.py, warfare.py and world.py's borders, diplomacy, battles, events and
//! cleanup): domain and vassal limits, overstretch, the warbands' strong eating the weak, last stands, casus belli,
//! declarations and war scores, peace terms, tributaries, rivals, great decisions; hosts that march four times a
//! year, field battles and sieges, risings and free communes; frontier battles; blight; abandoned towns.
//! (Vengeance and love join with the heart; faiths with slice 5; heroes and dragons in battle with slice 6.)

use crate::people::*;
use crate::state::State;
use crate::tables::*;

const TICKS: usize = 4;
/// The share of the old head count that takes the field. Levies, regiments, risings and the watch on a besieged wall
/// were once counted at a tenth and more of all the people. The record gives a large kingdom's field host as 0.3 to
/// 0.6 of one per cent of its people (England at Falkirk, 1298), with 1 per cent as a ceiling. Every count of men
/// is scaled by this one number, so host against host and host against wall weigh what they did.
pub const MUSTER: f64 = 1.0 / 30.0;
/// The men of one regiment.
pub const REGIMENT: f64 = 300.0 * MUSTER;
/// A host with fewer men than this has ceased to be one.
const BROKEN: f64 = 30.0 * MUSTER;
/// When both sides bring fewer men than this, the clash is a skirmish, not a battle: it is fought and counted the
/// same, but told as a skirmish and never remembered as "the Battle of" anywhere.
pub const SKIRMISH: i64 = 30;

/// Whether a clash of `winner` and `loser` men (as `State.battles_fought` keeps them) was only a skirmish.
pub fn is_skirmish(winner: i64, loser: i64) -> bool { winner < SKIRMISH && loser < SKIRMISH }

/// How a clash fought near `place` is named: "the Battle of Dolhold", or for a skirmish "the skirmish at Dolhold".
pub fn clash_name(place: &str, winner: i64, loser: i64) -> String {
    if is_skirmish(winner, loser) { format!("the skirmish at {place}") } else { format!("the Battle of {place}") }
}
/// The share of its men a crown army must lose in one battle for a rising to win.
const REBEL_ROUT: f64 = 0.3;
const SPEED: usize = 9;
const COHESION: [(&str, f64); 6] = [("tribal", 12.0), ("clan", 20.0), ("feudal", 45.0), ("theocracy", 40.0), ("republic", 30.0), ("administrative", 90.0)];
const DOMAIN_BASE: [f64; 4] = [6.0, 5.0, 6.0, 3.0];

// ------------------------------------------------------------ how realms hold together and fray (rules 31)
// Until rules 31 every realm past what it could hold rolled each year to lose its farthest duchy at once, with no
// war, no demand and no answer from the crown, orc realms at three times the odds; and the warbands swallowed any
// small warband beside them at 15% a year. Orc realms broke and were swallowed back in a loop (#75 part 9). Now
// overstretch shows first as autonomy in the far duchies (the appanages, palatinates and princes of the Empire),
// which the crown answers; a duchy goes its own way by an independence faction's war or a demand the crown yields,
// only at a moment of weakness, and a horde breaks at its warchief's death (Fletcher 1986: a steppe empire "depended
// for its existence upon his person"). `research/2026-12-09-fraying-realms/`.

/// A duchy past this much autonomy is restless: its duke may join an independence faction even on the crown's own
/// land and of its own people (`titles::factions_year`), and the crown answers it (`answer_restless`).
pub const RESTLESS: f64 = 40.0;
/// The autonomy the farthest duchy of a realm gains in a year for each measure the realm stands past what it can hold
/// (its towns over its cap, as a share of the cap, counted to two); the nearest gain half of it, and a duchy held by
/// the ruler's own house half again.
pub const AUTONOMY_GROWTH: f64 = 6.0;
/// What a duchy's autonomy loses in a year while its realm holds no more than it can, or while no vassal holds it.
pub const AUTONOMY_EBB: f64 = 3.0;
/// The share of a duchy's taxes the crown loses at full autonomy: the palatine counties kept their own revenues.
const AUTONOMY_TAX: f64 = 0.5;
/// The share of a duchy's levy that does not answer the crown's summons at full autonomy.
const AUTONOMY_LEVY: f64 = 0.5;
/// How far a war must have gone against a small warband (its score, from its side) before its chief swears fealty.
pub const SUBMIT_SCORE: f64 = 30.0;
/// A horde gathers a warband into itself only while the two together stay within this many times what it can hold
/// (`hold_cap`); past that a war won makes the beaten warband its tributary, as the Golden Horde held the Rus'
/// principalities, and no chief swears into it. A horde already this far past its cap holds no more land at all
/// (`beyond_reach`): what it wins it plunders, or takes in tribute.
pub const GATHER_ROOM: f64 = 2.0;
/// A chartered duchy's autonomy stands at least here while the crown that granted the charter holds it.
pub const CHARTER_FLOOR: f64 = 50.0;
/// A crown whose ruler's tyranny reaches this has broken its charters: their dukes may seek independence again.
pub const CHARTER_BROKEN: f64 = 40.0;
/// After a fray a realm does not fray again for this many years unless a new moment of weakness began since.
pub const FRAY_COOLDOWN: i64 = 20;
/// A duchy gathered back into the crown it broke from does not break away again for a generation.
pub const REUNION_PEACE: i64 = 25;
/// The first years of a reign are a moment of weakness: successions raised the risk of civil war (Kokkonen and
/// Sundell, 28 European states over 800 years), and a steppe empire's succession "usually entailed civil war"
/// (Fletcher 1986, p. 28).
pub const NEW_REIGN_YEARS: i64 = 5;
/// A ruler below this legitimacy is weak.
pub const WEAK_LEGITIMACY: f64 = 35.0;
/// The years a lost war leaves a crown weak.
pub const DEFEAT_YEARS: i64 = 5;
/// The share of a realm's people starving in a year that makes it a year of famine for the crown.
const FAMINE_SHARE: f64 = 0.01;
/// A crown answers one restless duchy in this many years.
pub const ANSWER_EVERY: i64 = 5;
/// The gold it costs to hold a restless duchy for a while, or to buy its duke out: this, and `HOLD_PER_TOWN` a town.
const HOLD_BASE: f64 = 20.0;
const HOLD_PER_TOWN: f64 = 10.0;
/// The autonomy that gold and men spent take from a restless duchy.
const HOLD_EFFECT: f64 = 25.0;
/// A warchief this renowned, or this martial, is strong enough to hold a horde within what it can hold (about the
/// top quarter of orc rulers by renown in a grown world); a horde past its cap needs renown in proportion, and
/// martial skill alone holds no more than the cap (`strong_warchief`).
pub const STRONG_RENOWN: f64 = 200.0;
pub const STRONG_MARTIAL: f64 = 12.0;
/// The years of a realm's losses kept to judge its end by (`Realm::losses`).
pub const LOSSES_YEARS: i64 = 25;
/// How a realm ends, for the books (`Realm::ended_by`): taken back by the realm it broke from; taken in war; divided
/// among several; joined to another by an oath, a confederacy or two crowns on one head; or its towns emptied.
pub const END_KINDS: [&str; 5] = ["reunion", "conquest", "partition", "union", "dying out"];

fn rank_vassals(r: &str) -> f64 { match r { "tribe" => 0.0, "chiefdom" => 2.0, "duchy" => 5.0, "kingdom" => 10.0, "empire" => 20.0, _ => 5.0 } }
fn rank_domain_limit(r: &str) -> f64 { match r { "tribe" => 2.0, "chiefdom" => 3.0, "duchy" => 4.0, "kingdom" => 5.0, "empire" => 6.0, _ => 4.0 } }
fn rank_domain(r: &str) -> f64 { match r { "tribe" => 0.0, "chiefdom" => 1.0, "duchy" => 2.0, "kingdom" => 3.0, "empire" => 4.0, _ => 1.0 } }
fn dist(a: (usize, usize), b: (usize, usize)) -> f64 { (a.0 as f64 - b.0 as f64).hypot(a.1 as f64 - b.1 as f64) }
fn cap1(s: &str) -> String { crate::prose::cap(s) }

/// Why a war is declared, as the clause that follows "declares war on X": the casus belli and what it is for.
/// `v` chooses between wordings of the same facts.
fn war_cause(cb: &str, duchy: Option<&str>, subj: bool, claimant: Option<&str>, v: usize) -> String {
    let one = |opts: &[String]| opts[v % opts.len()].clone();
    if let Some(whom) = cb.strip_prefix("vengeance for ") {
        return match duchy {
            Some(d) => one(&[format!(", to avenge their {whom}; {d} is the price"), format!(" in vengeance for their {whom}, and means to take {d}")]),
            None => one(&[format!(", to avenge their {whom}"), format!(" in vengeance for their {whom}")]),
        };
    }
    if let Some(res) = cb.strip_prefix("resource war for ") {
        return match duchy {
            Some(d) => one(&[format!(" for the {res} of {d}"), format!(", to take {d} and its {res}"), format!(", wanting the {res} that {d} holds")]),
            None => format!(", a war for {res}"),
        };
    }
    match (cb, duchy) {
        ("de jure claim", Some(d)) => one(&[format!(", claiming {d} by old right"), format!(": {d} is theirs by right, they say"), format!(" over {d}, which the old titles give them")]),
        ("holy war", Some(d)) => one(&[format!(", a holy war for {d}"), format!(": a holy war, with {d} as its prize"), format!(" for the faith, and for {d}")]),
        ("conquest", Some(d)) => one(&[format!(", to take {d} by conquest"), format!(", a war of conquest for {d}"), format!("; {d} is what they mean to take")]),
        ("border war", Some(d)) => one(&[format!(", a border war for {d}"), format!(" over the border, with {d} at stake"), format!(", a border war over {d}")]),
        ("divine decree", Some(d)) => format!(" by divine decree, for {d}"),
        ("divine decree", None) => " by divine decree".into(),
        ("independence", _) => one(&[", to be free of its tribute".into(), " for its independence".into()]),
        _ if subj => one(&[", to make it a tributary".into(), ", demanding its tribute".into(), ", to bring it under tribute".into()]),
        _ => match (claimant, duchy) {
            (Some(c), _) => one(&[format!(", to put {c} on its throne"), format!(" in the name of {c}, who claims its throne"), format!(", pressing the claim of {c} to its throne")]),
            (None, Some(d)) => format!(" ({cb} for {d})"),
            (None, None) => format!(" ({cb})"),
        },
    }
}

/// A casus belli as the name of the war fought over it: "conquest" is a "war of conquest".
fn war_noun(cb: &str) -> String {
    if let Some(whom) = cb.strip_prefix("vengeance for ") { return format!("war of vengeance for their {whom}"); }
    if let Some(res) = cb.strip_prefix("resource war for ") { return format!("war for {res}"); }
    match cb {
        "conquest" => "war of conquest".into(), "subjugation" => "war of subjugation".into(), "independence" => "war of independence".into(),
        "claim" => "war for the throne".into(), "de jure claim" => "war over a de jure claim".into(), "divine decree" => "war by divine decree".into(),
        _ => cb.to_string(),
    }
}

/// "after 3 years", "after 1 year", "within the year".
fn after_years(yrs: i64) -> String {
    if yrs <= 0 { "within the year".into() } else { format!("after {}", crate::prose::count(yrs, "year")) }
}

/// What a victor does, said of a name that is plural ("the Doldun Clans take ...", not "takes").
fn plural_verbs(what: &str) -> String {
    let mut s = what.to_string();
    for (a, b) in [("takes ", "take "), ("finds ", "find "), ("makes ", "make "), ("wins ", "win "), ("puts ", "put "), ("forces its ", "force their "),
                   ("has no one", "have no one"), ("throws off its ", "throw off their "), (" its tributary", " their tributary"),
                   ("beats ", "beat "), ("gathers ", "gather ")] {
        s = s.replace(a, b);
    }
    s
}

impl State {
    pub fn pname(&self, f: usize) -> String {
        let k = &self.realms[f];
        if self.realms.iter().filter(|o| o.people == k.people).count() <= 1 { PEOPLES[k.people].to_string() } else { k.short.clone() }
    }

    fn at_war(&self, k: usize) -> bool { self.war[k].iter().any(|&w| w) }

    fn naval_contact(&self, i: usize, j: usize) -> bool {
        let (a, b) = (&self.realms[i], &self.realms[j]);
        a.warships >= 3.0 && b.warships >= 3.0 && (a.known.contains(&b.home_land) || b.known.contains(&a.home_land))
    }

    pub fn contact(&self, k: usize, o: usize) -> bool {
        let lk: Vec<i32> = self.alive_towns_of(k).iter().map(|&t| self.towns[t].landmass).collect();
        if self.alive_towns_of(o).iter().any(|&t| lk.contains(&self.towns[t].landmass)) { return true; }
        self.naval_contact(k, o)
    }

    // ------------------------------------------------------------ limits
    fn limits_year(&mut self) {
        let y = self.year;
        for k in 0..self.realms.len() {
            if !self.active(k) { continue; }
            let r = self.realms[k].ruler;
            let ste = self.chars[r].attr(2, y);
            let vassals = self.duchies.values().filter(|d| d.ctrl == k && d.holder != NONE && d.holder != r).count() as f64;
            let demesne = self.alive_towns_of(k).iter().filter(|&&t| self.towns[t].duchy.and_then(|d| self.duchies.get(&d)).is_none_or(|d| d.holder == NONE || d.holder == r)).count() as f64;
            let realm = &mut self.realms[k];
            realm.vassal_limit = rank_vassals(realm.rank) + 5.0 + (ste / 2.0).floor();
            realm.domain_limit = rank_domain_limit(realm.rank) + (ste / 4.0).floor();
            realm.over_vassals = (vassals - realm.vassal_limit).max(0.0);
            let over_domain = (demesne - realm.domain_limit * 4.0).max(0.0);
            realm.tax_mult = (1.0 - 0.02 * realm.over_vassals - 0.01 * over_domain).max(0.4);
        }
        // the far duchies keep more of their own taxes, and send fewer of their men, as their dukes rule them as their
        // own (rules 31); and what each duchy owes the crown, by its charter (rules 42): its towns' shares
        for k in 0..self.realms.len() {
            if !self.active(k) { continue; }
            let towns = self.alive_towns_of(k);
            if towns.is_empty() { continue; }
            let (mut tax, mut levy) = (0.0, 0.0);
            for &t in &towns {
                let (a, b) = self.towns[t].duchy.map_or((1.0, 1.0), |dk| self.owed(dk, k));
                tax += a;
                levy += b;
            }
            let n = towns.len() as f64;
            self.realms[k].tax_mult *= tax / n;
            self.realms[k].levy *= levy / n;
        }
    }

    /// What duchy `dk` owes the crown of realm `k` this year (rules 42, #76 phase 1): the shares of its towns' taxes and
    /// of their levy that reach the crown. Its autonomy keeps back a share of both (`AUTONOMY_TAX`, `AUTONOMY_LEVY`), and
    /// while a vassal holds it under a charter of this crown its exemption and its own courts keep back more of its taxes
    /// (`titles::EXEMPT_TAX`, `titles::COURTS_TAX`). Towns of a duchy the realm does not hold owe in full. Its holder owes
    /// counsel besides (`stewardship::councils`). Draws nothing.
    pub fn owed(&self, dk: DKey, k: usize) -> (f64, f64) {
        let Some(d) = self.duchies.get(&dk).filter(|d| d.ctrl == k) else { return (1.0, 1.0) };
        let a = d.autonomy / 100.0;
        let r = self.realms[k].ruler;
        let chartered = d.holder != NONE && d.holder != r && d.charter == k;
        let bit = |b: u8| (chartered && d.privileges & b != 0) as u8 as f64;
        let kept = crate::titles::EXEMPT_TAX * bit(crate::titles::EXEMPT) + crate::titles::COURTS_TAX * bit(crate::titles::COURTS);
        ((1.0 - AUTONOMY_TAX * a - kept).max(0.0), 1.0 - AUTONOMY_LEVY * a)
    }

    fn domain_year(&mut self) {
        let y = self.year;
        for k in 0..self.realms.len() {
            if !self.active(k) { continue; }
            let r = self.realms[k].ruler;
            let inn = &self.cultures[self.realms[k].people].innovations;
            let limit = DOMAIN_BASE[self.realms[k].people] + (self.chars[r].attr(2, y) / 5.0).floor() + rank_domain(self.realms[k].rank)
                + inn.contains("Written Law") as u8 as f64 + 2.0 * inn.contains("Royal Chancery") as u8 as f64 + 3.0 * inn.contains("Bureaucracy") as u8 as f64;
            let mine: Vec<DKey> = self.duchies.iter().filter(|(_, d)| d.ctrl == k && (d.holder == NONE || d.holder == r)).map(|(dk, _)| *dk).collect();
            let held = self.alive_towns_of(k).iter().filter(|&&t| self.towns[t].duchy.is_some_and(|d| mine.contains(&d))).count() as f64;
            self.realms[k].domain_limit = limit;
            let over = (held - limit).max(0.0);
            self.realms[k].domain_penalty = (over / limit.max(1.0)).min(1.0);
            if over == 0.0 { continue; }
            let seat = self.capital_of(k);
            let sd = if seat != NONE { self.towns[seat].duchy } else { None };
            let vacant: Vec<DKey> = mine.into_iter().filter(|dk| self.duchies[dk].holder == NONE && Some(*dk) != sd).collect();
            let mut cands: Vec<usize> = self.living.iter().map(|&i| &self.chars[i]).filter(|c| c.alive && c.realm == k && c.adult(y) && c.id != r && !c.undead && c.duchies.is_empty()).map(|c| c.id).collect();
            for dk in vacant {
                if cands.is_empty() { break; }
                let i = (0..cands.len()).max_by(|&a, &b| {
                    let s = |c: usize| self.chars[c].attr(2, y) + self.chars[c].attr(1, y);
                    s(cands[a]).total_cmp(&s(cands[b]))
                }).unwrap();
                let c = cands.remove(i);
                self.give_duchy_of(c, dk, k);
            }
        }
    }

    /// How many towns a realm can hold: its government's cohesion and its people's administration, as its ruler's
    /// diplomacy and stewardship and legitimacy bear them; orc warbands hold the least. It draws nothing.
    pub fn hold_cap(&self, k: usize) -> f64 {
        let y = self.year;
        let r = self.realms[k].ruler;
        let inn = &self.cultures[self.realms[k].people].innovations;
        let admin = 15.0 * inn.contains("Written Law") as u8 as f64 + 25.0 * inn.contains("Royal Chancery") as u8 as f64 + 40.0 * inn.contains("Bureaucracy") as u8 as f64;
        let coh = COHESION.iter().find(|c| c.0 == self.realms[k].gov).map(|c| c.1).unwrap_or(30.0);
        let (att, leg) = if r != NONE { let rc = &self.chars[r]; (rc.attr(0, y) + rc.attr(2, y), rc.legitimacy.unwrap_or(50.0)) } else { (0.0, 50.0) };
        ((coh + admin) * (1.0 + att / 40.0) * (leg / 60.0).max(0.4) * if self.realms[k].people == 3 { 0.45 } else { 1.0 }).max(1.0)
    }

    /// The moment of weakness a crown stands in, if any, and the year it began (the newest, where there are several):
    /// a reign in its first `NEW_REIGN_YEARS` (for a warband, a new warchief), a regency, a ruler of doubtful right, a
    /// war lost in the last `DEFEAT_YEARS`, a famine this year, or a warband under a warchief who is not strong (the
    /// steppe held only under a strong khan). A realm frays only in one (rules 31). It draws nothing.
    pub fn weakness(&self, k: usize) -> Option<(&'static str, i64)> {
        let y = self.year;
        let realm = &self.realms[k];
        let r = realm.ruler;
        if r == NONE { return Some(("an empty throne", y)); }
        let start = realm.reigns.last().map(|x| x.start).unwrap_or(realm.founded_year);
        let mut best: Option<(&'static str, i64)> = None;
        let mut note = |what: &'static str, since: i64| if best.is_none_or(|b| since > b.1) { best = Some((what, since)); };
        if y - start < NEW_REIGN_YEARS { note(if realm.people == 3 { "a new warchief" } else { "a new reign" }, start); }
        if realm.people == 3 && !self.strong_warchief(k) { note("a weak warchief", start); }
        if realm.regent != NONE { note("a regency", start); }
        if self.chars[r].legitimacy.unwrap_or(50.0) < WEAK_LEGITIMACY { note("a ruler of doubtful right", start); }
        if y - realm.defeat < DEFEAT_YEARS { note("a lost war", realm.defeat); }
        // a ruler held by another realm (rules 43)
        if let Some(c) = self.captives.iter().find(|c| c.who == r) { note("a captive ruler", c.since); }
        let (mut dead, mut people) = (0.0, 0.0);
        for t in self.alive_towns_of(k) { dead += self.towns[t].hunger_dead; people += self.towns[t].pop; }
        if dead > 0.0 && dead >= FAMINE_SHARE * (people + dead) { note("a famine", y); }
        best
    }

    /// The moment of weakness in which a realm may fray this year: none while it is within `FRAY_COOLDOWN` years of
    /// its last fray, unless the moment began since (a new shock). It draws nothing.
    pub fn may_fray(&self, k: usize) -> Option<(&'static str, i64)> {
        let w = self.weakness(k)?;
        let last = self.realms[k].frayed;
        if self.year - last < FRAY_COOLDOWN && w.1 <= last { return None; }
        Some(w)
    }

    /// Whether a duchy's duke would seek to take it out of realm `k`: it is restless, no charter of this crown holds
    /// it (or the ruler is tyrant enough to have broken it), and it was not gathered back lately. It draws nothing.
    pub fn restless(&self, k: usize, dk: DKey) -> bool {
        let Some(d) = self.duchies.get(&dk) else { return false };
        let r = self.realms[k].ruler;
        let kept = d.charter == k && (r == NONE || self.felt_tyranny(k) < CHARTER_BROKEN);
        d.autonomy >= RESTLESS && !kept && self.year - d.reunited >= REUNION_PEACE
    }

    /// Whether a horde has grown as far past what it can hold as it can rule (`GATHER_ROOM`): beyond it a horde rules
    /// by tribute, not by holding the land, so a town it wins in the field is plundered and left, and a duchy won in a
    /// war is paid for in gold (rules 31). It draws nothing.
    pub fn beyond_reach(&self, k: usize) -> bool {
        self.realms[k].people == 3 && self.alive_towns_of(k).len() as f64 >= GATHER_ROOM * self.hold_cap(k)
    }

    /// Whether a strong warchief rules: renowned or martial enough to hold what his horde holds, so that its chiefs
    /// keep faith and small warbands kneel to him (`strong_eat_weak`). The khan's authority was his own person's
    /// (Fletcher 1986, p. 22), and it must answer to the size of what he holds: past its cap, a horde needs renown of
    /// `STRONG_RENOWN` for each multiple of the cap. It draws nothing.
    pub fn strong_warchief(&self, k: usize) -> bool {
        let r = self.realms[k].ruler;
        if r == NONE { return false; }
        let stretch = (self.alive_towns_of(k).len() as f64 / self.hold_cap(k)).max(1.0);
        self.chars[r].renown >= STRONG_RENOWN * stretch || (stretch <= 1.0 && self.chars[r].attr(1, self.year) >= STRONG_MARTIAL)
    }

    /// Among the warbands the strong gather the weak (rules 31): a small warband (one to three towns) that has stood
    /// `NEW_REIGN_YEARS`, on the land of a horde at least three times its size, swears fealty when the war between
    /// them has gone against it by `SUBMIT_SCORE`, the horde's warchief is strong and past his first years (no moment
    /// of weakness, `weakness`) and its own chief is neither brave, ambitious nor arrogant; a horde takes one such oath
    /// a year, and none that would take it past `GATHER_ROOM` times what it can hold. A war of
    /// subjugation won between warbands ends in the warband too (`end_war`). Until rules 31 any such pair rolled 15% a
    /// year, so the breakaways of the year before were swallowed again. A warband gathered back by the horde it broke
    /// from is a reunion. Nothing here is drawn.
    fn strong_eat_weak(&mut self) {
        let orcs: Vec<usize> = (0..self.realms.len()).filter(|&k| self.active(k) && self.realms[k].people == 3).collect();
        let mut size: Vec<usize> = vec![0; self.realms.len()];
        let mut lands: Vec<Vec<i32>> = vec![vec![]; self.realms.len()];
        for &k in &orcs { let ts = self.alive_towns_of(k); size[k] = ts.len(); lands[k] = ts.iter().map(|&t| self.towns[t].landmass).collect(); }
        let mut sworn: Vec<usize> = vec![];
        for &small in &orcs {
            if !self.active(small) || !(1..=3).contains(&size[small]) || self.realms[small].overlord != NONE || self.year - self.realms[small].founded_year < NEW_REIGN_YEARS { continue; }
            let chief = self.realms[small].ruler;
            if ["brave", "ambitious", "arrogant"].iter().any(|t| self.chars[chief].has_trait(t)) { continue; }
            let bigger: Vec<usize> = orcs.iter().copied().filter(|&b| b != small && self.active(b) && !sworn.contains(&b) && size[b] >= 3 * size[small]
                && self.strong_warchief(b) && self.weakness(b).is_none() && lands[b].iter().any(|l| lands[small].contains(l)) && self.war[b][small]
                && (size[b] + size[small]) as f64 <= GATHER_ROOM * self.hold_cap(b)
                && self.wars.iter().any(|w| (w.attacker == b && w.defender == small && w.score >= SUBMIT_SCORE) || (w.attacker == small && w.defender == b && w.score <= -SUBMIT_SCORE))).collect();
            let Some(&b) = bigger.iter().max_by_key(|&&b| size[b]) else { continue };
            sworn.push(b);
            let sname = self.realms[small].name.clone();
            let cname = self.chars[chief].name.clone();
            let reunion = self.realms[small].parent == b;
            let lord = self.who(self.realms[b].ruler);
            self.absorb(b, small, "union");
            size[b] += size[small];
            let text = if reunion { format!("**A reunion.** {cname} of {sname} swears fealty to {lord}, and the warband that broke away is one with {} again.", self.realms[b].name) }
                       else { format!("{cname} of {sname} swears fealty to {lord}; {sname} is one with {} now.", self.realms[b].name) };
            self.say("war", text, !reunion && size[b] < 20);
        }
    }

    /// Overstretch weakens a realm before it breaks it (rules 31). Each year a realm stands past what it can hold
    /// (`hold_cap`), the duchies its vassals hold gain autonomy, the far ones fastest and those of the ruler's own house
    /// at half the pace; within its cap, or with no vassal in them, they lose it. A duchy that grows restless is told;
    /// the crown answers one restless duchy in `ANSWER_EVERY` years (`answer_restless`). Nothing is drawn: a duchy
    /// goes its own way only by an independence faction (`titles::factions_year`) or a horde's breaking (`horde_breaks`).
    fn overstretch(&mut self) {
        let y = self.year;
        for k in 0..self.realms.len() {
            if !self.active(k) { continue; }
            let seat = self.capital_of(k);
            if seat == NONE { continue; }
            let r = self.realms[k].ruler;
            let towns = self.alive_towns_of(k);
            let over = (towns.len() as f64 / self.hold_cap(k) - 1.0).clamp(0.0, 2.0);
            let sp = self.towns[seat].pos;
            let rh = self.chars[r].house;
            let mut ds: Vec<(DKey, f64)> = vec![];
            for (dk, d) in &self.duchies {
                if d.ctrl != k { continue; }
                let near = towns.iter().filter(|&&t| self.towns[t].duchy == Some(*dk)).map(|&t| dist(self.towns[t].pos, sp)).fold(f64::MAX, f64::min);
                if near < f64::MAX { ds.push((*dk, near)); }
            }
            let reach = ds.iter().map(|d| d.1).fold(0.0, f64::max).max(1.0);
            let mut restless: Vec<DKey> = vec![];
            for (dk, near) in ds {
                let d = &self.duchies[&dk];
                let h = d.holder;
                let vassal = h != NONE && h != r && self.chars[h].alive && self.chars[h].realm == k;
                let was = d.autonomy;
                let now = if vassal && over > 0.0 {
                    let kin = rh != NONE && self.chars[h].house == rh;
                    (was + AUTONOMY_GROWTH * over * (0.5 + 0.5 * near / reach) * if kin { 0.5 } else { 1.0 }).min(100.0)
                } else { (was - AUTONOMY_EBB).max(0.0) };
                let now = if d.charter == k { now.max(CHARTER_FLOOR) } else { now };
                self.duchies.get_mut(&dk).unwrap().autonomy = now;
                if vassal && was < RESTLESS && now >= RESTLESS && self.restless(k, dk) { restless.push(dk); }
            }
            for dk in restless {
                let duke = self.duchies[&dk].holder;
                let text = format!("{} grows restless under {}: {} keeps the far towns' taxes and answers the crown's summons slowly.",
                                   cap1(&self.duchies[&dk].name), self.who(r), self.who(duke));
                self.say("politics", text, true);
            }
            if y >= self.realms[k].cooldown("answer") { self.answer_restless(k); }
        }
    }

    /// The crown answers its most restless duchy (rules 31), in the way its ruling house's mind leans (`State::lean`;
    /// a played ruler's own policy steers it): a charter of rights (the palatinate's answer: the duke keeps his
    /// autonomy, at no less than `CHARTER_FLOOR`, and seeks no independence while the charter holds), loyal kin seated
    /// in it (its duke bought out, the duchy given to an unlanded adult of the ruler's house), gold and men spent to
    /// hold it, or letting it go in peace; or it leaves the duchy be. Peace and relief lean to a charter; war leans to
    /// kin and to holding it, thrift against spending; letting go, rare in the record (León recognised Portugal only
    /// after the war was lost, 1143), takes a house leaning far to peace and a realm at least twice past its cap. A charter needs written law (no tribal or clan crown grants one); kin and holding need the gold. A crown
    /// that can do none of these leaves the duchy to its restlessness. Nothing is drawn.
    pub fn answer_restless(&mut self, k: usize) {
        let y = self.year;
        let r = self.realms[k].ruler;
        if r == NONE || !self.chars[r].adult(y) { return; }
        let mut pick: Option<(f64, DKey)> = None;
        for (dk, d) in &self.duchies {
            if d.ctrl != k || d.holder == NONE || d.holder == r || !self.chars[d.holder].alive || self.chars[d.holder].realm != k || !self.restless(k, *dk) { continue; }
            if pick.is_none_or(|p| d.autonomy > p.0) { pick = Some((d.autonomy, *dk)); }
        }
        let Some((_, dk)) = pick else { return };
        self.realms[k].set_cooldown("answer", y + ANSWER_EVERY);
        let duke = self.duchies[&dk].holder;
        let n = self.alive_towns_of(k).iter().filter(|&&t| self.towns[t].duchy == Some(dk)).count();
        let cost = HOLD_BASE + HOLD_PER_TOWN * n as f64;
        let gold = self.realms[k].gold;
        let over = (self.alive_towns_of(k).len() as f64 / self.hold_cap(k) - 1.0).clamp(0.0, 2.0);
        let (war, peace, thrift) = (self.lean(k, crate::minds::P_WAR), self.lean(k, crate::minds::P_PEACE), self.lean(k, crate::minds::P_THRIFT));
        let relief = (self.lean(k, crate::minds::P_RELIEF) + self.lean(k, crate::minds::P_TAX_RELIEF)) / 2.0;
        let rh = self.chars[r].house;
        let kin = if rh == NONE || self.chars[duke].house == rh { None } else {
            self.living.iter().copied().filter(|&c| { let cc = &self.chars[c];
                cc.alive && c != r && cc.house == rh && cc.realm == k && cc.adult(y) && !cc.undead && cc.duchies.is_empty() && cc.disgraced_until <= y && cc.ruled.is_none() })
                .max_by(|&a, &b| { let s = |c: usize| self.chars[c].attr(1, y) + self.chars[c].attr(2, y); s(a).total_cmp(&s(b)).then(b.cmp(&a)) })
        };
        let mut opts: Vec<(f64, &'static str)> = vec![(0.0, "be")];
        if !matches!(self.realms[k].gov, "tribal" | "clan") { opts.push((0.3 + 0.5 * (peace + relief), "charter")); }
        if kin.is_some() && gold >= cost { opts.push((0.3 + 0.4 * war - 0.2 * thrift, "kin")); }
        if gold >= cost { opts.push((0.2 + 0.5 * (war - thrift), "hold")); }
        // a duchy let go is a realm made: not in a world that holds as many as it may (`State::realm_room`)
        if over >= 1.0 && self.realm_room() { opts.push((peace - war - 1.0 + 0.2 * over, "let go")); }
        let mut best = opts[0];
        for &o in &opts[1..] { if o.0 > best.0 { best = o; } }
        let (dname, rname) = (self.duchies[&dk].name.clone(), self.realms[k].name.clone());
        match best.1 {
            "charter" => {
                let d = self.duchies.get_mut(&dk).unwrap();
                d.charter = k;
                d.autonomy = d.autonomy.max(CHARTER_FLOOR);
                // what the charter grants (rules 42): its own courts and the most of its own taxes
                d.privileges |= crate::titles::EXEMPT | crate::titles::COURTS;
                self.remember(duke, r, "granted me a charter of rights", 30.0, 0.5);
                let text = format!("**A charter of rights.** {} grants {} a charter for {dname}: its own courts, and the most of its own taxes, under the crown of {rname}.", self.who(r), self.who(duke));
                self.say("politics", text, false);
            }
            "kin" => {
                let c = kin.unwrap();
                self.realms[k].gold -= cost;
                self.chars[duke].gold += cost;
                self.books.push((k, "great vassals", -cost, String::new(), duke));
                self.remember(duke, r, "bought me out of my duchy", -15.0, 0.5);
                // a new grant halves the duchy's autonomy (`titles::give_duchy`), and kin gain it at half the pace
                self.hold_duchy(dk, NONE, 0, crate::titles::E_BOUGHT);
                self.give_duchy_of(c, dk, k);
                let text = format!("{} seats {} of the royal house in {dname}, buying {} out for {} gold.", self.who(r), self.who(c), self.chars[duke].name, crate::economy::thousands(cost));
                self.say("politics", text, true);
            }
            "hold" => {
                self.realms[k].gold -= cost;
                self.chars[duke].gold += cost / 2.0;
                self.books.push((k, "great vassals", -cost, String::new(), duke));
                self.realms[k].levy *= 0.9;
                self.remember(duke, r, "paid me to keep faith", 15.0, 0.5);
                let d = self.duchies.get_mut(&dk).unwrap();
                d.autonomy = (d.autonomy - HOLD_EFFECT).max(0.0);
                let text = format!("{} sends gold and men to hold {dname}, and pays {} to keep faith.", self.who(r), self.who(duke));
                self.say("politics", text, true);
            }
            "let go" => {
                let text = format!("**Let go in peace.** {} releases {dname} from {rname}: {} may go their own way, in friendship.", self.who(r), self.who(duke));
                self.say("politics", text, false);
                self.secede(k, &[dk], duke, 0, "let go");
            }
            _ => {}
        }
    }

    /// The horde breaks (rules 31). At a warchief's death a horde past what it can hold breaks back to it: the chiefs
    /// of its duchies, all but the new warchief's own children and spouse and those gathered back lately, hold them for
    /// no one but themselves and go their own way, the restless first and then the most autonomous, until what is left
    /// is within the cap. A steppe empire "depended for its existence upon his person. When he died, it ran a risk of
    /// collapse", and its usual split was "eastern and western realms under two brothers" (Fletcher 1986, pp. 22,
    /// 27). In other realms only a succession fought over breaks one, and only its restless dukes who are neither close
    /// kin of the new ruler nor well disposed to them go. Nothing is drawn.
    pub fn horde_breaks(&mut self, k: usize, old: usize, disputed: bool) {
        if self.realms[k].extinct || (self.realms[k].people != 3 && !disputed) { return; }
        let r = self.realms[k].ruler;
        if r == NONE || self.capital_of(k) == NONE { return; }
        let cap = self.hold_cap(k);
        let horde = self.realms[k].people == 3;
        let y = self.year;
        let mut going: Vec<(bool, f64, DKey)> = self.duchies.iter().filter(|(dk, d)| {
            let h = d.holder;
            d.ctrl == k && h != NONE && h != r && self.chars[h].alive && self.chars[h].realm == k
                && if horde { !self.chars[r].children.contains(&h) && self.chars[r].spouse != h && y - d.reunited >= REUNION_PEACE }
                   else { self.restless(k, **dk) && !self.close_kin(h, r) && self.opinion(h, r) < 30.0 }
        }).map(|(dk, d)| (self.restless(k, *dk), d.autonomy, *dk)).collect();
        going.sort_by(|a, b| b.0.cmp(&a.0).then(b.1.total_cmp(&a.1)).then(a.2.cmp(&b.2)));
        let dead = if old != NONE { self.chars[old].name.clone() } else { "the old ruler".into() };
        for (_, _, dk) in going {
            // each duchy that goes is a realm made: none past the world's most realms (`State::realm_room`)
            if self.alive_towns_of(k).len() as f64 <= cap || !self.realm_room() { break; }
            if !self.duchies.get(&dk).is_some_and(|d| d.ctrl == k) { continue; }
            let duke = self.duchies[&dk].holder;
            let text = if self.realms[k].people == 3 {
                format!("**The horde breaks.** {dead} is dead, and {} will not bend the knee to {}: they take {} out of {}.", self.who(duke), self.who(r), self.duchies[&dk].name, self.realms[k].name)
            } else {
                format!("**The realm frays.** With the throne of {} fought over, {} holds {} for no one but themselves.", self.realms[k].name, self.who(duke), self.duchies[&dk].name)
            };
            self.say("politics", text, false);
            self.secede(k, &[dk], duke, 0, "fray");
        }
    }

    fn last_stands(&mut self) {
        let mut held = [0usize; 4];
        for t in self.towns.iter().filter(|t| t.alive) { held[t.culture] += 1; }
        for p in 0..4 { self.people_peak[p] = self.people_peak[p].max(held[p]); }
        for k in 0..self.realms.len() {
            if self.realms[k].extinct { continue; }
            let r = self.realms[k].ruler;
            let floor = if r != NONE && self.chars[r].has_trait("paranoid") { 30.0 } else { 0.0 };
            self.realms[k].security = (self.realms[k].security * 0.97).max(floor);
            let p = self.realms[k].people;
            let (n, top) = (held[p], self.people_peak[p]);
            let stand = top >= 10 && (n as f64) <= (8.0f64).max(0.2 * top as f64);
            if stand && !self.realms[k].last_stand {
                let text = format!("**A last stand.** The {} hold only {} of the {top} their people once held; in {} every hand takes up a spear.", self.pname(k), crate::prose::count(n as i64, "town"), self.realms[k].name);
                self.say("war", text, false);
            }
            self.realms[k].last_stand = stand;
            if stand { self.realms[k].battle_mult *= 1.6; }
        }
    }

    // ------------------------------------------------------------ casus belli and war
    pub(crate) fn nearest_duchy(&self, k: usize, o: usize) -> Option<DKey> {
        let cap = self.capital_of(k);
        if cap == NONE { return None; }
        let cp = self.towns[cap].pos;
        let mut best: Option<(f64, DKey)> = None;
        for (dk, d) in &self.duchies {
            if d.ctrl != o { continue; }
            let dmin = self.alive_towns_of(o).iter().filter(|&&t| self.towns[t].duchy == Some(*dk)).map(|&t| dist(self.towns[t].pos, cp)).fold(f64::MAX, f64::min);
            if dmin < f64::MAX && best.is_none_or(|b| dmin < b.0) { best = Some((dmin, *dk)); }
        }
        best.map(|b| b.1)
    }

    /// The best reason this realm has for war on another, or none.
    fn cb_against(&mut self, k: usize, o: usize) -> Option<(String, Option<DKey>, bool, usize)> {
        let r = self.realms[k].ruler;
        if r == NONE { return None; }
        let v = self.vengeance_target(r);
        let (cb, goal) = self.cb_with(k, o, v)?;
        if let Some(goal) = goal { self.avenge_goal = goal; }
        Some(cb)
    }

    /// The best reason realm `k` has for war on realm `o`, given the vengeance its ruler is owed (`v`), and the
    /// avenging the war would be for. It changes nothing, so a played ruler can be told their causes without the
    /// telling moving the world (`agency`).
    #[allow(clippy::type_complexity)]
    pub(crate) fn cb_with(&self, k: usize, o: usize, v: Option<(usize, String)>) -> Option<((String, Option<DKey>, bool, usize), Option<(usize, usize, usize)>)> {
        let r = self.realms[k].ruler;
        if r == NONE { return None; }
        if let Some((v, whom)) = v {
            if self.chars[v].realm == o {
                let dk = self.nearest_duchy(k, o);
                return Some(((format!("vengeance for {whom}"), dk, false, NONE), Some((k, o, v))));
            }
        }
        self.cb_plain(k, o, r).map(|cb| (cb, None))
    }

    /// The causes for war that are not vengeance.
    fn cb_plain(&self, k: usize, o: usize, r: usize) -> Option<(String, Option<DKey>, bool, usize)> {
        let mine: Vec<DKey> = self.ktitles.iter().filter(|(_, kd)| kd.ctrl == k).map(|(kt, _)| *kt).collect();
        for (dk, d) in &self.duchies { if d.ctrl == o && mine.contains(&d.kt) { return Some(("de jure claim".into(), Some(*dk), false, NONE)); } }
        let (rk, ro) = (&self.realms[k], &self.realms[o]);
        if matches!(rk.gov, "tribal" | "clan") && matches!(ro.rank, "tribe" | "chiefdom") && ro.people == rk.people && rk.army_power > 3.0 * ro.army_power.max(1.0) {
            return Some(("subjugation".into(), None, true, NONE));
        }
        let y = self.year;
        let rh = self.chars[r].house;
        if ro.house != NONE && rh != NONE && self.chars[r].has_trait("ambitious") {
            if let Some(kin) = self.living.iter().map(|&i| &self.chars[i]).find(|c| c.alive && c.house == rh && c.adult(y) && c.spouse != NONE && self.chars[c.spouse].house == ro.house && c.id != r) {
                return Some(("claim".into(), None, false, kin.id));
            }
        }
        let target = self.nearest_duchy(k, o)?;
        if rk.faith != ro.faith && (!rk.tolerant || self.religions[rk.faith].has("holy war")) { return Some(("holy war".into(), Some(target), false, NONE)); }
        // a realm marches for what it can neither dig nor buy: until rules 12 it marched whenever the other held a
        // strategic deposit it lacked, though its markets bought all it wanted
        let lacks: Vec<usize> = ro.held.iter().copied().filter(|&x| RESOURCES[x].kind == "strategic" && !rk.has_resource(RESOURCES[x].name)).collect();
        if let Some(&want) = lacks.first() {
            let rd = self.alive_towns_of(o).into_iter().find(|&t| {
                let p = self.towns[t].pos;
                // a duchy of the other realm whose land holds the deposit
                (p.0.saturating_sub(8)..(p.0 + 9).min(self.map.h)).any(|rr| (p.1.saturating_sub(8)..(p.1 + 9).min(self.map.w)).any(|cc| self.res_grid.at(rr, cc) == want as i16 && self.owner.at(rr, cc) == t as i64))
            }).and_then(|t| self.towns[t].duchy);
            return Some((format!("resource war for {}", RESOURCES[want].name), rd.or(Some(target)), false, NONE));
        }
        let rc = &self.chars[r];
        if rk.agenda == "conquest" || (rc.has_trait("ambitious") && rc.has_trait("wrathful")) { return Some(("conquest".into(), Some(target), false, NONE)); }
        None
    }

    pub(crate) fn start_war(&mut self, a: usize, b: usize, cb: (String, Option<DKey>, bool, usize), freedom: bool) {
        let y = self.year;
        self.war[a][b] = true; self.war[b][a] = true;
        self.war_since[a][b] = y; self.war_since[b][a] = y;
        self.weariness[a][b] = 0.0; self.weariness[b][a] = 0.0;
        let (name, duchy, subj, claimant) = cb;
        let goal_duchy: Option<String> = duchy.filter(|d| self.duchies.contains_key(d)).map(|dk| self.duchies[&dk].name.clone());
        let goal_txt = if let Some(d) = &goal_duchy { format!(" for {d}") }
            else if subj { " to make it a tributary".into() }
            else if claimant != NONE { format!(" to put {} on its throne", self.chars[claimant].name) } else { String::new() };
        // `txt` is the key that pairs a declaration with those who join it within fifteen years; it is no longer shown
        let txt = format!(" ({name}{goal_txt})");
        let cause = war_cause(&name, goal_duchy.as_deref(), subj, if claimant != NONE { Some(self.chars[claimant].name.as_str()) } else { None },
                              crate::prose::pick(y, a, b, 3));
        self.wars.retain(|w| !((w.attacker == a && w.defender == b) || (w.attacker == b && w.defender == a)));
        self.wars.push(War { attacker: a, defender: b, cb: name, goal_duchy: duchy, subjugate: subj, freedom, claimant, start: y, score: 0.0, avenge: NONE,
                             allies: vec![], exhaustion: [0.0; 2], won: [[0; 3]; 2], lost: [0.0; 2], ransoms: 0.0 });
        let r = self.realms[a].ruler;
        let avenge = if self.avenge_goal.0 == a && self.avenge_goal.1 == b { self.avenge_goal.2 } else { NONE };
        self.avenge_goal = (NONE, NONE, NONE);
        if let Some(w) = self.wars.last_mut() { w.avenge = avenge; }
        self.reluct(r, "war", "going to war");
        let key = (b, txt.clone());
        let joined = self.recent_decl.iter().any(|d| d.0 == key && y - d.1 <= 15);
        self.recent_decl.retain(|d| d.0 != key && y - d.1 <= 15);
        self.recent_decl.push((key, y));
        let text = if joined { format!("{} of {} joins the fight against {}{cause}.", self.who(r), self.realms[a].name, self.realms[b].name) }
                   else { format!("**War.** {} of {} declares war on {}{cause}.", self.who(r), self.realms[a].name, self.realms[b].name) };
        // the busy roads between the two that the war shuts (`criers.rs`)
        let text = text + &self.roads_cut(a, b);
        self.say("war", text, joined);
        // a war to put a claimant on a throne: the crown backs them with a claim on it first (rules 42, #74 step 3)
        if claimant != NONE && self.chars[claimant].alive { if let Some(t) = self.crown_title(b) { self.grant_claim(r, claimant, t); } }
        self.raise_for_war(a, b);
        for t in 0..self.realms.len() {
            if self.realms[t].overlord == a && !self.realms[t].extinct && t != b {
                self.war[t][b] = true; self.war[b][t] = true;
                self.war_since[t][b] = y; self.war_since[b][t] = y;
            }
        }
        // each side calls the realms bound to it by marriage or tribute (rules 43)
        let wi = self.wars.len() - 1;
        self.call_allies(wi);
    }

    fn indemnity(&self, k: usize) -> f64 {
        let r = &self.realms[k];
        let ask = (0.5 * r.gold).max(1.5 * r.income * r.tax_now * r.collect).max(0.0);
        // a crown with coin pays what its treasury and its lenders can raise: the victor takes that and no more
        match self.can_raise(k) { Some(most) => ask.min(most), None => ask }
    }

    pub fn god_war(&mut self, a: usize, b: usize) {
        let dk = self.nearest_duchy(a, b);
        self.start_war(a, b, ("divine decree".into(), dk, false, NONE), false);
    }

    pub fn god_peace(&mut self, a: usize, b: usize) {
        if let Some(i) = self.wars.iter().position(|w| (w.attacker == a && w.defender == b) || (w.attacker == b && w.defender == a)) { self.end_war(i, "white"); }
        self.war[a][b] = false; self.war[b][a] = false;
        self.truce[a][b] = self.year + 30; self.truce[b][a] = self.year + 30;
    }

    pub fn battle_result_pub(&mut self, winner: usize, loser: usize) { self.battle_result(winner, loser, NONE); }

    /// A battle won (a host's or the frontier's), and the town `captured` with it (NONE for none), scored in the war the
    /// two fight in; an ally's victories count for its side (rules 43), and the war counts the battle, or the siege.
    fn battle_result(&mut self, winner: usize, loser: usize, captured: usize) {
        let Some((wi, _)) = self.war_of(winner, loser) else { return };
        let g = self.wars[wi].goal_duchy;
        let pts = 8.0 + if captured == NONE { 0.0 } else if g.is_some() && self.towns[captured].duchy == g { 25.0 } else { 10.0 };
        self.war_score(winner, loser, pts, if captured == NONE { 0 } else { 1 });
    }

    /// The war score for a town taken, apart from the battle that opened its gates.
    fn capture_result(&mut self, winner: usize, loser: usize, t: usize) {
        let Some((wi, _)) = self.war_of(winner, loser) else { return };
        let g = self.wars[wi].goal_duchy;
        self.war_score(winner, loser, if g.is_some() && self.towns[t].duchy == g { 25.0 } else { 10.0 }, 3);
    }

    fn wars_year(&mut self) {
        let y = self.year;
        let mut i = 0;
        while i < self.wars.len() {
            let (a, b) = (self.wars[i].attacker, self.wars[i].defender);
            if !self.war[a][b] { self.wars.remove(i); continue; }
            if self.realms[a].extinct || self.realms[b].extinct { self.end_war(i, "dissolved"); continue; }
            let dk = self.wars[i].goal_duchy;
            let mut score = self.wars[i].score;
            if dk.is_some_and(|d| self.duchies.get(&d).is_some_and(|x| x.ctrl == a)) { score += 10.0; }
            for t in self.alive_towns_of(b) { if self.towns[t].occupied_by == a { score += if self.towns[t].duchy == dk && dk.is_some() { 15.0 } else { 5.0 }; } }
            score -= 5.0 * self.alive_towns_of(a).iter().filter(|&&t| self.towns[t].occupied_by == b).count() as f64;
            let (pa, pb) = (self.realms[a].army_power, self.realms[b].army_power);
            score += 15.0 * (pa - pb) / (pa + pb).max(1.0) + self.rng.normal(0.0, 4.0);
            let start = self.wars[i].start;
            if y - start > 10 { score -= 2.0; }
            self.wars[i].score = score;
            // each side's exhaustion (rules 43): a side worn out sues for peace, on the terms the score allows
            self.wars[i].exhaustion = [self.exhaustion(i, 0), self.exhaustion(i, 1)];
            if score >= 100.0 { self.end_war(i, "attacker"); }
            else if score <= -100.0 { self.end_war(i, "defender"); }
            else if let Some(how) = self.sues(i) { self.war_counts[crate::hosts::EXHAUSTED] += 1; self.end_war_how(i, how, true); }
            else if y - start > 25 && score.abs() < 40.0 { self.end_war(i, "white"); }
            else { i += 1; }
        }
    }

    pub(crate) fn end_war(&mut self, i: usize, outcome: &'static str) { self.end_war_how(i, outcome, false); }

    /// A war ends, `exhausted` when a side worn out sued for peace (rules 43). Its terms (`hosts::peace_terms`) are told
    /// with it, and it is kept in the war book (`State::war_book`).
    pub fn end_war_how(&mut self, i: usize, outcome: &'static str, exhausted: bool) {
        let w = self.wars.remove(i);
        let (a, b) = (w.attacker, w.defender);
        let y = self.year;
        self.war[a][b] = false; self.war[b][a] = false;
        self.truce[a][b] = y + 15; self.truce[b][a] = y + 15;
        for t in 0..self.towns.len() {
            let s = &mut self.towns[t];
            if s.alive && (s.occupied_by == a || s.occupied_by == b) && (s.realm == a || s.realm == b) { s.occupied_by = NONE; }
        }
        self.relation[a][b] = -20.0; self.relation[b][a] = -20.0;
        let (ra, rb) = (self.realms[a].ruler, self.realms[b].ruler);
        if ra != NONE && rb != NONE {
            let lw = match outcome { "attacker" => Some((rb, ra)), "defender" => Some((ra, rb)), _ => None };
            if let Some((l, wn)) = lw { self.remember(l, wn, "defeated me in war", -40.0, 0.5); self.reluct(l, "defeat", "a lost war"); }
        }
        // a lost war is pressed against the crown at home (rules 26), and leaves it weak for a while (rules 31)
        match outcome {
            "attacker" => { self.realms[b].reform += crate::civics::REFORM_WAR_LOST; self.realms[b].defeat = y; }
            "defender" => { self.realms[a].reform += crate::civics::REFORM_WAR_LOST; self.realms[a].defeat = y; }
            _ => {}
        }
        let yrs = y - w.start;
        let (an, bn) = (self.realms[a].name.clone(), self.realms[b].name.clone());
        // the terms beyond land and gold: the truce's years, a hostage, a marriage, prisoners freed; the allies' peace
        let terms = if outcome == "dissolved" { vec![] } else { self.peace_terms(&w, outcome, exhausted) };
        let worn = if !exhausted { String::new() } else {
            match outcome { "attacker" => format!(" Worn out, {bn} {} for peace.", crate::prose::agree(&bn, "sues", "sue")),
                            "defender" => format!(" Worn out, {an} {} for peace.", crate::prose::agree(&an, "sues", "sue")), _ => String::new() } };
        let peace = if terms.is_empty() { worn } else { format!("{worn} The terms: {}.", crate::prose::list(&terms)) };
        let result: String = if outcome == "attacker" {
            let mut what: String = if w.goal_duchy.is_none() && w.avenge != NONE { "forces its terms".into() } else if let Some(dk) = w.goal_duchy.filter(|d| self.duchies.contains_key(d)) {
                let towns: Vec<usize> = self.alive_towns_of(b).into_iter().filter(|&t| self.towns[t].duchy == Some(dk)).collect();
                if !towns.is_empty() && self.beyond_reach(a) {
                    // a horde past its reach takes tribute for the duchy, not the duchy (rules 31)
                    let pay = self.indemnity(b);
                    self.realms[b].gold -= pay; self.realms[a].gold += pay;
                    self.books.push((b, "indemnity out", -pay, String::new(), NONE)); self.books.push((a, "indemnity in", pay, String::new(), NONE));
                    format!("takes {} gold in tribute for {}, which lies past what it can hold", crate::economy::thousands(pay), self.duchies[&dk].name)
                } else if !towns.is_empty() {
                    for &t in &towns { self.lose_lordship(t); self.set_town_realm(t, a); self.towns[t].capital = false; }
                    // a duchy won back from the realm that broke away with it is reunited, not conquered (rules 31)
                    let back = self.realms[b].parent == a;
                    if back { self.duchies.get_mut(&dk).unwrap().reunited = y; }
                    format!("{} {} ({})", if back { "takes back" } else { "takes" }, self.duchies[&dk].name, crate::prose::count(towns.len() as i64, "town"))
                } else {
                    let pay = self.indemnity(b);
                    self.realms[b].gold -= pay; self.realms[a].gold += pay;
                    self.books.push((b, "indemnity out", -pay, String::new(), NONE)); self.books.push((a, "indemnity in", pay, String::new(), NONE));
                    if pay >= 0.5 { format!("finds {} already lost to another, and takes {} gold in tribute instead", self.duchies[&dk].name, crate::economy::thousands(pay)) }
                    else { format!("finds {} already lost to another, and nothing left in the loser's treasury to take instead", self.duchies[&dk].name) }
                }
            } else if w.subjugate && self.realms[a].people == 3 && self.realms[b].people == 3 && matches!(self.realms[a].gov, "tribal" | "clan")
                && (self.alive_towns_of(a).len() + self.alive_towns_of(b).len()) as f64 <= GATHER_ROOM * self.hold_cap(a) {
                // among the warbands a war of subjugation won is the end of the beaten warband (rules 31), while the
                // horde has room for it (`GATHER_ROOM`): what `strong_eat_weak` once took at 15% a year
                let back = self.realms[b].parent == a;
                self.absorb(a, b, "conquest");
                if back { format!("gathers {bn} back into the warband") } else { format!("beats {bn} into the warband") }
            } else if w.subjugate {
                self.realms[b].overlord = a;
                format!("makes {bn} its tributary")
            } else if w.freedom {
                self.realms[a].overlord = NONE;
                "wins its freedom".into()
            } else {
                let mut claimant = w.claimant;
                if claimant != NONE && self.chars[claimant].ruled.is_some_and(|r| r.2.is_none()) {
                    let kids: Vec<usize> = self.chars[claimant].children.iter().copied().filter(|&x| self.chars[x].alive && self.chars[x].adult(y)
                        && !self.chars[x].ruled.is_some_and(|r| r.2.is_none())).collect();
                    claimant = kids.into_iter().min_by_key(|&x| self.chars[x].born).unwrap_or(NONE);
                }
                if claimant != NONE && self.chars[claimant].alive && rb != NONE {
                    if self.come_for(rb, a, true) == crate::fates::Fate::Dies { self.kill_by(rb, format!("was deposed by {an} and did not survive it"), true, ra); }
                    self.end_reign(b, &format!("deposed by {an}"));
                    self.chars[claimant].realm = b;
                    self.crown(b, claimant, "raised up when the line failed");
                    self.realms[b].overlord = a;
                    format!("puts {} on the throne of {bn}, a puppet now", self.chars[claimant].name)
                } else { "wins, but has no one to crown".into() }
            };
            let av = w.avenge;
            if av != NONE && self.chars[av].alive && ra != NONE && self.chars[ra].alive && self.come_for(av, a, false) == crate::fates::Fate::Dies {
                let whom = self.chars[ra].vendettas.iter().find(|x| x.0 == av).map(|x| x.2.clone()).unwrap_or("their beloved".into());
                let why = format!("was executed in vengeance by {}", self.chars[ra].name);
                self.kill_by(av, why, false, ra);
                self.avenged(ra, av, &whom);
                what += &format!(", and {} pays with their life", self.chars[av].name);
            }
            let (cbn, after) = (war_noun(&w.cb), after_years(yrs));
            // the sentence says what the table's outcome column says, in the victor's grammatical number
            let said = what.replace("wins its freedom", "throws off its overlord").replace("wins, but has no one", "has no one");
            let said = if crate::prose::is_plural_name(&an) { plural_verbs(&said) } else { said };
            let text = match crate::prose::pick(y, a, b, 3) {
                0 => format!("**{an} {} {} {cbn}** against {bn} {after} and {said}.{peace}", crate::prose::agree(&an, "wins", "win"), crate::prose::agree(&an, "its", "their")),
                1 => format!("**{bn} {} the {cbn} brought by {an}.** {}, {an} {said}.{peace}", crate::prose::agree(&bn, "loses", "lose"), cap1(&after)),
                _ => format!("**The {cbn} of {an} against {bn} is won** {after}: {an} {said}.{peace}"),
            };
            self.say("war", text, false);
            if ra != NONE && self.chars[ra].alive {
                self.honour(ra, 100.0 + 10.0 * yrs as f64, "war");
                if self.chars[ra].rival == rb && rb != NONE {
                    self.honour(ra, 300.0, "rival");
                    let text = format!("{} has humbled their rival, {}.", self.who(ra), self.chars[rb].name);
                    self.say("war", text, false);
                }
            }
            what
        } else if outcome == "defender" {
            if ra != NONE { let l = self.chars[ra].legitimacy.unwrap_or(50.0); self.chars[ra].legitimacy = Some((l - 10.0).max(0.0)); }
            let pay = self.indemnity(a);
            self.realms[a].gold -= pay; self.realms[b].gold += pay;
            self.books.push((a, "indemnity out", -pay, String::new(), NONE)); self.books.push((b, "indemnity in", pay, String::new(), NONE));
            if rb != NONE && self.chars[rb].alive { self.honour(rb, 80.0 + 5.0 * yrs as f64, "war"); }
            if w.freedom { self.realms[a].overlord = b; }
            let (cbn, after) = (war_noun(&w.cb), after_years(yrs));
            let pays = if pay >= 1.0 { format!("{} {} gold", crate::prose::agree(&an, "pays", "pay"), crate::economy::thousands(pay)) }
                       else { format!("{} nothing left to pay", crate::prose::agree(&an, "has", "have")) };
            let text = match crate::prose::pick(y, b, a, 3) {
                0 => format!("{bn} {} back the {cbn} of {an} {after}; {an} {pays}.{peace}", crate::prose::agree(&bn, "throws", "throw")),
                1 => format!("The {cbn} of {an} against {bn} fails {after}; {an} {pays}.{peace}"),
                _ => format!("{an} {} up {} {cbn} against {bn} {after}, and {pays}.{peace}", crate::prose::agree(&an, "gives", "give"), crate::prose::agree(&an, "its", "their")),
            };
            self.say("war", text, false);
            if pay >= 1.0 { format!("defender won; {} gold paid", crate::economy::thousands(pay)) } else { "defender won; nothing paid".into() }
        } else if outcome == "white" {
            if exhausted {
                // a peace of exhaustion (rules 43): told as the truce of Calais was made, both sides worn out
                let text = format!("**A peace of exhaustion.** Worn out by {} of war, {an} and {bn} make peace.{peace}", crate::prose::count(yrs.max(1), "year"));
                self.say("war", text, false);
            } else {
                self.say("war", format!("The {} between {an} and {bn} ends in a white peace {}.{peace}", war_noun(&w.cb), after_years(yrs)), true);
            }
            "white peace".into()
        } else { "dissolved".into() };
        // the war book (rules 43): sides, allies, aim, what each side won and lost, ransoms and terms
        let allied = |side: bool| w.allies.iter().filter(|x| x.1 == side && x.0 < self.realms.len()).map(|x| self.realms[x.0].name.clone()).collect::<Vec<_>>().join(", ");
        let allies = [allied(true), allied(false)];
        let took = match outcome { "attacker" => Some(result.clone()), "defender" => result.strip_prefix("defender won; ").map(|x| x.to_string()), _ => None };
        let kept = took.into_iter().chain(terms.iter().cloned()).collect::<Vec<_>>().join("; ");
        self.war_book.push(WarRecord { start: w.start, end: y, attacker: an.clone(), defender: bn.clone(), allies, cb: w.cb.clone(), outcome,
                                       won: w.won, lost: w.lost, ransoms: w.ransoms, terms: kept });
        self.war_log.push((y, an, bn, result, yrs, outcome, w.cb.clone()));
    }

    fn ambitions_year(&mut self) {
        let y = self.year;
        for k in 0..self.realms.len() {
            if !self.active(k) || self.realms[k].overlord != NONE { continue; }
            let r = self.realms[k].ruler;
            let v = self.vengeance_target(r);
            let urge = if v.is_some() { 0.45 } else { 0.08 * if self.chars[r].happy < -30.0 && self.chars[r].has_trait("wrathful") { 1.3 } else { 1.0 } };
            if self.war[k].iter().filter(|&&w| w).count() >= 2 || self.rng.random() > urge { continue; }
            if !self.chars[r].adult(y) { continue; }
            for o in 0..self.realms.len() {
                if o == k || !self.active(o) || self.war[k][o] || self.realms[k].allies.contains(&o) { continue; }
                if self.realms[o].overlord == k { continue; }
                let avenging = v.as_ref().is_some_and(|x| self.chars[x.0].realm == o);
                // a truce holds, unless a ruler owed vengeance on the other realm, or an ambitious and hot-headed one far
                // the stronger, breaks it at the cost of their word (rules 43, `hosts::break_truce`)
                let truce = y < self.truce[k][o];
                let bold = self.chars[r].has_trait("ambitious") && (self.chars[r].has_trait("wrathful") || self.chars[r].has_trait("arrogant"));
                if truce && !(avenging || (bold && self.realms[k].army_power >= crate::hosts::BREAK_POWER * self.realms[o].army_power)) { continue; }
                if self.realms[k].gold < 0.0 && !avenging { continue; }
                if !self.contact(k, o) { continue; }
                let or = self.realms[o].ruler;
                if self.opinion(r, or) > 30.0 && self.rng.random() < 0.7 { continue; }
                if !avenging && self.realms[k].army_power < 0.8 * self.realms[o].army_power { continue; }
                if !avenging && self.chars[r].loves.iter().any(|l| self.chars[l.0].alive && self.chars[l.0].realm == o) { continue; }
                if truce && self.rng.random() >= crate::hosts::BREAK_CHANCE { continue; }
                let cb = self.cb_against(k, o);
                let Some(cb) = cb else { continue };
                if truce { self.break_truce(k, o); }
                self.start_war(k, o, cb, false);
                break;
            }
        }
    }

    fn tributaries_year(&mut self) {
        for k in 0..self.realms.len() {
            let ov = self.realms[k].overlord;
            if ov == NONE { continue; }
            if self.realms[k].extinct || self.realms[ov].extinct { self.realms[k].overlord = NONE; continue; }
            let tribute = self.realms[k].gold.max(0.0) * 0.15;
            self.realms[k].gold -= tribute;
            self.realms[ov].gold += tribute;
            self.books.push((k, "tribute out", -tribute, String::new(), NONE)); self.books.push((ov, "tribute in", tribute, String::new(), NONE));
            if !self.realms[k].allies.contains(&ov) { self.realms[k].allies.push(ov); }
            if !self.realms[ov].allies.contains(&k) { self.realms[ov].allies.push(k); }
            if self.realms[k].army_power > 0.9 * self.realms[ov].army_power && self.rng.random() < 0.05 && self.active(k) {
                self.realms[k].overlord = NONE;
                self.start_war(k, ov, ("independence".into(), None, false, NONE), true);
                let text = format!("{} refuses tribute and fights to be free of {}.", self.realms[k].name, self.realms[ov].name);
                self.say("war", text, false);
            }
        }
    }

    fn rivals_year(&mut self) {
        for k in 0..self.realms.len() {
            if !self.active(k) { continue; }
            let r = self.realms[k].ruler;
            let riv = self.chars[r].rival;
            if riv != NONE && self.chars[riv].alive && self.chars[riv].ruled.is_some_and(|x| x.2.is_none()) { continue; }
            let cands: Vec<usize> = (0..self.realms.len()).filter(|&o| o != k && self.active(o) && self.realms[o].rank == self.realms[k].rank && self.contact(k, o)).collect();
            if let Some(&o) = cands.iter().max_by_key(|&&o| self.alive_towns_of(o).len()) {
                let orr = self.realms[o].ruler;
                self.chars[r].rival = orr;
                if self.chars[orr].rival == NONE { self.chars[orr].rival = r; }
            }
        }
    }

    fn great_decisions(&mut self) {
        let y = self.year;
        let total = self.towns.iter().filter(|t| t.alive).count();
        let mut by_land: std::collections::BTreeMap<i32, Vec<usize>> = Default::default();
        for t in self.towns.iter().filter(|t| t.alive) { by_land.entry(t.landmass).or_default().push(t.id); }
        for k in 0..self.realms.len() {
            if !self.active(k) { continue; }
            let r = self.realms[k].ruler;
            let subs: Vec<usize> = (0..self.realms.len()).filter(|&o| self.realms[o].overlord == k && !self.realms[o].extinct).collect();
            for (&lid, ts) in &by_land {
                if lid < 0 || self.map.lands[lid as usize].kind != "continent" || ts.len() < 40 || self.realms[k].done.contains(&("unite", lid)) { continue; }
                if self.realms[k].people == 3 && self.chars[r].renown < 800.0 { continue; }
                let held = ts.iter().filter(|&&t| self.towns[t].realm == k || subs.contains(&self.towns[t].realm)).count();
                if held as f64 >= 0.75 * ts.len() as f64 {
                    self.realms[k].done.push(("unite", lid));
                    let place = self.land_name(lid);
                    self.realms[k].great.push(place.clone());
                    self.realms[k].rank = "empire";
                    self.realms[k].name = format!("the Great Empire of {place}");
                    self.honour(r, 2000.0, "unification");
                    let text = format!("**{} unites {place}.** From shore to shore it answers to one throne: {}.", self.who(r), self.realms[k].name);
                    self.say("politics", text, false);
                }
            }
            let p = self.realms[k].people;
            let ever = self.realms.iter().filter(|o| o.people == p).count();
            if !self.realms[k].done.contains(&("people", -1)) && ever >= 4
                && (0..self.realms.len()).filter(|&o| self.realms[o].people == p && !self.realms[o].extinct).all(|o| o == k || subs.contains(&o)) {
                self.realms[k].done.push(("people", -1));
                self.honour(r, 800.0, "unification");
                self.chars[r].titles.push(format!("High Sovereign of the {} from year {y}", PEOPLES[p]));
                let text = format!("**{} is High Sovereign of all the {}**: every realm of their people kneels or pays tribute.", self.who(r), PEOPLES[p]);
                self.say("politics", text, false);
            }
            let mine = self.alive_towns_of(k).len() + subs.iter().map(|&o| self.alive_towns_of(o).len()).sum::<usize>();
            if !self.realms[k].done.contains(&("hegemony", -1)) && total > 200 && mine as f64 >= 0.35 * total as f64 {
                self.realms[k].done.push(("hegemony", -1));
                self.realms[k].rank = "hegemony";
                let place = if self.realms[k].place.is_empty() { self.realms[k].short.clone() } else { self.realms[k].place.clone() };
                self.realms[k].name = format!("the Hegemony of {place}");
                self.honour(r, 4000.0, "hegemony");
                let text = format!("**A hegemony.** {}: a third of the world's towns answer to {}.", self.realms[k].name, self.who(r));
                self.say("politics", text, false);
            }
        }
    }

    pub fn statecraft_year(&mut self) {
        self.last_stands();
        self.domain_year();
        self.strong_eat_weak();
        self.overstretch();
        self.limits_year();
        self.rivals_year();
        self.tributaries_year();
        self.ambitions_year();
        self.wars_year();
        self.great_decisions();
    }

    // ------------------------------------------------------------ armies
    fn army_power(&self, a: &Army) -> f64 {
        let lead = if a.commander != NONE && self.chars[a.commander].alive { 1.0 + self.chars[a.commander].attr(1, self.year) / 40.0 } else { 1.0 };
        a.men * a.quality * lead * a.morale
    }

    /// A realm musters its host: its levies as its granaries can feed them, its regiments, the free companies it can
    /// pay, its nobles and a siege train (rules 43, `hosts::muster`).
    fn raise_army(&mut self, k: usize) -> Option<usize> { self.muster(k) }

    fn raise_for_war(&mut self, a: usize, b: usize) {
        for f in [a, b] {
            self.raise_army(f);
            for t in 0..self.realms.len() { if self.realms[t].overlord == f && !self.realms[t].extinct { self.raise_army(t); } }
        }
    }

    /// A peasant rising takes the field (warfare.raise_rebels).
    pub fn raise_rebels(&mut self, k: usize, town: usize, leader: usize, why: &'static str) {
        let id = self.next_army;
        self.next_army += 1;
        let men = (self.towns[town].pop * 0.12 + self.towns[town].rallied) * MUSTER;
        self.towns[town].rallied = 0.0;
        self.armies.push(Army { id, realm: NONE, pos: self.towns[town].pos, men, quality: 0.8, commander: leader, morale: 1.0, siege: 0.0,
                                rebel: true, rebel_of: k, home: town, name: format!("the {} rising", self.towns[town].name), why, done: false,
                                levies: men, hired: 0.0, paid0: 0.0, nobles: vec![], train: 0.0, supply: 0.0, owed: 0.0 });
        self.raise_army(k);
    }

    fn enemies(&self, a: &Army, b: &Army) -> bool {
        if a.rebel { return b.realm == a.rebel_of; }
        if b.rebel { return a.realm == b.rebel_of; }
        a.realm != NONE && b.realm != NONE && a.realm != b.realm && self.war[a.realm][b.realm]
    }

    fn step_toward(&self, pos: (usize, usize), target: (usize, usize), speed: usize) -> (usize, usize) {
        let (mut r, mut c) = (pos.0 as i64, pos.1 as i64);
        let mut speed = speed as i64;
        let mut i = 0;
        while i < speed {
            i += 1;
            let (dy, dx) = (target.0 as i64 - r, target.1 as i64 - c);
            if dy.abs() + dx.abs() <= 1 { break; }
            let (sy, sx) = (dy.signum(), dx.signum());
            let mut next = None;
            for (my, mx) in [(sy, sx), (sy, 0), (0, sx), (sy, -sx), (-sy, sx)] {
                let (ny, nx) = (r + my, c + mx);
                if (my != 0 || mx != 0) && ny >= 0 && ny < self.map.h as i64 && nx >= 0 && nx < self.map.w as i64 && self.map.terrain.at(ny as usize, nx as usize) != OCEAN {
                    next = Some((ny, nx));
                    break;
                }
            }
            let Some((ny, nx)) = next else { break };
            r = ny; c = nx;
            if self.map.terrain.at(r as usize, c as usize) == MOUNTAIN { speed -= 1; }
        }
        (r as usize, c as usize)
    }

    /// (kind, index): 0 = an army, 1 = a town.
    fn pick_target(&self, ai: usize) -> Option<(u8, usize)> {
        let a = &self.armies[ai];
        let lid = self.map.landmass.at(a.pos.0, a.pos.1);
        if a.rebel {
            // (a late world keeps a thousand risings in the field, each asking four times a year: the realm's towns
            // are walked where they lie, with no list made of them)
            let seat = |t: usize| { let s = &self.towns[t]; s.alive && s.realm == a.rebel_of && s.landmass == lid && (s.capital || s.lord != NONE) && t != a.home };
            let nearest = |x: &usize, y: &usize| dist(self.towns[*x].pos, a.pos).total_cmp(&dist(self.towns[*y].pos, a.pos));
            if self.realm_towns_partial { return (0..self.towns.len()).filter(|&t| seat(t)).min_by(nearest).map(|t| (1, t)); }
            return self.realm_towns.get(a.rebel_of).and_then(|v| v.iter().copied().filter(|&t| seat(t)).min_by(nearest)).map(|t| (1, t));
        }
        // a host seeks battle only with an edge over the enemy host (rules 43): a commander "deliberately avoided battle"
        // with an equal or stronger foe, and besieged and harried instead (the French before the Black Prince, 1355)
        let mine = self.army_power(a);
        let near = (0..self.armies.len()).filter(|&j| j != ai && self.armies[j].men > 0.0 && self.enemies(a, &self.armies[j])
            && self.map.landmass.at(self.armies[j].pos.0, self.armies[j].pos.1) == lid && dist(self.armies[j].pos, a.pos) < 30.0
            && mine >= crate::hosts::BATTLE_EDGE * self.army_power(&self.armies[j]))
            .min_by(|&x, &y| dist(self.armies[x].pos, a.pos).total_cmp(&dist(self.armies[y].pos, a.pos)));
        if let Some(j) = near { return Some((0, j)); }
        let goal = self.wars.iter().find(|w| w.attacker == a.realm || w.defender == a.realm).and_then(|w| if w.attacker == a.realm { w.goal_duchy } else { None });
        let mut towns: Vec<usize> = vec![];
        for f in 0..self.realms.len() {
            if a.realm != NONE && self.war[a.realm][f] {
                towns.extend(self.alive_towns_of(f).into_iter().filter(|&t| self.towns[t].landmass == lid && self.towns[t].occupied_by == NONE));
            }
        }
        if towns.is_empty() { return None; }
        if let Some(g) = goal {
            let gt: Vec<usize> = towns.iter().copied().filter(|&t| self.towns[t].duchy == Some(g)).collect();
            if !gt.is_empty() { towns = gt; }
        }
        towns.into_iter().min_by(|&x, &y| dist(self.towns[x].pos, a.pos).total_cmp(&dist(self.towns[y].pos, a.pos))).map(|t| (1, t))
    }

    fn field_battle(&mut self, ai: usize, bi: usize) {
        let terr = match self.map.terrain.at(self.armies[bi].pos.0, self.armies[bi].pos.1) { MOUNTAIN => 1.3, HILLS => 1.2, FOREST => 1.15, _ => 1.0 };
        let pa = self.army_power(&self.armies[ai]);
        let pb = self.army_power(&self.armies[bi]) * terr;
        let ra = pa * self.rng.uniform(0.7, 1.3);
        let rb = pb * self.rng.uniform(0.7, 1.3);
        let (win, lose) = if ra > rb { (ai, bi) } else { (bi, ai) };
        let frac = ra.max(rb) / (ra + rb);
        let lost_l = self.armies[lose].men * self.rng.uniform(0.25, 0.45) * frac;
        let lost_w = self.armies[win].men * self.rng.uniform(0.06, 0.16) * (1.0 - frac) * 2.0;
        self.thin(lose, lost_l);
        self.thin(win, lost_w);
        self.host_losses[crate::hosts::BATTLE] += lost_l + lost_w;
        self.armies[lose].morale *= 0.7;
        self.armies[win].morale = (self.armies[win].morale * 1.05).min(1.2);
        let lr = self.armies[lose].realm;
        if lr != NONE { let home = self.capital_of(lr); if home != NONE { let p = self.step_toward(self.armies[lose].pos, self.towns[home].pos, SPEED); self.armies[lose].pos = p; } }
        let apos = self.armies[ai].pos;
        let where_ = self.towns.iter().filter(|t| t.alive).min_by(|x, y| dist(x.pos, apos).total_cmp(&dist(y.pos, apos))).map(|t| t.name.clone()).unwrap_or("the field".into());
        let total = lost_l + lost_w;
        let (wn0, ln0) = (self.armies[win].name.clone(), self.armies[lose].name.clone());
        // each side as the chronicle tells it, to the nearest man; a host that took the field had at least one man in it
        let (wm0, lm0) = (((self.armies[win].men + lost_w).round() as i64).max(1), ((self.armies[lose].men + lost_l).round() as i64).max(1));
        let skirmish = is_skirmish(wm0, lm0);
        self.battles_fought.push((self.year, where_.clone(), wn0, ln0, wm0, lm0, total as i64));
        self.battle_sides.push((self.armies[win].realm, self.armies[lose].realm));
        let big = total > 3000.0 * MUSTER;
        let (wn, ln) = (self.armies[win].name.clone(), self.armies[lose].name.clone());
        let (cl, cw) = (self.armies[lose].commander, self.armies[win].commander);
        // the same facts three ways: plainly, led by the victor's commander, or naming the commander who lost.
        // Every battle opens "The Battle of", holds ") breaks" and ends "fall."; every skirmish opens "A skirmish",
        // holds ") drives off" and ends "fall." (tools/reference_check.py counts both as battles).
        let (wmen, lmen, dead) = (crate::economy::thousands(wm0 as f64), crate::economy::thousands(lm0 as f64), crate::economy::thousands(total));
        let wmen = if wmen == "1" { "1 man".to_string() } else { format!("{wmen} men") };
        let fall = match dead.as_str() { "0" => "none fall".to_string(), "1" => "only one is seen to fall".to_string(), _ => format!("{dead} fall") };
        let named = |c: usize| c != NONE && self.chars[c].alive;
        let (lead, under) = match crate::prose::pick(self.year, self.armies[win].id, self.armies[lose].id, 3) {
            1 if named(cw) => (format!("Led by {}, {wn}", self.who(cw)), String::new()),      // not "Under Under-Queen Gerny"
            2 if named(cl) => (cap1(&wn), format!(" led by {}", self.who(cl))),
            _ => (cap1(&wn), String::new()),
        };
        let text = if skirmish {
            let at = if where_ == "the field" { "in the open field".to_string() } else { format!("near {where_}") };
            format!("A skirmish {at}. {lead} ({wmen}) drives off {ln} ({lmen}){under}; {fall}.")
        } else {
            format!("{}The Battle of {where_}{} {lead} ({wmen}) breaks {ln} ({lmen}){under}; {fall}.", if big { "**" } else { "" }, if big { ".**" } else { "." })
        };
        self.say("war", text, !big);
        if cl != NONE && self.chars[cl].alive && self.rng.random() < self.peril(cl, 0.08) {
            let how = if skirmish { format!("fell in a skirmish near {where_}") } else { format!("fell at the Battle of {where_}") };
            self.kill_by(cl, how, false, cw);
        }
        // between realms: the losses and the battle are set to each side's war, and the beaten host's nobles may be
        // taken for ransom (rules 43)
        let (wr, lr) = (self.armies[win].realm, self.armies[lose].realm);
        if wr != NONE && lr != NONE && !self.armies[win].rebel && !self.armies[lose].rebel {
            self.war_loss(lr, wr, lost_l);
            self.war_loss(wr, lr, lost_w);
            if !skirmish { self.take_nobles(lose, wr, frac, &where_); }
        }
        if cw != NONE && self.chars[cw].alive { self.honour(cw, 20.0 + total / (400.0 * MUSTER), "war"); }
        for (side, lost) in [(lose, lost_l), (win, lost_w)] {
            let r = self.armies[side].realm;
            if r == NONE { continue; }
            let towns = self.alive_towns_of(r);
            let tot = { let t: f64 = towns.iter().map(|&t| self.towns[t].pop).sum(); if t == 0.0 { 1.0 } else { t } };
            for t in towns { let p = self.towns[t].pop; self.towns[t].pop -= lost * p / tot * 0.7; }
        }
        // A rising wins when it routs the crown's army: the loser lost more than three in ten of the men it brought.
        // (The old test compared against half the loser's strength, which a single battle can never take, at most
        // 45 in 100 fall, so no rising ever won in the field.)
        if self.armies[win].rebel && lost_l > REBEL_ROUT * (self.armies[lose].men + lost_l) {
            let home = self.armies[win].home;
            if home != NONE && self.towns[home].alive { let host = self.armies[lose].name.clone(); self.rebels_win(win, home, Some(host)); return; }
        }
        if !self.armies[win].rebel && !self.armies[lose].rebel && self.armies[win].realm != NONE {
            let (wr, lr) = (self.armies[win].realm, self.armies[lose].realm);
            self.battle_result(wr, lr, NONE);
        }
    }

    fn siege(&mut self, ai: usize, t: usize) {
        let k = self.armies[ai].realm;
        let mages = if k != NONE { self.realms[k].maa.iter().filter(|x| MAA[x.0].0 == "War Mages").map(|x| x.1).sum::<u32>() as f64 } else { 0.0 };
        // the watch on the wall is counted on the host's scale
        let sh_def: f64 = self.strongholds.iter().filter(|s| s.alive && s.town == t).map(|s| s.total_defense()).sum();
        let hold = (self.towns[t].garrison * (1.0 + 0.4 * self.towns[t].walls as f64) + 30.0 + sh_def) * MUSTER;
        let p = self.army_power(&self.armies[ai]);
        // a siege train batters the walls down sooner (rules 43)
        self.armies[ai].siege += 25.0 * p / (hold * 10.0) * (1.0 + 0.5 * mages) * (1.0 + crate::hosts::TRAIN_SPEED * self.armies[ai].train);
        if self.armies[ai].siege < 100.0 { return; }
        self.armies[ai].siege = 0.0;
        if self.armies[ai].rebel { self.rebels_win(ai, t, None); return; }
        let old = self.towns[t].realm;
        self.towns[t].occupied_by = k;
        let loot = self.towns[t].wealth * 0.4;
        self.towns[t].wealth -= loot;
        self.towns[t].pop *= 0.92;
        if k != NONE { self.realms[k].gold += loot; self.books.push((k, "loot", loot, format!("sacks {}", self.towns[t].name), NONE)); }
        self.battle_result(k, old, t);
        self.sieges_won += 1;
        // whose town it was and what was carried off are told as well; every form ends "after a siege."
        let (host, tn, seat) = (self.armies[ai].name.clone(), self.towns[t].name.clone(), self.towns[t].capital);
        // the town's lord is taken with it, and a ruler in their seat may be (rules 43)
        if k != NONE && old < self.realms.len() && old != k {
            let lord = self.towns[t].lord;
            if lord != NONE && self.chars[lord].alive && self.chars[lord].realm == old { self.take_captive(lord, k, format!("is taken when {tn} falls")); }
            let r = self.realms[old].ruler;
            if seat && r != NONE && self.chars[r].alive && !self.is_captive(r) && !self.armies.iter().any(|a| a.realm == old && a.commander == r && a.men > 0.0)
                && self.rng.random() < crate::hosts::SEAT_TAKEN {
                self.take_captive(r, k, format!("is taken in {tn} when it falls"));
            }
        }
        let of = if old < self.realms.len() && old != k { Some(self.realms[old].name.clone()) } else { None };
        let text = match (crate::prose::pick(self.year, t, self.armies[ai].id, 4), of) {
            (1, Some(o)) => format!("{} takes {tn} from {o} after a siege.", cap1(&host)),
            (2, Some(o)) => format!("{tn}, {} {o}, falls to {host} after a siege.", if seat { "seat of" } else { "a town of" }),
            (3, Some(o)) if loot >= 1.0 => format!("{} takes {tn} from {o}, and {} gold with it, after a siege.", cap1(&host), crate::economy::thousands(loot)),
            (_, Some(o)) if seat => format!("{} takes {tn}, seat of {o}, after a siege.", cap1(&host)),
            _ => format!("{} takes {tn} after a siege.", cap1(&host)),
        };
        let minor = !seat;
        self.say("war", text, minor);
    }

    /// The crown must treat with a rising: it broke the royal host in the field (`routed` names the host) or took
    /// the town `t` by siege.
    fn rebels_win(&mut self, ai: usize, t: usize, routed: Option<String>) {
        let k = self.armies[ai].rebel_of;
        let r = self.realms[k].ruler;
        self.realms[k].tax_relief = self.year + 20;
        // its host goes home having won: it is not then broken as a rising crushed, its leader hanged and its crown made
        // a tyrant for it (until rules 35 every rising that won was, 153 of them in the 36 judging worlds)
        self.armies[ai].men = 0.0;
        self.armies[ai].done = true;
        self.armies[ai].levies = 0.0;
        let who = if r != NONE { self.who(r) } else { self.realms[k].name.clone() };
        let deed = match routed { Some(host) => format!("routs {host}"), None => format!("takes {}", self.towns[t].name) };
        let text = format!("**The rising wins.** {} {deed}; {who} must grant what the people demanded ({}).", cap1(&self.armies[ai].name), self.armies[ai].why);
        self.say("people", text, false);
        if r != NONE { let l = self.chars[r].legitimacy.unwrap_or(50.0); self.chars[r].legitimacy = Some((l - 10.0).max(0.0)); }
        let (home, leader) = (self.armies[ai].home, self.armies[ai].commander);
        self.rising_over(home, k, leader, "won");
        // a town that bought its charter has its council already: it throws off its lord the more readily (`guilds.rs`)
        let commune = if home != NONE && self.towns[home].charter.0 > 0 { crate::guilds::COMMUNE_CHARTERED } else { 0.4 };
        // the draw is made whatever the cap; a commune is a realm made, so none in a world that holds as many as it may
        if home != NONE && self.towns[home].alive && self.towns[home].realm == k && self.towns[home].pop > 200.0 && self.rng.random() < commune && self.realm_room() {
            self.free_commune(k, home, leader);
        }
    }

    fn free_commune(&mut self, k: usize, town: usize, leader: usize) {
        let name = format!("the Free Commune of {}", self.towns[town].name);
        let short = format!("commoners of {}", self.towns[town].name);
        let place = self.towns[town].name.clone();
        let nid = self.new_realm(self.towns[town].culture, name, short, "duchy", "republic", [230, 230, 230], place);
        self.realms[nid].law = "elective";
        self.realms[nid].faith = self.realms[k].faith;
        self.realms[nid].parent = k;
        self.realms[nid].home_land = self.towns[town].landmass;
        self.realms[nid].known = self.realms[k].known.clone();
        self.set_town_realm(town, nid);
        self.towns[town].capital = true;
        if leader != NONE && self.chars[leader].alive { self.chars[leader].realm = nid; self.crown(nid, leader, "raised up when the line failed"); }
        self.truce[k][nid] = self.year + 15; self.truce[nid][k] = self.year + 15;
        self.breakaways.push((self.year, nid, k, leader));
        let text = format!("**A free commune.** {} throws off {} and governs itself.", self.towns[town].name, self.realms[k].name);
        self.say("people", text, false);
    }

    /// An occupation lasts while there is someone to hold it (rules 9): a town is free of a realm that has ended, and
    /// of one that has become its own. A peace still ends the rest (`end_war`). Until rules 9 a realm that ended
    /// occupied its towns for ever, at six tenths of their output: 33 to 96 towns of a world of 1,200 at any time from
    /// year 500 on, most of all the occupations there were.
    pub fn lift_occupations(&mut self) {
        for t in 0..self.towns.len() {
            let o = self.towns[t].occupied_by;
            if o != NONE && self.towns[t].alive && (self.realms[o].extinct || self.towns[t].realm == o) { self.towns[t].occupied_by = NONE; }
        }
    }

    /// Four seasons of marching, fighting and besieging (warfare.armies_year). Since rules 43 the seasons are kept: in
    /// spring the realms at war take the field again (`hosts::spring_muster`), at the harvest the levies go home unless
    /// they are kept (`hosts::harvest_home`), and in winter a host at home goes into quarters. Each season a host eats
    /// and sickens (`hosts::feed`), pays its hired companies (`hosts::pay_companies`), and fights, besieges, or harries
    /// the enemy's country it stands in (`hosts::raid`).
    pub fn armies_year(&mut self) {
        self.lift_occupations();
        for tick in 0..TICKS {
            if tick == 0 { self.spring_muster(); }
            for ai in 0..self.armies.len() {
                if self.armies[ai].men < BROKEN { continue; }
                let a = &self.armies[ai];
                if !a.rebel && (a.realm == NONE || !self.at_war(a.realm)) && !self.armies.iter().any(|b| b.rebel && b.rebel_of == a.realm && b.men > 0.0) {
                    self.disband(ai);
                    continue;
                }
                if a.rebel && self.realms[a.rebel_of].extinct {
                    // the crown it rose against is gone: its men go home, and no one is left to hang them
                    let (home, k, c) = (a.home, a.rebel_of, a.commander);
                    self.armies[ai].men = 0.0;
                    self.armies[ai].done = true;
                    self.armies[ai].levies = 0.0;
                    self.rising_over(home, k, c, "spent");
                    continue;
                }
                // A rising is of its town and its day. When the town has fallen, or its rising is over (thirty years
                // on, `moods_year`), the host goes home and no one is hanged for it. Until rules 8 a rising with no seat
                // left to march on stood in the field for ever: a thousand of them by year 4,000, each holding the siege
                // it last sat, shutting that town's roads, and keeping its realm's own host from going home.
                if a.rebel && (a.home == NONE || !self.towns[a.home].alive || self.towns[a.home].rising.is_none()) {
                    let standing = a.home != NONE && self.towns[a.home].alive;
                    let how = if standing { "its anger is spent, and its men go home" } else { "its town is gone, and its men scatter" };
                    let text = format!("{} disbands: {how}.", cap1(&a.name));
                    let (home, k, c) = (a.home, a.rebel_of, a.commander);
                    self.armies[ai].men = 0.0;
                    self.armies[ai].levies = 0.0;
                    self.armies[ai].done = true;
                    self.say("people", text, true);
                    self.rising_over(home, k, c, if standing { "spent" } else { "scattered" });
                    continue;
                }
                let rebel = a.rebel;
                if tick == crate::hosts::HARVEST && !rebel {
                    self.harvest_home(ai);
                    if self.armies[ai].men < BROKEN { self.disband(ai); continue; }
                }
                let pos = self.armies[ai].pos;
                let o = self.owner.at(pos.0, pos.1);
                let home = !rebel && o >= 0 && self.towns[o as usize].realm == self.armies[ai].realm;
                let target = if tick == crate::hosts::WINTER && home { None } else { self.pick_target(ai) };
                if let Some((kind, obj)) = target {
                    let dest = if kind == 0 { self.armies[obj].pos } else { self.towns[obj].pos };
                    let speed = if self.armies[ai].train > 0.0 { SPEED - crate::hosts::TRAIN_SLOW } else { SPEED };
                    if dist(dest, self.armies[ai].pos) > 2.0 { let p = self.step_toward(self.armies[ai].pos, dest, speed); self.armies[ai].pos = p; }
                }
                let pos = self.armies[ai].pos;
                let sieging = matches!(target, Some((1, t)) if self.towns[t].alive && dist(self.towns[t].pos, pos) <= 2.0);
                self.feed(ai, tick, sieging);
                self.pay_companies(ai);
                if self.armies[ai].men < BROKEN { continue; }
                match target {
                    Some((0, obj)) if self.armies[obj].men > 0.0 && dist(self.armies[obj].pos, pos) <= 3.0 => self.field_battle(ai, obj),
                    Some((1, obj)) if sieging => self.siege(ai, obj),
                    _ => self.raid(ai),
                }
            }
        }
        for ai in 0..self.armies.len() {
            let a = &self.armies[ai];
            if a.rebel && a.men < BROKEN && !a.done {
                let (k, home, c) = (a.rebel_of, a.home, a.commander);
                self.armies[ai].done = true;
                // the town's rising stands its thirty years (`moods_year`), as its neighbours' who joined it do: until
                // rules 35 a crushed town could rise again the next year, and 46 in the 36 judging worlds did within five
                let r = self.realms[k].ruler;
                if c != NONE && self.chars[c].alive && r != NONE && self.come_for(c, k, false) == crate::fates::Fate::Dies {
                    // the kin of a leader hanged remember who hanged them, as the kin of the murdered do
                    self.remember_kin(c, r, "hanged my kin", -60.0);
                    let why = format!("was hanged when {} was crushed", self.armies[ai].name);
                    self.kill_by(c, why, false, r);
                }
                self.rising_over(home, k, c, "crushed");
                // the crown that broke a rising is remembered for it (rules 26), at most twice a year
                if r != NONE && !self.realms[k].extinct && self.chars[r].alive { self.rising_crushed(r); }
            }
        }
        // a host broken in the field: what is left of its regiments goes home (rules 43)
        for ai in 0..self.armies.len() { if self.armies[ai].men < BROKEN && !self.armies[ai].rebel { self.disband(ai); } }
        self.armies.retain(|a| a.men >= BROKEN);
        self.captives_year();
        self.companies_year();
    }

    // ------------------------------------------------------------ borders, diplomacy, frontier battles
    /// Touching realms and town pairs on the frontier. (What trade crosses a border is the markets' to say: it is paid
    /// in `trade_year`.)
    pub fn borders_and_diplomacy_with(&mut self, _trade: bool) -> Vec<(usize, usize)> {
        let n = self.realms.len();
        let (h, w) = (self.map.h, self.map.w);
        let mut pf = vec![vec![0.0f64; n]; n];
        // every border edge's pair of towns, sorted and made unique once the map is walked (as a set would give them)
        let mut pairs: Vec<(usize, usize)> = vec![];
        // each town's realm, side by side: the map is walked cell by cell, and a town's record is a long way to go for it
        let town_realm: Vec<usize> = self.towns.iter().map(|t| t.realm).collect();
        let realm_of = |o: i64| if o < 0 { NONE } else { town_realm[o as usize] };
        for r in 0..h {
            for c in 0..w {
                let a = self.owner.at(r, c);
                for (rr, cc) in [(r, c + 1), (r + 1, c)] {
                    if rr >= h || cc >= w { continue; }
                    let b = self.owner.at(rr, cc);
                    if a == b { continue; }   // one town's land, or no one's: no border runs here
                    let (fa, fb) = (realm_of(a), realm_of(b));
                    if fa != NONE && fb != NONE && fa != fb {
                        pf[fa][fb] += 1.0; pf[fb][fa] += 1.0;
                        pairs.push(((a.min(b)) as usize, (a.max(b)) as usize));
                    }
                }
            }
        }
        pairs.sort_unstable();
        pairs.dedup();
        // A realm once extinct stays so, so only those living now are paired (in the same order); one that falls
        // while the pairs are weighed is still passed over by the check below.
        let live: Vec<usize> = (0..n).filter(|&k| !self.realms[k].extinct).collect();
        for (at, &i) in live.iter().enumerate() {
            for &j in &live[at + 1..] {
                if self.realms[i].extinct || self.realms[j].extinct { continue; }
                let (pi, pj) = (self.realms[i].people, self.realms[j].people);
                let (ri, rj) = (self.realms[i].ruler, self.realms[j].ruler);
                let mut rel = self.relation[i][j];
                rel += 0.08 * ((BASE_REL[pi][pj] - if pi == pj { 20.0 } else { 0.0 }) - rel) + self.rng.normal(0.0, 3.0);
                if ri != NONE && rj != NONE { rel += (self.chars[ri].attr(0, self.year) + self.chars[rj].attr(0, self.year) - 16.0) * 0.05; }
                let allied = self.realms[i].allies.contains(&j);
                if allied { rel += 2.0; }
                let contact = pf[i][j] > 0.0 || self.naval_contact(i, j);
                if pf[i][j] > 0.0 { rel -= (0.15 * pf[i][j]).min(8.0) * (AGGRESSION[pi] + AGGRESSION[pj]) / 2.0; } else if contact { rel -= 1.0; }
                if self.war[i][j] { rel -= 1.0; }
                let mut rel = rel.clamp(-100.0, 100.0);
                self.relation[i][j] = rel; self.relation[j][i] = rel;
                if !self.war[i][j] {
                    let tribal = matches!(self.realms[i].rank, "tribe" | "chiefdom") || matches!(self.realms[j].rank, "tribe" | "chiefdom");
                    // every pair of realms is weighed now (it was the first four only), so the chance per pair is lower;
                    // a house whose doctrine leans to war raises it, one that leans to peace lowers it
                    let lean = self.lean(i, crate::minds::P_WAR).max(self.lean(j, crate::minds::P_WAR));
                    let p = 0.10 * (AGGRESSION[pi] * self.realms[i].aggr).max(AGGRESSION[pj] * self.realms[j].aggr) * if tribal { 2.0 } else { 1.0 }
                        * self.tenet_aggression(i).max(self.tenet_aggression(j)) * (1.0 + crate::minds::WAR_CHANCE_SHARE * lean);
                    if self.realms[i].faith != self.realms[j].faith { rel -= 1.0; }
                    if contact && !allied && self.year >= self.truce[i][j] && rel < if tribal { -20.0 } else { -45.0 } && self.rng.random() < p
                        && ri != NONE && rj != NONE {
                        let (x, y) = (self.rng.random(), self.rng.random());
                        let (a, b) = if AGGRESSION[pi] * self.realms[i].aggr * x > AGGRESSION[pj] * self.realms[j].aggr * y { (i, j) } else { (j, i) };
                        let cb = self.cb_against(a, b);
                        let cb = cb.or_else(|| self.nearest_duchy(a, b).map(|dk| ("border war".to_string(), Some(dk), false, NONE)));
                        if let Some(cb) = cb { self.start_war(a, b, cb, false); }
                    }
                } else {
                    let wsum = self.weariness[i][j] + self.weariness[j][i];
                    let long = self.year - self.war_since[i][j];
                    let declared = self.wars.iter().any(|w| (w.attacker == i && w.defender == j) || (w.attacker == j && w.defender == i));
                    let x = self.rng.random();
                    let peace = (self.lean(i, crate::minds::P_PEACE) + self.lean(j, crate::minds::P_PEACE)) / 2.0;
                    let end = !declared && (wsum > 0.25 + x * 0.3 || long > 40 || !contact) && self.rng.random() < 0.35 * (1.0 + crate::minds::PEACE_CHANCE_SHARE * peace);
                    if end {
                        self.war[i][j] = false; self.war[j][i] = false;
                        self.relation[i][j] = -15.0; self.relation[j][i] = -15.0;
                        let t = self.year + 15 + self.rng.integers(0, 20);
                        self.truce[i][j] = t; self.truce[j][i] = t;
                        let towns: Vec<usize> = self.alive_towns_of(i).into_iter().chain(self.alive_towns_of(j)).collect();
                        let place = if towns.is_empty() { "the border".into() } else { self.towns[towns[self.rng.integers(0, towns.len() as i64) as usize]].name.clone() };
                        let (pi, pj) = (self.pname(i), self.pname(j));
                        let text = if long <= 0 { format!("**Peace.** The Peace of {place} ends the war between the {pi} and the {pj} within a year of its start.") }
                            else if crate::prose::pick(self.year, i, j, 2) == 0 { format!("**Peace.** The Peace of {place} ends {} of war between the {pi} and the {pj}.", crate::prose::count(long, "year")) }
                            else { format!("**Peace.** After {} of war the {pi} and the {pj} make the Peace of {place}.", crate::prose::count(long, "year")) };
                        self.say("war", text, false);
                    }
                }
            }
        }
        pairs
    }

    /// Frontier battles between towns of realms at war, with the heroes' strength behind each side (world.battles).
    pub fn frontier_year(&mut self, mut pairs: Vec<(usize, usize)>, war_power: Vec<f64>) -> Vec<u32> {
        let mut won = vec![0u32; self.realms.len()];
        let n = self.realms.len();
        let mut fpop = vec![0.0; n];
        for t in self.towns.iter().filter(|t| t.alive) { fpop[t.realm] += t.pop; }
        let y = self.year;
        let hero_mult: Vec<f64> = (0..n).map(|f| 1.0 + (war_power.get(f).copied().unwrap_or(0.0) * self.realms[f].modv("war_power", y) / (fpop[f] * 0.1).max(1.0)).min(1.5)).collect();
        for i in (1..pairs.len()).rev() { let j = self.rng.integers(0, i as i64 + 1) as usize; pairs.swap(i, j); }
        let mut fought = std::collections::HashSet::new();
        for (a, b) in pairs {
            let (fa0, fd0) = (self.towns[a].realm, self.towns[b].realm);
            if !self.towns[a].alive || !self.towns[b].alive || fa0 == fd0 || !self.war[fa0][fd0] || fought.contains(&a) || fought.contains(&b) || self.rng.random() > 0.25 { continue; }
            fought.insert(a); fought.insert(b);
            let (pa_, pd_) = (self.realms[fa0].people, self.realms[fd0].people);
            let ea = AGGRESSION[pa_] * self.realms[fa0].aggr;
            let ed = AGGRESSION[pd_] * self.realms[fd0].aggr;
            let (at, de) = if self.rng.random() > ea / (ea + ed) { (b, a) } else { (a, b) };
            let (fa, fd) = (self.towns[at].realm, self.towns[de].realm);
            let (ca, cd) = (self.realms[fa].people, self.realms[fd].people);
            let (sa, sd) = (&self.towns[at], &self.towns[de]);
            let pa = sa.pop * 0.3 * MARTIAL[ca] * (1.0 + 0.5 * sa.magic) * hero_mult[fa] * self.realms[fa].battle_mult;
            let pd = sd.pop * 0.3 * MARTIAL[cd] * (1.0 + 0.5 * sd.magic) * (1.0 + 0.3 * sd.walls as f64) * DEFENSE[cd] * hero_mult[fd] * self.realms[fd].battle_mult + sd.guard + sd.garrison;
            let ra = pa * self.rng.uniform(0.6, 1.4);
            let rd = pd * self.rng.uniform(0.6, 1.4);
            let frac = ra / (ra + rd + 1e-9);
            let (la, ld) = (self.towns[at].pop * 0.12 * (1.0 - frac), self.towns[de].pop * 0.2 * frac);
            self.towns[at].pop -= la;
            self.towns[de].pop -= ld;
            // the attackers drive off the beasts of the country they ride through, as far as they carry the day (rules 30)
            if let Some(h) = self.towns[de].herd.as_mut() { *h *= 1.0 - crate::economy::RAIDED_HERD * frac; }
            self.weariness[fa][fd] += la / fpop[fa].max(1.0);
            self.weariness[fd][fa] += ld / fpop[fd].max(1.0);
            // the dead of the frontier wear each side down in its war (rules 43)
            self.war_loss(fa, fd, la);
            self.war_loss(fd, fa, ld);
            if ra <= rd { won[fd] += 1; }
            if ra > rd {
                won[fa] += 1;
                let weak = self.towns[de].pop < self.towns[at].pop * 0.7;
                // the battle counts now; the town's points only if it is taken
                self.battle_result(fa, fd, NONE);
                if weak && self.rng.random() < 0.08 {
                    self.capture_result(fa, fd, de);
                    let was_cap = self.towns[de].capital;
                    let ruler = self.realms[fa].ruler;
                    // the hand that rules burns, and answers for it (`governance::hand_has`, rules 46)
                    let cruel = self.hand_has(ruler, "cruel");
                    let (an, dn, kn) = (self.towns[at].name.clone(), self.towns[de].name.clone(), self.realms[fd].name.clone());
                    let seat = if was_cap { format!(", seat of {kn}") } else { String::new() };
                    if self.rng.random() < if ca == 3 { 0.4 } else { 0.05 } + if cruel { 0.2 } else { 0.0 } {
                        let text = format!("The {} of {an} sack and burn {dn}{seat}.", self.pname(fa));
                        self.say("war", text, !was_cap);
                        self.destroy(de);
                        self.realms[fd].lost += 1;
                        self.realms[fd].reform += crate::civics::REFORM_TOWN_LOST;
                        if cruel { self.add_tyranny(ruler, 4.0, &format!("the burning of {dn}")); }
                    } else if self.beyond_reach(fa) {
                        // a horde past its reach plunders what it wins and rides on (rules 31)
                        let loot = self.towns[de].wealth * 0.5;
                        self.towns[de].wealth -= loot;
                        self.towns[de].pop *= 0.85;
                        self.realms[fa].gold += loot;
                        self.books.push((fa, "loot", loot, format!("plunders {dn}"), NONE));
                        let text = format!("The {} of {an} plunder {dn}{seat} and ride on: it lies past what {} can hold.", self.pname(fa), self.realms[fa].name);
                        self.say("war", text, true);
                    } else {
                        let seat = if was_cap { format!(", seat of {kn},") } else { String::new() };
                        let text = format!("{dn}{seat} falls to the {} of {an}.", self.pname(fa));
                        self.say("war", text, !was_cap);
                        self.lose_lordship(de);
                        self.set_town_realm(de, fa);
                        let s = &mut self.towns[de];
                        s.capital = false; s.pop *= 0.6; s.walls = s.walls.saturating_sub(1);
                        self.realms[fd].lost += 1;
                        self.realms[fd].reform += crate::civics::REFORM_TOWN_LOST;
                    }
                    self.realms[fa].taken += 1;
                }
            }
        }
        for f in 0..n {
            if self.realms[f].extinct || !self.at_war(f) { continue; }
            let r = self.realms[f].ruler;
            if r != NONE && self.chars[r].alive && self.chars[r].has_trait("brave") && !self.chars[r].undead && self.chars[r].adult(self.year) && self.rng.random() < self.peril(r, 0.015) {
                let fid = (0..n).find(|&o| self.war[f][o]).unwrap();
                let foe = self.pname(fid);
                let by = self.realms[fid].ruler;
                self.kill_by(r, format!("fell leading the host against the {foe}"), false, by);
            }
        }
        won
    }

    pub fn destroy(&mut self, s: usize) {
        let k = self.towns[s].realm;
        if self.towns[s].alive && k < self.realms.len() { self.note_loss(k, NONE); }
        self.lose_lordship(s);
        self.towns[s].alive = false;
        self.towns[s].fell = self.year;
        // a town emptied by hunger or plague in the year it falls could be left at a few people below none
        self.towns[s].pop = self.towns[s].pop.max(0.0);
        let name = format!("the ruins of {}", self.towns[s].name);
        let riches = 1 + ((self.towns[s].wealth / 40.0) as i64).min(5);
        let depth = 1.0 + self.towns[s].walls as f64 * 0.4;
        self.add_ruin(Ruin::new(name, self.towns[s].pos, riches, depth));
        self.reopen_ground(s);
    }

    /// Blight, abandoned towns, realms whose last town has fallen, seats lost (world.events, world.cleanup).
    pub fn events_and_blight(&mut self) {
        if self.blight > 0 { self.blight -= 1; }
        else if self.rng.random() < 0.008 {
            self.blight = self.rng.integers(1, 4);
            let text = format!("Blight. The harvests fail across the land for {} year{}.", self.blight, if self.blight > 1 { "s" } else { "" });
            self.say("nature", text, false);
        }
    }

    /// A town realm `k` has lost, to realm `to` (NONE when it fell), kept for `LOSSES_YEARS` (`Realm::losses`).
    pub fn note_loss(&mut self, k: usize, to: usize) {
        let y = self.year;
        let v = &mut self.realms[k].losses;
        v.retain(|l| y - l.0 < LOSSES_YEARS);
        v.push((y, to));
    }

    /// How a realm whose last town has gone ended, by the towns it lost in its last `LOSSES_YEARS` (`END_KINDS`): died
    /// out when at least half of them were emptied rather than taken; reunited when the realm it broke from took the
    /// most; divided when no one took two thirds of those taken and a second taker took a quarter; else conquered. It
    /// draws nothing.
    pub fn end_kind(&self, k: usize) -> &'static str {
        let y = self.year;
        let lost: Vec<usize> = self.realms[k].losses.iter().filter(|l| y - l.0 < LOSSES_YEARS).map(|l| l.1).collect();
        let emptied = lost.iter().filter(|&&x| x == NONE).count();
        if lost.is_empty() || 2 * emptied >= lost.len() { return "dying out"; }
        let mut takers: Vec<(usize, usize)> = vec![];
        for &x in lost.iter().filter(|&&x| x != NONE) { match takers.iter_mut().find(|t| t.0 == x) { Some(t) => t.1 += 1, None => takers.push((x, 1)) } }
        takers.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        let taken = lost.len() - emptied;
        if takers[0].0 == self.realms[k].parent { "reunion" }
        else if takers.len() > 1 && 3 * takers[0].1 < 2 * taken && 4 * takers[1].1 >= taken { "partition" }
        else { "conquest" }
    }

    pub fn cleanup(&mut self) {
        let gone: Vec<usize> = (0..self.towns.len()).filter(|&t| self.towns[t].alive && self.towns[t].pop < 15.0).collect();
        for &s in &gone { self.destroy(s); }
        if !gone.is_empty() {
            let names: Vec<String> = gone.iter().map(|&s| format!("{} ({})", self.towns[s].name, self.pname(self.towns[s].realm))).collect();
            let text = format!("{} town{} abandoned: {}.", gone.len(), if gone.len() > 1 { "s are" } else { " is" }, names.join(", "));
            self.say("people", text, true);
        }
        for f in 0..self.realms.len() {
            if self.realms[f].extinct { continue; }
            let towns = self.alive_towns_of(f);
            if towns.is_empty() {
                self.realms[f].extinct = true;
                for i in 0..self.realms.len() { self.war[f][i] = false; self.war[i][f] = false; }
                let p = self.realms[f].people;
                let still = self.towns.iter().any(|t| t.alive && t.culture == p);
                self.realms[f].ended = Some(self.year);
                self.realms[f].ended_by = self.end_kind(f);
                let stood = self.year - self.realms[f].founded_year;
                let name = self.realms[f].name.clone();
                let text = format!("**{name} {} no more.** {} last town has fallen.{}{}", crate::prose::agree(&name, "is", "are"), crate::prose::agree(&name, "Its", "Their"),
                                   if stood >= 2 { format!(" {} had stood {stood} years.", crate::prose::agree(&name, "It", "They")) } else { String::new() },
                                   if still { String::new() } else { format!(" The {} are gone from the world.", PEOPLES[p]) });
                self.say("politics", text, false);
                let alive: Vec<usize> = (0..self.realms.len()).filter(|&k| !self.realms[k].extinct).collect();
                let same: Vec<usize> = alive.iter().copied().filter(|&k| self.realms[k].people == p).collect();
                let pool = if same.is_empty() { &alive } else { &same };
                let dest = pool.iter().copied().max_by_key(|&k| self.alive_towns_of(k).len()).unwrap_or(0);
                for c in self.living.clone() {
                    if self.chars[c].alive && self.chars[c].realm == f {
                        let home = self.chars[c].home;
                        self.chars[c].realm = if home != NONE && self.towns[home].alive { self.towns[home].realm } else { dest };
                    }
                }
                continue;
            }
            if self.capital_of(f) == NONE {
                let s = *towns.iter().max_by(|&&a, &&b| self.towns[a].pop.total_cmp(&self.towns[b].pop)).unwrap();
                self.towns[s].capital = true;
                let text = format!("{} makes {} its new seat.", self.realms[f].name, self.towns[s].name);
                self.say("politics", text, false);
            }
        }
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

    /// The vassal duchies of a realm: held by a living duke of the realm who is not its ruler, with a town standing.
    fn vassal_duchies(st: &State, k: usize) -> Vec<DKey> {
        let r = st.realms[k].ruler;
        let mut v: Vec<DKey> = st.duchies.iter().filter(|(dk, d)| d.ctrl == k && d.holder != NONE && d.holder != r && st.chars[d.holder].alive
            && st.chars[d.holder].realm == k && st.alive_towns_of(k).iter().any(|&t| st.towns[t].duchy == Some(**dk))).map(|(dk, _)| *dk).collect();
        v.sort();
        v
    }

    /// A grown world and a standing realm with a capital, a grown ruler and at least `n` vassal duchies, for which
    /// `want` holds, searched over seeds.
    fn realm_where(n: usize, want: impl Fn(&State, usize) -> bool) -> (State, usize) {
        (1..=16).find_map(|seed| {
            let st = world(seed, 80);
            let y = st.year;
            let k = (0..st.realms.len()).find(|&k| st.active(k) && st.capital_of(k) != NONE && st.chars[st.realms[k].ruler].adult(y)
                && vassal_duchies(&st, k).len() >= n && want(&st, k))?;
            Some((st, k))
        }).expect("no such realm in sixteen worlds")
    }

    /// A realm past what it can hold gives its vassal duchies autonomy each year, the far ones faster, those of the
    /// ruler's own house at half the pace; a chartered duchy keeps its floor; within its cap autonomy ebbs (rules 31).
    #[test]
    fn overstretch_gives_the_far_duchies_autonomy_before_anything_breaks() {
        let (mut st, k) = realm_where(2, |st, k| st.alive_towns_of(k).len() as f64 > 1.5 * st.hold_cap(k));
        let y = st.year;
        st.realms[k].set_cooldown("answer", y + 1000);
        let r = st.realms[k].ruler;
        let seat = st.towns[st.capital_of(k)].pos;
        let towns = st.alive_towns_of(k);
        let over = (towns.len() as f64 / st.hold_cap(k) - 1.0).clamp(0.0, 2.0);
        assert!(over > 0.0);
        let near = |st: &State, dk: DKey| towns.iter().filter(|&&t| st.towns[t].duchy == Some(dk)).map(|&t| dist(st.towns[t].pos, seat)).fold(f64::MAX, f64::min);
        let all: Vec<DKey> = { let mut v: Vec<DKey> = st.duchies.iter().filter(|(dk, d)| d.ctrl == k && near(&st, **dk) < f64::MAX).map(|(dk, _)| *dk).collect(); v.sort(); v };
        let reach = all.iter().map(|&dk| near(&st, dk)).fold(0.0, f64::max).max(1.0);
        let vassals = vassal_duchies(&st, k);
        for dk in st.duchies.keys().copied().collect::<Vec<_>>() { let d = st.duchies.get_mut(&dk).unwrap(); d.autonomy = 10.0; d.charter = NONE; }
        let chartered = vassals[0];
        st.duchies.get_mut(&chartered).unwrap().charter = k;
        let before: Vec<(DKey, f64)> = all.iter().map(|&dk| (dk, st.duchies[&dk].autonomy)).collect();
        let rh = st.chars[r].house;
        let n0 = st.log.len();
        st.overstretch();
        for (dk, was) in before {
            let d = &st.duchies[&dk];
            let expected = if vassals.contains(&dk) {
                let kin = rh != NONE && st.chars[d.holder].house == rh;
                (was + AUTONOMY_GROWTH * over * (0.5 + 0.5 * near(&st, dk) / reach) * if kin { 0.5 } else { 1.0 }).min(100.0)
            } else { (was - AUTONOMY_EBB).max(0.0) };
            let expected = if dk == chartered { expected.max(CHARTER_FLOOR) } else { expected };
            assert!((d.autonomy - expected).abs() < 1e-9, "{}: {} against {expected}", d.name, d.autonomy);
        }
        // nothing went its own way: overstretch alone breaks nothing
        assert!(!st.log[n0..].iter().any(|e| e.2.contains("**A new realm.**")));
        // within its cap, the same duchies lose autonomy instead (a ruler of better right holds more)
        let auto = |st: &State| vassals.iter().map(|dk| st.duchies[dk].autonomy).sum::<f64>();
        let a0 = auto(&st);
        st.chars[r].legitimacy = Some(100.0);
        st.realms[k].gov = "administrative";
        if st.alive_towns_of(k).len() as f64 <= st.hold_cap(k) {
            st.overstretch();
            assert!(auto(&st) < a0);
            assert!(st.duchies[&chartered].autonomy >= CHARTER_FLOOR);
        }
    }

    /// The crown answers its most restless duchy as its house's mind leans (rules 31): a peaceful, open-handed house
    /// with written law grants a charter; a warlike, open-handed one with gold holds it with gold and men (or seats kin);
    /// a tribal crown with no gold leaves it be.
    #[test]
    fn the_crown_answers_a_restless_duchy_as_its_house_leans() {
        let (mut st, k) = realm_where(1, |st, k| st.realms[k].people != 3);
        let y = st.year;
        let dk = vassal_duchies(&st, k)[0];
        let duke = st.duchies[&dk].holder;
        let ready = |st: &mut State, policy: [f64; crate::minds::POLICY_N], gov: &'static str, gold: f64| {
            st.realms[k].ultimatum_cooldown.clear();
            st.realms[k].gov = gov;
            st.realms[k].gold = gold;
            st.policy.resize(st.realms.len(), [0.0; crate::minds::POLICY_N]);
            st.policy[k] = policy;
            st.chars[st.realms[k].ruler].tyranny = 0.0;
            let d = st.duchies.get_mut(&dk).unwrap();
            d.autonomy = 70.0;
            d.charter = NONE;
            d.reunited = -99;
            d.holder = duke;
        };
        // peace and relief: a charter, the duke content and the duchy's autonomy kept at its floor at least
        ready(&mut st, [0.8, 0.8, 0.0, 0.0, -0.5, 0.8], "feudal", 0.0);
        let n0 = st.log.len();
        st.answer_restless(k);
        assert_eq!(st.duchies[&dk].charter, k, "{:?}", &st.log[n0..]);
        assert!(st.log[n0..].iter().any(|e| e.2.starts_with("**A charter of rights.**")));
        assert!(!st.restless(k, dk), "a duchy under a kept charter is not restless");
        assert_eq!(st.realms[k].cooldown("answer"), y + ANSWER_EVERY);
        // a tyrant breaks the charter: restless again
        st.chars[st.realms[k].ruler].tyranny = CHARTER_BROKEN;
        assert!(st.restless(k, dk));
        // war and an open hand, with gold: gold and men, or kin seated in the duchy; either way the autonomy falls
        ready(&mut st, [0.0, 0.0, -0.8, 0.0, 0.8, -0.8], "feudal", 1e6);
        let n0 = st.log.len();
        st.answer_restless(k);
        let told: Vec<&String> = st.log[n0..].iter().map(|e| &e.2).collect();
        assert!(told.iter().any(|t| t.contains("sends gold and men to hold") || t.contains("of the royal house in")), "{told:?}");
        assert!(st.duchies[&dk].autonomy < 70.0);
        // a tribal crown with an empty treasury can neither charter, hold nor buy: it leaves the duchy be
        ready(&mut st, [0.0, 0.0, 0.8, 0.0, 0.8, -0.8], "tribal", 0.0);
        let n0 = st.log.len();
        st.answer_restless(k);
        assert_eq!(st.log.len(), n0);
        assert_eq!(st.duchies[&dk].autonomy, 70.0);
        assert_eq!(st.duchies[&dk].holder, duke);
    }

    /// A realm frays only in a moment of weakness, and not again soon after a fray unless a new shock comes (rules 31).
    #[test]
    fn a_realm_frays_only_in_a_moment_of_weakness() {
        let (mut st, k) = realm_where(1, |st, k| st.realms[k].people != 3);
        let y = st.year;
        let calm = |st: &mut State| {
            let r = st.realms[k].ruler;
            st.chars[r].legitimacy = Some(90.0);
            st.realms[k].regent = NONE;
            st.realms[k].defeat = -99;
            st.realms[k].frayed = -99;
            if let Some(rg) = st.realms[k].reigns.last_mut() { rg.start = y - 40; }
            for t in st.alive_towns_of(k) { st.towns[t].hunger_dead = 0.0; }
        };
        calm(&mut st);
        assert_eq!(st.weakness(k), None);
        assert_eq!(st.may_fray(k), None);
        st.realms[k].defeat = y - 2;
        assert_eq!(st.weakness(k), Some(("a lost war", y - 2)));
        assert!(st.may_fray(k).is_some());
        // a fray since the defeat: no second fray on the same shock
        st.realms[k].frayed = y - 1;
        assert_eq!(st.may_fray(k), None);
        // a new reign after the fray is a new shock
        if let Some(rg) = st.realms[k].reigns.last_mut() { rg.start = y; }
        assert_eq!(st.may_fray(k), Some(("a new reign", y)));
        // past the cooldown the old shock serves again
        if let Some(rg) = st.realms[k].reigns.last_mut() { rg.start = y - 40; }
        st.realms[k].frayed = y - FRAY_COOLDOWN;
        assert!(st.may_fray(k).is_some());
        // a famine, a regency and doubtful right are moments of weakness too
        calm(&mut st);
        let t = st.alive_towns_of(k)[0];
        st.towns[t].hunger_dead = st.alive_towns_of(k).iter().map(|&t| st.towns[t].pop).sum::<f64>();
        assert_eq!(st.weakness(k).map(|w| w.0), Some("a famine"));
        calm(&mut st);
        st.realms[k].regent = st.realms[k].ruler;
        assert_eq!(st.weakness(k).map(|w| w.0), Some("a regency"));
        calm(&mut st);
        let r = st.realms[k].ruler;
        st.chars[r].legitimacy = Some(WEAK_LEGITIMACY - 1.0);
        assert_eq!(st.weakness(k).map(|w| w.0), Some("a ruler of doubtful right"));
    }

    /// A breakaway gathered back by the realm it broke from is a reunion (rules 31): told as one in the books, its
    /// duchies the crown's to grant again, and not free to break away again for a generation. A fray counts once a
    /// year on the realm that frays, however many duchies go.
    #[test]
    fn a_breakaway_taken_back_is_a_reunion_and_holds_for_a_generation() {
        let (mut st, k) = realm_where(2, |_, _| true);
        let y = st.year;
        let ds = vassal_duchies(&st, k);
        let (frays, frayed) = (st.realms[k].frays, st.realms[k].frayed);
        let leader = st.duchies[&ds[0]].holder;
        st.secede(k, &[ds[0]], leader, 0, "fray");
        let leader2 = st.duchies[&ds[1]].holder;
        if leader2 != NONE && st.chars[leader2].realm == k { st.secede(k, &[ds[1]], leader2, 0, "fray"); }
        assert_eq!(st.realms[k].frays, frays + 1, "two duchies in one year are one fray");
        assert!(st.realms[k].frayed == y && frayed != y);
        let nid = st.breakaways.iter().rev().find(|b| b.0 == y && b.2 == k && b.3 == leader).map(|b| b.1).expect("no breakaway recorded");
        assert_eq!(st.realms[nid].parent, k);
        st.secede(nid, &[], leader, 0, "partition");
        assert_eq!(st.realms[nid].frays, 0, "a partition is not a fray");
        st.absorb(k, nid, "union");
        assert!(st.realms[nid].extinct);
        assert_eq!(st.realms[nid].ended_by, "reunion");
        let d = &st.duchies[&ds[0]];
        assert_eq!((d.reunited, d.autonomy, d.holder, d.charter), (y, 0.0, NONE, NONE));
        st.duchies.get_mut(&ds[0]).unwrap().autonomy = 90.0;
        assert!(!st.restless(k, ds[0]), "a duchy reunited this year is not free to go");
        st.year += REUNION_PEACE;
        assert!(st.restless(k, ds[0]));
    }

    /// How a realm whose last town has gone ended, read from the towns it lost in its last `LOSSES_YEARS` years.
    #[test]
    fn a_realms_end_is_read_from_what_it_lost() {
        let (mut st, k) = realm_where(0, |st, k| st.realms[k].parent != NONE && st.active(st.realms[k].parent));
        let (y, p) = (st.year, st.realms[k].parent);
        let other = (0..st.realms.len()).find(|&o| o != k && o != p).unwrap();
        let third = (0..st.realms.len()).find(|&o| o != k && o != p && o != other).unwrap();
        let mut case = |losses: Vec<(i64, usize)>| { st.realms[k].losses = losses; st.end_kind(k) };
        assert_eq!(case(vec![(y, NONE), (y, NONE), (y, other)]), "dying out");
        assert_eq!(case(vec![(y, p), (y, p), (y, other)]), "reunion");
        assert_eq!(case(vec![(y, other), (y, other), (y, third), (y, third)]), "partition");
        assert_eq!(case(vec![(y, other), (y, other), (y, other), (y, third)]), "conquest");
        // what it lost long ago does not count
        assert_eq!(case(vec![(y - LOSSES_YEARS, NONE), (y - LOSSES_YEARS, NONE), (y, other)]), "conquest");
        assert!(END_KINDS.contains(&case(vec![])));
    }

    /// Among the warbands a small one swears into a horde only when a war with it has gone against it, the horde's
    /// warchief is strong and past his first years, and the horde has room; never at 15% a year (rules 31).
    #[test]
    fn a_warband_kneels_only_to_a_strong_warchief_winning_a_war() {
        let (mut st, big, small) = (1..=24).find_map(|seed| {
            let st = world(seed, 80);
            let orcs: Vec<usize> = (0..st.realms.len()).filter(|&k| st.active(k) && st.realms[k].people == 3 && st.capital_of(k) != NONE).collect();
            let land = |k: usize| st.towns[st.capital_of(k)].landmass;
            for &s in &orcs {
                let n = st.alive_towns_of(s).len();
                if !(1..=3).contains(&n) || st.realms[s].overlord != NONE { continue; }
                if let Some(&b) = orcs.iter().find(|&&b| b != s && st.alive_towns_of(b).len() >= 3 * n && land(b) == land(s)) { return Some((st, b, s)); }
            }
            None
        }).expect("no horde beside a small warband in 24 worlds");
        let y = st.year;
        let (rb, rs) = (st.realms[big].ruler, st.realms[small].ruler);
        let ix = |t: &str| PERSONALITY.iter().position(|p| *p == t).unwrap();
        let bold = ["brave", "ambitious", "arrogant"].map(ix);
        st.chars[rs].personality.retain(|p| !bold.contains(p));
        st.chars[rb].renown = 1e6;
        st.chars[rb].legitimacy = Some(90.0);
        st.realms[big].gov = "clan";
        st.realms[big].defeat = -99;
        st.realms[big].regent = NONE;
        if let Some(rg) = st.realms[big].reigns.last_mut() { rg.start = y - 30; }
        for t in st.alive_towns_of(big) { st.towns[t].hunger_dead = 0.0; }
        st.realms[small].founded_year = y - 30;
        // room enough: an administrative horde holds more
        let room = |st: &State| (st.alive_towns_of(big).len() + st.alive_towns_of(small).len()) as f64 <= GATHER_ROOM * st.hold_cap(big);
        if !room(&st) { st.realms[big].gov = "administrative"; }
        assert!(st.strong_warchief(big) && st.weakness(big).is_none());
        // at peace, hostile or not, nothing happens however long it goes on
        st.wars.retain(|w| !((w.attacker == big && w.defender == small) || (w.attacker == small && w.defender == big)));
        st.war[big][small] = false;
        st.war[small][big] = false;
        st.relation[big][small] = -80.0;
        for _ in 0..30 { st.strong_eat_weak(); }
        assert!(st.active(small));
        // a war going against the small warband: it swears fealty
        st.start_war(big, small, ("subjugation".into(), None, true, NONE), false);
        st.strong_eat_weak();
        assert!(st.active(small), "the war has only begun");
        assert!(room(&st), "the horde has no room for the warband");
        st.wars.iter_mut().find(|w| w.attacker == big && w.defender == small).unwrap().score = SUBMIT_SCORE;
        st.strong_eat_weak();
        assert!(st.realms[small].extinct);
        assert_eq!(st.realms[small].ended_by, if st.realms[small].parent == big { "reunion" } else { "union" });
    }

    /// At a warchief's death a horde past what it can hold breaks back to its cap, all its chiefs but the new
    /// warchief's children and spouse free to go; it frays once (rules 31). Outside the warbands a peaceful succession
    /// breaks nothing.
    #[test]
    fn a_horde_breaks_back_to_its_cap_when_its_warchief_dies() {
        let (mut st, k) = realm_where(2, |st, k| st.realms[k].people == 3 && st.alive_towns_of(k).len() as f64 > 1.2 * st.hold_cap(k));
        let y = st.year;
        let r = st.realms[k].ruler;
        let frays = st.realms[k].frays;
        let n0 = st.alive_towns_of(k).len();
        let free: Vec<DKey> = vassal_duchies(&st, k).into_iter().filter(|dk| { let h = st.duchies[dk].holder; !st.chars[r].children.contains(&h) && st.chars[r].spouse != h }).collect();
        for dk in &free { st.duchies.get_mut(dk).unwrap().reunited = -99; }
        let cap = st.hold_cap(k);
        st.horde_breaks(k, NONE, false);
        let n1 = st.alive_towns_of(k).len();
        assert!(n1 < n0 || free.is_empty());
        let left: Vec<DKey> = free.iter().copied().filter(|dk| st.duchies[dk].ctrl == k && st.alive_towns_of(k).iter().any(|&t| st.towns[t].duchy == Some(*dk))).collect();
        assert!(n1 as f64 <= cap || left.is_empty(), "{n1} towns against a cap of {cap}, and {} free duchies still held", left.len());
        assert_eq!(st.realms[k].frays, frays + if n1 < n0 { 1 } else { 0 });
        if n1 < n0 { assert_eq!(st.realms[k].frayed, y); }
        // a kingdom's undisputed succession breaks nothing
        let (mut st, k) = realm_where(1, |st, k| st.realms[k].people != 3);
        for dk in vassal_duchies(&st, k) { st.duchies.get_mut(&dk).unwrap().autonomy = 100.0; }
        let n0 = st.alive_towns_of(k).len();
        st.horde_breaks(k, NONE, false);
        assert_eq!(st.alive_towns_of(k).len(), n0);
    }

    /// A horde as far past its cap as it can rule (`GATHER_ROOM`) is beyond its reach: no other people's realm ever is.
    #[test]
    fn only_a_horde_far_past_its_cap_is_beyond_reach() {
        let st = world(3, 80);
        for k in 0..st.realms.len() {
            if !st.active(k) { continue; }
            let far = st.alive_towns_of(k).len() as f64 >= GATHER_ROOM * st.hold_cap(k);
            assert_eq!(st.beyond_reach(k), st.realms[k].people == 3 && far, "{}", st.realms[k].name);
        }
    }


    /// What a duchy owes the crown shapes the realm's take (rules 42): a vassal duchy under a charter of rights keeps a
    /// quarter more of its taxes for its exemption and a tenth for its own courts, on top of what its autonomy keeps;
    /// its levy answers as its autonomy lets it. The realm's tax and levy follow its towns' shares.
    #[test]
    fn what_its_duchies_owe_shapes_the_realms_take() {
        let (mut st, k) = realm_where(1, |_, _| true);
        let dk = vassal_duchies(&st, k)[0];
        for d in st.duchies.values_mut() { d.autonomy = 0.0; d.charter = NONE; d.privileges = 0; }
        let towns = st.alive_towns_of(k);
        let n = towns.len() as f64;
        let mine = towns.iter().filter(|&&t| st.towns[t].duchy == Some(dk)).count() as f64;
        assert_eq!(st.owed(dk, k), (1.0, 1.0));
        let take = |st: &mut State| { st.realms[k].levy = 1000.0; st.limits_year(); (st.realms[k].tax_mult, st.realms[k].levy) };
        let (tax0, levy0) = take(&mut st);
        assert_eq!(levy0, 1000.0);
        { let d = st.duchies.get_mut(&dk).unwrap(); d.charter = k; d.privileges = crate::titles::EXEMPT | crate::titles::COURTS; }
        let owed = 1.0 - crate::titles::EXEMPT_TAX - crate::titles::COURTS_TAX;
        assert!((st.owed(dk, k).0 - owed).abs() < 1e-12 && st.owed(dk, k).1 == 1.0);
        let (tax1, levy1) = take(&mut st);
        assert!((tax1 / tax0 - (n - mine * (1.0 - owed)) / n).abs() < 1e-9, "the take fell from {tax0} to {tax1}");
        assert_eq!(levy1, 1000.0);
        // autonomy keeps back a share of both; a market charter alone owes the crown the same
        st.duchies.get_mut(&dk).unwrap().autonomy = 40.0;
        let (t, l) = st.owed(dk, k);
        assert!((t - (owed - AUTONOMY_TAX * 0.4)).abs() < 1e-12 && (l - (1.0 - AUTONOMY_LEVY * 0.4)).abs() < 1e-12);
        let (_, levy2) = take(&mut st);
        assert!((levy2 / 1000.0 - (n - mine * AUTONOMY_LEVY * 0.4) / n).abs() < 1e-9);
        { let d = st.duchies.get_mut(&dk).unwrap(); d.autonomy = 0.0; d.charter = NONE; d.privileges = crate::titles::MARKET; }
        assert_eq!(st.owed(dk, k), (1.0, 1.0));
        // the privileges of a charter are the holder's: a duchy the crown holds itself owes it in full
        let r = st.realms[k].ruler;
        { let d = st.duchies.get_mut(&dk).unwrap(); d.charter = k; d.privileges = crate::titles::EXEMPT; }
        st.hold_duchy(dk, r, crate::titles::G_CROWN, crate::titles::E_CROWN);
        assert_eq!(st.owed(dk, k), (1.0, 1.0));
    }

    /// A war to put a claimant on a throne is fought on a claim: the crown grants its claimant a claim on the crown it
    /// fights for, and the chronicle tells it (rules 42).
    #[test]
    fn a_war_for_a_throne_grants_its_claimant_a_claim() {
        let (mut st, a) = realm_where(0, |_, _| true);
        let b = (0..st.realms.len()).find(|&o| o != a && st.active(o) && st.crown_title(o).is_some()).expect("a second realm");
        let y = st.year;
        let claimant = st.make_character(a, y - 30, Some(false), NONE, NONE, NONE);
        st.chars[claimant].realm = a;
        let t = st.crown_title(b).unwrap();
        let n0 = st.log.len();
        st.start_war(a, b, ("claim".into(), None, false, claimant), false);
        let cl = st.claims_of(claimant).iter().copied().find(|c| c.title == t).expect("no claim granted");
        assert_eq!((cl.how, cl.strong, cl.since), (crate::claims::GRANT, false, y));
        assert!(st.log[n0..].iter().any(|e| e.2.contains("a claim on") && e.2.contains(&st.title_name(t))));
    }
}
