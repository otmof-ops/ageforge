//! Dragons as their design meant (issue #80 part 1; the tales and the targets are in
//! `research/2026-12-09-dragons/README.md`).
//!
//! **Slain rarely, at great cost.** Whoever comes against a dragon (a Wardens' band, a realm's host led by a
//! Dragonslayer, a calamity, a shinobi, a town's defenders, a lone hero sent by a hand) meets its guard
//! (`dragon_guard`): its strength now, in which its age, size and wounds already are, times what its stage makes it
//! hard to bring down (`STAGE_GUARD`), and a share of its parent's while it is young and near. The attackers prevail
//! with rules 27's odds, the strength ratio squared (`fates::odds`). A dragon that loses takes wing if its temper and
//! age let it (`monsters::set_power`), or dies; the ones who lose are burned. A slaying is a great event
//! (`dragon_slain`): the slayer takes the dragon's name as a byname, as Sigurd was Fafnisbani, and the Dragonslayer's
//! calling; a maker of the realm sings it; the hoard, scale, bone and soulstone come into the world; `dragon_log`
//! keeps it for the books and the works that come after.
//!
//! **Beaten, it flees, and remembers** (`dragon_fled`, `dragon_returns`): a grudge against the realm, the town and the
//! person that drove it off, due fifteen to sixty years on. Healed, it comes back to that town, burns it, and hunts the
//! one who hurt it, and the chronicle names the wound it avenges.
//!
//! **The young show** (`dragon_young`, `dragon_room`): a dragon breeds while its land has a lair free for its young,
//! not under a cap on the whole world. The hatchling is hidden in the lair, takes its first flight at twenty, makes its
//! first lair at fifty, burns its first town, comes of age at 150. In its first years it can be stolen from the lair by
//! a thief, at the thief's peril, or sold by its parent to a realm that has long paid it tithe; either way it is raised
//! by whoever there can bond with it.
//!
//! **Tribute has a story** (`monsters::tribute_year`, `worship`, `pact`): a tithe fails for an empty treasury, a famine
//! in the towns that send the cattle, or a proud new ruler, and the next burning says what it was for. Forty years
//! paid, a realm comes to worship its dragon: a faith of the dragon is proclaimed under its lair, the town there its
//! holy site, and its faithful do not hunt dragons. A dragon guards its tributaries from other monsters and burns
//! their enemies at war; a ruler who worships it may make a pact at its lair, and dragon blood runs in their line.

use crate::fates::odds;
use crate::monsters::{dragon_stage, mdist};
use crate::people::*;
use crate::state::State;
use crate::tables::*;

/// The stages of a dragon's life, in order (`monsters::dragon_stage` names them by age).
pub const STAGES: [&str; 5] = ["wyrmling", "young", "adult", "elder", "ancient"];
/// How much harder than its strength alone a dragon of each stage is to bring down. A wyrmling is caught in the
/// lair; a young dragon fights like a cornered beast; an elder knows every trick of the air and the lair, and an
/// ancient more. Design, not record: with rules 27's odds a band of the world's middling strength (about 1,000) brings
/// down a young dragon one time in five, the greatest bands (3,000) an adult one time in seven, and nothing short of a
/// calamity or a great host led by a Dragonslayer touches an elder.
pub const STAGE_GUARD: [f64; 5] = [0.5, 0.75, 1.0, 3.0, 6.0];
/// What a slaying of each stage is worth in renown to the slayer.
const STAGE_RENOWN: [f64; 5] = [40.0, 150.0, 300.0, 600.0, 1000.0];
/// The share of its parent's guard a young dragon has while it is near the parent's lair.
const WING: f64 = 0.5;
/// How near the parent must be to shelter it, in cells.
const WING_REACH: f64 = 20.0;
/// What share of a host's force counts against a dragon: men cannot reach it in the air, and the Dragonslayer at
/// their head is what kills it.
const HOST_SHARE: f64 = 0.25;
/// Years a dragon that fled hides in the far peaks to heal: no quest finds it, it takes no tithe and burns nothing.
const HEAL_YEARS: i64 = 10;
/// When a grudge for a wound comes due: this many years after it, the upper bound left out.
const GRUDGE_YEARS: (i64, i64) = (15, 61);
/// When a grudge for a stolen egg comes due.
const EGG_GRUDGE_YEARS: (i64, i64) = (1, 6);
/// A band takes a dragon quest only if it reckons its odds at least this (the Hall does not send bands to die).
const DARE: f64 = 0.15;
/// How far from home a lone Dragonslayer goes after a dragon, in cells (a band takes a quest anywhere on its land, as
/// the Hall posts every quest).
const HUNT_REACH: f64 = 40.0;
/// Years of tithe after which a realm may come to worship its dragon,
const WORSHIP_YEARS: i64 = 40;
/// and the chance of it in each year after.
const WORSHIP_CHANCE: f64 = 0.05;
/// The chance in a year that a ruler who worships a dragon makes a pact at its lair.
const PACT_CHANCE: f64 = 0.03;
/// Years of tithe after which a realm may buy an egg of the dragon's clutch, and the chance of it in a year.
const BARGAIN_YEARS: i64 = 20;
const BARGAIN_CHANCE: f64 = 0.1;
/// The room a grown dragon holds: the spacing the peaks keep between dragons (`spawn_monsters`). A land has room for
/// a clutch only while it has such a territory free for each young dragon already waiting on it, and one more
/// (`dragon_room`).
pub const ROOM: f64 = 45.0;
/// A young dragon's first lair keeps at least this far from every other dragon: a young one hunts a smaller range.
const FIRST_LAIR_ROOM: f64 = 30.0;
/// Hatchlings are eggs and helpless things in the lair for their first years: a thief can carry them off.
const EGG_YEARS: i64 = 5;
/// The chance in a year that a thief near a lair with hatchlings in it tries for one,
const THEFT_CHANCE: f64 = 0.08;
/// how far from the lair a thief may live, in cells,
const THIEF_REACH: f64 = 30.0;
/// and the share of the parent's guard a thief meets: it is often away hunting.
const THIEF_WING: f64 = 0.15;
/// How far a dragon's protection reaches from its lair over its tributaries' towns (its raiding reach).
const GUARD_REACH: f64 = 18.0;
/// A famine this deep (the share short past what belts can bear) in a town that sends cattle stops the tithe.
const TITHE_FAMINE: f64 = 0.1;

/// Who came against a dragon, for the grudge and for the tale. `how` is one of `Grudge::why`'s; `beast` is a
/// monster that fought it (a calamity), or `NONE`.
pub struct Foe { pub realm: usize, pub town: usize, pub who: usize, pub how: &'static str, pub beast: usize }

/// The stage of a dragon of this age, as its place in `STAGES`.
pub fn stage_ix(age: i64) -> usize { match dragon_stage(age) { "wyrmling" => 0, "young" => 1, "adult" => 2, "elder" => 3, _ => 4 } }

impl State {
    /// A dragon's name as the tales tell it, without its traits ("Glaondor Kingsbane").
    pub fn dragon_short(&self, m: usize) -> String { self.monsters[m].name.split(" (").next().unwrap_or("").to_string() }

