//! The common people (populace.py): the estates' moods and risings. Their sicknesses are `disease.rs`'s (rules 34).

use crate::people::*;
use crate::state::State;
use crate::trade::Reads;

/// Mood a burgher town gains for each share of its comforts (wine, spices, furs, silk) its market met above the world's
/// mean, and loses below it; and the smaller the same for wares (rules 15). A good the town had and lost sours it.
pub const COMFORT_MOOD: f64 = 10.0;
pub const WARES_MOOD: f64 = 4.0;

/// What the commons do short of rising (rules 35). When a town's peasants' mood falls under `PETITION_AT` they petition
/// their crown, at most once in `PETITION_EVERY` years, and not while an enemy holds the town or a host of theirs is in
/// the field: the villeins of Darnhall petitioned their king, his justiciar, Parliament and the queen for sixty years
/// before they took up arms, and Florence's wool workers "submitted their own demands" before they rose
/// (research/2026-12-09-risings). The level is design: halfway from content to the mood at which they may rise.
pub const PETITION_AT: f64 = -5.0;
pub const PETITION_EVERY: i64 = 5;
/// A crown that hears a petition for relief eases the town's taxes for `EASED_YEARS`, to `EASED` of what it owed, as it
/// eases a whole realm's in hard times (`stewardship::manage_year`): the town keeps more, the crown takes less, and the
/// town's mood is relieved as the realm's is.
pub const EASED_YEARS: i64 = 5;
pub const EASED: f64 = 0.6;
/// The chance a crown grants a petition (`State::petition_chance`), design: `PETITION_GRANT` for a ruler of no
/// particular temper (most petitions failed: Darnhall's every one, the Great Rumour's appeals of 1377), `PETITION_TEMPER`
/// more for each of compassion, justice, generosity and kindness and less for each of cruelty, greed, callousness and
/// caprice, `PETITION_LEAN` more as the ruling house leans to relief of the poor (`minds::P_RELIEF`), `PETITION_LORD`
/// more when a good lord speaks for the town, and at most `PETITION_MOST`. A tyrant hears none, and a crown that does
/// not tolerate other faiths confirms no other people's customs and faith.
pub const PETITION_GRANT: f64 = 0.3;
pub const PETITION_TEMPER: f64 = 0.15;
pub const PETITION_LEAN: f64 = 0.2;
pub const PETITION_LORD: f64 = 0.15;
pub const PETITION_MOST: f64 = 0.9;
/// A town whose people are not its crown's own is grieved by it (`FOREIGN_MOOD`), and by half that when the crown has
/// confirmed its customs and faith: its faith is then no grievance at all, as Granada's surrender treaty of 1491 kept
/// its people's "laws ... as they were before" and its mosques "as they were".
pub const FOREIGN_MOOD: f64 = 12.0;

/// What moves one of a town's people to lead its rising (`State::rising_leader`), and the weight each carries in the
/// draw: kin put to death by the crown ("kin"), kin fallen in its wars ("fallen"), a soldier home from the wars while
/// war, an enemy or raiders are near ("war"), a working townsperson in debt ("debt"), one of the town's notables, the
/// innkeeper, the smith or the miller ("standing"), and a hedge priest, the town's acolyte or a pilgrim ("faith"). Design
/// on the record of who led: an archer back from France and a radical priest in 1381, village officials and "people ...
/// who mainly held some land and goods", not the poorest; a rich farmer in Flanders, a woolcomber in Florence
/// (research/2026-12-09-risings). The debtor counts half again in a rising over bread or the taxes, the notable twice over
/// the taxes, the soldier half again against an enemy who holds the town, and the priest twice against a tyrant or a
/// lord; clerics were few among the insurgents ("only 2 percent" in medieval Italy), if not among those who led them.
pub const GRIEVANCES: [(&str, f64); 6] = [("kin", 3.0), ("fallen", 2.0), ("war", 3.0), ("debt", 1.0), ("standing", 0.6), ("faith", 0.3)];
/// Below this share of their trade's purse (`folk::trade_purse`) a townsperson is in debt: the poorest fifth of a trade.
pub const DEBT: f64 = 0.8;

