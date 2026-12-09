//! Forgetting: a world of a hundred thousand years cannot keep everyone who ever lived in it.
//!
//! Every few years the world lets go of the long dead and the long lost. It is part of the rules, and it is
//! decided by the world alone (its year and what it holds), so a world grown twice forgets the same things in the
//! same years, and a saved world replays exactly. What is forgotten reads as a shade from then on (`roll.rs`):
//! "one long forgotten", dead, of no house. The totals count the forgotten still (`Forgotten`, and a roll's `len`).
//!
//! Kept whatever their age: the living; the dead the rules still read (`State::kept_dead`: the forebears of the living to
//! the fourth generation, their nearest dead kin, everyone who reigned over a realm that still stands, the dead still
//! named by a standing town, a duchy, a work, a house or a thing the world holds, and the last to die who named each
//! house, town and realm within the world's clock); and a thing someone or something still holds.
//!
//! What a world forgets of its people, things and records is `memory_years` old. What the rules read of its furniture
//! (ruins, dead beasts, lost works, houses, the ties of realms long gone, and the places of fallen towns and gone realms,
//! which a new town or realm may take) goes on the world's own clock (`State::horizon`): `HORIZON` years, whatever a
//! memory shorter than that (until rules 46, on its memory). So every memory of `HORIZON` years or less grows one
//! history.
//!
//! A world of a longer memory keeps its furniture as long as it remembers, as every world did until rules 46. A town and
//! a realm are named by their place on the roll, so a place taken again while the world still held the dead and the
//! records of the town that fell there would give them to the new one. A world of memory 0 forgets nothing at all, its
//! furniture included, for the same reason. Both grow the same history as the others for their first `HORIZON` years,
//! and part from them once those let go of their first furniture.

use std::collections::HashSet;

use crate::people::NONE;
use crate::state::State;

/// How long the dead and the lost are remembered, in years.
pub const HORIZON: i64 = 1000;
/// The world looks for what to forget once in this many years.
const EVERY: i64 = 25;

/// How much a world has forgotten.
#[derive(Default, Clone, Debug, PartialEq)]
pub struct Forgotten {
    pub people: u64,
    pub things: u64,
    /// Chronicle entries let go, how many of them were minor, and how many of each kind (in the order of
    /// `prose::KINDS`).
    pub entries: u64,
    pub minor: u64,
    pub kinds: Vec<u64>,
    /// Entries let go from the other records, in the order of `RECORDS`.
    pub records: Vec<u64>,
}

/// The records that keep a window of `memory_years` and a count of what fell out of it.
pub const RECORDS: [&str; 26] = ["realms", "towns", "wars", "battles", "naval battles", "risings", "bankruptcies", "famines", "calamities", "delves", "myths", "payments",
    "merges", "gates", "tiers", "rites", "riders", "pirate kings", "doctrine turns", "breakaways", "sovereigns", "hall", "curses", "epidemics", "skirmishes", "murrains"];

/// The towns and realms that anyone remembered named when the world last looked (`forget_year`), and how many
/// people had been born by then. A new town or realm asking for a place on the roll (`free_town`, `free_realm`)
/// reads this and looks only at the living and at those born since, in place of everyone remembered: the dead do
/// not move house. It is part of the world, and written with it, so a world grown twice or loaded half way gives
/// the same places.
#[derive(Default, Clone, Debug, PartialEq)]
pub struct Named {
    pub chars: usize,
    pub towns: Vec<bool>,
    pub realms: Vec<bool>,
}