    /// A dragon's first name alone ("Glaondor"), what a slayer's byname is made of.
    fn dragon_first(&self, m: usize) -> String { self.monsters[m].name.split([' ', ',']).next().unwrap_or("").to_string() }

    /// A dragon that fled is hiding in the far peaks to heal.
    pub fn dragon_healing(&self, m: usize) -> bool { self.monsters[m].fled.is_some_and(|f| self.year - f < HEAL_YEARS) }

    /// Whether faith `f` holds the dragons gods (`dragon veneration`).
    pub fn venerates(&self, f: usize) -> bool { f < self.religions.len() && self.religions[f].has("dragon veneration") }

    /// The parent sheltering young dragon `m`: a living parent within `WING_REACH`, while `m` is not yet grown.
    fn wing(&self, m: usize) -> Option<usize> {
        let mo = &self.monsters[m];
        if self.year - mo.born >= 150 { return None; }
        mo.parents.iter().copied().filter(|&p| self.monsters[p].alive && self.monsters[p].kind == "dragon" && mdist(self.monsters[p].pos, mo.pos) <= WING_REACH)
            .max_by(|&a, &b| self.monsters[a].power.total_cmp(&self.monsters[b].power).then(b.cmp(&a)))
    }

    /// A dragon's own guard: its strength now times its stage's (`STAGE_GUARD`).
    fn own_guard(&self, m: usize) -> f64 { self.monsters[m].power.max(0.0) * STAGE_GUARD[stage_ix(self.year - self.monsters[m].born)] }

    /// What it takes to bring dragon `m` down: its own guard and, while it is young and its parent near, half its
    /// parent's. Reads the world and draws nothing.
    pub fn dragon_guard(&self, m: usize) -> f64 {
        let own = self.own_guard(m);
        match self.wing(m) { Some(p) => own + WING * self.own_guard(p), None => own }
    }

    /// One bout against dragon `m` by a force of strength `force`. The attackers prevail with rules 27's odds against
    /// its guard (`fates::odds`); then the dragon is beaten, and takes wing if it can (`set_power`), or dies. If they
    /// lose, it is wounded as the fight was close, and may still break off. Returns "slain" (it is dead and its slaying
    /// told), "fled" (it took wing, wounded, with a grudge) or "beaten" (the attackers lost, and the dragon's wrath
    /// falls on their realm for ten years). The caller reckons the attackers' own wounds and losses. Draws one number
    /// for the bout, and one when it is hurt enough to flee.
    pub fn dragon_bout(&mut self, m: usize, force: f64, foe: &Foe) -> &'static str {
        let guard = self.dragon_guard(m);
        let y = self.year;
        if self.rng.random() < odds(force, guard) {
            // beaten: it breaks off if it can, the more surely held the more the attackers outmatch it
            let base = self.monsters[m].base;
            let alive = self.monsters[m].alive;
            self.monsters[m].power = if alive && self.takes_wing(m, force / guard.max(1.0)) { 0.15 * base } else { -1.0 };
        } else {
            let wound = self.monsters[m].power * (0.5 * force / guard.max(1.0)).min(0.5);
            self.hit(m, wound);
        }
        if self.monsters[m].fled == Some(y) && self.monsters[m].power > 0.0 {
            self.dragon_fled(m, foe);
            return "fled";
        }
        if self.monsters[m].power <= 0.0 && self.monsters[m].alive {
            self.monsters[m].alive = false;
            let slayer = if foe.who != NONE && self.chars[foe.who].alive { foe.who } else { NONE };
            self.on_monster_slain(m, slayer, foe.how);
            return "slain";
        }
        if foe.realm != NONE && foe.realm < self.realms.len() {
            self.monsters[m].wrath.retain(|w| w.0 != foe.realm);
            self.monsters[m].wrath.push((foe.realm, y + 10));
        }
        "beaten"
    }

    /// The words for who came against a dragon, as the chronicle tells them.
    fn foe_words(&self, foe: &Foe) -> String {
        let who = |c: usize| if c != NONE && self.chars.has(c) { self.who(c) } else { "a stranger".to_string() };
        match foe.how {
            "band" => if foe.who != NONE { format!("the band of {}", who(foe.who)) } else { "a band of heroes".into() },
            "host" => if foe.realm != NONE && foe.realm < self.realms.len() { format!("the host of {}", self.realms[foe.realm].name) } else { "a host".into() },
            "defenders" => if foe.town != NONE { format!("the defenders of {}", self.towns[foe.town].name) } else { "the defenders of a town".into() },
            "calamity" => if foe.beast != NONE { self.monsters[foe.beast].name.clone() } else { "a calamity".into() },
            _ => who(foe.who),
        }
    }

    /// Dragon `m` took wing from `foe`: it keeps a grudge against them (when they have a realm, a town or a name it
    /// can come back to), flies to the far peaks to heal, and the chronicle says who drove it off.
    pub(crate) fn dragon_fled(&mut self, m: usize, foe: &Foe) {
        let y = self.year;
        let st = dragon_stage(y - self.monsters[m].born);
        let words = self.foe_words(foe);
        self.dragon_log.push((y, self.monsters[m].name.clone(), st, "fled", foe.how, foe.who));
        let mut remember = "who hurt it".to_string();
        if foe.realm != NONE || foe.town != NONE {
            let due = y + self.rng.integers(GRUDGE_YEARS.0, GRUDGE_YEARS.1);
            self.monsters[m].grudges.push(Grudge { realm: foe.realm, town: foe.town, who: foe.who, year: y, due, why: foe.how });
            if foe.town != NONE { remember = self.towns[foe.town].name.clone(); }
            else if foe.realm < self.realms.len() { remember = self.realms[foe.realm].name.clone(); }
        }
        self.monsters[m].fled_told = Some(y);
        let t = format!("{}, torn and bleeding, breaks off the fight with {words} and takes wing; it will remember {remember}.", self.monsters[m].name);
        self.say("monsters", t, false);
        // it goes to the far peaks to heal (`settle`, wounded)
        let dragons: Vec<usize> = self.beasts.iter().copied().filter(|&o| self.monsters[o].alive && self.monsters[o].kind == "dragon").collect();
        self.settle(m, &dragons);
    }

