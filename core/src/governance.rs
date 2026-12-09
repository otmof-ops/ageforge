//! Rule and its costs (governance.py, and the realm's multipliers from dynasty.council): the ruler's legitimacy
//! and tyranny, the council's corruption, purges, risings and overthrows, lords of towns, and legacy from deeds.

use crate::people::*;
use crate::state::State;
use crate::tables::*;

const SEAT_NAMES: [&str; 6] = ["marshal", "steward", "spymaster", "mage", "loremaster", "admiral"];

fn clamp(v: f64) -> f64 { v.clamp(0.0, 100.0) }

/// How a ruler's temperament moves their tyranny each year, before their acts (`yearly_tyranny`).
fn tyranny_drip(c: &Character) -> f64 {
    let p = |t: &str| c.has_trait(t) as u8 as f64;
    0.5 * p("cruel") + 0.3 * p("paranoid") + 0.2 * p("wrathful") - 0.4 * p("kind") - 0.2 * p("calm")
}

/// A ruler's tyranny a year on, before this year's acts: what is kept of it, and the drip of their temperament.
pub fn yearly_tyranny(tyr: f64, drip: f64) -> f64 { clamp(tyr * TYR_DECAY + drip) }

// Tyranny as a record of acts (rules 26, Design A's grievance ledger): what a ruler does, not only who they are.
// The weights are the census's (notes6/census.md, A3), set so that two heavy acts in a few years make 40 and three
// make a tyrant at 60, while a reign with no such act stays where temperament alone leaves it.
/// What a ruler's tyranny keeps of itself each year (was 0.985): a reign's acts fade slowly within it, and the
/// ledger starts again with the next ruler, who brings their own.
pub const TYR_DECAY: f64 = 0.99;
/// A ruler's acts add at most this much tyranny in one year (seizing the throne is not an act and is not counted).
pub const TYR_ACTS_CAP: f64 = 40.0;
/// Risings crushed add at most this much in one year, inside the acts' cap: the bound on the loop from tyranny to
/// the people's mood to risings and back.
pub const TYR_RISINGS_CAP: f64 = 16.0;
/// Money taken without consent: a forced loan on the merchants and guilds, or the crown's bonds broken.
pub const ACT_FORCED_LOAN: f64 = 20.0;
pub const ACT_DEFAULT: f64 = 20.0;
/// Each step of a crisis surtax laid without counsel.
pub const ACT_SURTAX: f64 = 5.0;
/// Each duke stripped of a title after a failed faction.
pub const ACT_REVOCATION: f64 = 10.0;
/// The crown's authority raised over the great.
pub const ACT_CROWN_LAW: f64 = 12.0;
/// A rising of the common folk crushed by the crown's host, its leader hanged.
pub const ACT_RISING_CRUSHED: f64 = 8.0;
/// A plotter or a faction's leader put to death (were 5 and 6).
pub const ACT_EXECUTION: f64 = 20.0;
/// Up to here dread grows with tyranny; past it fear is fear (`opinion.rs` `dread`).
pub const DREAD_TYR_CAP: f64 = 40.0;

/// How a house founded on land says it began, in its origin (`House::origin`), after "founded in year Y by N": a
/// hero knighted for their deeds, a merchant who bought a lordship, anyone else granted a lordship or a duchy or heir to
/// one. The calibration book knows the houses by these words (`State::house_began`).
pub const KNIGHTED_ORIGIN: &str = ", knighted for their deeds and granted the ";
pub const BOUGHT_ORIGIN: &str = ", who bought the ";
pub const LANDED_ORIGIN: &str = ", granted the ";
pub const HEIR_ORIGIN: &str = ", heir to the ";

// Lordships that pass to heirs, and the land the crown gives again (rules 32, #74 steps 1 and 2). Until rules 32 a
// lordship died with its lord and only the council was granted one, so the bottom rung of the ladder was never family
// land, and a lord of no house founded none (`research/2026-12-09-lordships-and-houses/`).
/// The most lordships one person holds: the old cap, kept. A grant or a sale passes over anyone who holds this many, and
/// an heir who does leaves the lordship to the dead lord's next child.
pub const LORDSHIPS_MOST: usize = 3;
/// A hero this renowned may be granted a vacant lordship, knighted for their deeds: the renown the duchy rule asks of
/// one of no house (`titles.rs` `grant_duchies`).
pub const KNIGHT_RENOWN: f64 = 200.0;
/// What a lordship sells for, in years of what the crown takes from its town a year: in the fifteenth-century English
/// land market the price was twenty times the sworn yearly value (C. A. F. Meekings, in J. Ross on Hooton Pagnell).
pub const YEARS_PURCHASE: f64 = 20.0;
/// The prestige a title brings a house: a lordship, and a duchy (`titles.rs` `give_duchy`). A house founded on land
/// starts with it, and a house gains it again with each title granted or bought (an inheritance brings none).
pub const LORDSHIP_PRESTIGE: f64 = 10.0;
pub const DUCHY_PRESTIGE: f64 = 25.0;
/// A ruler of arbitrary temper takes a lordship without cause from a lord they hate (`opinion::RIVALS_BELOW` or
/// worse) on these odds a year (`revoke_year`).
pub const REVOKE_ODDS: f64 = 0.1;
/// What a lord and their kin remember of their land taken without cause, as a family's throne taken is remembered.
pub const LAND_TAKEN: f64 = -50.0;
/// How many ways a lordship changes hands (`ROUTES`).
pub const ROUTES_N: usize = 7;
/// The ways a lordship changes hands, counted in `State::lordship_routes`: granted for service, granted to a hero
/// knighted for their deeds, bought (by a merchant, or with a pirate's pardon), passed to an heir, fallen to the crown
/// (no heir who can hold it, the heir the crown itself, the lord gone to another realm or crowned), forfeit for treason,
/// and taken without cause.
pub const ROUTES: [&str; ROUTES_N] = ["granted", "knighted", "bought", "inherited", "escheated", "forfeit", "revoked"];
pub const GRANTED: usize = 0;
pub const KNIGHTED: usize = 1;
pub const BOUGHT: usize = 2;
pub const INHERITED: usize = 3;
pub const ESCHEATED: usize = 4;
pub const FORFEIT: usize = 5;
pub const REVOKED: usize = 6;

impl State {
    /// How far deeds are told (lineage.storytelling).
    fn storytelling(&self, c: usize) -> f64 {
        let cc = &self.chars[c];
        let y = self.year;
        let keeper = if cc.realm < self.realms.len() { self.realms[cc.realm].council[4] } else { NONE };
        let lore = cc.attr(5, y) + if keeper != NONE && self.chars[keeper].alive { self.chars[keeper].attr(5, y) } else { 5.0 };
        (lore / 20.0 * STORY[cc.people]).max(0.2)
    }

    /// Deeds become legacy only as far as they are told (lineage.gain_legacy).
    pub fn gain_legacy(&mut self, c: usize, kind: &str, renown: f64) {
        if renown <= 0.0 { return; }
        let kix = LEGACY_KINDS.iter().position(|x| *x == kind).unwrap();
        let pts = renown * self.storytelling(c);
        let lv = |p: f64| crate::power::level_of(p, &LEGACY_LEVELS);
        let cur = self.chars[c].legacy.iter().find(|x| x.0 == kix).map(|x| x.1).unwrap_or(0.0);
        let (before, after) = (lv(cur), lv(cur + pts));
        match self.chars[c].legacy.iter_mut().find(|x| x.0 == kix) { Some(x) => x.1 += pts, None => self.chars[c].legacy.push((kix, pts)) }
        if after > before && after >= 2 {
            let name = LEGACY_NAMES[kix];
            let text = format!("The songs of {} spread; theirs is now a legacy of {name} {}.", self.who(c), ROMAN[after as usize]);
            self.say("culture", text, after < 5);
        }
        let h = self.chars[c].house;
        if h != NONE {
            let share = if self.houses[h].track == kind { 0.5 } else { 0.2 };
            self.houses[h].legacy += pts * share;
        }
    }

    /// Renown, legacy and prestige for a ruler's great deed (statecraft.honour).
    pub fn honour(&mut self, r: usize, renown: f64, why: &'static str) {
        self.chars[r].renown += renown;
        self.gain_legacy(r, "ruler", renown * 0.5);
        let h = self.chars[r].house;
        if h != NONE { self.houses[h].prestige += renown * 0.5; }
        let d = &mut self.chars[r].deeds;
        match d.iter_mut().find(|x| x.0 == why) { Some(x) => x.1 += 1.0, None => d.push((why, 1.0)) }
    }

    /// The hand that rules for ruler `c` (rules 46): their regent while `c` is a crowned child and a living regent rules
    /// for them (`dynasty.rs` `regency`), otherwise `c`. The crown's acts under a regency are the regent's, and so is
    /// the tyranny they earn: the child is not called a tyrant for what was done in their name, and the regent is.
    /// Until rules 46 every act was charged to the crowned child, and eight worlds in twelve had a child ruler at 100.
    pub fn ruling_hand(&self, c: usize) -> usize {
        if c == NONE { return c; }
        let cc = &self.chars[c];
        let Some((k, _, None)) = cc.ruled else { return c };
        if k >= self.realms.len() || self.realms[k].ruler != c || cc.adult(self.year) { return c; }
        let reg = self.realms[k].regent;
        if reg != NONE && reg != c && self.chars[reg].alive { reg } else { c }
    }

    /// The tyranny realm `k` lives under, which its people, its great and its guilds answer: its ruler's, or the regent's
    /// while a regent rules for a child (`ruling_hand`). A harsh regency breeds risings and reform as a harsh reign does;
    /// what the people think of the child, and what the child is remembered as, stay the child's own.
    pub fn felt_tyranny(&self, k: usize) -> f64 {
        let r = self.realms[k].ruler;
        if r == NONE { 0.0 } else { self.chars[self.ruling_hand(r)].tyranny }
    }

    /// Whether the hand that rules for ruler `r` (`ruling_hand`) is of temper `t`, the temper a decision of the crown
    /// reads. An act charged to a crown as tyranny is decided on the temper of the hand that is charged for it (rules
    /// 46): the purge, the plotter spared, the forced loan and the land taken without cause (`purge_minded`,
    /// `dynasty::judge_of`, `stewardship::crisis_temper`, `arbitrary_hand`), a town burnt in war, a thief hanged by the
    /// watch and the reformers fought or yielded to. Until then a regent answered for what a child's cruelty chose.
    pub fn hand_has(&self, r: usize, t: &str) -> bool { r != NONE && self.chars[self.ruling_hand(r)].has_trait(t) }

    /// A crown's act adds to its tyranny, inside the year's cap (`TYR_ACTS_CAP`); `why` names it in the chronicle if
    /// it makes a tyrant. Under a regency it is the regent's (`ruling_hand`).
    pub fn add_tyranny(&mut self, c: usize, amount: f64, why: &str) {
        let c = self.ruling_hand(c);
        self.grow_tyranny(c, amount, why, false);
    }

    /// An act of a ruler's own hand adds to their own tyranny, whoever rules for them (rules 46): a working of ruin a
    /// crowned child casts on their own towns is the child's, not their regent's.
    pub fn own_tyranny(&mut self, c: usize, amount: f64, why: &str) { self.grow_tyranny(c, amount, why, false); }