/// What the world keeps between years to spare working it out again. Never written, and never read before it is
/// checked against the world as it stands.
#[derive(Default, Clone, Debug, PartialEq)]
pub struct Scratch {
    /// `threat_year`: each town's place as the rows last saw it (standing, where, which landmass), and for each
    /// living beast of the land how near every town is to it.
    pub threat_towns: Vec<(bool, (usize, usize), i32)>,
    pub threat_rows: Vec<ThreatRow>,
    /// `town_distance`: the standing towns (place on the roll, where) the distance grid was last worked out from, in
    /// roll order. Empty when it is not known (a new world, or one just read).
    pub dist_towns: Vec<(usize, (usize, usize))>,
    /// `goods_year`: the year's ways between the towns, for `plague_year` (`trade::Ways`, which says what year it is for).
    pub ways: crate::trade::Ways,
    /// `town_year`: what each town's land gave this year besides its food, by town (`economy::LAND_GOODS`): fish salted
    /// for sale, wool and sea salt. Written before the markets read it, in the same land's year, so a world read back
    /// between years loses nothing.
    pub land_goods: Vec<[f64; 3]>,
    /// `town_year`: the fish and the meat among each town's food this year, by town, after its dues, the great market,
    /// the carts and the hungry's slaughter, for the markets' diets. Written in the same land's year as they read it.
    pub table: Vec<[f64; 2]>,
    /// `goods_year`: what each town's market took off its table of the foods and put on it this year, by town
    /// (`trade::MarketFood`, rules 46), for the land's year that called it. Written in the same land's year as it is read.
    pub market_food: Vec<crate::trade::MarketFood>,
    /// `governance::grow_tyranny`: this year's ledger of acts, (person, year, tyranny their acts added, of it by risings
    /// crushed). An entry of another year is never read, so a world read back between years loses nothing.
    pub tyranny: Vec<(usize, i64, f64, f64)>,
    /// `talk`: each played person's last exchange, as beats, for whoever gives the other a voice. Never in a snapshot:
    /// a voice is asked between an order and the next, and a world read back has no exchange in hand.
    pub talks: std::collections::HashMap<usize, crate::beats::LastTalk>,
    /// How many exchanges have been told since the world was opened (`LastTalk::serial`).
    pub talk_serial: u64,
    /// `goods_year`: the guilds' rents of the year (`guilds.rs`), (town, the chapter's kind, gold on a person's scale),
    /// for the chapters' purses later in the same year.
    pub guild_fees: Vec<(usize, &'static str, f64)>,
    /// `folk_of`: who was met in each townsperson's place, by (town, place, generation), as the first entry of
    /// `State::folk_met` with that place gives it; `folk_index_n` is how many entries of `folk_met` it covers. Kept up by
    /// `meet_folk`; when it does not cover them all (a world just read), `folk_of` reads `folk_met` itself.
    pub folk_index: std::collections::HashMap<(usize, usize, i64), usize>,
    pub folk_index_n: usize,
}

#[derive(Default, Clone, Debug, PartialEq)]
pub struct ThreatRow { pub id: usize, pub pos: (usize, usize), pub land: i32, pub reach: f64, pub near: Vec<f64> }

impl Forgotten {
    /// How many entries of a record have been let go.
    pub fn of(&self, record: &str) -> u64 { RECORDS.iter().position(|r| *r == record).and_then(|i| self.records.get(i)).copied().unwrap_or(0) }
    fn add(&mut self, record: &str, n: usize) {
        if self.records.len() < RECORDS.len() { self.records.resize(RECORDS.len(), 0); }
        if let Some(i) = RECORDS.iter().position(|r| *r == record) { self.records[i] += n as u64; }
    }
}

/// Drop the entries older than `before` from the front of a record kept in year order; how many went.
fn drop_old<T>(v: &mut Vec<T>, before: i64, year: impl Fn(&T) -> i64) -> usize {
    let n = v.iter().take_while(|e| year(e) < before).count();
    v.drain(..n);
    n
}

impl State {
    /// How long the world keeps what the rules read of its furniture, in years: `HORIZON`, or its memory where that is
    /// longer. Never sooner than `HORIZON`, so that every shorter memory lets go of a ruin, a house or a fallen town's
    /// place in the same year (rules 46); never sooner than the memory, so that nothing the world still remembers names
    /// a place another town or realm has taken.
    pub fn horizon(&self) -> i64 { HORIZON.max(self.memory_years) }

    pub fn forget_year(&mut self) {
        if self.memory_years <= 0 || self.year % EVERY != 0 { return; }
        let keep = self.kept_dead();
        self.forget_people(&keep);
        self.forget_houses(&keep);
        self.forget_beasts();
        self.forget_works();
        self.forget_ruins();
        self.forget_things();
        self.forget_records();
        self.forget_ties();
        self.forget_folk();
        self.name_places(&keep);
    }

    /// The townsfolk met (`State::folk_met`) whose entries can never be asked for again: the person they became is
    /// forgotten, and their town has fallen or the generation of their place is past (`folk::place_generation` only
    /// grows with the year, and a fallen town's place, when it is taken, takes none of its entries, `clear_town_place`).
    /// Until rules 46 every one met was kept for ever. Changes no answer of `folk_of`.
    fn forget_folk(&mut self) {
        let gone = |st: &State, &(t, slot, gen, id): &(usize, usize, i64, usize)| !st.chars.has(id)
            && (t >= st.towns.len() || !st.towns[t].alive || (gen & 0xffff_ffff) < st.place_generation(t, slot));
        if !self.folk_met.iter().any(|m| gone(self, m)) { return; }
        let met = std::mem::take(&mut self.folk_met);
        self.folk_met = met.into_iter().filter(|m| !gone(self, m)).collect();
        self.scratch.folk_index.clear();
        self.scratch.folk_index_n = 0;
        self.index_folk_met();
    }

    /// Note which towns and realms the living and the dead the world keeps whatever its memory (`kept_dead`) name
    /// (`Named`). Until rules 46 it was anyone remembered, so a world of a shorter memory freed places sooner.
    fn name_places(&mut self, keep: &HashSet<usize>) {
        let (nt, nk) = (self.towns.len(), self.realms.len());
        let (mut towns, mut realms) = (vec![false; nt], vec![false; nk]);
        for &c in self.living.iter().chain(keep.iter()) { if let Some(c) = self.chars.get(c) { Self::name_of(c, &mut towns, &mut realms); } }
        self.named = Named { chars: self.chars.len(), towns, realms };
    }