    /// A dragon is dead by a hand (`on_monster_slain`): the great event. The slayer takes the dragon's name as a byname
    /// (the first dragon they slay names them) and the Dragonslayer's calling, and renown by the dragon's stage; a maker
    /// of the realm sings it; the dragon's lair, if no one took the hoard, lies open; `dragon_log` keeps it.
    pub(crate) fn dragon_slain(&mut self, m: usize, slayer: usize, how: &'static str) {
        let y = self.year;
        let age = y - self.monsters[m].born;
        let (st, si) = (dragon_stage(age), stage_ix(age));
        let (name, short, first) = (self.monsters[m].name.clone(), self.dragon_short(m), self.dragon_first(m));
        let land = self.land_name(self.monsters[m].landmass);
        let named_before = slayer != NONE && self.dragon_log.iter().any(|e| e.3 == "slain" && e.5 == slayer);
        self.dragon_log.push((y, name.clone(), st, "slain", how, slayer));
        // who did it, in the chronicle's words
        let by = match how {
            "band" if slayer != NONE => format!("{} and their band", self.who(slayer)),
            "host" if slayer != NONE => format!("{} at the head of the host of {}", self.who(slayer), self.realms[self.chars[slayer].realm].name),
            "defenders" => match (0..self.towns.len()).find(|&t| self.towns[t].raided_by == m && self.towns[t].raided == Some("repelled")) {
                Some(t) => format!("the defenders of {}", self.towns[t].name), None => "the defenders of a town".into() },
            "calamity" => {
                let pos = self.monsters[m].pos;
                match self.beasts.iter().copied().filter(|&c| self.monsters[c].alive && self.monsters[c].kind == "calamity")
                    .min_by(|&a, &b| mdist(self.monsters[a].pos, pos).total_cmp(&mdist(self.monsters[b].pos, pos)).then(a.cmp(&b))) {
                    Some(c) => self.monsters[c].name.clone(), None => "a calamity".into() }
            }
            _ if slayer != NONE => self.who(slayer),
            _ => "unknown hands".into(),
        };
        let mut tale = format!("**A dragon falls.** {name}, the {st} wyrm of {land}, {} old, is slain by {by}", crate::prose::count(age, "year"));
        if slayer != NONE && self.chars[slayer].alive {
            if !named_before {
                let ep = format!("{first}bane");
                self.chars[slayer].epithet = Some(ep.clone());
                tale += &format!("; they call {} {ep} now", self.chars[slayer].name);
            }
            if let Some(ds) = CLASSES.iter().position(|c| c.name == "Dragonslayer") {
                if !self.chars[slayer].classes.iter().any(|x| x.0 == ds) {
                    self.chars[slayer].classes.push((ds, 0));
                    self.life(slayer, "heroes", format!("Takes up the Dragonslayer's calling, earned on {short}."));
                }
            }
            self.renown(slayer, STAGE_RENOWN[si]);
            let k = self.chars[slayer].realm;
            if let Some(song) = self.sing_of(&name, &short, slayer, k) { tale += &format!("; {song}"); }
        } else if how != "defenders" && (self.monsters[m].hoard > 1.0 || !self.monsters[m].items.is_empty()) {
            // no one carried the hoard home (a town's defenders take it in at their gates): the lair lies open to
            // whoever comes for it
            let (hoard, pos) = (self.monsters[m].hoard, self.monsters[m].pos);
            let mut r = Ruin::new(format!("the lair of {first}"), pos, 2 + ((hoard / 300.0) as i64).min(6), 2.5);
            r.loot = std::mem::take(&mut self.monsters[m].items);
            self.monsters[m].hoard = 0.0;
            tale += &format!("; its lair lies open now, {}", r.name);
            self.add_ruin(r);
        }
        self.say("monsters", format!("{tale}."), false);
    }

    /// A maker of realm `k` makes a song of a dragon's slaying: the most gifted living artist of the realm (born
    /// `artistic`), as an epic if their people write and they are learned, else as a song. Returns how the chronicle
    /// tells it, or `None` when the realm has no maker (the slaying waits in `dragon_log` for a later one,
    /// `works::subject_for`). Draws one number (the work's quality).
    fn sing_of(&mut self, name: &str, short: &str, slayer: usize, k: usize) -> Option<String> {
        if k >= self.realms.len() || self.realms[k].extinct { return None; }
        let y = self.year;
        let g = gene("artistic");
        let maker = self.living.iter().copied().filter(|&c| { let ch = &self.chars[c];
            ch.alive && ch.realm == k && ch.has(g) && ch.adult(y) && ch.jailed_until <= y && !ch.undead })
            .max_by(|&a, &b| self.chars[a].attr(5, y).total_cmp(&self.chars[b].attr(5, y)).then(b.cmp(&a)))?;
        let p = self.chars[maker].people;
        let epic = self.cultures[p].era >= 1 && self.chars[maker].attr(4, y) >= 14.0;
        let kind = if epic { "epic" } else { "song" };
        let stem = crate::prose::title_case(&format!("the fall of {short}"));
        let title = if epic { format!("The Lay of {stem}") } else { format!("A Song of {stem}") };
        let title = if self.works.iter().any(|w| w.title == title) { format!("{title} of {}", self.chars[maker].name) } else { title };
        // a great deed lifts what is made of it
        let q = (self.quality_of(maker) + 10.0).min(100.0);
        let home = self.chars[maker].home;
        let town = if home != NONE && self.towns[home].alive { home } else { self.capital_of(k) };
        let subject = format!("the slaying of {name} by {} in year {y}", self.chars[slayer].name);
        let w = self.add_work(kind, title.clone(), maker, subject, q, k, town);
        self.works[w].hero = if epic { slayer } else { NONE };
        if epic && town != NONE { self.works[w].copies.push(town); }
        let mn = self.chars[maker].name.clone();
        self.note(w, format!("made by {mn} of the slaying of {short}"));
        self.gain_fame(maker, "artist", q);
        self.life(maker, "culture", format!("Makes {title}, of the fall of {short}."));
        Some(format!("{} makes {} of it", self.who(maker), crate::prose::a(kind)))
    }

    /// The strongest Dragonslayer of realm `k` fit to lead a host: alive, grown, whole enough to ride, not in a cell.
    fn dragonslayer_of(&self, k: usize) -> Option<usize> {
        let ds = CLASSES.iter().position(|c| c.name == "Dragonslayer")?;
        let y = self.year;
        self.living.iter().copied().filter(|&c| { let ch = &self.chars[c];
            ch.alive && ch.realm == k && ch.adult(y) && ch.hp >= 40.0 && ch.jailed_until <= y && ch.classes.iter().any(|x| x.0 == ds) })
            .max_by(|&a, &b| self.cr(&self.chars[a], true).total_cmp(&self.cr(&self.chars[b], true)).then(b.cmp(&a)))
    }

    /// Whether a band (`members`) dares a dragon quest against dragon `m`: three or more, not mostly of a faith that
    /// holds the dragons gods, and its odds against the dragon's guard at least `DARE`. Reads the world and draws
    /// nothing.
    pub fn band_dares(&self, members: &[usize], m: usize) -> bool {
        let mo = &self.monsters[m];
        if members.len() < 3 || !mo.alive || mo.kind != "dragon" || self.dragon_hidden(m) { return false; }
        let faithful = members.iter().filter(|&&h| self.venerates(self.chars[h].religion)).count();
        if 2 * faithful >= members.len() { return false; }
        let guard = self.dragon_guard(m);
        odds(self.strength(members, guard), guard) >= DARE
    }