    /// How much more a ruler's temper makes their new acts weigh (rules 26): double for a cruel ruler, and as much
    /// again for a paranoid one.
    pub fn tyrant_temper(&self, c: usize) -> f64 {
        let cc = &self.chars[c];
        1.0 + cc.has_trait("cruel") as u8 as f64 + cc.has_trait("paranoid") as u8 as f64
    }

    /// One of the acts the great remember against a crown (rules 26): its weight times the ruler's temper.
    pub fn tyrant_act(&mut self, c: usize, weight: f64, why: &str) {
        if c == NONE { return; }
        let c = self.ruling_hand(c);
        let w = weight * self.tyrant_temper(c);
        self.grow_tyranny(c, w, why, false);
    }

    /// A rising crushed by the crown's host: an act, and capped again on its own.
    pub fn rising_crushed(&mut self, c: usize) {
        if c == NONE { return; }
        let c = self.ruling_hand(c);
        let w = ACT_RISING_CRUSHED * self.tyrant_temper(c);
        self.grow_tyranny(c, w, "the risings put down in blood", true);
    }

    fn grow_tyranny(&mut self, c: usize, amount: f64, why: &str, rising: bool) {
        if c == NONE { return; }
        let mut amount = amount;
        if amount > 0.0 {
            // the year's ledger: what this person's acts have already added this year (`memory::Scratch`)
            let y = self.year;
            let led = &mut self.scratch.tyranny;
            led.retain(|e| e.1 == y);
            let i = match led.iter().position(|e| e.0 == c) { Some(i) => i, None => { led.push((c, y, 0.0, 0.0)); led.len() - 1 } };
            if rising { amount = amount.min(TYR_RISINGS_CAP - led[i].3).max(0.0); }
            amount = amount.min(TYR_ACTS_CAP - led[i].2).max(0.0);
            led[i].2 += amount;
            if rising { led[i].3 += amount; }
            if amount <= 0.0 { return; }
        }
        let before = self.chars[c].tyranny;
        self.chars[c].tyranny = clamp(before + amount);
        if before < 60.0 && self.chars[c].tyranny >= 60.0 {
            let w = if why.is_empty() { String::new() } else { format!(", after {why}") };
            let text = format!("{} is called a tyrant now{w}. Men lower their eyes when the crown rides by.", self.who(c));
            self.say("politics", text, false);
        }
    }

    fn official_target(&self, c: usize, skill: f64, ruler: usize) -> f64 {
        let cc = &self.chars[c];
        let p = |t: &str| cc.has_trait(t) as u8 as f64;
        let mut t = 45.0 + skill * 1.2 + 15.0 * p("honest") - 15.0 * p("greedy") - 10.0 * p("deceitful") + 5.0 * p("diligent") - 5.0 * p("lazy");
        if ruler != NONE { if let Some(l) = self.chars[ruler].legitimacy { t += (l - 50.0) / 5.0 - self.chars[ruler].tyranny / 10.0; } }
        t
    }

    /// The realm's multipliers from its marshal, steward and mage, and its ruler's temper.
    pub fn council_effects(&mut self) {
        let y = self.year;
        for k in 0..self.realms.len() {
            if !self.active(k) { continue; }
            let r = self.realms[k].ruler;
            let [m, s, _, mg, _, _] = self.realms[k].council;
            let rc = &self.chars[r];
            let battle = (1.0 + ((if m != NONE { self.chars[m].attr(1, y) } else { 0.0 }) + rc.attr(1, y) * 0.5) / 60.0) * self.realms[k].modv("martial", y);
            let growth = 1.0 + ((if s != NONE { self.chars[s].attr(2, y) } else { 0.0 }) + rc.attr(2, y) * 0.5) / 80.0;
            let tier = if mg != NONE { self.tier(&self.chars[mg]).max(0) } else { 0 };
            let p = |t: &str| rc.has_trait(t) as u8 as f64;
            let aggr = (1.0 + 0.5 * p("ambitious") + 0.5 * p("wrathful") + 0.3 * p("cruel") - 0.4 * p("content") - 0.3 * p("calm") - 0.3 * p("kind")).max(0.2);
            let realm = &mut self.realms[k];
            realm.battle_mult = battle;
            realm.growth_mult = growth;
            let sh_tier: i64 = self.strongholds.iter().filter(|s| s.alive && s.realm == k).map(|s| (s.total_defense() / 50.0) as i64).sum();
            realm.realm_tier = tier + sh_tier;
            realm.aggr = aggr;
        }
    }

    pub fn govern_year(&mut self) {
        let y = self.year;
        for k in 0..self.realms.len() {
            if !self.active(k) { continue; }
            let r = self.realms[k].ruler;
            if self.chars[r].legitimacy.is_none() { self.chars[r].legitimacy = Some(50.0); }
            let rc = &self.chars[r];
            let reign = y - rc.ruled.map(|x| x.1).unwrap_or(y);
            let ruler_kind = LEGACY_KINDS.iter().position(|x| *x == "ruler").unwrap();
            let lvl = self.legacy_level(rc, ruler_kind) as f64;
            let p = |t: &str| rc.has_trait(t) as u8 as f64;
            let mut target = 50.0 + (rc.attr(0, y) + rc.attr(2, y) - 10.0) * 1.5 + lvl * 5.0 + (rc.renown / 80.0).min(15.0)
                + (reign as f64 / 5.0).min(15.0) - rc.tyranny / 2.0
                + (2.0 * (self.realms[k].taken as f64 - 2.0 * self.realms[k].lost as f64)).clamp(-20.0, 15.0)
                + 5.0 * p("honest") - 5.0 * p("deceitful") - 5.0 * p("greedy");
            if rc.house != NONE && self.houses[rc.house].track == "ruler" { target += 3.0 * lvl; }
            // the bearing of the Majesty path (`court::path_weights` sets a ruler of doubtful claim on it): until rules
            // 32 no rule read it
            target += crate::court::perk_value(rc, "legit");
            target += self.ruler_faith_legitimacy(k, r);
            let leg = rc.legitimacy.unwrap();
            // the temper that shows in the realm's rule is the ruling hand's: under a regency the child's tyranny only
            // fades, and the regent's moves with the regent's temper (below)
            let hand = self.ruling_hand(r);
            let tyr = yearly_tyranny(rc.tyranny, if hand == r { tyranny_drip(rc) } else { 0.0 });
            let (honest_or_diligent, cruel_paranoid) = (rc.has_trait("honest") || rc.has_trait("diligent"), self.purge_minded(r));
            let undead = rc.undead;
            let rc = &mut self.chars[r];
            rc.legitimacy = Some(clamp(leg + 0.1 * (target - leg)));
            rc.tyranny = clamp(tyr);
            // a regent who wears no crown of their own has no reign to fade their tyranny in: it fades here while they rule
            if hand != r && !matches!(self.chars[hand].ruled, Some((_, _, None))) {
                let drip = tyranny_drip(&self.chars[hand]);
                self.chars[hand].tyranny = yearly_tyranny(self.chars[hand].tyranny, drip);
            }
            if !undead { let l = self.chars[r].legitimacy.unwrap(); self.gain_legacy(r, "ruler", 2.0 + l / 25.0); }
            // the council: low legitimacy is corruption
            let mut corrupt = vec![];
            for seat in 0..6 {
                let c = self.realms[k].council[seat];
                if c == NONE || !self.chars[c].alive { continue; }
                let cc = &self.chars[c];
                let skill = match seat { 0 => cc.attr(1, y), 1 => cc.attr(2, y), 2 => cc.attr(3, y), 3 => self.tier(cc).max(0) as f64 * 2.0,
                                         4 => cc.attr(5, y), _ => cc.skills[crate::power::skill_ix("Seamanship")] / 6.0 };
                let tgt = self.official_target(c, skill, r);
                if self.chars[c].legitimacy.is_none() { let n = self.rng.normal(0.0, 8.0); self.chars[c].legitimacy = Some(clamp(tgt + n)); }
                let was = self.chars[c].legitimacy.unwrap() < 30.0;
                let n = self.rng.normal(0.0, 2.0);
                let l = self.chars[c].legitimacy.unwrap();
                self.chars[c].legitimacy = Some(clamp(l + 0.1 * (tgt - l) + n));
                if self.chars[c].legitimacy.unwrap() < 30.0 {
                    corrupt.push(seat);
                    if !was {
                        let text = format!("{}, {} of {}, has grown corrupt; coin goes missing from the treasury.", self.who(c), SEAT_NAMES[seat], self.realms[k].name);
                        self.say("politics", text, true);
                    }
                    if self.chars[r].legitimacy.unwrap() >= 60.0 && honest_or_diligent && self.rng.random() < 0.3 {
                        self.chars[c].disgraced_until = y + 25;
                        self.realms[k].council[seat] = NONE;
                        let text = format!("{} strips {} of the office of {} for corruption.", self.who(r), self.chars[c].name, SEAT_NAMES[seat]);
                        self.say("politics", text, false);
                    }
                }
            }
            let rl = self.chars[r].legitimacy.unwrap();
            let corruption = ((50.0 - rl) / 50.0).max(0.0) + 0.1 * corrupt.len() as f64;
            let realm = &mut self.realms[k];
            realm.corruption = corruption.min(1.0);
            realm.growth_mult *= 1.0 - 0.15 * realm.corruption;
            if corrupt.contains(&0) { realm.battle_mult *= 0.9; }
            if corrupt.contains(&3) { realm.realm_tier = (realm.realm_tier - 1).max(0); }
            realm.corrupt_seats = corrupt;
            let cor = realm.corruption;
            for t in self.alive_towns_of(k) { self.towns[t].wealth *= 1.0 - 0.03 * cor; }
            if cruel_paranoid && self.rng.random() < 0.04 { self.purge(k, r); }
            if !self.chars[r].alive { continue; }
            if self.rng.random() < 0.004 * self.felt_tyranny(k) / 10.0 { self.rising_against(k, r); }
            let rl = self.chars[r].legitimacy.unwrap();
            if rl < 25.0 && self.rng.random() < 0.03 * (30.0 - rl) / 30.0 { self.overthrow(k, r); }
        }
        self.lords_year();
    }

    /// Whether the crown of ruler `r` is minded to purge its court: the hand that rules (`ruling_hand`) both cruel and
    /// paranoid. Until rules 46 the crowned child's own temper decided under a regency, and the regent was charged.
    pub fn purge_minded(&self, r: usize) -> bool {
        let c = &self.chars[self.ruling_hand(r)];
        c.has_trait("cruel") && c.has_trait("paranoid")
    }

    fn purge(&mut self, k: usize, r: usize) {
        // the hand that rules purges (rules 46), sparing the crown's house and its own, and never itself: until rules 46 a
        // regent of another house than the crown's could be dragged out in a purge charged to them
        let h = self.ruling_hand(r);
        let (rh, hh) = (self.chars[r].house, self.chars[h].house);
        let victims: Vec<usize> = self.adults_of(k, NONE).into_iter()
            .filter(|&c| c != r && c != h && self.chars[c].house != NONE && !self.chars[c].undead && self.chars[c].house != rh && self.chars[c].house != hh).collect();
        if victims.is_empty() { return; }
        let v = victims[self.rng.integers(0, victims.len() as i64) as usize];
        // the strong are not always dragged out (`fates`)
        if self.come_for(v, k, false) != crate::fates::Fate::Dies { self.add_tyranny(h, 8.0, "the purges"); self.realms[k].fear_until = self.year + 10; return; }
        let text = format!("{} purges the court: {} is dragged out and put to death.", self.who(h), self.who(v));
        self.say("politics", text, false);
        self.remember_kin(v, h, "purged my kin", -60.0);
        self.reluct(h, "execute", "the purges");
        let by = if h == r { format!("{} {}", self.chars[r].name, self.chars[r].regnal.clone().unwrap_or_default()) }
                 else { format!("{}, regent of {}", self.chars[h].name, self.realms[k].name) };
        let why = format!("was put to death in the purges of {by}");
        // a traitor's lands go to the crown, not to their heir
        self.forfeit(v, "treason");
        self.kill_by(v, why, true, h);
        self.add_tyranny(h, 8.0, "the purges");
        self.realms[k].fear_until = self.year + 10;
    }