    fn name_of(c: &crate::people::Character, towns: &mut [bool], realms: &mut [bool]) {
        for t in [c.home, c.birthplace].into_iter().chain(c.lordships.iter().copied()) { if t < towns.len() { towns[t] = true; } }
        if c.realm < realms.len() { realms[c.realm] = true; }
        if let Some(r) = c.ruled { if r.0 < realms.len() { realms[r.0] = true; } }
    }

    /// The towns and realms named by anyone remembered: by the last look, by those born since, and by the living.
    fn named_places(&self) -> (Vec<bool>, Vec<bool>) {
        let (nt, nk) = (self.towns.len(), self.realms.len());
        let (mut towns, mut realms) = (self.named.towns.clone(), self.named.realms.clone());
        towns.resize(nt, false);
        realms.resize(nk, false);
        for c in (self.named.chars..self.chars.len()).filter_map(|c| self.chars.get(c)) { Self::name_of(c, &mut towns, &mut realms); }
        for &c in &self.living { Self::name_of(&self.chars[c], &mut towns, &mut realms); }
        (towns, realms)
    }

    /// A house no one remembered belongs to any more: none of the living, none of the dead still kept, no realm
    /// that stands, no curse still lying, no heirloom still in the world. Its last member died a thousand years
    /// ago or more (`State::horizon`, whatever a shorter memory). A branch of it that lives on is a house of its own from
    /// now.
    fn forget_houses(&mut self, keep: &HashSet<usize>) {
        let n = self.houses.len();
        let mut named = vec![false; n];
        let mut mark = |h: usize| if h < n { named[h] = true; };
        // the living and the dead kept whatever the memory (`kept_dead`, which keeps each house's last to die for the
        // world's clock), so a house goes in the same year under every memory no longer than `HORIZON`; until rules 46,
        // anyone remembered (as it still is under a longer memory, where the clock is the memory and everyone remembered
        // died within it)
        for &c in self.living.iter().chain(keep.iter()) { if let Some(c) = self.chars.get(c) { mark(c.house); } }
        for k in self.realms.iter().filter(|k| !k.extinct) { mark(k.house); }
        for cu in self.curses.iter().filter(|cu| cu.lifted.is_none()) { mark(cu.house); }
        for w in self.works.iter().filter(|w| w.lost.is_none()) { mark(w.house); }
        let gone: Vec<usize> = self.houses.ids().filter(|&h| !named[h]).collect();
        if gone.is_empty() { return; }
        for h in gone {
            // its name is free again: the bare name under the style of its people, unless a town still bears it (a house
            // of land is named for its seat, rules 32, and the town keeps its name when the house is forgotten)
            let name = std::mem::take(&mut self.houses[h].name);
            for style in crate::tables::HOUSE_STYLE {
                let (a, b) = style.split_once("{}").unwrap_or((style, ""));
                if let Some(bare) = name.strip_prefix(a).and_then(|x| x.strip_suffix(b)) {
                    if !self.towns.iter().any(|t| t.name == bare) { self.used_names.remove(bare); }
                }
            }
            self.houses.forget(h);
        }
        self.houses.settle();
        for h in self.houses.iter_mut() { if h.parent < n && !named[h.parent] { h.parent = NONE; } }
    }

    /// The beasts dead longer than the world's clock (`State::horizon`), whatever a shorter memory: the rules read the
    /// dead beasts (a dragon's line, the beasts a hero slew), so they go on the world's own clock (until rules 46, on its
    /// memory). Kept: one a living beast was born of, the body a dominion wears, an alpha, one watched, the lord of the
    /// gates, one a town was raided by or the hall has a notice for.
    fn forget_beasts(&mut self) {
        let (y, before) = (self.year, self.year - self.horizon());
        for m in self.monsters.iter_mut() { if !m.alive && m.gone == 0 { m.gone = y; } }
        let mut keep: HashSet<usize> = HashSet::new();
        for m in self.monsters.iter().filter(|m| m.alive) { keep.extend(m.parents.iter().copied()); }
        for cy in &self.cycles { keep.insert(cy.monster); }
        for a in &self.eco.alphas { keep.insert(a.0); }
        keep.extend(self.watch.iter().copied());
        if let Some(g) = &self.gates { keep.insert(g.lord); }
        for t in self.towns.iter().filter(|t| t.alive) { keep.insert(t.raided_by); }
        for q in self.hall.quests.iter().filter(|q| q.target.0 == 'm') { keep.insert(q.target.1); }
        let gone: Vec<usize> = self.monsters.ids().filter(|&m| { let mo = &self.monsters[m]; !mo.alive && mo.gone < before && !keep.contains(&m) }).collect();
        if gone.is_empty() { return; }
        for m in gone {
            let name = std::mem::take(&mut self.monsters[m].name);
            let bare = name.split(", ").next().unwrap_or(&name);
            self.used_names.remove(bare.split(" (").next().unwrap_or(bare));
            self.monsters.forget(m);
        }
        self.monsters.settle();
    }