    /// The dragon a hero who holds the Dragonslayer calling goes after when sent hunting: the nearest on their land
    /// within `HUNT_REACH` of their home, not hiding, that they dare alone (`DARE`, their strength against its guard).
    /// None for anyone else: the guild never sends a lone hero at a dragon. Reads the world and draws nothing.
    pub fn dragon_quarry(&self, h: usize, home: usize) -> Option<usize> {
        let ds = CLASSES.iter().position(|c| c.name == "Dragonslayer")?;
        let c = &self.chars[h];
        if !c.classes.iter().any(|x| x.0 == ds) || self.venerates(c.religion) || home == NONE { return None; }
        let (pos, lid) = (self.towns[home].pos, self.towns[home].landmass);
        let mine = self.cr(c, true) * self.mods(c)[5];
        self.beasts.iter().copied().filter(|&m| { let mo = &self.monsters[m];
            mo.alive && mo.kind == "dragon" && mo.landmass == lid && !self.dragon_hidden(m) && mdist(mo.pos, pos) <= HUNT_REACH && odds(mine, self.dragon_guard(m)) >= DARE })
            .min_by(|&a, &b| mdist(self.monsters[a].pos, pos).total_cmp(&mdist(self.monsters[b].pos, pos)).then(a.cmp(&b)))
    }

    /// The realms dragon `m` is at war with march against it: those whose towns it burned last year, and those its
    /// wrath is on (a tithe they stopped, a host or band it beat, a town it came back to burn), who would rather strike
    /// first. A realm marches if it has a Dragonslayer to lead its host, a town on the dragon's land, a crown that can
    /// pay the muster and a ruler with the stomach for it, does not pay it tithe, does not hold the dragons gods, and its
    /// marshal reckons the host one chance in twenty or better. One host a dragon a year. The host counts for
    /// `HOST_SHARE` of the realm's force (`fates::crown_force`) with the Dragonslayer's own strength; win or lose it loses
    /// regiments, a tenth on a win and a third on a loss, and the Dragonslayer is burned.
    pub(crate) fn dragon_hosts(&mut self, dragons: &[usize]) {
        let y = self.year;
        for &m in dragons {
            if !self.monsters[m].alive || self.dragon_hidden(m) { continue; }
            let lid = self.monsters[m].landmass;
            let mut hit: Vec<usize> = (0..self.towns.len()).filter(|&t| self.towns[t].alive && self.towns[t].raided_by == m && self.towns[t].raided == Some("lost"))
                .map(|t| self.towns[t].realm).collect();
            hit.extend(self.monsters[m].wrath.iter().filter(|w| w.1 > y).map(|w| w.0));
            hit.sort_unstable();
            hit.dedup();
            for k in hit {
                if k >= self.realms.len() || !self.active(k) || self.monsters[m].tributaries.iter().any(|x| x.0 == k) || self.venerates(self.realms[k].faith) { continue; }
                if !self.alive_towns_of(k).iter().any(|&t| self.towns[t].landmass == lid) { continue; }
                let Some(ds) = self.dragonslayer_of(k) else { continue };
                let champion = self.cr(&self.chars[ds], true) * self.mods(&self.chars[ds])[5];
                if odds(champion + HOST_SHARE * self.crown_force(k), self.dragon_guard(m)) < DARE / 3.0 { continue; }
                let r = self.realms[k].ruler;
                let rc = &self.chars[r];
                let will = if rc.has_trait("craven") { 0.0 } else if rc.has_trait("brave") || rc.has_trait("wrathful") || rc.has_trait("arrogant") || rc.has_trait("zealous") { 0.5 } else { 0.25 };
                let whole = self.crown_force(k);
                let cost = 20.0 + 0.02 * whole;
                if self.realms[k].gold < cost || self.rng.random() >= will { continue; }
                self.realms[k].gold -= cost;
                let mname = self.monsters[m].name.clone();
                self.books.push((k, "muster", -cost, format!("a host against {mname}"), NONE));
                let force = champion + HOST_SHARE * whole;
                let cap = self.capital_of(k);
                let t = format!("**The host of {} rides against {mname},** with {} the Dragonslayer at its head.", self.realms[k].name, self.who(ds));
                self.say("monsters", t, false);
                let foe = Foe { realm: k, town: cap, who: ds, how: "host", beast: NONE };
                let guard = self.dragon_guard(m);
                let out = self.dragon_bout(m, force, &foe);
                let share = if out == "beaten" { 0.35 } else { 0.1 };
                let mut lost = 0u32;
                for x in self.realms[k].maa.iter_mut() { let l = (x.1 as f64 * share).round() as u32; x.1 -= l; lost += l; }
                self.realms[k].maa.retain(|x| x.1 > 0);
                let d = if out == "beaten" { self.rng.uniform(50.0, 140.0) } else { self.rng.uniform(5.0, 50.0) } * 2.0 * guard / (guard + force).max(1.0);
                self.hurt(ds, d, format!("was burned leading the host of {} against {mname}", self.realms[k].name), m, NONE);
                let fell = if self.chars[ds].alive { String::new() } else { format!(", and {} falls with them", self.chars[ds].name) };
                let regs = match lost { 0 => "its men are scattered".to_string(), 1 => "one regiment is lost".to_string(), n => format!("{} are lost", crate::prose::count_words(n as i64, "regiment")) };
                let t = match out {
                    "beaten" => Some(format!("**The host of {} is burned** on the slopes below the lair of {mname}: {regs}{fell}.", self.realms[k].name)),
                    "fled" => Some(format!("The host of {} comes home from the mountain: {regs}{fell}.", self.realms[k].name)),
                    _ => if lost > 0 || !fell.is_empty() { Some(format!("The host of {} pays for the slaying: {regs}{fell}.", self.realms[k].name)) } else { None },
                };
                if let Some(t) = t { self.say("monsters", t, out == "slain"); }
                break;
            }
        }
    }

    /// A calamity near a dragon's lair fights it (one chance in four a year): the dragon's guard against the calamity's
    /// strength. A dragon that wins turns it back, wounded by half the dragon's strength (a calamity is never killed
    /// so: it goes on, weaker).
    pub(crate) fn calamity_meets_dragon(&mut self, c: usize) {
        if !self.monsters[c].alive { return; }
        let (lid, pos, world) = (self.monsters[c].landmass, self.monsters[c].pos, self.monsters[c].world);
        let Some(d) = self.beasts.iter().copied().filter(|&d| { let mo = &self.monsters[d];
            mo.alive && mo.kind == "dragon" && !self.dragon_hidden(d) && (world || mo.landmass == lid) && mdist(mo.pos, pos) <= 25.0 })
            .min_by(|&a, &b| mdist(self.monsters[a].pos, pos).total_cmp(&mdist(self.monsters[b].pos, pos)).then(a.cmp(&b))) else { return };
        if self.rng.random() >= 0.25 { return; }
        let force = self.monsters[c].power;
        let foe = Foe { realm: NONE, town: NONE, who: NONE, how: "calamity", beast: c };
        let out = self.dragon_bout(d, force, &foe);
        let fire = self.monsters[d].power.max(0.0) * if out == "beaten" { 0.5 } else { 0.2 };
        self.monsters[c].power = (self.monsters[c].power - fire).max(1.0);
        if out == "beaten" {
            let t = format!("**{} turns {} back** over {}: the sky burns for a night, and the calamity goes on wounded.", self.monsters[d].name, self.monsters[c].name, self.land_name(lid));
            self.say("monsters", t, false);
        }
    }