/// Why a townsperson of `trade` with `gold` would lead a rising (`GRIEVANCES`), if anything moves them: a soldier only
/// while war, an enemy or raiders are near (`war_near`). The poorest (beggars, servants, stablehands) and those only
/// passing through (refugees) do not lead.
fn grievance(trade: &str, gold: f64, war_near: bool) -> Option<&'static str> {
    match trade {
        "veteran" if war_near => Some("war"),
        "acolyte" | "pilgrim" => Some("faith"),
        "beggar" | "servant" | "stablehand" | "refugee" => None,
        _ if gold < DEBT * crate::folk::trade_purse(trade) => Some("debt"),
        "innkeeper" | "smith" | "miller" => Some("standing"),
        _ => None,
    }
}

/// The weight of a grievance in the draw for a rising's leader over `why` (`GRIEVANCES`).
fn grievance_weight(g: &str, why: &str) -> f64 {
    let base = GRIEVANCES.iter().find(|x| x.0 == g).map(|x| x.1).unwrap_or(0.0);
    base * match (g, why) { ("debt", "bread" | "the taxes") => 1.5, ("standing", "the taxes") => 2.0, ("war", "the occupiers") => 1.5,
                             ("faith", "the tyrant" | "their lord") => 2.0, _ => 1.0 }
}

impl State {
    pub fn moods_year(&mut self) {
        let y = self.year;
        // the comforts each town's market met, against the mean town of those whose moods are set this year
        let towns: Vec<usize> = (0..self.realms.len()).filter(|&k| self.active(k)).flat_map(|k| self.alive_towns_of(k)).collect();
        let mut comfort = vec![0.0; self.towns.len()];
        for ((&t, c), w) in towns.iter().zip(self.above_mean(&towns, Reads::Comforts, false)).zip(self.above_mean(&towns, Reads::Wares, false)) {
            comfort[t] = COMFORT_MOOD * c + WARES_MOOD * w;
        }
        // the towns whose rising's host is in the field: at war with their crown, not petitioning it
        let afield: Vec<usize> = self.armies.iter().filter(|a| a.rebel && a.men > 0.0).map(|a| a.home).collect();
        for k in 0..self.realms.len() {
            if !self.active(k) { continue; }
            let r = self.realms[k].ruler;
            // the tax its people feel: their government's rate and the levies new to them, not the levels long settled
            // (`civics::felt_tax`, rules 46; until then the whole of `tax_now`), and a crisis surtax on top
            let (tax, relief, people) = (crate::civics::felt_tax(&self.realms[k], y) * (1.0 + crate::stewardship::SURTAX_MOOD * self.realms[k].surtax), self.realms[k].tax_relief > y, self.realms[k].people);
            let protect = self.realms[k].trade_protectionist;
            // a law binding the labourers to the old wages chafes where the work wants hands (rules 34)
            let bound = self.realms[k].labour_law > 0;
            let tyranny = self.felt_tyranny(k);
            let at_war = self.war[k].iter().any(|&w| w);
            let rel = self.chars[r].religion;
            for t in self.alive_towns_of(k) {
                // a town of another people whose customs and faith its crown confirmed (`petition`)
                let confirmed = self.towns[t].customs == k;
                let faith_ok = confirmed || self.faith_of_town(t) == rel;
                let lord_good = self.towns[t].lord != NONE && self.chars[self.towns[t].lord].legitimacy.unwrap_or(0.0) >= 60.0;
                let guild = self.cultures[self.towns[t].culture].innovations.contains("Guild Charters");
                // a town whose guilds lost their privileges lately is sour; one with a charter has its guildsmen on its
                // council (`guilds.rs`)
                let wronged = self.chapters.iter().any(|c| c.town == t && c.lost > 0 && y - c.lost <= crate::guilds::GRIEVANCE);
                let s = &mut self.towns[t];
                let mp = s.mood_p.unwrap_or(10.0);
                // (a town's faith and its lord join with slices 4 and 5: until then the ruler's faith is the town's)
                let occupied = s.occupied_by != NONE;
                // a town whose petition its crown heard pays its eased taxes, and is relieved as a realm's easing relieves
                let eased = s.eased > y;
                let (tax, relief) = if eased { (tax * EASED, true) } else { (tax, relief) };
                let p = 12.0 - 120.0 * s.famine - if occupied { 20.0 } else { 0.0 } - 60.0 * s.sick_now - 60.0 * (tax - 0.25) - 6.0 * at_war as u8 as f64
                    - tyranny / 3.0 - if faith_ok { 0.0 } else { 10.0 } + if lord_good { 5.0 } else { 0.0 } + if relief { 15.0 } else { 0.0 } + s.econ_mood
                    - if s.culture == people { 0.0 } else if confirmed { FOREIGN_MOOD / 2.0 } else { FOREIGN_MOOD } - if bound { crate::disease::LAW_MOOD * crate::disease::want_of_hands(s) } else { 0.0 };
                let b = 10.0 + 3.0 * s.trade.min(10.0) - 40.0 * s.crime - 40.0 * (tax - 0.25) - if protect { 15.0 } else { 0.0 } + comfort[t]
                    - if wronged { crate::guilds::WRONGED_MOOD } else { 0.0 };
                let mp = mp + 0.3 * (p - mp);
                s.mood_p = Some(mp);
                s.mood_b += 0.3 * (b - s.mood_b);
                let share = 0.06 + 0.04 * s.port as u8 as f64 + 0.04 * guild as u8 as f64 + crate::guilds::COUNCIL * (s.charter.0 > 0) as u8 as f64;
                s.burghers += 0.05 * (share - s.burghers);
                if s.rising.is_some_and(|ry| y - ry > 30) { s.rising = None; }
                // short of rising, the commons petition their crown, and do not rise in a year it hears them
                let ask = mp < PETITION_AT && s.pop > 200.0 && y - s.petitioned >= PETITION_EVERY && !eased && !occupied && !afield.contains(&t);
                if ask && self.petition(k, t) { continue; }
                let s = &self.towns[t];
                if mp < -15.0 && s.rising.is_none() && s.pop > 200.0 && self.rng.random() < 0.05 * (-mp - 15.0) / 20.0 {
                    // a town an enemy holds rises against the enemy, not against its own crown
                    let o = s.occupied_by;
                    if o != NONE && o != k { self.rise_against(k, o, t) } else { self.rise(k, t) }
                }
            }
        }
    }