    /// A work lost longer than the world's clock (`State::horizon`) is forgotten, whatever a shorter memory (until rules
    /// 46, its memory: a title is free again once its work is forgotten, `works_year`): no one is left who knows there
    /// was such a thing to look for.
    fn forget_works(&mut self) {
        let before = self.year - self.horizon();
        // what befell a work longer ago than memory goes with it, all but its making: an heirloom gains a line each
        // time it changes hands, for as long as its house lasts
        for w in self.works.iter_mut() {
            if w.history.len() > 1 && w.history[1].0 < before {
                let mut first = true;
                w.history.retain(|e| std::mem::take(&mut first) || e.0 >= before);
            }
        }
        let gone: Vec<usize> = self.works.ids().filter(|&w| self.works[w].lost.is_some_and(|l| l < before)).collect();
        if gone.is_empty() { return; }
        for w in gone { self.works.forget(w); }
        self.works.settle();
    }

    /// A ruin falls in and grows over when no one has reached its bottom within the world's clock (`State::horizon`), and
    /// it is older than that itself: what lay in it is lost with it. One the hall has a notice for, or where a lost work
    /// is still said to lie, stands a while longer. Every ruin that stands is drawn for each year (`dungeons_year`, the
    /// hall's notices), so it falls on the world's own clock, whatever a shorter memory (until rules 46, on its memory).
    fn forget_ruins(&mut self) {
        let (y, before) = (self.year, self.year - self.horizon());
        for r in self.ruins.iter_mut() { if r.made == 0 { r.made = y; } }
        let mut keep: HashSet<usize> = HashSet::new();
        for q in self.hall.quests.iter().filter(|q| q.target.0 == 'r') { keep.insert(q.target.1); }
        for w in self.works.iter() { keep.insert(w.ruin); }
        let gone: Vec<usize> = self.ruins.ids().filter(|&r| { let ru = &self.ruins[r];
            ru.made < before && !ru.conquests.last().is_some_and(|c| c.0 >= before) && !keep.contains(&r) }).collect();
        if gone.is_empty() { return; }
        for r in gone {
            let name = self.ruins[r].name.clone();
            self.used_names.remove(name.strip_prefix("the ").unwrap_or(&name));
            self.ruins.forget(r);
        }
        self.ruins.settle();
        self.ruin_squares.clear();
    }

    /// What a realm long gone was still said to be to the standing: a mother realm, an overlord, an ally. Its place on
    /// the roll can then be taken (`free_realm`). A town it occupied is free of it from the year it ended
    /// (`war::lift_occupations`, rules 9), so an occupation no longer holds a gone realm's place. On the world's own
    /// clock (`State::horizon`), whatever a shorter memory (until rules 46, its memory).
    fn forget_ties(&mut self) {
        let before = self.year - self.horizon();
        let gone: Vec<bool> = self.realms.iter().map(|k| k.extinct && k.ended.is_some_and(|e| e < before)).collect();
        if !gone.iter().any(|&g| g) { return; }
        let is = |k: usize| k < gone.len() && gone[k];
        for k in self.realms.iter_mut().filter(|k| !k.extinct) {
            if is(k.overlord) { k.overlord = NONE; }
            if is(k.parent) { k.parent = NONE; }
            k.allies.retain(|&a| !is(a));
        }
    }