    /// Dragon `m` burnt town `s` of realm `f` (a raid it won): its first burning, for one hatched in the world, is
    /// told; so is a burning that pays for a stopped tithe.
    pub(crate) fn dragon_burns(&mut self, m: usize, s: usize, f: usize) {
        self.monsters[m].burnt += 1;
        let (name, tname) = (self.monsters[m].name.clone(), self.towns[s].name.clone());
        if self.monsters[m].burnt == 1 && !self.monsters[m].parents.is_empty() {
            let t = format!("{name}, hatched in year {}, burns its first town: {tname}.", self.monsters[m].born);
            self.say("monsters", t, false);
        }
        if let Some(gi) = self.monsters[m].grudges.iter().position(|g| g.why == "tithe" && g.realm == f) {
            let g = self.monsters[m].grudges.remove(gi);
            let t = format!("{} burns {tname}: the tithe {} stopped in year {} is paid in fire.", self.dragon_short(m), self.realms[f].name, g.year);
            self.say("monsters", t, false);
        }
    }

    /// Dragon `d` keeps beast `m` off town `s`, which pays it tithe: half its strength in fire, and the raid is turned
    /// back (or the beast burnt to the bone).
    pub(crate) fn dragon_guards(&mut self, d: usize, m: usize, s: usize) {
        self.towns[s].raided = Some("repelled");
        self.towns[s].raided_by = m;
        let fire = 0.5 * self.monsters[d].power.max(0.0);
        self.hit(m, fire);
        let (dn, mn, tn) = (self.dragon_short(d), self.monsters[m].name.clone(), self.towns[s].name.clone());
        let end = if self.monsters[m].power <= 0.0 && self.monsters[m].alive {
            self.monsters[m].alive = false;
            self.on_monster_slain(m, NONE, "dragon");
            "burns it to the bone"
        } else { "drives it off" };
        let t = format!("{dn} comes down on {mn} at {tn}, which pays it tithe, and {end}.");
        self.say("monsters", t, true);
    }

    /// The grudges that have come due: a healed dragon (not hiding, at three quarters of its strength) goes back to
    /// the town it holds to blame (or the nearest town of that realm on its land), burns it, keeps its wrath on the
    /// realm ten years more, and hunts the one who hurt it if they live. One return a dragon a year; a grudge with
    /// nowhere left to go is let go.
    pub(crate) fn dragon_returns(&mut self, dragons: &[usize]) {
        let y = self.year;
        for &m in dragons {
            if !self.monsters[m].alive || self.dragon_hidden(m) || self.monsters[m].power < 0.75 * self.monsters[m].base { continue; }
            let Some(gi) = self.monsters[m].grudges.iter().position(|g| g.why != "tithe" && g.due <= y) else { continue };
            // a dragon does not seek out one stronger than itself (rules 44): while the one it holds to blame lives on its
            // land and would outmatch it, it keeps its grudge and its distance, and weighs them again in ten years
            let foe = self.monsters[m].grudges[gi].who;
            if foe != NONE && self.chars.has(foe) && self.chars[foe].alive && self.chars[foe].home != NONE
                && self.towns[self.chars[foe].home].landmass == self.monsters[m].landmass
                && self.cr(&self.chars[foe], true) > self.dragon_guard(m) {
                self.monsters[m].grudges[gi].due = y + 10;
                continue;
            }
            let g = self.monsters[m].grudges.remove(gi);
            let (lid, mp) = (self.monsters[m].landmass, self.monsters[m].pos);
            let town = if g.town != NONE && g.town < self.towns.len() && self.towns[g.town].alive && self.towns[g.town].landmass == lid { g.town }
                else if g.realm < self.realms.len() && !self.realms[g.realm].extinct {
                    self.alive_towns_of(g.realm).into_iter().filter(|&t| self.towns[t].landmass == lid)
                        .min_by(|&a, &b| mdist(self.towns[a].pos, mp).total_cmp(&mdist(self.towns[b].pos, mp)).then(a.cmp(&b))).unwrap_or(NONE)
                } else { NONE };
            if town == NONE { continue; }
            let (tname, k, short) = (self.towns[town].name.clone(), self.towns[town].realm, self.dragon_short(m));
            let st = dragon_stage(y - self.monsters[m].born);
            self.dragon_log.push((y, self.monsters[m].name.clone(), st, "returned", g.why, g.who));
            let what = if g.why == "egg" { "was robbed from" } else { "wounded it" };
            let ago = crate::prose::count_words(y - g.year, "year");
            let loss = crate::tables::MONSTER.iter().find(|x| x.0 == "dragon").map(|x| x.5).unwrap_or(0.15);
            self.assault(m, town, loss);
            let outcome = if !self.towns[town].alive { "nothing of it is left standing".to_string() }
                else if self.towns[town].raided == Some("lost") { format!("{tname} burns") }
                else { format!("the walls of {tname} hold, and it is driven off again") };
            let mut tail = String::new();
            if self.monsters[m].alive && g.who != NONE && self.chars.has(g.who) && self.chars[g.who].alive && self.chars[g.who].home != NONE
                && self.towns[self.chars[g.who].home].landmass == lid {
                let foe = self.who(g.who);
                let mine = self.cr(&self.chars[g.who], true);
                let guard = self.dragon_guard(m);
                if self.rng.random() < odds(mine, guard) { tail = format!("; {foe} meets it again, and lives"); }
                else {
                    let why = format!("was hunted down by {short}, which they had driven off in year {}", g.year);
                    self.kill_by_monster(g.who, why, m);
                    tail = format!("; it hunts down {foe}, who drove it off");
                }
            }
            if k < self.realms.len() && !self.realms[k].extinct {
                self.monsters[m].wrath.retain(|w| w.0 != k);
                self.monsters[m].wrath.push((k, y + 10));
            }
            let place = if g.why == "egg" { format!("{tname}, whose thief {what} its lair") } else { format!("{tname}, which {what}") };
            let t = format!("**{short} returns to {place} {ago} ago.** {}{tail}.", crate::prose::cap(&outcome));
            self.say("monsters", t, false);
        }
    }

    /// The young as they grow, each step told: the first flight at twenty, the first lair at fifty (a far place no
    /// other dragon holds, if the land has one), coming of age at 150; and the hatchlings in their first years, which
    /// a thief may try for.
    pub(crate) fn dragon_young(&mut self, dragons: &[usize]) {
        let y = self.year;
        for &m in dragons {
            if !self.monsters[m].alive || self.monsters[m].parents.is_empty() { continue; }
            let age = y - self.monsters[m].born;
            let mother = self.monsters[m].parents[0];
            let (name, pname) = (self.monsters[m].name.clone(), self.dragon_short(mother));
            match age {
                20 => {
                    let t = format!("{name}, hatched in the lair of {pname}, takes its first flight over {}.", self.nearest_town_name(self.monsters[m].pos));
                    self.say("monsters", t, true);
                }
                50 => self.first_lair(m, dragons),
                150 => { let t = format!("{name}, of the brood of {pname}, is grown: an adult wyrm now."); self.say("monsters", t, true); }
                _ => {}
            }
            if age < EGG_YEARS { self.steal_egg(m); }
        }
    }