    /// The chance the crown of realm `k` grants town `t`'s petition, and what the town asks: "customs" (its customs and
    /// faith confirmed) for a town not of the crown's own people that has not had them confirmed, else "relief"
    /// (`PETITION_GRANT`). Reads the world and draws nothing.
    pub fn petition_chance(&self, k: usize, t: usize) -> (f64, &'static str) {
        let s = &self.towns[t];
        let ask = if s.culture != self.realms[k].people && s.customs != k { "customs" } else { "relief" };
        let r = self.realms[k].ruler;
        if r == NONE || !self.chars[r].alive { return (0.0, ask); }
        let rc = &self.chars[r];
        if self.felt_tyranny(k) >= 50.0 || (ask == "customs" && !self.realms[k].tolerant) { return (0.0, ask); }
        let has = |x: &str| rc.has_trait(x) as u8 as f64;
        let temper = has("compassionate") + has("just") + has("generous") + has("kind") - has("cruel") - has("greedy") - has("callous") - has("arbitrary");
        let lord_good = s.lord != NONE && self.chars[s.lord].legitimacy.unwrap_or(0.0) >= 60.0;
        let g = PETITION_GRANT + PETITION_TEMPER * temper + PETITION_LEAN * self.lean(k, crate::minds::P_RELIEF) + if lord_good { PETITION_LORD } else { 0.0 };
        (g.clamp(0.0, PETITION_MOST), ask)
    }

    /// The commons of town `t` petition the crown of realm `k` (`PETITION_AT`): for relief of their taxes, or, a town not
    /// of the crown's people, to keep their own customs and faith. A crown grants relief only when its treasury can bear
    /// the taxes it forgoes. True when the petition is granted. Draws one number when the crown could grant it.
    pub fn petition(&mut self, k: usize, t: usize) -> bool {
        let y = self.year;
        self.towns[t].petitioned = y;
        let (chance, ask) = self.petition_chance(k, t);
        let forgo = if ask == "relief" { self.towns[t].income.max(0.0) * self.realms[k].tax_now * (1.0 - EASED) * EASED_YEARS as f64 } else { 0.0 };
        let granted = chance > 0.0 && self.realms[k].gold >= forgo && self.rng.random() < chance;
        let r = self.realms[k].ruler;
        let who = if r != NONE { self.who(r) } else { self.realms[k].name.clone() };
        let (tn, folk) = (self.towns[t].name.clone(), crate::tables::PEOPLES[self.towns[t].culture.min(3)]);
        let text = match (ask, granted) {
            ("customs", true) => { self.towns[t].customs = k; self.petitions[1] += 1;
                format!("The {folk} of {tn} petition {who} to keep their own customs and faith, and it is granted.") }
            ("customs", false) => { self.petitions[2] += 1; format!("The {folk} of {tn} petition {who} to keep their own customs and faith, and are refused.") }
            (_, true) => { self.towns[t].eased = y + EASED_YEARS; self.petitions[0] += 1;
                format!("The commons of {tn} petition {who} for relief, and their taxes are eased for five years.") }
            _ => { self.petitions[2] += 1; format!("The commons of {tn} petition {who} for relief, and are refused.") }
        };
        self.say("people", text, true);
        granted
    }