    /// The chronicle and the other records keep the last `memory_years`; what falls out is counted.
    fn forget_records(&mut self) {
        let before = self.year - self.memory_years;
        let n = self.log.iter().take_while(|e| e.0 < before).count().min(self.log_kind.len());
        if n > 0 {
            if self.forgotten.kinds.len() < crate::prose::KINDS.len() { self.forgotten.kinds.resize(crate::prose::KINDS.len(), 0); }
            for (e, kind) in self.log[..n].iter().zip(&self.log_kind[..n]) {
                if e.1 { self.forgotten.minor += 1; }
                if let Some(i) = crate::prose::KINDS.iter().position(|k| k == kind) { self.forgotten.kinds[i] += 1; }
            }
            self.forgotten.entries += n as u64;
            self.log.drain(..n);
            self.log_kind.drain(..n);
        }
        let n = self.battles_fought.iter().take_while(|e| e.0 < before).count().min(self.battle_sides.len());
        // the skirmishes among them, so the count of pitched battles survives the forgetting
        let skirmishes = self.battles_fought[..n].iter().filter(|b| crate::war::is_skirmish(b.4, b.5)).count();
        self.battles_fought.drain(..n);
        self.battle_sides.drain(..n);
        self.forgotten.add("battles", n);
        self.forgotten.add("skirmishes", skirmishes);
        let f = &mut self.forgotten;
        f.add("wars", drop_old(&mut self.war_log, before, |e| e.0));
        drop_old(&mut self.war_book, before, |e| e.end);
        f.add("naval battles", drop_old(&mut self.naval_battles, before, |e| e.0));
        f.add("risings", drop_old(&mut self.risings, before, |e| e.0));
        drop_old(&mut self.rising_leaders, before, |e| e.0);
        f.add("bankruptcies", drop_old(&mut self.bankruptcies, before, |e| e.0));
        f.add("famines", drop_old(&mut self.famines, before, |e| e.0));
        f.add("murrains", drop_old(&mut self.murrains, before, |e| e.0));
        f.add("labour laws", drop_old(&mut self.labour_laws, before, |e| e.0));
        // a calamity's record is of its end and is kept by it, in which order the record stands. Until rules 46 it went
        // by the year the calamity rose: one that rose longer ago than the memory was let go in the first forgetting
        // after it fell, and a maker of the realm no longer had its fall to tell of (`works::subject_for` reads a
        // century of them), so a world of a short memory chose another subject and drew otherwise
        f.add("calamities", drop_old(&mut self.calamity_log, before, |e| e.2));
        f.add("delves", drop_old(&mut self.dungeon_log, before, |e| e.0));
        f.add("myths", drop_old(&mut self.myths, before, |e| e.0));
        f.add("payments", drop_old(&mut self.tx, before, |e| e.0));
        f.add("merges", drop_old(&mut self.merges, before, |e| e.0));
        f.add("gates", drop_old(&mut self.gate_history, before, |e| e.0));
        f.add("tiers", drop_old(&mut self.tier_events, before, |e| e.0));
        f.add("rites", drop_old(&mut self.rites, before, |e| e.0));
        f.add("riders", drop_old(&mut self.dragon_riders, before, |e| e.0));
        f.add("pirate kings", drop_old(&mut self.pirate_kings, before, |e| e.0));
        f.add("doctrine turns", drop_old(&mut self.doctrine_turns, before, |e| e.0));
        f.add("breakaways", drop_old(&mut self.breakaways, before, |e| e.0));
        f.add("sovereigns", drop_old(&mut self.sovereign_line, before, |e| e.0));
        f.add("hall", drop_old(&mut self.hall.log, before, |e| e.0));
        // curses lifted and sicknesses ended before memory begins
        let n = self.curses.len();
        self.curses.retain(|cu| !cu.lifted.is_some_and(|l| l < before));
        f.add("curses", n - self.curses.len());
        let n = self.epidemics.len();
        self.epidemics.retain(|e| !e.end.is_some_and(|x| x < before));
        f.add("epidemics", n - self.epidemics.len());
        // the ledgers of years out of memory
        self.ledger = self.ledger.split_off(&(before, 0));
        drop_old(&mut self.eco.events, before, |e| e.0);
        drop_old(&mut self.climate.eruptions, before, |e| e.0);
        drop_old(&mut self.climate.history, before, |e| e.0);
    }

    /// The place on the roll of a realm that ended longer ago than the world's clock (`State::horizon`) and that nothing
    /// still names: a new realm may take it. The realms' tables (who is at war with whom, who thinks what of whom) are
    /// square in the length of the roll, and every pass over the realms walks it, so a roll that kept every realm that
    /// ever was would grow a world's year without end. By then the realm's own people, wars and records are out of
    /// memory too (the clock is never shorter than the memory). A realm still named by anyone kept, a standing town, a
    /// title, a host or a war keeps its place; a work it held passes to whoever holds the town it stands in, or is lost
    /// (`clear_realm_place`).
    pub fn free_realm(&self) -> Option<usize> {
        if self.memory_years <= 0 { return None; }
        let before = self.year - self.horizon();
        let n = self.realms.len();
        let gone = |k: &crate::people::Realm| k.extinct && k.ended.is_some_and(|e| e < before);
        if !self.realms.iter().any(gone) { return None; }
        let mut named = self.named_places().1;
        let mut mark = |k: usize| if k < n { named[k] = true; };
        for t in self.towns.iter().filter(|t| t.alive) { mark(t.realm); mark(t.occupied_by); }
        for k in self.realms.iter().filter(|k| !k.extinct) { mark(k.overlord); mark(k.parent); for &a in &k.allies { mark(a); } }
        for a in &self.armies { mark(a.realm); mark(a.rebel_of); }
        for w in &self.wars { mark(w.attacker); mark(w.defender); for a in &w.allies { mark(a.0); } }
        for c in &self.captives { mark(c.by); mark(c.of); }
        for d in self.duchies.values() { mark(d.ctrl); }
        for t in self.ktitles.values() { mark(t.ctrl); }
        for d in &self.recent_decl { mark(d.0.0); }
        for k in [self.avenge_goal.0, self.avenge_goal.1, self.avenge_goal.2] { mark(k); }
        for m in self.monsters.iter().filter(|m| m.alive) { for t in &m.tributaries { mark(t.0); } for w in &m.wrath { mark(w.0); } for g in &m.grudges { mark(g.realm); } }
        (0..n).find(|&k| gone(&self.realms[k]) && !named[k])
    }