    fn rising_against(&mut self, k: usize, r: usize) {
        let towns = self.alive_towns_of(k);
        if towns.is_empty() { return; }
        let t = towns[self.rng.integers(0, towns.len() as i64) as usize];
        let s = &mut self.towns[t];
        s.pop *= 0.8;
        s.walls = s.walls.saturating_sub(1);
        s.wealth *= 0.6;
        let l = self.chars[r].legitimacy.unwrap_or(50.0);
        self.chars[r].legitimacy = Some(clamp(l - 4.0));
        let text = format!("The common folk of {} rise against {}; the rising is put down in blood.", self.towns[t].name, self.who(r));
        let minor = self.felt_tyranny(k) < 50.0;
        self.say("people", text, minor);
        self.add_tyranny(r, 3.0, "the risings");
    }

    fn overthrow(&mut self, k: usize, r: usize) {
        let cands: Vec<usize> = self.pool_of(k).into_iter().filter(|&c| c != r).collect();
        if cands.is_empty() { return; }
        let mut best = (f64::MIN, NONE);
        for c in cands { let s = self.claim_of(c) + self.chars[c].legitimacy.unwrap_or(50.0) / 10.0; if s > best.0 { best = (s, c); } }
        let rival = best.1;
        let why = if self.chars[r].tyranny >= 50.0 { "tyranny" } else { "corruption" };
        let text = format!("**The realm rises.** {} will no longer suffer the {why} of {}; the great lords raise the banner of {}.", self.realms[k].name, self.who(r), self.who(rival));
        self.say("politics", text, false);
        let win = self.civil_war_of(k, r, rival);
        if win == rival {
            if self.chars[r].alive && self.come_for(r, k, true) == crate::fates::Fate::Dies { self.kill_by(r, format!("was overthrown for {why}"), true, NONE); }
            self.end_reign(k, &format!("overthrown for {why}"));
            self.crown(k, rival, &format!("overthrowing a ruler hated for {why}"));
        } else {
            self.add_tyranny(r, 10.0, "crushing the rising");
            let l = self.chars[r].legitimacy.unwrap_or(50.0);
            self.chars[r].legitimacy = Some(clamp(l + 10.0));
        }
    }

    /// Person `c` comes to hold the lordship of town `s`, by `route` (`GRANTED`, `KNIGHTED`, `BOUGHT` or `INHERITED`),
    /// counted in `lordship_routes`; `why`, when given, is told. One of no house founds one named for the seat, and a
    /// house gains the title's prestige (`hold_land`).
    pub fn grant_lordship(&mut self, c: usize, s: usize, why: &str, route: usize) {
        if self.towns[s].lord != NONE { return; }
        self.towns[s].lord = c;
        self.chars[c].lordships.push(s);
        self.lordship_routes[route] += 1;
        let title = format!("{} of {}", if self.chars[c].female { "Lady" } else { "Lord" }, self.towns[s].name);
        self.chars[c].titles.push(format!("{title} from year {}", self.year));
        if self.chars[c].legitimacy.is_none() {
            let cc = &self.chars[c];
            self.chars[c].legitimacy = Some(clamp(55.0 + 10.0 * cc.has_trait("honest") as u8 as f64 - 10.0 * cc.has_trait("greedy") as u8 as f64));
        }
        if !why.is_empty() { let text = format!("{} is made {title}{why}.", self.who(c)); self.say("politics", text, true); }
        let place = self.towns[s].name.clone();
        self.hold_land(c, &place, false, route);
    }

    pub fn lose_lordship(&mut self, s: usize) {
        let c = self.towns[s].lord;
        if c == NONE { return; }
        self.chars[c].lordships.retain(|&x| x != s);
        self.towns[s].lord = NONE;
    }

    /// Person `c` comes to hold land, a lordship or a duchy (`duchy`) whose seat is `place`, by `route` (#74 step 2).
    /// One of no house founds a house named for the seat (`landed_house`), with the title's prestige. A house of their
    /// own gains the title's prestige when it was granted or bought (not inherited), and holds land from this year if it
    /// never has (`House::landed`).
    pub fn hold_land(&mut self, c: usize, place: &str, duchy: bool, route: usize) {
        let worth = if duchy { DUCHY_PRESTIGE } else { LORDSHIP_PRESTIGE };
        let h = self.chars[c].house;
        if h == NONE {
            let how = match route { KNIGHTED => KNIGHTED_ORIGIN, BOUGHT => BOUGHT_ORIGIN, INHERITED => HEIR_ORIGIN, _ => LANDED_ORIGIN };
            let title = format!("{how}{} of {place}", if duchy { "duchy" } else { "lordship" });
            self.landed_house(c, place, &title, worth);
            return;
        }
        if route != INHERITED { self.houses[h].prestige += worth; }
        if self.houses[h].landed.is_none() { self.houses[h].landed = Some(self.year); }
    }

    /// A house for someone of no house who comes to hold land (#74 step 2): named for their seat under their people's
    /// style (`HOUSE_STYLE`), or for themselves of it when another house already bears that name. Its origin says how it
    /// began (`title`, after "founded in year Y by N"), its first prestige is the title's, it is landed from this year, and
    /// the founder's family of no house take its name with them: a spouse, and the children and theirs, so those born
    /// before the grant are of the house as those born after it are. Draws only what `new_house` does.
    pub fn landed_house(&mut self, c: usize, place: &str, title: &str, prestige: f64) -> usize {
        let (f, y) = (self.chars[c].people, self.year);
        let own = self.chars[c].name.clone();
        let taken = |st: &State, n: &str| { let full = HOUSE_STYLE[f].replace("{}", n); st.houses.iter().any(|h| h.name == full) };
        let mut name = place.to_string();
        if taken(self, &name) { name = format!("{own} of {place}"); }
        let mut n = 2;
        while taken(self, &name) { name = format!("{own} of {place} {}", roman(n)); n += 1; }
        let h = self.new_house(c, Some(name));
        let hs = &mut self.houses[h];
        hs.origin = format!("founded in year {y} by {own}{title}");
        hs.prestige = prestige;
        hs.landed = Some(y);
        let mut kin: Vec<usize> = vec![];
        let sp = self.chars[c].spouse;
        if sp != NONE && self.chars[sp].alive && self.chars[sp].house == NONE { kin.push(sp); }
        let mut next: Vec<usize> = self.chars[c].children.clone();
        while let Some(x) = next.pop() {
            // a child of another house stays in it, and so do their children
            if self.chars[x].house != NONE { continue; }
            if self.chars[x].alive { kin.push(x); }
            next.extend(self.chars[x].children.iter().copied());
        }
        for x in kin { self.chars[x].house = h; }
        let text = format!("{} founds {}, named for {place}.", self.who(c), self.houses[h].name);
        self.say("politics", text, true);
        h
    }

    /// Who takes a dead lord's lordship of town `s` (#74 step 1), by the law of the duchy the town lies in (rules 42,
    /// #76 phase 1, `titles::heir_by_law`): by primogeniture their line of descent, sons before daughters (a grandchild
    /// through a child who died before them), then their brothers' and sisters' lines; under a partible law the son who
    /// holds the fewest lordships, so the sons share them (gavelkind); by seniority, tanistry or election a member of
    /// their house. Where women do not inherit, no daughter and no one through one. Failing all of these, the eldest of
    /// their house (the nearest heir of the blood the house keeps). Each alive in the town's realm, holding fewer than
    /// `LORDSHIPS_MOST`, and not its ruler (land that falls to the crown is the crown's to give again). A spouse inherits
    /// nothing (until rules 42 a childless lord's widow or widower did). NONE when there is none. Reads the world and draws
    /// nothing.
    pub fn lord_heir(&self, c: usize, s: usize) -> usize {
        let k = self.towns[s].realm;
        let ruler = if k < self.realms.len() { self.realms[k].ruler } else { NONE };
        let can = |x: usize| x != NONE && x != c && x != ruler && self.chars.has(x) && self.chars[x].alive && self.chars[x].realm == k && self.chars[x].lordships.len() < LORDSHIPS_MOST;
        let (law, women) = self.towns[s].duchy.and_then(|dk| self.duchies.get(&dk)).map(|d| (d.law, d.women)).unwrap_or(("primogeniture", true));
        if law == "partible" {
            let p = self.chars[c].people;
            let son = self.chars[c].children.iter().copied().filter(|&x| self.chars.has(x) && !self.chars[x].female && self.chars[x].people == p && can(x))
                .min_by_key(|&x| (self.chars[x].lordships.len(), self.chars[x].born, x));
            if let Some(x) = son { return x; }
        }
        let got = self.heir_by_law(c, law, women, &can);
        if got != NONE { return got; }
        let (h, y) = (self.chars[c].house, self.year);
        if h == NONE { return NONE; }
        self.living.iter().copied().filter(|&x| self.chars[x].house == h && self.chars[x].adult(y) && (women || !self.chars[x].female) && can(x))
            .min_by_key(|&x| (self.chars[x].born, x)).unwrap_or(NONE)
    }

    /// A dead lord's lordship of town `s` passes to their heir (`lord_heir`), as the counts' honours passed to their sons
    /// by the late ninth century; with none who can hold it, it falls to the crown (escheat), which grants it again.
    fn lordship_falls_in(&mut self, s: usize, c: usize) {
        self.lose_lordship(s);
        let heir = self.lord_heir(c, s);
        let (tn, dead) = (self.towns[s].name.clone(), self.chars[c].name.clone());
        if heir == NONE {
            self.lordship_routes[ESCHEATED] += 1;
            let text = format!("The lordship of {tn} falls to the crown on the death of {}.", self.who(c));
            self.say("politics", text, true);
            return;
        }
        self.life(heir, "politics", format!("Inherits the lordship of {tn} from {dead}."));
        self.grant_lordship(heir, s, "", INHERITED);
    }

    /// A traitor's lands are forfeit to the crown (#74 step 1): every lordship person `c` holds falls vacant for the
    /// crown to grant again, and their heir has none of it. `why` says what they did. Draws nothing.
    pub fn forfeit(&mut self, c: usize, why: &str) {
        let held: Vec<usize> = self.chars[c].lordships.iter().copied().filter(|&t| t < self.towns.len() && self.towns[t].lord == c).collect();
        self.chars[c].lordships.clear();
        if held.is_empty() { return; }
        for &t in &held { self.towns[t].lord = NONE; }
        self.lordship_routes[FORFEIT] += held.len() as u64;
        let names: Vec<String> = held.iter().map(|&t| self.towns[t].name.clone()).collect();
        let text = format!("The lands of {} are forfeit to the crown for {why}: {}.", self.who(c), crate::prose::list(&names));
        self.say("politics", text, true);
    }