    /// Who leads a rising of town `t` against realm `k` over `why`, and their grievance (`GRIEVANCES`): one of the town's
    /// own, drawn by the weight of what moves them. Its named commoners (no house, no title, no crown; not a hero, not
    /// already at the head of a host), each of whom must have kin, and its settled townsfolk not yet met who have a
    /// household among the rest (`folk::household`). A townsperson drawn is met with that household
    /// (`folk::meet_household`), from their own dice. `None` when no one in the town would lead it (#75 parts 7 and 8:
    /// nobody is made for the purpose). Draws one number when anyone would.
    pub fn rising_leader(&mut self, k: usize, t: usize, why: &str) -> Option<(usize, &'static str)> {
        let y = self.year;
        let r = self.realms[k].ruler;
        let s = &self.towns[t];
        let war_near = self.war[k].iter().any(|&w| w) || s.occupied_by != NONE || (s.raided_year > 0 && y - s.raided_year <= 5);
        let commanding: Vec<usize> = self.armies.iter().filter(|a| a.men > 0.0).map(|a| a.commander).collect();
        let mut named: Vec<(usize, &'static str)> = vec![];
        for &c in &self.living {
            let ch = &self.chars[c];
            if !ch.alive || ch.home != t || ch.realm != k || !ch.adult(y) || ch.undead || ch.hero || ch.house != NONE || ch.ruled.is_some()
                || !ch.lordships.is_empty() || c == r || commanding.contains(&c) { continue; }
            let kin: Vec<usize> = [ch.father, ch.mother, ch.spouse].into_iter().filter(|&x| x != NONE).chain(ch.children.iter().copied()).chain(ch.former.iter().copied()).collect();
            if kin.is_empty() { continue; }
            // kin the crown put to death, or kin fallen in its wars: someone who lost kin to the tax or the war
            let lost = |how: &[&str]| kin.iter().any(|&x| self.chars.get(x).is_some_and(|o| !o.alive && o.cause.as_deref().is_some_and(|w| how.iter().any(|h| w.starts_with(h)))));
            let g = if lost(&["was hanged", "was executed", "was put to death"]) { Some("kin") }
                else if lost(&["fell at the Battle", "fell in a skirmish"]) { Some("fallen") }
                else { ch.trade.and_then(|tr| grievance(tr, ch.gold, war_near)) };
            if let Some(g) = g { named.push((c, g)); }
        }
        let folk = self.folk_of(t);
        let mut met: Vec<(usize, &'static str)> = vec![];
        for (i, f) in folk.iter().enumerate() {
            if f.met.is_some() || f.slot >= 100 { continue; }
            let Some(g) = grievance(f.trade, f.gold, war_near) else { continue };
            if self.household(f, &folk) == (None, None, None) { continue; }
            met.push((i, g));
        }
        let w: Vec<f64> = named.iter().chain(met.iter()).map(|x| grievance_weight(x.1, why)).collect();
        if w.iter().sum::<f64>() <= 0.0 { return None; }
        let pick = self.rng.weighted(&w);
        if pick < named.len() { return Some(named[pick]); }
        let (i, g) = met[pick - named.len()];
        Some((self.meet_household(&folk[i]), g))
    }

    /// How the chronicle names a rising's leader by their grievance (`GRIEVANCES`).
    fn grievance_words(&self, c: usize, g: &str) -> String {
        let trade = self.chars[c].trade.unwrap_or("townsman");
        match g {
            "kin" => "whose kin the crown put to death".into(),
            "fallen" => "who lost kin to the wars".into(),
            "war" => "a soldier home from the wars".into(),
            "debt" => format!("{}, deep in debt", crate::prose::a(trade)),
            "standing" => format!("the {trade}, who speaks for the town"),
            _ => "a hedge priest".into(),
        }
    }

    /// The kin of person `c` (parents, spouse and children) hear what `c` did: a line in each living one's life.
    fn tell_kin(&mut self, c: usize, did: &str) {
        let ch = &self.chars[c];
        let (child, spouse, parent) = if ch.female { ("daughter", "wife", "mother") } else { ("son", "husband", "father") };
        let mut kin: Vec<(usize, &str)> = [ch.father, ch.mother].into_iter().filter(|&x| x != NONE).map(|x| (x, child)).collect();
        if ch.spouse != NONE { kin.push((ch.spouse, spouse)); }
        kin.extend(ch.children.iter().map(|&x| (x, parent)));
        let name = ch.name.clone();
        for (x, rel) in kin { if self.chars.get(x).is_some_and(|o| o.alive) { self.life(x, "heart", format!("Their {rel}, {name}, {did}.")); } }
    }

    /// The rising of town `home` against realm `k`, led by `leader`, is over (`how`, as `State::rising_leaders` keeps
    /// it), and its leader's kin remember it, as the kin of the murdered remember a murder (`opinion::remember_kin`). A
    /// rising crushed is held against the crown that crushed it, by its leader if they live and by their kin; the kin of a
    /// leader hanged for it remember the hanging (`war.rs`, where the crown sends for them).
    pub(crate) fn rising_over(&mut self, home: usize, k: usize, leader: usize, how: &'static str) {
        let y = self.year;
        if let Some(e) = self.rising_leaders.iter_mut().rev().find(|e| e.1 == home && e.4 == 0) { e.4 = y; e.5 = how; }
        if leader == NONE || !self.chars.has(leader) { return; }
        let r = if k < self.realms.len() { self.realms[k].ruler } else { NONE };
        let tn = self.towns.get(home).map(|x| x.name.clone()).unwrap_or_else(|| "their town".into());
        let hanged = self.chars[leader].cause.as_deref().is_some_and(|c| c.starts_with("was hanged"));
        match how {
            // the hanged leader's kin heard it from the hangman (`kill_by`)
            "crushed" if hanged => {}
            "crushed" => {
                if r != NONE && r != leader {
                    if self.chars[leader].alive { self.remember(leader, r, "crushed my rising", -40.0, 1.0); }
                    self.remember_kin(leader, r, "crushed my kin's rising", -30.0);
                }
                self.tell_kin(leader, &format!("led the rising of {tn}, and saw it crushed"));
            }
            "won" => self.tell_kin(leader, &format!("led the rising of {tn}, and won")),
            _ => self.tell_kin(leader, &format!("led the rising of {tn}, and its men went home")),
        }
    }

    /// The peasants of town `t`, of realm `k` and held by realm `o` since a siege, rise against the occupiers: their anger
    /// at the occupation is the occupiers', not their own crown's (until rules 35 three risings in ten came in a town an
    /// enemy held, and every one marched on its own crown; the Flemish towns rose against the French who held them in
    /// 1302). With a host of the occupiers within reach they are put down, and their leader hanged by its crown; with
    /// none, they drive out the men who hold the town, and it is its own crown's again. Its leader and their kin are
    /// as any rising's (`rising_leader`, `rising_over`).
    pub fn rise_against(&mut self, k: usize, o: usize, t: usize) {
        let y = self.year;
        let why = "the occupiers";
        let (leader, grievance) = self.rising_leader(k, t, why).unwrap_or((NONE, ""));
        let (pos, land) = (self.towns[t].pos, self.towns[t].landmass);
        let reach = |p: (usize, usize)| (p.0 as f64 - pos.0 as f64).hypot(p.1 as f64 - pos.1 as f64) < 18.0;
        let near = self.armies.iter().any(|a| !a.rebel && a.realm == o && a.men > 0.0 && self.map.landmass.at(a.pos.0, a.pos.1) == land && reach(a.pos));
        // the angry towns near it that the same enemy holds rise with it, as they would against their crown (`rise`)
        let with: Vec<usize> = (0..self.towns.len()).filter(|&x| x != t && self.towns[x].alive && self.towns[x].occupied_by == o && self.towns[x].landmass == land
            && self.towns[x].rising.is_none() && self.towns[x].mood_p.unwrap_or(0.0) < -10.0 && reach(self.towns[x].pos)).collect();
        self.towns[t].rising = Some(y);
        for &x in &with { self.towns[x].rising = Some(y); }
        self.risings.push((y, t, o, why));
        self.rising_leaders.push((y, t, leader, grievance, 0, ""));
        let (tn, on) = (self.towns[t].name.clone(), self.realms[o].name.clone());
        let led = if leader == NONE { ", with no one at their head".to_string() } else { format!(", led by {}, {}", self.chars[leader].name, self.grievance_words(leader, grievance)) };
        let text = if near { format!("**A rising.** The peasants of {tn} rise against the men of {on} who hold their town{led}; the host of {on} is near, and puts them down.") }
            else { format!("**A rising.** The peasants of {tn} rise against the men of {on} who hold their town{led}, and drive them out.") };
        let minor = self.towns[t].pop < 1500.0;
        self.say("people", text, minor);
        if leader != NONE {
            self.life(leader, "lives", format!("Leads the peasants of {tn} against the men of {on} who hold the town."));
            self.tell_kin(leader, &format!("leads the peasants of {tn} against the men of {on} who hold the town"));
        }
        if !near {
            for x in with.into_iter().chain(std::iter::once(t)) { self.towns[x].occupied_by = NONE; }
            self.rising_over(t, o, leader, "won");
            return;
        }
        let r = self.realms[o].ruler;
        if leader != NONE && self.chars[leader].alive && r != NONE && self.chars[r].alive && self.come_for(leader, o, false) == crate::fates::Fate::Dies {
            // the kin of a leader hanged remember who hanged them, as the kin of the murdered do
            self.remember_kin(leader, r, "hanged my kin", -60.0);
            self.kill_by(leader, format!("was hanged by the men of {on} when the rising of {tn} was put down"), false, r);
        }
        self.rising_over(t, o, leader, "crushed");
    }

    /// The peasants of town `t` rise against realm `k`: over what grieves them most (bread, the plague, the taxes, a
    /// tyrant, or their lord), led by one of their own (`rising_leader`), with the angry towns near them (`rallied`).
    /// They rise over the taxes when a levy is new to them, a level of crown law raised within a generation or a crisis
    /// surtax (`civics::new_levies`, rules 46): until then, wherever the tax passed 0.3, however long it had stood.
    pub fn rise(&mut self, k: usize, t: usize) {
        let s = &self.towns[t];
        let levy = crate::civics::new_levies(&self.realms[k], self.year) > 0 || self.realms[k].surtax > 0.0;
        let why = if s.famine > 0.05 { "bread" } else if s.sick_now > 0.05 { "the plague" }
            else if levy { "the taxes" } else if self.felt_tyranny(k) >= 50.0 { "the tyrant" }
            else if self.realms[k].labour_law > 0 && crate::disease::want_of_hands(s) > crate::disease::LAW_END { "the labour laws" }
            else { "their lord" };
        let (leader, grievance) = self.rising_leader(k, t, why).unwrap_or((NONE, ""));
        let s = &self.towns[t];
        let (pos, land) = (s.pos, s.landmass);
        self.towns[t].rising = Some(self.year);
        for o in self.alive_towns_of(k) {
            let os = &self.towns[o];
            if o != t && os.landmass == land && os.mood_p.unwrap_or(0.0) < -10.0
                && (os.pos.0 as f64 - pos.0 as f64).hypot(os.pos.1 as f64 - pos.1 as f64) < 18.0 {
                let add = os.pop * 0.08;
                self.towns[o].rising = Some(self.year);
                self.towns[t].rallied += add;
            }
        }
        self.risings.push((self.year, t, k, why));
        self.rising_leaders.push((self.year, t, leader, grievance, 0, ""));
        self.raise_rebels(k, t, leader, why);
        let (tn, kn) = (self.towns[t].name.clone(), self.realms[k].name.clone());
        let text = if leader == NONE { format!("**A rising.** The peasants of {tn} rise against {kn} over {why}, with no one at their head.") }
            else { format!("**A rising.** The peasants of {tn} rise against {kn} over {why}, led by {}, {}.", self.chars[leader].name, self.grievance_words(leader, grievance)) };
        let minor = self.towns[t].pop < 1500.0;
        self.say("people", text, minor);
        if leader != NONE {
            self.life(leader, "lives", format!("Leads the peasants of {tn} against {kn} over {why}."));
            self.tell_kin(leader, &format!("leads the peasants of {tn} against {kn} over {why}"));
        }
    }
}