    /// The place on the roll of a town that fell longer ago than the world's clock (`State::horizon`) and that nothing
    /// still names: a new town may take it, so the roll of towns is the standing and the lately fallen, not every town
    /// there ever was.
    pub fn free_town(&self) -> Option<usize> {
        if self.memory_years <= 0 { return None; }
        let before = self.year - self.horizon();
        let n = self.towns.len();
        let gone = |t: &crate::people::Town| !t.alive && t.fell < before;
        if !self.towns.iter().any(gone) { return None; }
        let mut named = self.named_places().0;
        let mut mark = |t: usize| if t < n { named[t] = true; };
        for t in self.towns.iter().filter(|t| t.alive) { mark(t.metropole); }
        for &o in &self.owner.v { if o >= 0 { mark(o as usize); } }
        for a in &self.armies { mark(a.home); }
        for m in self.monsters.iter().filter(|m| m.alive) { for b in &m.bounties { mark(b.0); } for g in &m.grudges { mark(g.town); } }
        for cy in &self.cycles { mark(cy.kept_at); }
        for r in self.religions.iter().filter(|r| !r.dead) { mark(r.holy_site); }
        for e in self.epidemics.iter().filter(|e| e.start >= before) { for &t in &e.towns { mark(t); } for f in &e.front { mark(f.0); } }
        for k in self.realms.iter().filter(|k| !k.extinct) { for &t in &k.corrupt_seats { mark(t); } }
        for q in self.hall.quests.iter().filter(|q| q.target.0 == 'x') { mark(q.target.1); }
        (0..n).find(|&t| gone(&self.towns[t]) && !named[t])
    }

    /// Clear what still pointed at the fallen town whose place `t` a new town is about to take: copies of books it
    /// held, its line in the towns-by-realm index, its name. A work that still stood in it is lost with the last
    /// memory of the town.
    pub fn clear_town_place(&mut self, t: usize) {
        self.forgotten.add("towns", 1);
        let (y, was) = (self.year, self.towns[t].name.clone());
        for w in self.works.iter_mut() {
            w.copies.retain(|&x| x != t);
            if w.town != t { continue; }
            w.town = NONE;
            if w.lost.is_none() {
                w.lost = Some(y);
                w.realm = NONE;
                w.history.push((y, format!("lost: {was}, where it stood, is long fallen and no one remembers the way")));
            }
        }
        for v in self.realm_towns.iter_mut() { v.retain(|&x| x != t); }
        let name = std::mem::take(&mut self.towns[t].name);
        self.used_names.remove(&name);
        // the townsfolk met in the fallen town: the new town's places are its own (until rules 46 one of them could be
        // given an old townsperson, or pass a place on, by an entry of the town that stood there before)
        if self.folk_met.iter().any(|m| m.0 == t) {
            self.folk_met.retain(|m| m.0 != t);
            self.scratch.folk_index.clear();
            self.scratch.folk_index_n = 0;
            self.index_folk_met();
        }
    }

    /// Make the tables ready for the new realm now standing at place `k`: it meets the others as a realm new to
    /// the roll does (`grow_tables`), with no war, truce or weariness left from the realm that stood there.
    pub fn clear_realm_place(&mut self, k: usize) {
        self.forgotten.add("realms", 1);
        // what the realm long gone was still said to hold passes to whoever holds it now, or is lost
        let y = self.year;
        for w in self.works.all() {
            if self.works[w].realm != k || self.works[w].lost.is_some() { continue; }
            let (town, holder) = (self.works[w].town, self.works[w].holder);
            if holder != NONE && self.chars[holder].alive { self.works[w].realm = self.chars[holder].realm; }
            else if town < self.towns.len() && self.towns[town].alive { self.works[w].realm = self.towns[town].realm; }
            else {
                self.works[w].lost = Some(y);
                self.works[w].realm = NONE;
                self.works[w].history.push((y, "lost: the realm that kept it is long gone and no one remembers where it lay".into()));
            }
        }
        let n = self.realms.len();
        for j in 0..n {
            let (pk, pj) = (self.realms[k].people, self.realms[j].people);
            let rel = if j == k { 0.0 } else { crate::tables::BASE_REL[pk][pj] - if pk == pj { 20.0 } else { 0.0 } };
            self.relation[k][j] = rel;
            self.relation[j][k] = if j == k { 0.0 } else { crate::tables::BASE_REL[pj][pk] - if pk == pj { 20.0 } else { 0.0 } };
            self.war[k][j] = false; self.war[j][k] = false;
            self.war_since[k][j] = 0; self.war_since[j][k] = 0;
            self.weariness[k][j] = 0.0; self.weariness[j][k] = 0.0;
            self.truce[k][j] = 0; self.truce[j][k] = 0;
        }
        if let Some(p) = self.policy.get_mut(k) { *p = [0.0; crate::minds::POLICY_N]; }
        if let Some(p) = self.piracy.get_mut(k) { *p = 0.0; }
        if let Some(p) = self.sea_terror.get_mut(k) { *p = 0.0; }
        if let Some(t) = self.realm_towns.get_mut(k) { t.clear(); }
    }