    /// A young dragon of fifty leaves its parent's lair for a far place on its land where no other dragon is within
    /// `FIRST_LAIR_ROOM`, the one with the most game; with no such place it stays in its parent's shadow.
    fn first_lair(&mut self, m: usize, dragons: &[usize]) {
        let lid = self.monsters[m].landmass;
        let (lm, terrain) = (&self.map.landmass, &self.map.terrain);
        let cells = Self::remote_cells_in(self.map.h, self.map.w, &self.town_dist, &mut self.rng, &|r, c| terrain.at(r, c) != OCEAN && lm.at(r, c) == lid);
        let others: Vec<(usize, usize)> = dragons.iter().copied().filter(|&o| o != m && self.monsters[o].alive).map(|o| self.monsters[o].pos).collect();
        let free: Vec<(usize, usize)> = cells.into_iter().filter(|&p| others.iter().all(|&o| mdist(o, p) >= FIRST_LAIR_ROOM)).collect();
        let parent = self.dragon_short(self.monsters[m].parents[0]);
        let name = self.monsters[m].name.clone();
        let Some(&np) = free.iter().max_by(|&&a, &&b| self.game_near(a, 3).total_cmp(&self.game_near(b, 3)).then(b.cmp(&a))) else {
            let t = format!("{name} finds no lair of its own on {}, and stays in the shadow of {parent}.", self.land_name(lid));
            self.say("monsters", t, true);
            return;
        };
        let g0 = self.game_near(np, 3).max(1.0);
        let mo = &mut self.monsters[m];
        mo.pos = np;
        mo.settled = self.year;
        mo.game0 = Some(g0);
        mo.hungry = 0;
        let t = format!("{name} leaves the lair of {parent} and makes its first lair near {}.", self.nearest_town_name(np));
        self.say("monsters", t, false);
    }

    /// Someone who can raise a dragon in realm `k`: a grown dragon-merged person without a beast, else a beastspeaker
    /// of Beast Taming 60 or more without one, the most skilled first.
    fn raiser_in(&self, k: usize) -> Option<usize> {
        let y = self.year;
        let bt = crate::power::skill_ix("Beast Taming");
        let fit = |c: usize, g: &str| { let ch = &self.chars[c]; ch.alive && ch.realm == k && ch.adult(y) && ch.beast.is_none() && ch.has(gene(g)) };
        let best = |v: Vec<usize>| v.into_iter().max_by(|&a, &b| self.skill_val(&self.chars[a], bt).total_cmp(&self.skill_val(&self.chars[b], bt)).then(b.cmp(&a)));
        best(self.living.iter().copied().filter(|&c| fit(c, "dragon-merged")).collect())
            .or_else(|| best(self.living.iter().copied().filter(|&c| fit(c, "beastspeaker") && self.skill_val(&self.chars[c], bt) >= 60.0).collect()))
    }

    /// Hatchling `m` leaves the wild for realm `k` (stolen or sold): raised by whoever there can bond with it
    /// (`raiser_in`), or lost in its cage when no one can. Returns who raises it.
    fn take_hatchling(&mut self, m: usize, k: usize, how: &'static str, who: usize) -> Option<usize> {
        let y = self.year;
        self.monsters[m].alive = false;
        let st = dragon_stage(y - self.monsters[m].born);
        self.dragon_log.push((y, self.monsters[m].name.clone(), st, how, "", who));
        let raiser = self.raiser_in(k)?;
        let name = self.dragon_short(m);
        let life = BEASTS.iter().find(|b| b.0 == "dragon").map(|b| b.3).unwrap_or(1500.0);
        self.chars[raiser].beast = Some(("dragon", name.clone(), self.monsters[m].adult_base, y, life));
        self.dragon_riders.push((y, raiser, name, how));
        Some(raiser)
    }

    /// A thief near the lair tries for hatchling `m` (in its first `EGG_YEARS`, its parent near): the strongest
    /// thief, rogue or beastspeaker of any realm living within `THIEF_REACH` of it, one time in twelve or so a year.
    /// An attempt in the dark, as rules 27 has it: the thief's strength with surprise (`fates::SURPRISE`) against the
    /// hatchling's own guard and a share of its parent's, who is often away hunting. Caught, the thief burns, and the
    /// parent keeps a grudge against their town.
    fn steal_egg(&mut self, m: usize) {
        let Some(parent) = self.wing(m) else { return };
        let (pos, lid) = (self.monsters[m].pos, self.monsters[m].landmass);
        let y = self.year;
        let rogue = CLASSES.iter().position(|c| c.name == "Rogue");
        let beastspeaker = gene("beastspeaker");
        let thief = self.living.iter().copied().filter(|&c| { let ch = &self.chars[c];
            ch.alive && ch.adult(y) && ch.jailed_until <= y && ch.home != NONE && self.towns[ch.home].alive && self.towns[ch.home].landmass == lid
                && mdist(self.towns[ch.home].pos, pos) <= THIEF_REACH && ch.realm < self.realms.len() && !self.realms[ch.realm].extinct
                && (ch.profession == Some("thief") || ch.has(beastspeaker) || rogue.is_some_and(|r| ch.classes.iter().any(|x| x.0 == r))) })
            .max_by(|&a, &b| self.cr(&self.chars[a], true).total_cmp(&self.cr(&self.chars[b], true)).then(b.cmp(&a)));
        let Some(thief) = thief else { return };
        if self.rng.random() >= THEFT_CHANCE { return; }
        let guard = self.own_guard(m) + THIEF_WING * self.own_guard(parent);
        let mine = self.cr(&self.chars[thief], true) * crate::fates::SURPRISE;
        let (k, home) = (self.chars[thief].realm, self.chars[thief].home);
        let (hname, pname, tname) = (self.dragon_short(m), self.dragon_short(parent), self.towns[home].name.clone());
        let tw = self.who(thief);
        let due = y + self.rng.integers(EGG_GRUDGE_YEARS.0, EGG_GRUDGE_YEARS.1);
        self.monsters[parent].grudges.push(Grudge { realm: k, town: home, who: thief, year: y, due, why: "egg" });
        if self.rng.random() < odds(mine, guard) {
            let raised = match self.take_hatchling(m, k, "stolen", thief) {
                Some(r) => format!("{} raises it in {}", self.who(r), self.realms[k].name),
                None => format!("no one in {} can raise it, and it pines in its cage and dies", self.realms[k].name),
            };
            let t = format!("**An egg is stolen.** {tw} carries {hname} out of the lair of {pname} by night; {raised}. {pname} will come for {tname}.");
            self.say("monsters", t, false);
        } else {
            let why = format!("was burned in the lair of {pname}, reaching for its clutch");
            self.kill_by_monster(thief, why, parent);
            let t = format!("{tw} is caught in the lair of {pname} reaching for its clutch, and burned; {pname} will come for {tname}.");
            self.say("monsters", t, false);
        }
    }