    /// What a hero is knighted for, told with the grant: the greatest beast they slew (by the renown its kind brings,
    /// then its strength), else the deed they are best known for. Reads the world and draws nothing.
    fn knighted_for(&self, h: usize) -> String {
        let worth = |kind: &str| MONSTER.iter().find(|x| x.0 == kind).map(|x| x.7).unwrap_or(10.0);
        let slain = self.monsters.iter().filter(|m| m.slain_by == h && !m.name.is_empty())
            .max_by(|a, b| worth(a.kind).total_cmp(&worth(b.kind)).then(a.base.total_cmp(&b.base)));
        if let Some(m) = slain { return format!("for service against {}", m.name); }
        let cc = &self.chars[h];
        let best = cc.deeds.iter().filter(|d| !matches!(d.0, "rest" | "train")).max_by(|a, b| a.1.total_cmp(&b.1)).map(|d| d.0).unwrap_or("");
        let realm = if cc.realm < self.realms.len() { self.realms[cc.realm].name.clone() } else { "the realm".into() };
        match best {
            "war" => format!("for service in the wars of {realm}"),
            "guard" => match cc.home { t if t < self.towns.len() => format!("for keeping watch over {}", self.towns[t].name), _ => "for keeping watch over the realm".into() },
            "delve" => "for what they brought up out of the deep places".into(),
            "study" => "for their learning".into(),
            "rite" => "for speaking a World Rite".into(),
            "calamity" => "for standing against a calamity".into(),
            _ => "for their deeds".into(),
        }
    }

    /// A ruler of arbitrary temper (cruel, greedy, paranoid or arbitrary, and neither just nor honest) may take a
    /// lordship without cause from the lord of another house they hate most, if they hate one at `opinion::RIVALS_BELOW`
    /// or worse: on `REVOKE_ODDS` a year. It is an act against the great (`ACT_REVOCATION`, weighed by the ruler's
    /// temper), and the lord and their kin remember it (`LAND_TAKEN`). Disseisin without judgment is what Magna Carta's
    /// clause 39 forbade (1215), and Richard II's seizure of the Lancastrian inheritance in 1399 cost him his crown.
    fn revoke_year(&mut self, k: usize) {
        let r = self.realms[k].ruler;
        let Some(h) = self.arbitrary_hand(r) else { return };
        // the crown's house and the hand's own are spared
        let (rh, hh) = (self.chars[r].house, self.chars[h].house);
        let mut worst = (crate::opinion::RIVALS_BELOW, NONE);
        for t in self.alive_towns_of(k) {
            let l = self.towns[t].lord;
            if l == NONE || l == r || l == h || (rh != NONE && self.chars[l].house == rh) || (hh != NONE && self.chars[l].house == hh) { continue; }
            let op = self.opinion(h, l);
            if op <= worst.0 && (op < worst.0 || worst.1 == NONE) { worst = (op, l); }
        }
        let lord = worst.1;
        if lord == NONE || self.rng.random() >= REVOKE_ODDS { return; }
        let held: Vec<usize> = self.chars[lord].lordships.iter().copied().filter(|&t| t < self.towns.len() && self.towns[t].realm == k && self.towns[t].lord == lord).collect();
        let Some(&s) = held.iter().max_by(|&&a, &&b| self.towns[a].pop.total_cmp(&self.towns[b].pop)) else { return };
        self.lose_lordship(s);
        self.lordship_routes[REVOKED] += 1;
        // land taken without judgment is still theirs by right: a strong claim on it (rules 42, #74 step 3)
        let y = self.year;
        self.add_claim(lord, crate::claims::Claim { title: crate::claims::Title::Lordship(s), strong: true, how: crate::claims::HOLDING, via: 0, gen: 0, since: y });
        let text = format!("**Land taken.** {} takes the lordship of {} from {} without judgment or cause.", self.who(h), self.towns[s].name, self.who(lord));
        self.say("politics", text, false);
        self.remember(lord, h, "took my family's land", LAND_TAKEN, 0.5);
        self.remember_kin(lord, h, "took my family's land", LAND_TAKEN);
        self.tyrant_act(h, ACT_REVOCATION, "taking land from the great without cause");
    }

    /// Who would take land without cause for ruler `r` (`revoke_year`): the hand that rules (`ruling_hand`), when grown and
    /// of arbitrary temper (cruel, greedy, paranoid or arbitrary, and neither just nor honest). A child with no regent
    /// takes none; under a regency it is the regent's temper, as the act is the regent's (rules 46).
    pub fn arbitrary_hand(&self, r: usize) -> Option<usize> {
        let h = self.ruling_hand(r);
        let hc = &self.chars[h];
        let arbitrary = ["cruel", "greedy", "paranoid", "arbitrary"].iter().any(|t| hc.has_trait(t)) && !["just", "honest"].iter().any(|t| hc.has_trait(t));
        (arbitrary && hc.adult(self.year)).then_some(h)
    }

    /// The lords of towns (#74 steps 1 and 2): a dead lord's lordship passes to their heir or falls to the crown, a lord
    /// gone to another realm loses theirs, and each lord's standing moves the town's growth. Then each realm's crown may
    /// take land without cause (`revoke_year`) and gives one vacant lordship a year on 30% odds: sold to the realm's
    /// richest merchant when the crown is in need (it owes more than its lenders will carry, as when it forces loans) or
    /// its ruler is greedy (or no one deserves it), at `YEARS_PURCHASE` years of what the crown takes from the town, as
    /// Richard I sold offices and honours for his crusade in 1189; otherwise granted to the most renowned of the
    /// deserving, the council and the realm's heroes of `KNIGHT_RENOWN`, a hero knighted for their deeds. No one is given
    /// more than `LORDSHIPS_MOST`.
    fn lords_year(&mut self) {
        let y = self.year;
        for s in 0..self.towns.len() {
            // a fallen town is no one's lordship, and takes up no place among its lord's
            if !self.towns[s].alive { self.lose_lordship(s); continue; }
            let c = self.towns[s].lord;
            if c != NONE && !self.chars[c].alive { self.lordship_falls_in(s, c); }
            else if c != NONE && self.chars[c].realm != self.towns[s].realm { self.lose_lordship(s); self.lordship_routes[ESCHEATED] += 1; }
            let c = self.towns[s].lord;
            if c == NONE { self.towns[s].lord_mod = 1.0; continue; }
            let r = self.realms[self.towns[s].realm].ruler;
            let tgt = self.official_target(c, self.chars[c].attr(2, y), r);
            let n = self.rng.normal(0.0, 2.0);
            let l = self.chars[c].legitimacy.unwrap_or(tgt);
            self.chars[c].legitimacy = Some(clamp(l + 0.1 * (tgt - l) + n));
            if self.chars[c].legitimacy.unwrap() < 30.0 { self.towns[s].wealth *= 0.95; self.towns[s].lord_mod = 0.9; }
            else { self.towns[s].lord_mod = 1.0 + (self.chars[c].attr(2, y) - 5.0) / 60.0; }
        }
        // the realms' renowned heroes and richest merchants, in one walk of the living
        let n = self.realms.len();
        let (mut heroes, mut rich): (Vec<Vec<usize>>, Vec<usize>) = (vec![vec![]; n], vec![NONE; n]);
        for &i in &self.living {
            let c = &self.chars[i];
            if !c.alive || c.realm >= n || !c.adult(y) || c.disgraced_until > y { continue; }
            if c.hero && !c.undead && c.renown >= KNIGHT_RENOWN { heroes[c.realm].push(i); }
            if c.profession == Some("merchant") && c.jailed_until <= y && (rich[c.realm] == NONE || c.gold > self.chars[rich[c.realm]].gold) { rich[c.realm] = i; }
        }
        for k in 0..n {
            if !self.active(k) { continue; }
            self.revoke_year(k);
            let vacant: Vec<usize> = self.alive_towns_of(k).into_iter().filter(|&s| self.towns[s].lord == NONE && !self.towns[s].capital).collect();
            if vacant.is_empty() || self.rng.random() > 0.3 { continue; }
            let s = *vacant.iter().max_by(|&&a, &&b| self.towns[a].pop.total_cmp(&self.towns[b].pop)).unwrap();
            let r = self.realms[k].ruler;
            let under = |st: &State, c: usize| st.chars[c].alive && st.chars[c].lordships.len() < LORDSHIPS_MOST;
            let mut deserving: Vec<usize> = self.realms[k].council.iter().copied().filter(|&c| c != NONE && under(self, c) && self.chars[c].disgraced_until <= y).collect();
            for &h in &heroes[k] { if h != r && under(self, h) && !deserving.contains(&h) { deserving.push(h); } }
            // the richest merchant buys, if they can pay twenty years of what the crown has of the town, from a crown in
            // need (owing more than its lenders will carry, or owing at all with no lenders) or with a greedy ruler
            let realm = &self.realms[k];
            let price = YEARS_PURCHASE * self.towns[s].income * realm.tax_now * realm.collect;
            let b = rich[k];
            let buyer = b != NONE && b != r && under(self, b) && price > 0.0 && self.chars[b].gold >= price;
            let need = match self.credit_line(k) { Some(line) => -realm.gold > line, None => realm.gold < 0.0 };
            if buyer && (need || self.chars[r].has_trait("greedy") || deserving.is_empty()) {
                self.sell_lordship(k, s, b, price);
                continue;
            }
            if deserving.is_empty() { continue; }
            let mut best = (f64::MIN, NONE);
            for c in deserving { let sc = self.chars[c].renown + self.rng.random() * 50.0; if sc > best.0 { best = (sc, c); } }
            let c = best.1;
            if self.chars[c].hero && self.chars[c].renown >= KNIGHT_RENOWN {
                // the grant is told first, then the house it founds; a hero who holds land already was knighted with it
                let title = if self.chars[c].female { "Lady" } else { "Lord" };
                let (tn, why) = (self.towns[s].name.clone(), self.knighted_for(c));
                let line = if self.chars[c].lordships.is_empty() {
                    self.life(c, "politics", format!("Is knighted for their deeds and made {title} of {tn}."));
                    format!("{}, knighted for their deeds, is made {title} of {tn} by grant of the crown {why}.", self.who(c))
                } else {
                    self.life(c, "politics", format!("Is made {title} of {tn} as well."));
                    format!("{} is made {title} of {tn} as well, by grant of the crown {why}.", self.who(c))
                };
                self.say("politics", line, true);
                self.grant_lordship(c, s, "", KNIGHTED);
            } else {
                self.grant_lordship(c, s, " by grant of the crown", GRANTED);
            }
        }
    }