    /// The dead a world keeps whatever its memory: those the rules still read, and those by whom it knows how long a
    /// house, a town or a realm has gone unnamed. Worked out from the living and from what stands, so every memory keeps
    /// the same ones; a world forgets the rest of its dead once they are `memory_years` gone (`forget_people`).
    pub fn kept_dead(&self) -> HashSet<usize> {
        let y = self.year;
        let mut keep: HashSet<usize> = HashSet::new();
        // the dead whom what stands still names: the lord of a standing town and the holder of a duchy, from whom an heir is
        // sought (`titles::heir_by_law`) and whose children are a landed family's still (`dynasty::marriages`), and the
        // maker of each work, whose people its learning serves (`works::science_points`); until rules 46 they were
        // forgotten, and a world that forgot them grew another history. A lost work's maker is kept with the rest: the
        // work lies in a ruin until someone clears it (`works::fates_year`) or the world's clock lets it go
        // (`forget_works`), and a maker kept only while it was not lost would be forgotten under a short memory and named
        // again under a long one when it was found
        let mut named: Vec<usize> = vec![];
        named.extend(self.towns.iter().filter(|t| t.alive && t.lord != NONE).map(|t| t.lord));
        named.extend(self.duchies.values().filter(|d| d.holder != NONE).map(|d| d.holder));
        named.extend(self.works.iter().filter(|w| w.maker != NONE).map(|w| w.maker));
        named.retain(|&c| self.chars.has(c));
        keep.extend(named.iter().copied());
        // the forebears of the living and of those, four generations up: a dead ruler's heir is sought up to four
        // generations above them and down again (`dynasty::primo_heir`, which reads the house of each forebear it climbs
        // to), and a match outside the fourth degree of kinship (`dynasty::blood_line`); until rules 46, three
        let mut line: Vec<usize> = self.living.iter().copied().chain(named.iter().copied()).collect();
        for _ in 0..4 {
            let mut up = vec![];
            for &c in &line {
                for p in [self.chars[c].father, self.chars[c].mother] { if p != NONE && keep.insert(p) { up.push(p); } }
            }
            line = up;
        }
        // those who reigned over a realm that stands
        for k in self.realms.iter().filter(|k| !k.extinct) { for r in &k.reigns { keep.insert(r.id); } }
        // the maker, the enchanter and the last bearer of each thing the world holds: in a living hand, a realm's market or
        // treasury, a ruin, a monster's hoard, or the keeping of a legend or a curse. A sale still pays the first two and
        // the chronicle names all three when the thing is in a market or a treasury (`crafts::market`,
        // `criers::cry_item_abroad`, `heroes::start_hero`), and it comes there from any of the others, so they are kept
        // wherever it lies. Every memory keeps a thing so held (`forget_things`), and one that no one holds is not taken up
        // again. Kept only while the thing lay in a market or a treasury, an enchanter whose work went out in a hero's
        // hands and came back to a treasury two centuries on was forgotten under a short memory and kept again under a
        // long one, where they went on naming the town they were born in. And the master of each guild, whom the next
        // succeeds (`society::guilds_year`)
        let held = self.living.iter().flat_map(|&c| self.chars[c].items.iter())
            .chain(self.realms.iter().flat_map(|k| k.market.iter().chain(&k.treasury)))
            .chain(self.ruins.iter().flat_map(|r| r.loot.iter()))
            .chain(self.monsters.iter().flat_map(|m| m.items.iter()))
            .copied()
            .chain(self.cycles.iter().flat_map(|cy| [cy.relic, cy.blade]))
            .chain(self.curses.iter().map(|cu| cu.item));
        for it in held.filter_map(|i| self.items.get(i)) {
            keep.extend([it.maker, it.enchanter].into_iter().chain(it.bearers.last().copied()).filter(|&x| x != NONE));
        }
        keep.extend(self.guilds_soc.iter().map(|g| g.master).filter(|&x| x != NONE));
        // the founder of a house that has no mind yet, and the founder's father and mother, whose house's mind it takes
        // after when it first needs one (`State::ensure_mind`)
        for h in self.houses.iter().filter(|h| h.mind.is_none() && self.chars.has(h.founder)) {
            let f = &self.chars[h.founder];
            keep.extend([h.founder, f.father, f.mother].into_iter().filter(|&x| x != NONE));
        }
        // the heads of the households that raised the living, whose house they are bound to (`State::opinion`)
        for &c in &self.living { let f = self.chars[c].fostered; if f != NONE { keep.insert(f); } }
        // the dead nearest the living: their spouses, former spouses and children, and their brothers and sisters. The
        // rules read them by more than whether they live: who was born first (`court::station`, `princes_errant`), whose
        // spouse they were (`hosts::bond`), how they died (`populace::rising_leader`); until rules 46 they were forgotten
        // with the rest
        for &c in &self.living {
            let cc = &self.chars[c];
            keep.extend([cc.spouse].into_iter().chain(cc.former.iter().copied()).chain(cc.children.iter().copied()).filter(|&x| x != NONE));
            for p in [cc.father, cc.mother] { if p != NONE { keep.extend(self.chars[p].children.iter().copied()); } }
        }
        // the dead who still hold a lordship: a dead lord keeps it until the lords of the year let it fall in or go
        // (`governance::lords_year`, `lose_lordship`), so what the dead name by their lordships changes after death and is
        // read from them while it lasts, not from the last to die below
        keep.extend(self.chars.iter().filter(|c| !c.alive && !c.lordships.is_empty()).map(|c| c.id));
        // of the dead who died within the world's clock, the last to die of each house and the last to die who named each
        // town (by home or birthplace, which do not change after death) and realm: a house is forgotten, and a fallen town's
        // or a gone realm's place taken, once no one within the clock named it (`forget_houses`, `free_town`, `free_realm`),
        // and these say so under every memory. Until rules 46 a world kept every one it remembered, so a shorter memory
        // freed sooner. Under a memory longer than `HORIZON` the clock is the memory, everyone remembered died within it, and
        // so whoever is remembered and names a place has the last of them kept here: the place is not taken
        let since = y - self.horizon();
        let (nh, nt, nk) = (self.houses.len(), self.towns.len(), self.realms.len());
        let (mut house, mut town, mut realm) = (vec![(i64::MIN, NONE); nh], vec![(i64::MIN, NONE); nt], vec![(i64::MIN, NONE); nk]);
        let last = |v: &mut Vec<(i64, usize)>, i: usize, d: i64, c: usize| if i < v.len() && (d, c) > v[i] { v[i] = (d, c); };
        for c in self.chars.iter() {
            let Some(d) = c.died.filter(|&d| !c.alive && d >= since) else { continue };
            last(&mut house, c.house, d, c.id);
            for t in [c.home, c.birthplace] { last(&mut town, t, d, c.id); }
            last(&mut realm, c.realm, d, c.id);
            if let Some(r) = c.ruled { last(&mut realm, r.0, d, c.id); }
        }
        keep.extend(house.iter().chain(&town).chain(&realm).map(|x| x.1).filter(|&c| c != NONE));
        keep
    }