    /// Whether dragon `m`'s land has room for a clutch: free territories (far places, `remote_cells_in`, at least
    /// `ROOM` from every dragon on the land and from each other) for each wyrmling already waiting in a lair on it, and
    /// one more. A land holds as many dragons as it has territories; this is the cap on breeding, in place of a cap on
    /// the whole world. Draws on the world's generator as `remote_cells_in` does.
    pub fn dragon_room(&mut self, m: usize) -> bool {
        let (lid, y) = (self.monsters[m].landmass, self.year);
        let on: Vec<usize> = self.beasts.iter().copied().filter(|&o| self.monsters[o].alive && self.monsters[o].kind == "dragon" && self.monsters[o].landmass == lid).collect();
        let waiting = on.iter().filter(|&&o| y - self.monsters[o].born < 50).count();
        let others: Vec<(usize, usize)> = on.iter().map(|&o| self.monsters[o].pos).collect();
        let (lm, terrain) = (&self.map.landmass, &self.map.terrain);
        let cells = Self::remote_cells_in(self.map.h, self.map.w, &self.town_dist, &mut self.rng, &|r, c| terrain.at(r, c) != OCEAN && lm.at(r, c) == lid);
        let mut free: Vec<(usize, usize)> = vec![];
        for p in cells {
            if others.iter().chain(free.iter()).all(|&o| mdist(o, p) >= ROOM) {
                free.push(p);
                if free.len() > waiting { return true; }
            }
        }
        false
    }

    /// The dragon that guards town `s` from other monsters: a living dragon, not hiding, on its land within
    /// `GUARD_REACH` of it, to which its realm pays tithe; the strongest if more than one.
    pub(crate) fn dragon_guarding(&self, s: usize) -> Option<usize> {
        let (k, pos, lid) = (self.towns[s].realm, self.towns[s].pos, self.towns[s].landmass);
        self.beasts.iter().copied().filter(|&d| { let mo = &self.monsters[d];
            mo.alive && mo.kind == "dragon" && mo.landmass == lid && !self.dragon_hidden(d) && mdist(mo.pos, pos) <= GUARD_REACH && mo.tributaries.iter().any(|x| x.0 == k) })
            .max_by(|&a, &b| self.monsters[a].power.total_cmp(&self.monsters[b].power).then(b.cmp(&a)))
    }

    /// Whether the tithe sent from `towns` (a realm's towns under a dragon) fails for famine this year: towns holding
    /// most of their people are short past `TITHE_FAMINE`, and there are no cattle to send up the mountain. Gives the
    /// hungriest of them.
    pub(crate) fn tithe_famine(&self, towns: &[usize]) -> Option<usize> {
        let all: f64 = towns.iter().map(|&t| self.towns[t].pop).sum();
        let hungry: f64 = towns.iter().filter(|&&t| self.towns[t].famine > TITHE_FAMINE).map(|&t| self.towns[t].pop).sum();
        if hungry <= 0.5 * all { return None; }
        towns.iter().copied().max_by(|&a, &b| self.towns[a].famine.total_cmp(&self.towns[b].famine).then(b.cmp(&a)))
    }

    /// Long tribute becomes worship (`WORSHIP_YEARS`): someone of realm `kid` living under dragon `m`'s lair (a
    /// priest first, then the zealous, then the best speaker) proclaims a faith of the dragon in the town nearest the
    /// lair, its holy site. Its tenets are the dragons' veneration and one more; it begins as any faith does
    /// (`society::proclaim`), with a scripture, and spreads or dies as they do.
    pub(crate) fn worship(&mut self, m: usize, kid: usize, towns: &[usize], since: i64) {
        let y = self.year;
        let cult = self.monsters[m].cult;
        if y - since < WORSHIP_YEARS || (cult != NONE && cult < self.religions.len() && !self.religions[cult].dead) { return; }
        if self.rng.random() >= WORSHIP_CHANCE { return; }
        let mp = self.monsters[m].pos;
        let Some(&site) = towns.iter().min_by(|&&a, &&b| mdist(self.towns[a].pos, mp).total_cmp(&mdist(self.towns[b].pos, mp)).then(a.cmp(&b))) else { return };
        let speech = crate::power::skill_ix("Speech");
        let founder = self.living.iter().copied().filter(|&c| { let ch = &self.chars[c]; ch.alive && ch.realm == kid && ch.adult(y) && ch.home != NONE && towns.contains(&ch.home) })
            .max_by(|&a, &b| {
                let key = |c: usize| (self.chars[c].profession == Some("priest"), self.chars[c].has_trait("zealous"));
                key(a).cmp(&key(b)).then(self.skill_val(&self.chars[a], speech).total_cmp(&self.skill_val(&self.chars[b], speech))).then(b.cmp(&a))
            });
        let Some(founder) = founder else { return };
        let mut tenets: Vec<&'static str> = vec!["dragon veneration"];
        let others: Vec<&'static str> = TENETS.iter().map(|t| t.0).filter(|&t| t != "dragon veneration" && t != "pacifism" && t != "the Concord awaits").collect();
        tenets.push(others[self.rng.integers(0, others.len() as i64) as usize]);
        let short = self.dragon_short(m);
        let name = format!("the {} of {}", FAITH_A[self.rng.integers(0, FAITH_A.len() as i64) as usize], short.split(' ').next().unwrap_or(&short));
        let parent = self.chars[founder].religion;
        let id = self.religions.len();
        let teach = tenets.iter().map(|t| TENETS.iter().find(|x| x.0 == *t).unwrap().1).collect::<Vec<_>>().join("; ");
        self.religions.push(Religion { id, name: name.clone(), deity: short.clone(), tenets, founder, founded: y, people: self.chars[founder].people, parent,
                                       holy_site: site, peak: 0.0, followers: 0.0, dead: false });
        self.chars[founder].religion = id;
        self.shift(site, id, 0.3);
        self.write_scripture(founder, id, site);
        if self.chars[founder].profession.is_none() { self.chars[founder].profession = Some("priest"); }
        self.monsters[m].cult = id;
        let st = dragon_stage(y - self.monsters[m].born);
        self.dragon_log.push((y, self.monsters[m].name.clone(), st, "cult", "", founder));
        let t = format!("**A dragon is worshipped.** After {} of tithe, the folk of {} call {short} a god: {} proclaims {name}, and the lair above {} is a holy place. Its teachings: {teach}.",
                        crate::prose::count_words(y - since, "year"), self.towns[site].name, self.who(founder), self.towns[site].name);
        self.say("faith", t, false);
        self.gain_fame(founder, "prophet", 100.0);
    }