    /// The realm's richest merchant `b` buys the lordship of town `s` from the crown of realm `k` for `price`: gold to the
    /// crown's purse, booked as a sale. A merchant house that gains land keeps its name and its past and is landed from
    /// now, which is told (#74 step 2); one of no house founds a house of land (`hold_land`).
    fn sell_lordship(&mut self, k: usize, s: usize, b: usize, price: f64) {
        self.chars[b].gold -= price;
        self.realms[k].gold += price;
        let (tn, bn) = (self.towns[s].name.clone(), self.chars[b].name.clone());
        self.books.push((k, "lordships sold", price, format!("the lordship of {tn} to {bn}"), b));
        let h = self.chars[b].house;
        let first_land = h != NONE && self.houses[h].merchant.0 > 0 && self.houses[h].landed.is_none();
        let gold = crate::economy::thousands(price);
        self.life(b, "economy", format!("Buys the lordship of {tn} from the crown for {gold} gold."));
        let (who, house) = (self.who(b), if h != NONE { self.houses[h].name.clone() } else { String::new() });
        let text = if first_land {
            let market = self.houses[h].merchant.1;
            let of = if market < self.towns.len() { format!(", merchants of {}", self.towns[market].name) } else { String::new() };
            format!("**{}{of}, are landed now.** {who} buys the lordship of {tn} from the crown for {gold} gold.", crate::prose::cap(&house))
        } else {
            format!("{who}, a merchant, buys the lordship of {tn} from the crown for {gold} gold.")
        };
        // the sale is told first, then the house it founds
        self.say("politics", text, !first_land);
        self.grant_lordship(b, s, "", BOUGHT);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn world(seed: u64, years: i64) -> State {
        let (s, i) = crate::engine::seed_state(seed);
        let mut st = State::new_world(120, 68, s, i);
        st.run_years(years);
        st
    }

    /// A living grown ruler with none of the traits that move tyranny, at tyranny 0, with the year's ledger empty.
    fn plain_ruler(st: &mut State) -> usize {
        let y = st.year;
        let k = (0..st.realms.len()).find(|&k| st.active(k) && st.chars[st.realms[k].ruler].alive && !st.chars[st.realms[k].ruler].undead
            && st.chars[st.realms[k].ruler].adult(y)).expect("a living ruler");
        let r = st.realms[k].ruler;
        set_temper(st, r, false, false);
        st.chars[r].tyranny = 0.0;
        st.scratch.tyranny.clear();
        r
    }

    fn set_temper(st: &mut State, c: usize, cruel: bool, paranoid: bool) {
        let ix = |t: &str| PERSONALITY.iter().position(|p| *p == t).unwrap();
        let drop = ["cruel", "paranoid", "wrathful", "kind", "calm"].map(ix);
        st.chars[c].personality.retain(|p| !drop.contains(p));
        if cruel { st.chars[c].personality.push(ix("cruel")); }
        if paranoid { st.chars[c].personality.push(ix("paranoid")); }
    }

    /// Realm of a plain ruler (`plain_ruler`) made a child of six, with an adult of the realm who wears no crown ruling
    /// for them as regent, of no particular temper and at tyranny 0: (realm, child, regent).
    fn regency(st: &mut State) -> (usize, usize, usize) {
        let y = st.year;
        let r = plain_ruler(st);
        let k = st.realm_ruled_by(r).expect("the ruler's realm");
        let reg = st.adults_of(k, NONE).into_iter().find(|&c| c != r && st.chars[c].alive && !st.chars[c].undead && st.chars[c].ruled.is_none()).expect("an adult to be regent");
        st.chars[r].born = y - 6;
        set_temper(st, reg, false, false);
        st.chars[reg].tyranny = 0.0;
        st.realms[k].regent = reg;
        (k, r, reg)
    }

    /// The acts of a crown under a regent are the regent's (rules 46): the regent's temper weighs them, the regent is
    /// called a tyrant for them and the child is not, and the realm lives under the regent's tyranny. Grown, the child
    /// answers for their own acts again. Until rules 46 a child of six could be called a tyrant for a regent's executions.
    #[test]
    fn a_regents_acts_are_the_regents_and_the_realm_feels_them() {
        let mut st = world(3, 30);
        let (k, child, reg) = regency(&mut st);
        assert_eq!(st.ruling_hand(child), reg);
        assert_eq!(st.ruling_hand(reg), reg, "the regent rules for themselves");
        set_temper(&mut st, child, true, true);
        set_temper(&mut st, reg, true, false);
        st.year += 1;
        st.tyrant_act(child, ACT_FORCED_LOAN, "the forced loans");
        assert_eq!(st.chars[reg].tyranny, 40.0, "the act weighs as the cruel regent's, double");
        assert_eq!(st.chars[child].tyranny, 0.0, "nothing lands on the child");
        assert_eq!(st.felt_tyranny(k), 40.0, "the realm lives under the regent's tyranny");
        st.year += 1;
        let n = st.log.len();
        st.add_tyranny(child, ACT_EXECUTION, "the executions");
        st.rising_crushed(child);
        assert_eq!(st.chars[reg].tyranny, 76.0);
        assert_eq!(st.chars[child].tyranny, 0.0);
        let told: Vec<&str> = st.log[n..].iter().map(|e| e.2.as_str()).filter(|t| t.contains("is called a tyrant now")).collect();
        assert_eq!(told.len(), 1, "{told:?}");
        assert!(told[0].starts_with(&st.who(reg)), "the regent is the tyrant: {}", told[0]);
        // the regent dead, no hand rules for the child but their own
        st.chars[reg].alive = false;
        assert_eq!(st.ruling_hand(child), child);
        assert_eq!(st.felt_tyranny(k), 0.0);
        st.chars[reg].alive = true;
        // grown, the ruler answers for their own acts and the realm lives under their tyranny
        st.chars[child].born = st.year - ADULT[st.chars[child].people] as i64 - 5;
        assert_eq!(st.ruling_hand(child), child);
        st.year += 1;
        st.tyrant_act(child, ACT_SURTAX, "the new taxes");
        assert_eq!(st.chars[child].tyranny, 15.0, "cruel and paranoid, three times the weight");
        assert_eq!(st.chars[reg].tyranny, 76.0);
        assert_eq!(st.felt_tyranny(k), 15.0);
    }

    /// Under a regency the child's temper does not rule (rules 46): the child's tyranny only fades, and the regent's moves
    /// with the regent's temper, as a ruler's does with their own.
    #[test]
    fn under_a_regency_the_regents_temper_moves_tyranny() {
        let mut st = world(4, 30);
        let (_, child, reg) = regency(&mut st);
        set_temper(&mut st, child, true, false);
        set_temper(&mut st, reg, true, false);
        st.chars[child].tyranny = 30.0;
        st.chars[reg].tyranny = 30.0;
        st.govern_year();
        assert_eq!(st.chars[child].tyranny, 30.0 * TYR_DECAY, "the child's tyranny only fades");
        // the cruel regent's drip (+0.5), and any rising this year, which is the regent's too
        assert!(st.chars[reg].tyranny >= 30.0 * TYR_DECAY + 0.5 - 1e-9, "the regent's tyranny is {}", st.chars[reg].tyranny);
    }

    /// Person `c` given exactly these of the tempers the crown's decisions read, and none of the others.
    fn tempers(st: &mut State, c: usize, these: &[&str]) {
        let ix = |t: &str| PERSONALITY.iter().position(|p| *p == t).unwrap();
        let read = ["cruel", "paranoid", "wrathful", "kind", "calm", "compassionate", "forgiving", "greedy", "deceitful", "arbitrary", "honest", "just"].map(ix);
        st.chars[c].personality.retain(|p| !read.contains(p));
        for t in these { st.chars[c].personality.push(ix(t)); }
    }

    /// Under a regency the regent's temper decides the purge (rules 46), and the regent's purge takes neither the regent
    /// nor anyone of the crown's house or the regent's; what it does is told as the regent's and weighs on the regent.
    #[test]
    fn a_regents_temper_decides_the_purge_and_spares_the_regent() {
        let mut st = world(3, 30);
        let (k, child, reg) = regency(&mut st);
        tempers(&mut st, child, &[]);
        tempers(&mut st, reg, &["cruel", "paranoid"]);
        assert!(st.purge_minded(child), "a cruel and paranoid regent purges");
        tempers(&mut st, child, &["cruel", "paranoid"]);
        tempers(&mut st, reg, &["kind"]);
        assert!(!st.purge_minded(child), "a cruel and paranoid child does not, under a kind regent");
        assert!(st.houses.len() >= 3);
        // every other adult of the crown's house, the regent of another: before rules 46 the regent was the one victim
        st.chars[child].house = 0;
        st.chars[reg].house = 1;
        let others: Vec<usize> = st.adults_of(k, NONE).into_iter().filter(|&c| c != child && c != reg).collect();
        for &c in &others { st.chars[c].house = 0; }
        st.year += 1;
        let n = st.log.len();
        st.purge(k, child);
        assert!(st.chars[reg].alive && st.log.len() == n && st.chars[reg].tyranny == 0.0, "the regent's purge takes no one, and not the regent");
        // one adult of a third house: the purge is the regent's, told as theirs and weighing on them
        let v = others.iter().copied().find(|&c| !st.chars[c].undead).expect("another living adult of the realm");
        st.chars[v].house = 2;
        st.purge(k, child);
        assert!(st.chars[reg].alive);
        assert_eq!(st.chars[reg].tyranny, 8.0, "the purge weighs on the regent");
        assert_eq!(st.chars[child].tyranny, 0.0);
        if let Some(e) = st.log[n..].iter().find(|e| e.2.contains("purges the court")) { assert!(e.2.starts_with(&st.who(reg)), "{}", e.2); }
        // no regent: the crowned ruler's own temper and hand, as before
        st.realms[k].regent = NONE;
        st.chars[child].born = st.year - ADULT[st.chars[child].people] as i64 - 5;
        assert!(st.purge_minded(child));
    }

    /// A plotter found out is judged by the hand that rules (rules 46), on its temper; a regent found out plotting is
    /// judged by the crowned ruler's own temper, as a regent does not sit in judgment on themselves; with no regent the
    /// ruler judges as before.
    #[test]
    fn the_hand_that_rules_judges_a_plotter_but_not_itself() {
        let mut st = world(3, 30);
        let (k, child, reg) = regency(&mut st);
        tempers(&mut st, child, &["compassionate"]);
        tempers(&mut st, reg, &["cruel"]);
        let other = st.adults_of(k, NONE).into_iter().find(|&c| c != child && c != reg).expect("a plotter");
        assert_eq!(st.judge_of(child, other), reg);
        assert_eq!(st.spare_odds(st.judge_of(child, other)), 0.1, "the cruel regent seldom spares");
        assert_eq!(st.judge_of(child, reg), child, "the regent found out is judged on the child's temper");
        assert_eq!(st.spare_odds(st.judge_of(child, reg)), 0.85);
        // the regent put to death on the child's judgment: no regent lives to rule, so the act is the child's
        st.chars[reg].alive = false;
        st.year += 1;
        st.add_tyranny(st.judge_of(child, reg), ACT_EXECUTION, "the executions");
        assert_eq!(st.chars[child].tyranny, ACT_EXECUTION);
        st.chars[reg].alive = true;
        st.realms[k].regent = NONE;
        assert_eq!(st.judge_of(child, other), child, "no regent, the ruler judges");
    }

    /// In a crisis the hand that rules weighs honesty against venality (rules 46): under a regency the regent's temper
    /// decides the forced loan, not the crowned child's.
    #[test]
    fn a_regents_temper_decides_the_forced_loan() {
        let mut st = world(3, 30);
        let (k, child, reg) = regency(&mut st);
        tempers(&mut st, child, &["honest", "just"]);
        tempers(&mut st, reg, &["greedy", "deceitful", "cruel"]);
        assert_eq!(st.crisis_temper(child, 0.0), (0, 3), "the venal regent's");
        assert_eq!(st.crisis_temper(child, 12.0), (1, 3), "a good steward counts for honesty whoever rules");
        st.realms[k].regent = NONE;
        assert_eq!(st.crisis_temper(child, 0.0), (2, 0), "no regent: the child's own");
    }

    /// Land taken without cause is the hand's act on the hand's temper (rules 46): an arbitrary regent may take it in their
    /// ward's name, a child with no regent takes none, and a just regent none.
    #[test]
    fn a_regents_temper_decides_land_taken_without_cause() {
        let mut st = world(3, 30);
        let (k, child, reg) = regency(&mut st);
        tempers(&mut st, child, &[]);
        tempers(&mut st, reg, &["greedy"]);
        assert_eq!(st.arbitrary_hand(child), Some(reg));
        tempers(&mut st, reg, &["greedy", "just"]);
        assert_eq!(st.arbitrary_hand(child), None, "a just regent takes no land");
        tempers(&mut st, child, &["cruel"]);
        st.realms[k].regent = NONE;
        assert_eq!(st.arbitrary_hand(child), None, "a child with no regent takes none");
        st.chars[child].born = st.year - ADULT[st.chars[child].people] as i64 - 5;
        assert_eq!(st.arbitrary_hand(child), Some(child), "grown, their own temper");
    }

    /// The hand that is charged is the hand whose temper decides (rules 46): under a regency a town is burnt, a thief
    /// hanged and the reformers fought or yielded to on the regent's temper (`hand_has`), not the crowned child's; with
    /// no regent it is the ruler's own. An act of a ruler's own hand is their own whoever rules for them.
    #[test]
    fn the_hand_that_is_charged_is_the_hand_whose_temper_decides() {
        let mut st = world(3, 30);
        let (k, child, reg) = regency(&mut st);
        tempers(&mut st, child, &["cruel"]);
        tempers(&mut st, reg, &["kind"]);
        assert!(!st.hand_has(child, "cruel") && st.hand_has(child, "kind"), "the regent's temper, not the child's");
        assert!(!st.hand_has(NONE, "cruel"), "no ruler, no temper");
        // a working of ruin the child casts on their own towns is the child's own act
        st.year += 1;
        st.own_tyranny(child, 15.0, "laying waste to their own towns");
        assert_eq!((st.chars[child].tyranny, st.chars[reg].tyranny), (15.0, 0.0));
        // and what the crown does is the regent's
        st.add_tyranny(child, 4.0, "the burning of a town");
        assert_eq!((st.chars[child].tyranny, st.chars[reg].tyranny), (15.0, 4.0));
        st.realms[k].regent = NONE;
        assert!(st.hand_has(child, "cruel") && !st.hand_has(child, "kind"), "no regent: the child's own temper");
    }

    /// Each act weighs what the census set (A3), for a ruler of no particular temper, one act a year.
    #[test]
    fn each_act_weighs_its_weight() {
        let mut st = world(1, 20);
        let r = plain_ruler(&mut st);
        for (w, want) in [(ACT_FORCED_LOAN, 20.0), (ACT_DEFAULT, 20.0), (ACT_SURTAX, 5.0), (ACT_REVOCATION, 10.0), (ACT_CROWN_LAW, 12.0)] {
            assert_eq!(w, want);
            st.year += 1;
            st.chars[r].tyranny = 10.0;
            st.tyrant_act(r, w, "a test");
            assert_eq!(st.chars[r].tyranny, 10.0 + want, "an act of weight {want}");
        }
        assert_eq!(ACT_RISING_CRUSHED, 8.0);
        st.year += 1;
        st.chars[r].tyranny = 10.0;
        st.rising_crushed(r);
        assert_eq!(st.chars[r].tyranny, 18.0, "a rising crushed");
        // executions were +5 (a plotter) and +6 (a faction's leader): +20 now, the temper not counted
        assert_eq!(ACT_EXECUTION, 20.0);
        set_temper(&mut st, r, true, true);
        st.year += 1;
        st.chars[r].tyranny = 10.0;
        st.add_tyranny(r, ACT_EXECUTION, "the executions");
        assert_eq!(st.chars[r].tyranny, 30.0, "an execution, whatever the temper");
    }

    /// A cruel ruler's new acts count double, a paranoid one's double, one both cruel and paranoid's three times; the
    /// old acts (`add_tyranny`) are not multiplied.
    #[test]
    fn cruel_and_paranoid_rulers_acts_weigh_more() {
        let mut st = world(2, 20);
        let r = plain_ruler(&mut st);
        for (cruel, paranoid, mult) in [(false, false, 1.0), (true, false, 2.0), (false, true, 2.0), (true, true, 3.0)] {
            set_temper(&mut st, r, cruel, paranoid);
            assert_eq!(st.tyrant_temper(r), mult);
            st.year += 1;
            st.chars[r].tyranny = 0.0;
            st.tyrant_act(r, ACT_REVOCATION, "a test");
            assert_eq!(st.chars[r].tyranny, 10.0 * mult, "cruel {cruel}, paranoid {paranoid}");
            st.year += 1;
            st.chars[r].tyranny = 0.0;
            st.rising_crushed(r);
            assert_eq!(st.chars[r].tyranny, (8.0 * mult).min(TYR_RISINGS_CAP), "a rising, cruel {cruel}, paranoid {paranoid}");
            st.year += 1;
            st.chars[r].tyranny = 0.0;
            st.add_tyranny(r, 8.0, "the purges");
            assert_eq!(st.chars[r].tyranny, 8.0);
        }
    }

    /// Acts add at most 40 a year, risings crushed at most 16 of it; the next year the ledger is open again; a fall in
    /// tyranny is never capped.
    #[test]
    fn act_gain_capped_per_year() {
        let mut st = world(3, 20);
        let r = plain_ruler(&mut st);
        st.year += 1;
        st.tyrant_act(r, ACT_FORCED_LOAN, "the forced loans");
        st.tyrant_act(r, ACT_CROWN_LAW, "raising the crown over the great");
        assert_eq!(st.chars[r].tyranny, 32.0);
        st.tyrant_act(r, ACT_FORCED_LOAN, "the forced loans");
        assert_eq!(st.chars[r].tyranny, 40.0, "the third act is cut to the cap");
        st.add_tyranny(r, 8.0, "the purges");
        assert_eq!(st.chars[r].tyranny, 40.0, "old acts count against the cap too");
        st.add_tyranny(r, -5.0, "");
        assert_eq!(st.chars[r].tyranny, 35.0);
        st.year += 1;
        st.tyrant_act(r, ACT_SURTAX, "the new taxes");
        assert_eq!(st.chars[r].tyranny, 40.0, "a new year, a new ledger");
        // risings: 8 and 8, then nothing more that year, while other acts still fit under 40
        st.year += 1;
        st.chars[r].tyranny = 0.0;
        for _ in 0..3 { st.rising_crushed(r); }
        assert_eq!(st.chars[r].tyranny, 16.0);
        st.tyrant_act(r, ACT_FORCED_LOAN, "the forced loans");
        assert_eq!(st.chars[r].tyranny, 36.0);
        st.rising_crushed(r);
        assert_eq!(st.chars[r].tyranny, 36.0);
        // the ledger is the person's own: another ruler's acts are not counted against them
        st.year += 1;
        let o = (0..st.realms.len()).filter(|&k| st.active(k)).map(|k| st.realms[k].ruler).find(|&o| o != r && st.chars[o].alive).expect("a second ruler");
        set_temper(&mut st, o, false, false);
        st.chars[o].tyranny = 0.0;
        st.tyrant_act(r, ACT_FORCED_LOAN, "the forced loans");
        st.tyrant_act(r, ACT_FORCED_LOAN, "the forced loans");
        st.tyrant_act(o, ACT_FORCED_LOAN, "the forced loans");
        assert_eq!(st.chars[o].tyranny, 20.0);
    }

    /// Crossing 60 is told once, with the act that did it.
    #[test]
    fn acts_cross_sixty_and_announce_once() {
        let mut st = world(4, 20);
        let r = plain_ruler(&mut st);
        st.chars[r].tyranny = 45.0;
        st.year += 1;
        let n0 = st.log.len();
        st.tyrant_act(r, ACT_FORCED_LOAN, "the forced loans");
        st.tyrant_act(r, ACT_SURTAX, "the new taxes");
        let told: Vec<&str> = st.log[n0..].iter().map(|e| e.2.as_str()).filter(|t| t.contains("is called a tyrant now")).collect();
        assert_eq!(told.len(), 1, "{told:?}");
        assert!(told[0].contains("after the forced loans"), "{}", told[0]);
    }

    /// The yearly step keeps 99% (was 98.5%), and temperament alone, with no act, does not make a tyrant: a cruel and
    /// paranoid ruler stays under 25 after thirty years.
    #[test]
    fn decay_and_drip_alone() {
        assert_eq!(TYR_DECAY, 0.99);
        assert_eq!(yearly_tyranny(50.0, 0.0), 49.5);
        assert_eq!(yearly_tyranny(0.0, -0.4), 0.0);
        let mut t = 0.0;
        for _ in 0..30 { t = yearly_tyranny(t, 0.5 + 0.3); }
        assert!(t < 25.0 && t > 20.0, "{t}");
        // in the world: rulers of no temper at 5 are at 4.95 a year on, unless a rising was put down (+3)
        let mut st = world(5, 20);
        let rulers: Vec<usize> = (0..st.realms.len()).filter(|&k| st.active(k)).map(|k| st.realms[k].ruler).collect();
        for &r in &rulers { set_temper(&mut st, r, false, false); st.chars[r].tyranny = 5.0; st.chars[r].legitimacy = Some(70.0); }
        st.govern_year();
        let after: Vec<f64> = rulers.iter().filter(|&&r| st.chars[r].alive).map(|&r| st.chars[r].tyranny).collect();
        assert!(after.iter().filter(|&&t| t == 5.0 * 0.99).count() >= after.len() / 2, "{after:?}");
        assert!(after.iter().all(|&t| t == 5.0 * 0.99 || t == 5.0 * 0.99 + 3.0), "{after:?}");
    }

    // ------------------------------------------------------------ lordships (rules 32, #74 steps 1 and 2)

    /// The first standing town (not a seat) of an active realm whose living lord holds only it and is not the ruler, and
    /// whose heir (`lord_heir`) is someone or no one as `with_heir` asks: (realm, town, lord, heir).
    fn lordship(st: &State, with_heir: bool) -> (usize, usize, usize, usize) {
        (0..st.towns.len()).filter_map(|t| {
            let (tt, l) = (&st.towns[t], st.towns[t].lord);
            if !tt.alive || tt.capital || l == NONE || !st.active(tt.realm) || !st.chars[l].alive || st.chars[l].lordships.len() != 1 || st.realms[tt.realm].ruler == l { return None; }
            let heir = st.lord_heir(l, t);
            (with_heir == (heir != NONE)).then_some((tt.realm, t, l, heir))
        }).next().expect("such a lordship")
    }

    /// The first standing town (not a seat) of an active realm whose living lord holds only it and is not the ruler, and
    /// whose heir by the law of the town's duchy (`lord_heir`) is one of their children: (realm, town, lord, child).
    /// (Until rules 42 the heir was the eldest living child of their people, `heir_of`, whatever the law.)
    fn lordship_with_child(st: &State) -> (usize, usize, usize, usize) {
        (0..st.towns.len()).filter_map(|t| {
            let (tt, l) = (&st.towns[t], st.towns[t].lord);
            if !tt.alive || tt.capital || l == NONE || !st.active(tt.realm) || !st.chars[l].alive || st.chars[l].lordships.len() != 1 || st.realms[tt.realm].ruler == l { return None; }
            let kid = st.lord_heir(l, t);
            (kid != NONE && st.chars[l].children.contains(&kid)).then_some((tt.realm, t, l, kid))
        }).next().expect("a lord with a child to follow them")
    }

    /// The name house `h`, founded by `c` on the lordship of `tn`, should bear: the seat's, or the founder's of it when
    /// another house bore the seat's name already (a world may have had one before).
    fn seat_house(st: &State, h: usize, c: usize, tn: &str) -> String {
        let f = st.chars[c].people;
        let seat = HOUSE_STYLE[f].replace("{}", tn);
        if st.houses.iter().any(|x| x.id != h && x.name == seat) { HOUSE_STYLE[f].replace("{}", &format!("{} of {tn}", st.chars[c].name)) } else { seat }
    }

    /// An active realm with a standing town that is not its seat, made vacant: (realm, town).
    fn vacancy(st: &mut State) -> (usize, usize) {
        let k = (0..st.realms.len()).find(|&k| st.active(k) && st.alive_towns_of(k).iter().any(|&t| !st.towns[t].capital)).expect("a realm of two towns");
        (k, vacancy_of(st, k))
    }

    /// The greatest town of realm `k` that is not its seat, with every such town of the realm made vacant.
    fn vacancy_of(st: &mut State, k: usize) -> usize {
        for t in st.alive_towns_of(k) { if !st.towns[t].capital { st.lose_lordship(t); } }
        st.alive_towns_of(k).into_iter().filter(|&t| !st.towns[t].capital).max_by(|&a, &b| st.towns[a].pop.total_cmp(&st.towns[b].pop)).unwrap()
    }

    /// A grown living person of realm `k`, of no house, holding nothing, who is not its ruler.
    fn commoner(st: &State, k: usize) -> usize { commoner_but(st, k, &[]) }

    /// The same, other than any of `not`.
    fn commoner_but(st: &State, k: usize, not: &[usize]) -> usize {
        let y = st.year;
        st.living.iter().copied().find(|&c| { let cc = &st.chars[c]; cc.alive && cc.realm == k && cc.adult(y) && !cc.undead && cc.house == NONE && !not.contains(&c)
            && cc.lordships.is_empty() && cc.duchies.is_empty() && st.realms[k].ruler != c && cc.disgraced_until <= y && cc.jailed_until <= y }).expect("a commoner")
    }

    /// Runs the lords' year until `done`, at most a hundred times (the crown gives on 30% odds a year).
    fn until(st: &mut State, done: impl Fn(&State) -> bool) {
        for _ in 0..100 { if done(st) { return; } st.lords_year(); }
        assert!(done(st), "the lords' year never did it");
    }

    /// A dead lord's lordship goes to their heir, and is counted and written in the heir's titles.
    #[test]
    fn a_dead_lords_lordship_passes_to_their_heir() {
        let mut st = world(7, 80);
        let (_, s, lord, heir) = lordship_with_child(&st);
        let before = st.lordship_routes[INHERITED];
        st.kill(lord, "died of illness".into());
        st.lords_year();
        assert_eq!(st.towns[s].lord, heir);
        assert!(st.chars[heir].lordships.contains(&s));
        assert!(st.lordship_routes[INHERITED] > before);
        let tn = st.towns[s].name.clone();
        assert!(st.chars[heir].titles.iter().any(|t| t.ends_with(&format!("of {tn} from year {}", st.year))), "{:?}", st.chars[heir].titles);
        // the heir is of a house now: their own, or the one their family founded on the land
        assert_ne!(st.chars[heir].house, NONE);
    }

    /// A child who died before the lord leaves the land to their own child; with no line of descent a brother or a
    /// sister takes it; past the cap the next heir does. Where the law of the town's duchy lets no woman inherit, the
    /// brother takes it before the dead son's daughter (rules 42).
    #[test]
    fn the_heir_is_found_down_the_line_and_across_it() {
        let mut st = world(7, 80);
        let (k, s, lord, _) = lordship(&st, true);
        let y = st.year;
        // the town's duchy under primogeniture, daughters after sons (the land's law decides the heir since rules 42)
        let dk = st.towns[s].duchy.unwrap();
        { let d = st.duchies.get_mut(&dk).unwrap(); d.law = "primogeniture"; d.women = true; }
        // a lord with one son, dead, who left a daughter; and a brother
        let mum = st.make_character(k, y - 70, Some(true), NONE, NONE, NONE);
        let dad = st.make_character(k, y - 70, Some(false), NONE, NONE, NONE);
        let l2 = st.make_character(k, y - 50, Some(false), dad, mum, NONE);
        let brother = st.make_character(k, y - 48, Some(false), dad, mum, NONE);
        let son = st.make_character(k, y - 30, Some(false), l2, NONE, NONE);
        let grand = st.make_character(k, y - 5, Some(true), son, NONE, NONE);
        for &c in &[l2, brother, son, grand] { st.chars[c].realm = k; }
        st.chars[son].alive = false;
        st.chars[son].died = Some(y - 1);
        // the granddaughter is of her mother's house, so the house the grant founds does not take her in
        st.chars[grand].house = st.chars[lord].house.min(st.houses.len() - 1);
        st.lose_lordship(s);
        st.grant_lordship(l2, s, "", GRANTED);
        st.chars[l2].alive = false;
        assert_eq!(st.lord_heir(l2, s), grand, "the dead son's daughter");
        // where no woman inherits, her great-uncle does
        st.duchies.get_mut(&dk).unwrap().women = false;
        assert_eq!(st.lord_heir(l2, s), brother, "an agnatic law passed over a man for a woman");
        st.duchies.get_mut(&dk).unwrap().women = true;
        // past the cap she cannot take it, and the brother does
        st.chars[grand].lordships = vec![NONE - 1; LORDSHIPS_MOST];
        assert_eq!(st.lord_heir(l2, s), brother);
        st.chars[grand].lordships.clear();
        // the ruler takes nothing as a lord: land that falls to the crown is the crown's
        let r = st.realms[k].ruler;
        st.chars[grand].alive = false;
        st.realms[k].ruler = brother;
        assert_eq!(st.lord_heir(l2, s), NONE);
        st.realms[k].ruler = r;
    }

    /// With no one to hold it, a lordship falls to the crown, which is told; a traitor's lands are forfeit and their
    /// heir has none of them.
    #[test]
    fn without_an_heir_or_for_treason_the_land_goes_to_the_crown() {
        let mut st = world(7, 80);
        let (_, s, lord, _) = lordship(&st, false);
        let (tn, before) = (st.towns[s].name.clone(), st.lordship_routes[ESCHEATED]);
        st.kill(lord, "died of illness".into());
        let n0 = st.log.len();
        st.lords_year();
        assert!(st.lordship_routes[ESCHEATED] > before);
        assert!(st.log[n0..].iter().any(|e| e.2.contains(&format!("The lordship of {tn} falls to the crown on the death of"))));
        assert!(st.towns[s].lord != lord);
        // treason
        let (_, s, lord, heir) = lordship_with_child(&st);
        let (tn, before) = (st.towns[s].name.clone(), st.lordship_routes[FORFEIT]);
        let n0 = st.log.len();
        st.forfeit(lord, "treason");
        assert_eq!(st.towns[s].lord, NONE);
        assert!(st.chars[lord].lordships.is_empty());
        assert_eq!(st.lordship_routes[FORFEIT], before + 1);
        assert!(st.log[n0..].iter().any(|e| e.2.contains("are forfeit to the crown for treason") && e.2.contains(&tn)), "{:?}", &st.log[n0..]);
        st.kill(lord, "was put to death".into());
        st.lords_year();
        assert_ne!(st.towns[s].lord, heir, "the heir of a traitor inherits nothing");
        // a lord who takes a throne gives their land to the crown
        let (k, s, lord, _) = lordship(&st, true);
        st.end_reign(k, "deposed");
        st.crown(k, lord, "raised up when the line failed");
        assert!(st.chars[lord].lordships.is_empty());
        assert_eq!(st.towns[s].lord, NONE);
    }

    /// A ruler of arbitrary temper who hates a lord may take their land without cause: it is an act against the great,
    /// weighed by their temper, and the lord and their kin remember it.
    #[test]
    fn land_taken_without_cause_costs_the_crown() {
        let mut st = world(7, 80);
        let (k, s, lord, _) = lordship(&st, true);
        let r = st.realms[k].ruler;
        set_temper(&mut st, r, true, false);
        let ix = |t: &str| PERSONALITY.iter().position(|p| *p == t).unwrap();
        let drop = ["just", "honest", "greedy", "arbitrary"].map(ix);
        st.chars[r].personality.retain(|p| !drop.contains(p));
        let rh = st.chars[r].house;
        if rh != NONE && st.chars[lord].house == rh { st.chars[lord].house = NONE; }
        st.remember(lord, r, "a test", 0.0, 0.0);
        st.remember(r, lord, "plotted against me", -300.0, 0.0);
        let kin: Vec<usize> = st.chars[lord].children.iter().copied().filter(|&c| st.chars[c].alive).collect();
        let tn = st.towns[s].name.clone();
        let revoked = st.lordship_routes[REVOKED];
        let mut taken = false;
        for _ in 0..300 {
            st.year += 1;
            st.chars[r].tyranny = 0.0;
            let n0 = st.log.len();
            st.revoke_year(k);
            if st.towns[s].lord == lord { continue; }
            taken = true;
            assert_eq!(st.chars[r].tyranny, ACT_REVOCATION * 2.0, "a cruel ruler's revocation weighs double");
            assert_eq!(st.lordship_routes[REVOKED], revoked + 1);
            assert!(st.log[n0..].iter().any(|e| e.2.contains("**Land taken.**") && e.2.contains(&tn)));
            assert!(st.chars[lord].memories.iter().any(|m| m.0 == r && m.1 == "took my family's land" && m.2 == LAND_TAKEN));
            for &c in &kin { assert!(st.chars[c].memories.iter().any(|m| m.0 == r && m.1 == "took my family's land"), "kin {c}"); }
            break;
        }
        assert!(taken, "a hated lord kept their land for 300 years");
        // a just ruler never does it
        let (k, s, lord, _) = lordship(&st, true);
        let r = st.realms[k].ruler;
        set_temper(&mut st, r, true, true);
        st.chars[r].personality.push(ix("just"));
        st.remember(r, lord, "plotted against me", -300.0, 0.0);
        for _ in 0..200 { st.year += 1; st.revoke_year(k); }
        assert_eq!(st.towns[s].lord, lord);
    }

    /// A renowned hero is knighted and granted a vacant lordship, founding a house named for it.
    #[test]
    fn a_renowned_hero_is_knighted_and_founds_a_house() {
        let mut st = world(8, 60);
        let (k, _) = vacancy(&mut st);
        let r = st.realms[k].ruler;
        let h = commoner(&st, k);
        st.chars[h].hero = true;
        // the most renowned of the realm's deserving, whoever else the world has made a hero there
        st.chars[h].renown = 500.0 + st.living.iter().filter(|&&c| st.chars[c].realm == k).map(|&c| st.chars[c].renown).fold(0.0, f64::max);
        st.realms[k].council = [NONE; 6];
        st.realms[k].gold = st.realms[k].gold.max(10.0);
        let greedy = PERSONALITY.iter().position(|p| *p == "greedy").unwrap();
        st.chars[r].personality.retain(|&p| p != greedy);
        let before = st.lordship_routes[KNIGHTED];
        let n0 = st.log.len();
        until(&mut st, |st| !st.chars[h].lordships.is_empty());
        let s = st.chars[h].lordships[0];
        let tn = st.towns[s].name.clone();
        // (other crowns may knight heroes in the same years: the count is the world's)
        assert!(st.lordship_routes[KNIGHTED] > before);
        assert!(st.log[n0..].iter().any(|e| e.2.contains("knighted for their deeds") && e.2.contains(&format!("of {tn} by grant of the crown for "))), "{:?}", &st.log[n0..]);
        let hh = st.chars[h].house;
        assert_ne!(hh, NONE);
        assert_eq!(st.houses[hh].name, seat_house(&st, hh, h, &tn));
        let house = &st.houses[hh];
        assert_eq!((house.founder, house.prestige, house.landed), (h, LORDSHIP_PRESTIGE, Some(house.founded)));
        assert!(house.origin.contains(&format!("{KNIGHTED_ORIGIN}lordship of {tn}")), "{}", house.origin);
        assert_eq!(st.house_began(hh), 5);
    }

    /// A crown in debt sells a vacant lordship to the realm's richest merchant: the gold goes to its purse and into its
    /// books; a merchant house keeps its name and is landed from then, which is told.
    #[test]
    fn the_richest_merchant_buys_a_lordship_from_a_crown_in_debt() {
        let mut st = world(8, 60);
        let (k, s0) = vacancy(&mut st);
        // a crown that taxes the town it sells, so the lordship has a price (a realm's first may take nothing yet)
        if st.realms[k].tax_now <= 0.0 || st.realms[k].collect <= 0.0 { st.realms[k].tax_now = 0.1; st.realms[k].collect = 1.0; }
        if st.towns[s0].income <= 0.0 { st.towns[s0].income = 100.0; }
        let m = commoner(&st, k);
        st.chars[m].profession = Some("merchant");
        st.chars[m].gold = 1e9;
        // a merchant house that rose on a market thirty years ago
        let hm = st.new_house(m, Some("Testmark".into()));
        let market = st.capital_of(k);
        st.houses[hm].merchant = (st.year - 30, market);
        st.houses[hm].origin = format!("founded in year {} by {}{}{}", st.year - 30, st.chars[m].name, crate::crafts::MERCHANT_ORIGIN, st.towns[market].name);
        // in need: owing more than its lenders will carry
        st.realms[k].gold = -(st.credit_line(k).unwrap_or(0.0) + 100.0);
        let (gold0, before) = (st.realms[k].gold, st.lordship_routes[BOUGHT]);
        let n0 = st.log.len();
        until(&mut st, |st| !st.chars[m].lordships.is_empty());
        let s = st.chars[m].lordships[0];
        let tn = st.towns[s].name.clone();
        // (other crowns may sell in the same years: the count is the world's)
        assert!(st.lordship_routes[BOUGHT] > before);
        let paid = 1e9 - st.chars[m].gold;
        assert!(paid > 0.0 && (st.realms[k].gold - gold0 - paid).abs() < 1e-6, "paid {paid}, the crown has {} more", st.realms[k].gold - gold0);
        assert!(st.books.iter().any(|b| b.0 == k && b.1 == "lordships sold" && (b.2 - paid).abs() < 1e-6 && b.3.contains(&tn) && b.4 == m), "{:?}", st.books.iter().filter(|b| b.1 == "lordships sold").collect::<Vec<_>>());
        // the house keeps its name and its past, and is landed now
        assert_eq!(st.chars[m].house, hm);
        assert_eq!(st.houses[hm].name, HOUSE_STYLE[st.chars[m].people].replace("{}", "Testmark"));
        assert_eq!((st.houses[hm].landed, st.house_began(hm)), (Some(st.year), 4));
        assert!(st.log[n0..].iter().any(|e| e.2.contains("are landed now.") && e.2.contains(&format!("buys the lordship of {tn} from the crown"))), "{:?}", &st.log[n0..]);
        // a crown not in debt, with someone deserving, grants instead
        let (k, _) = vacancy(&mut st);
        let m2 = commoner(&st, k);
        st.chars[m2].profession = Some("merchant");
        st.chars[m2].gold = 2e9;
        st.realms[k].gold = 1000.0;
        let r = st.realms[k].ruler;
        let greedy = PERSONALITY.iter().position(|p| *p == "greedy").unwrap();
        st.chars[r].personality.retain(|&p| p != greedy);
        let c = commoner_but(&st, k, &[m2]);
        st.realms[k].council = [c, NONE, NONE, NONE, NONE, NONE];
        // the most renowned of the realm's deserving, whoever else the world has made a hero there
        st.chars[c].renown = 500.0 + st.living.iter().filter(|&&x| st.chars[x].realm == k).map(|&x| st.chars[x].renown).fold(0.0, f64::max);
        until(&mut st, |st| !st.chars[c].lordships.is_empty());
        assert!(st.chars[m2].lordships.is_empty() && st.chars[m2].gold == 2e9);
    }

    /// Anyone of no house granted a lordship or a duchy founds a house named for its seat, with the title's prestige, and
    /// their family of no house takes its name; a second house for the same seat is named for its founder.
    #[test]
    fn a_granted_title_founds_a_house() {
        // a realm with a town beyond its seat, a duchy and someone of no house, in the first world that has one (seed
        // 9's first realm of two towns held a duchy until rules 46 moved the worlds: the test looks for what it needs,
        // and makes the two more people of no house it grants to)
        let (mut st, k) = (9u64..33).find_map(|seed| {
            let st = world(seed, 60);
            let y = st.year;
            let plain = |k: usize| st.living.iter().any(|&c| { let cc = &st.chars[c]; cc.alive && cc.realm == k && cc.adult(y) && !cc.undead && cc.house == NONE
                && cc.lordships.is_empty() && cc.duchies.is_empty() && st.realms[k].ruler != c && cc.disgraced_until <= y && cc.jailed_until <= y });
            let k = (0..st.realms.len()).find(|&k| st.active(k) && st.alive_towns_of(k).iter().any(|&t| !st.towns[t].capital)
                && st.duchies.values().any(|x| x.ctrl == k) && plain(k))?;
            Some((st, k))
        }).expect("a realm of two towns that holds a duchy, in 24 worlds");
        // one of no house and no kin, grown, of realm `k` and of the people of `like`
        let stranger = |st: &mut State, like: usize| -> usize {
            let (born, people) = (st.year - 2 * ADULT[st.chars[like].people] as i64, st.chars[like].people);
            let x = st.make_character(k, born, None, NONE, NONE, NONE);
            (st.chars[x].realm, st.chars[x].people) = (k, people);
            x
        };
        let s = vacancy_of(&mut st, k);
        let c = commoner(&st, k);
        let kid = st.make_character(k, st.year - 3, None, c, NONE, NONE);
        st.chars[kid].realm = k;
        st.grant_lordship(c, s, " by grant of the crown", GRANTED);
        let tn = st.towns[s].name.clone();
        let h = st.chars[c].house;
        assert_ne!(h, NONE);
        assert_eq!(st.houses[h].name, seat_house(&st, h, c, &tn));
        assert_eq!((st.houses[h].prestige, st.houses[h].landed), (LORDSHIP_PRESTIGE, Some(st.year)));
        assert!(st.houses[h].origin.contains(&format!("{LANDED_ORIGIN}lordship of {tn}")), "{}", st.houses[h].origin);
        assert_eq!(st.chars[kid].house, h, "the child born before the grant is of the house");
        assert_eq!(st.house_began(h), 7);
        // the same seat again, for another of no house and of the same people (a house is styled as its people style
        // theirs, so one of another people would take the seat's name in their own style)
        st.lose_lordship(s);
        let c2 = stranger(&mut st, c);
        st.grant_lordship(c2, s, "", GRANTED);
        let own = st.chars[c2].name.clone();
        assert_eq!(st.houses[st.chars[c2].house].name, HOUSE_STYLE[st.chars[c2].people].replace("{}", &format!("{own} of {tn}")));
        // a house of one's own gains the title's prestige
        let p0 = st.houses[h].prestige;
        let s2 = vacancy_of(&mut st, k);
        st.chars[c].lordships.clear();
        st.towns[s].lord = NONE;
        st.grant_lordship(c, s2, "", GRANTED);
        assert_eq!(st.houses[h].prestige, p0 + LORDSHIP_PRESTIGE);
        // a duchy
        let d = stranger(&mut st, c);
        let dk = *st.duchies.iter().find(|(_, x)| x.ctrl == k).map(|(dk, _)| dk).expect("a duchy of the realm");
        st.give_duchy_of(d, dk, k);
        let place = st.duchies[&dk].name.replace("the Duchy of ", "");
        let hd = st.chars[d].house;
        assert_ne!(hd, NONE);
        assert!(st.houses[hd].name.contains(&place), "{} for {place}", st.houses[hd].name);
        assert_eq!(st.houses[hd].prestige, DUCHY_PRESTIGE);
        assert!(st.houses[hd].origin.contains(&format!("{LANDED_ORIGIN}duchy of {place}")), "{}", st.houses[hd].origin);
    }

    /// Over a long world no one holds more than three lordships, every lord is of a house, the lordships and their lords
    /// agree (`check_invariants`), and the reader counts every house and every throne.
    #[test]
    fn a_grown_world_keeps_its_lords_in_order() {
        let st = world(3, 150);
        st.check_invariants().unwrap();
        let lords: Vec<usize> = st.living.iter().copied().filter(|&c| !st.chars[c].lordships.is_empty()).collect();
        assert!(!lords.is_empty());
        assert!(lords.iter().all(|&c| st.chars[c].lordships.len() <= LORDSHIPS_MOST));
        assert!(lords.iter().all(|&c| st.chars[c].house != NONE), "a lord of no house");
        assert!(st.lordship_routes[INHERITED] > 0 && st.lordship_routes[GRANTED] > 0 && st.lordship_routes[ESCHEATED] > 0, "{:?}", st.lordship_routes);
        let t = st.house_table();
        assert_eq!(t.houses.iter().sum::<usize>(), st.houses.count());
        assert_eq!(t.thrones.iter().sum::<usize>(), (0..st.realms.len()).filter(|&k| st.active(k)).count());
        assert!(t.houses[0] > 0 && t.houses[7] > 0, "{:?}", t.houses);
        let m = st.metrics();
        for key in ["houses_granted", "thrones_founding", "throne_years_pct_consort", "lordships_inherited", "lordships_held_pct", "landed_houses", "nobodies_raised"] {
            assert!(m.numbers.iter().any(|x| x.0 == key), "{key}");
        }
    }

    /// Fear saturates: a crown is no more dreaded at 90 than at 40.
    #[test]
    fn dread_saturates_at_forty() {
        let mut st = world(6, 20);
        let r = plain_ruler(&mut st);
        st.chars[r].tyranny = 20.0;
        let d20 = st.dread(r);
        st.chars[r].tyranny = 40.0;
        let d40 = st.dread(r);
        st.chars[r].tyranny = 90.0;
        assert_eq!(d40 - d20, 12.0);
        assert_eq!(st.dread(r), d40);
    }
}