    /// The dead `memory_years` gone, but for those kept (`kept_dead`). A forgotten person's name is not given back: it
    /// was never taken for them (`State::name` gives the names of places, houses and beasts), and until rules 46 forgetting
    /// one freed the name of a house or a town that bore the same.
    fn forget_people(&mut self, keep: &HashSet<usize>) {
        let before = self.year - self.memory_years;
        let gone: Vec<usize> = self.chars.iter().filter(|c| !c.alive && c.died.is_some_and(|d| d < before) && !keep.contains(&c.id)).map(|c| c.id).collect();
        self.forgotten.people += gone.len() as u64;
        for c in gone { self.chars.forget(c); }
        self.chars.settle();
    }

    fn forget_things(&mut self) {
        let before = self.year - self.memory_years;
        let mut held: HashSet<usize> = HashSet::new();
        for c in self.chars.iter() { held.extend(c.items.iter().copied()); }
        // what a realm holds: its market and treasury (`Realm.made` is the metals its smiths forged in the year, by index
        // into the metals table, not items)
        for k in self.realms.iter() { held.extend(k.market.iter().chain(&k.treasury).copied()); }
        for r in self.ruins.iter() { held.extend(r.loot.iter().copied()); }
        for m in self.monsters.iter() { held.extend(m.items.iter().copied()); }
        for cy in self.cycles.iter() { held.insert(cy.relic); held.insert(cy.blade); }
        for cu in self.curses.iter() { held.insert(cu.item); }
        let gone: Vec<usize> = self.items.ids().filter(|&i| self.items[i].year < before && !held.contains(&i)).collect();
        self.forgotten.things += gone.len() as u64;
        for i in gone { self.items.forget(i); }
        self.items.settle();
    }
}