    /// The ruler of realm `kid`, where dragon `m` is worshipped (its faith's holy site is a town of the realm, or the
    /// realm's faith or the ruler's own is that faith), makes a pact at its lair: a year's revenue into its hoard, and
    /// the dragon's blood in their line (`dragonblood`, which passes to their children as the power bloods do). One
    /// chance in thirty-three a year; never twice for one ruler.
    pub(crate) fn pact(&mut self, m: usize, kid: usize) {
        let cult = self.monsters[m].cult;
        let r = self.realms[kid].ruler;
        let g = gene("dragonblood");
        if cult == NONE || cult >= self.religions.len() || self.religions[cult].dead || r == NONE || !self.chars[r].alive || self.chars[r].has(g) { return; }
        let site = self.religions[cult].holy_site;
        let hosts = site != NONE && site < self.towns.len() && self.towns[site].alive && self.towns[site].realm == kid;
        if !hosts && self.realms[kid].faith != cult && self.chars[r].religion != cult { return; }
        if self.rng.random() >= PACT_CHANCE { return; }
        let revenue = (self.realms[kid].income * self.realms[kid].tax_now).max(0.0);
        let gift = revenue.min(self.realms[kid].gold);
        if gift < 1.0 { return; }
        self.realms[kid].gold -= gift;
        self.monsters[m].hoard += gift;
        let note = format!("a pact with {}", self.dragon_short(m));
        self.books.push((kid, "dragon tribute", -gift, note, r));
        let fx = GENETIC_FX[g];
        let c = &mut self.chars[r];
        c.genetic.push(g);
        c.latent.retain(|&x| x != g);
        for i in 0..6 { c.attrs[i] += fx[i]; }
        c.prowess += fx[6]; c.talent = (c.talent + fx[7]).min(10.0); c.life *= fx[8];
        let y = self.year;
        let st = dragon_stage(y - self.monsters[m].born);
        self.dragon_log.push((y, self.monsters[m].name.clone(), st, "pact", "", r));
        let short = self.dragon_short(m);
        self.life(r, "magic", format!("Made a pact with {short} at its lair, and drank of its blood."));
        let line = if self.chars[r].house != NONE { format!("dragon blood runs in {} now", self.houses[self.chars[r].house].name) } else { "dragon blood runs in their line now".into() };
        let t = format!("**A dragon's pact.** {} climbs to the lair of {short} with {} gold and drinks of its blood; {line}.", self.who(r), crate::economy::thousands(gift));
        self.say("magic", t, false);
    }

    /// Realm `kid`, paying dragon `m` tithe since `since`, buys a hatchling of its clutch (`BARGAIN_YEARS` paid, a
    /// hatchling in its first `EGG_YEARS` in the lair, someone at home to raise it, twice a year's revenue in the
    /// treasury): dragons love gold above their young. One chance in ten a year.
    pub(crate) fn egg_bargain(&mut self, m: usize, kid: usize, since: i64) {
        let y = self.year;
        if y - since < BARGAIN_YEARS { return; }
        let Some(h) = self.monsters[m].children.iter().copied().find(|&h| self.monsters[h].alive && y - self.monsters[h].born < EGG_YEARS) else { return };
        if self.raiser_in(kid).is_none() { return; }
        let price = 2.0 * (self.realms[kid].income * self.realms[kid].tax_now).max(1.0);
        if self.realms[kid].gold < price || self.rng.random() >= BARGAIN_CHANCE { return; }
        self.realms[kid].gold -= price;
        self.monsters[m].hoard += price;
        let (hname, pname) = (self.dragon_short(h), self.dragon_short(m));
        self.books.push((kid, "dragon tribute", -price, format!("an egg of {pname}"), NONE));
        let r = self.realms[kid].ruler;
        let Some(raiser) = self.take_hatchling(h, kid, "bought", r) else { return };
        let t = format!("**An egg for gold.** {} pays {pname} {} gold for {hname}, of its clutch; {} raises it.", self.who(r), crate::economy::thousands(price), self.who(raiser));
        self.say("monsters", t, false);
    }

    /// The dragons in numbers, for the bestiary (`metrics`, metrics.json, the books): ever, alive by stage, dead, slain
    /// and by whom, taken from the wild, generations, kills, titles, flights, returns, tributes, cults, pacts, eggs and
    /// towns burnt. Reads the world and draws nothing.
    pub fn dragon_bestiary(&self) -> Vec<(&'static str, f64)> {
        let y = self.year;
        let all: Vec<&Monster> = self.monsters.iter().filter(|m| m.kind == "dragon").collect();
        let alive: Vec<&&Monster> = all.iter().filter(|m| m.alive).collect();
        let stage = |s: usize| alive.iter().filter(|m| stage_ix(y - m.born) == s).count() as f64;
        let log = |what: &str| self.dragon_log.iter().filter(|e| e.3 == what).count() as f64;
        let by = |how: &str| self.dragon_log.iter().filter(|e| e.3 == "slain" && e.4 == how).count() as f64;
        let slain = log("slain");
        let named = by("band") + by("host") + by("calamity") + by("defenders") + by("shinobi");
        vec![
            ("dragon_ever", all.len() as f64),
            ("dragon_alive", alive.len() as f64),
            ("dragon_dead", (all.len() - alive.len()) as f64),
            ("dragon_wyrmlings", stage(0)),
            ("dragon_young", stage(1)),
            ("dragon_adults", stage(2)),
            ("dragon_elders", stage(3)),
            ("dragon_ancients", stage(4)),
            ("dragon_slain", slain),
            ("dragon_slain_by_bands", by("band")),
            ("dragon_slain_by_hosts", by("host")),
            ("dragon_slain_by_calamities", by("calamity")),
            ("dragon_slain_by_defenders", by("defenders")),
            ("dragon_slain_by_shinobi", by("shinobi")),
            ("dragon_slain_otherwise", slain - named),
            ("dragon_slain_elder_or_older", self.dragon_log.iter().filter(|e| e.3 == "slain" && matches!(e.2, "elder" | "ancient")).count() as f64),
            ("dragon_died_of_age", log("died")),
            ("dragon_taken", self.dragon_riders.iter().filter(|r| r.3 != "inherited").count() as f64),
            ("dragon_generations", all.iter().map(|m| m.generation).max().unwrap_or(0) as f64),
            ("dragon_kills", all.iter().map(|m| m.kills as f64).sum()),
            ("dragon_titles", alive.iter().filter(|m| m.title.is_some()).count() as f64),
            ("dragon_flights", log("fled")),
            ("dragon_returns", log("returned")),
            ("dragon_tributes", log("tribute")),
            ("dragon_tributes_lapsed", log("lapsed")),
            ("dragon_cults", log("cult")),
            ("dragon_pacts", log("pact")),
            ("dragon_hatched", log("hatched")),
            ("dragon_eggs_stolen", log("stolen")),
            ("dragon_eggs_bought", log("bought")),
            ("dragon_towns_burnt", all.iter().map(|m| m.burnt as f64).sum()),
        ]
    }
}
