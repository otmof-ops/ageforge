//! The year at court (dynasty.py): deaths and births, marriages and alliances, regencies, plots, and succession
//! by each realm's law, with epithets for the reigns that end and wars for contested thrones.
//! (Heroes join the pools with slice 6; partition of tribal lands with titles, slice 4.)

use crate::people::*;
use crate::state::State;
use crate::tables::*;

/// How much less likely each child already born, by any husband, makes the next (`births`). 0.92 since rules 13, when
/// more marriages were cut short by a death and none was made again; remarriage (rules 23) left children per married
/// woman inside rules 20's spread at 0.92, and 0.9 put it below (`PORT.md`).
pub const PARITY: f64 = 0.92;
/// A widower's yearly odds of wedding again against one never wed, while no older than a woman's fertile years; they
/// fall to nought at four fifths of the lifespan. Widowers remarried more often and sooner than widows (Schofield and
/// Wrigley 1981): as readily as the never wed, here.
pub const WIDOWER: f64 = 1.0;
/// A widow's, while no older than the middle of her fertile years; they fall to nought at their end.
pub const WIDOW: f64 = 0.6;
/// What each living child not yet grown leaves of a widow's odds (a widower's children do not cut his).
pub const WIDOW_CHILD: f64 = 0.8;
/// Whole years from the death before a widower may wed again, and a widow (a year of mourning, then the year's turn).
pub const WIDOWER_MOURNS: i64 = 1;
pub const WIDOW_MOURNS: i64 = 2;

/// The yearly odds that a court's plotters murder its ruler, for each point of the most dangerous plotter's intrigue
/// over the guard (`plots`), and the most that one plotter makes them. Until rules 30 the odds were 1.5% a point and
/// rolled for each plotter; read once for the ruler, with the plotters' resolve and reach and the hired knives in the
/// same roll, 1% a point gives about one murder in 100 years of finished human reigns over the usual twelve seeds,
/// Eisner's rate (2011: 1,003 per 100,000 ruler-years).
const PLOT_ODDS: f64 = 0.01;
const PLOT_ONE: f64 = 0.08;
/// More plotters raise the odds by this much for each step in the square root of their number: four plotters are
/// half again as dangerous as one, nine twice as dangerous.
const PLOT_CROWD: f64 = 0.5;
/// The most a court of enemies makes them, before the pace of the people's lives.
const PLOT_MOST: f64 = 0.12;
/// What the court's Bodyguard adds to the guard against plots.
const PLOT_BODYGUARD: f64 = 3.0;
/// How far dislike alone drives a plotter towards murder, against the half or more that ambition, a claim of blood,
/// the regency, a vendetta or hatred each add.
const PLOT_DISLIKE: f64 = 0.25;
/// How near a plotter who is not of the court (a renowned lord of the realm) stands to the ruler.
const PLOT_AFAR: f64 = 0.5;
/// The yearly odds that the spymaster uncovers one of the court's plots, for each point of their intrigue (`plots`):
/// one roll a year for the court, which more plotters raise as they raise the murder roll (`PLOT_CROWD`). Until rules
/// 46 the spymaster rolled these odds for every plotter every year, so a crowded court sent three times as many to
/// their deaths once rules 35 to 37 tripled the plotters, and their executions were three quarters of all tyranny.
const UNCOVER_ODDS: f64 = 0.002;

/// The one of `among` (indices into `w`) on whom the point `x`, between 0 and the sum of their weights, falls: the plotter
/// the spymaster finds out, likelier the more dangerous. The last of them if `x` runs past the sum.
fn pick_one(w: &[f64], among: &[usize], x: f64) -> usize {
    let mut x = x;
    for &i in among { if x < w[i] { return i; } x -= w[i]; }
    among[among.len() - 1]
}

/// The yearly odds that a spymaster of `intrigue` uncovers one of the court's plots, when the plotters' reach adds up to
/// `near` (a plotter at court 1, one afar `PLOT_AFAR`): `UNCOVER_ODDS` a point, raised by the crowd as the murder roll is.
fn uncover_odds(intrigue: f64, near: f64) -> f64 { UNCOVER_ODDS * intrigue * (1.0 + PLOT_CROWD * (near.max(1.0).sqrt() - 1.0)) }
/// A hired blade's skill (Sneak, half its Blade, a third of its Alchemy), read as a plotter's intrigue.
const KNIFE_SCALE: f64 = 8.0;
/// How far a paid contract drives the blade: a professional's resolve, short of a vendetta's.
const KNIFE_PAID: f64 = 0.75;

/// What a match into another realm's royal family adds to its score (`find_match`), in the score's own units (renown,
/// which a house's mind weighs at 1 to begin with): this for a realm as mighty as the seeker's whose lands touch it,
/// more or less as the other's might is more or less (twice its share of the two realms' might), and half as much for
/// one that does not border it. Design: about the renown of the most renowned tenth of a court at year 300 (45 to 191
/// on the plain worlds of rules 31), so a royal match across a border outweighs a lesser house abroad
/// (`research/2026-12-09-marriage-market/`).
pub const ALLIANCE_WORTH: f64 = 100.0;
/// How much older than the age a court looks for (the seeker's own, or for a widower a bride about eight years younger)
/// a husband may be, and a wife, in human years (each people's are scaled by its fertile years against humans'). The
/// marriages of English kings from William I to Henry VI, widowers' aside, ran from the wife eleven years older (Eleanor
/// of Aquitaine) to the husband twenty-one, eleven of fourteen with the husband nought to sixteen years older
/// (`research/2026-12-09-marriage-market/`). A spouse used to be made up within five years of the age sought; a noble
/// sought at any age gave old brides of few children.
pub const MATCH_HUSBAND_OLDER: f64 = 15.0;
pub const MATCH_WIFE_OLDER: f64 = 5.0;
/// How many generations back a common ancestor bars a match: the Fourth Lateran Council (1215) forbade marriage
/// within the fourth degree, counted back to the common ancestor, so fourth cousins could wed and third cousins could
/// not ([Wikipedia, Consanguinity](https://en.wikipedia.org/wiki/Consanguinity)). Until rules 32 a court might not
/// wed anyone of its own house, however distant, and might wed a first cousin of another.
pub const KIN_DEGREES: usize = 4;
/// The nearest kin a court weds by dispensation, where no match outside the degrees is to be had: none who share a
/// grandparent (the second degree) or nearer. Courts bought dispensations for the third and fourth degrees as
/// a matter of course (nine of the eleven marriages of Spanish monarchs from 1450 to 1661 were between kin:
/// [Wikipedia, Royal intermarriage](https://en.wikipedia.org/wiki/Royal_intermarriage)); a small world's few noble
/// houses are all kin within four generations in a century or two.
pub const KIN_DISPENSED: usize = 2;
/// No court weds into a realm it is on worse terms with than this (relation, -100 to 100): the old rule's floor.
pub const MATCH_RELATION_FLOOR: f64 = -30.0;

/// The kinds of court marriage counted in `State::court_weddings` for each people, by the seeker's (`marriages`): to a
/// noble of the realm, into another realm's royal family (an alliance), to another house of another realm, to a child
/// of the realm's townsfolk (the last resort, `lesser_match`), and a seeker who found no one that year; and beside
/// them, the marriages of kin by dispensation.
pub const WED_HOME: usize = 0;
pub const WED_ALLIANCE: usize = 1;
pub const WED_ABROAD: usize = 2;
pub const WED_LESSER: usize = 3;
pub const WED_NONE: usize = 4;
/// Of the court marriages, those between kin within the fourth degree, by dispensation (`KIN_DISPENSED`).
pub const WED_DISPENSED: usize = 5;

/// The year's marriage market, read off the world before the courts seek (`dynasty_year`, `State::marriage_market`; it
/// draws nothing): the nobles free to wed in each realm, men and women apart, and which realms' lands touch. A seeker's
/// pool is gathered from it realm by realm, never from every adult of every realm (#75 part 2); whoever weds, dies or
/// leaves during the year is judged again as they are sought (`find_match`).
pub struct MarriageMarket {
    /// For each realm, its nobles free to wed, men and then women, each in id order: a person of a house, not a hero
    /// on the road, grown, never wed and of an age to (`FERTILE_END`), or widowed and out of mourning (`wed_odds`).
    free: Vec<[Vec<usize>; 2]>,
    /// Whether two realms' lands touch (`n * n`, read off the map's owners this year).
    touch: Vec<bool>,
    n: usize,
}

impl MarriageMarket {
    /// Whether the lands of realms `a` and `b` touch.
    pub fn touches(&self, a: usize, b: usize) -> bool { a < self.n && b < self.n && self.touch[a * self.n + b] }
    /// The nobles of realm `k` free to wed, of one sex.
    pub fn free_of(&self, k: usize, female: bool) -> &[usize] { self.free.get(k).map(|f| f[female as usize].as_slice()).unwrap_or(&[]) }
}

impl State {
    /// A person dies (world.kill): legacy passes to the children, the realm hears of a ruler's death.
    pub fn kill(&mut self, cid: usize, cause: String) {
        self.kill_by(cid, cause, false, NONE);
    }

    pub fn kill_by(&mut self, cid: usize, cause: String, quiet: bool, by: usize) {
        if !self.chars[cid].alive { return; }
        let y = self.year;
        let c = &mut self.chars[cid];
        c.alive = false;
        c.died = Some(y);
        c.cause = Some(cause.clone());
        // deeds done after the children were born still reach them (lineage.pass_legacy_on_death)
        let legacy = self.chars[cid].legacy.clone();
        for kid in self.chars[cid].children.clone() {
            if !self.chars[kid].alive { continue; }
            for &(kind, pts) in &legacy {
                let kl = &mut self.chars[kid].legacy;
                match kl.iter_mut().find(|x| x.0 == kind) { Some(x) => if pts * 0.5 > x.1 { x.1 = pts * 0.5 }, None => kl.push((kind, pts * 0.5)) }
            }
        }
        let why = cause.clone();
        self.life(cid, "lives", format!("Dies, aged {}: {why}.", self.chars[cid].age(y)));
        let sp = self.chars[cid].spouse;
        if sp != NONE && self.chars[sp].alive { let n = self.chars[cid].name.clone(); self.life(sp, "heart", format!("Their spouse, {n}, {why}.")); }
        self.on_parent_death(cid, by);
        self.heart_on_death(cid, by);
        if self.chars[cid].hero { let p = self.chars[cid].people; self.hero_guilds[p].deaths_total += 1; }
        let kh = if by != NONE { self.chars[by].house } else { NONE };
        self.legends_on_death(cid, &cause, kh);
        let heir = self.heir_of(cid);
        self.pass_beast(cid, heir);
        self.leave_heirloom(cid);
        self.inherit(cid, None);
        // their claims pass to their children, and their spouse's by marriage end (rules 42)
        self.claims_at_death(cid);
        let k = self.chars[cid].realm;
        if k < self.realms.len() && self.realms[k].ruler == cid && !self.chars[cid].hero && !quiet {
            // the cause is the record's own word (calibration reads it); the reign is told with it
            let (who, age) = (self.who(cid), self.chars[cid].age(y));
            let reign = self.chars[cid].ruled.map(|r| y - r.1).unwrap_or(0);
            let text = if reign <= 0 { format!("{who} {cause}, aged {age}, within a year of the crowning.") } else {
                let yrs = crate::prose::count(reign, "year");
                match crate::prose::pick(y, cid, k, 3) {
                    0 => format!("{who} {cause}, aged {age}, after {yrs} on the throne."),
                    1 => format!("After a reign of {yrs}, {who} {cause}, aged {age}."),
                    _ => format!("{who} {cause}, aged {age}; the reign had lasted {yrs}."),
                }
            };
            self.say("lives", text, false);
        }
        // an ambition not yet reached dies with its holder, and the people's mind learns from that too (otherwise
        // it would hear only from those who lived long enough to be judged late in life)
        if !self.chars[cid].ambition.is_empty() && self.chars[cid].ambition_met.is_none() { self.judge_ambition(cid, false); }
    }

    /// A year's chance of death, calibrated on the medieval elite and scaled to a lifespan.
    fn mortality(&self, c: &Character, a: i64) -> f64 {
        let mut h = a as f64 * 75.0 / c.life.max(1.0);
        // a grown person is past the perils of the cradle, however long their line lives: scaled by an ageless line's
        // span (a million years), a grown demon or succubus would stand in its first year for ever, and die of it at
        // an infant's rate; so did a grown elf of long-lived or elder blood (780 or 1,800 years) until 52 or 120
        if c.adult(self.year) { h = h.max(5.0); }
        let mut q = if h < 5.0 { 0.045 } else if h < 15.0 { 0.011 } else { 0.008 + 0.004 * (0.085 * (h - 30.0)).exp() };
        q *= 1.0 + (5.0 - c.health).max(0.0) / 3.0;
        let k = &self.realms[c.realm.min(self.realms.len() - 1)];
        if k.physician && c.house != NONE && c.house == k.house { q *= 0.7; }
        q
    }

    pub fn dynasty_year(&mut self) {
        let y = self.year;
        let t_mort = std::time::Instant::now();
        let living: Vec<usize> = self.living.iter().copied().filter(|&i| self.chars[i].alive).collect();
        for cid in living {
            let c = &self.chars[cid];
            let a = c.age(y);
            if !c.latent.is_empty() && c.adult(y) && a < 2 * ADULT[c.people] as i64 + 20 && self.rng.random() < 0.004 {
                self.awaken(cid, "in the prime of life");
            }
            let c = &self.chars[cid];
            if c.undead { continue; }
            if a as f64 > c.life * 1.3 {
                self.kill(cid, "died of old age".into());
            } else if self.rng.random() < self.mortality(c, a) {
                let frac = a as f64 / c.life.max(1.0);
                let why = if a < 1 { "died in infancy" } else if !c.adult(y) { "died in childhood" } else if frac < 0.75 { "died of illness" } else { "died of old age" };
                // sickness finds no hold in a being whose line no disease touches (`RACES`, as in a camp's flux): only
                // the years end them, and an ageless line not even those
                if why == "died of old age" || !self.race_immune(cid, "disease") { self.kill(cid, why.into()); }
            }
        }
        self.sub_tick("dynasty: deaths", t_mort);
        let t = std::time::Instant::now(); self.births(); self.sub_tick("dynasty: births", t);
        let (mut t_succ, mut t_plot, mut t_marry, mut t_court) = (0.0, 0.0, 0.0, 0.0);
        // the Quiet Hand's blades already on a contract this year: one blade, one contract
        let mut busy: Vec<usize> = vec![];
        let t = std::time::Instant::now();
        let market = self.marriage_market();
        t_marry += t.elapsed().as_secs_f64();
        for k in 0..self.realms.len() {
            if self.realms[k].extinct { continue; }
            let t = std::time::Instant::now();
            let r = self.realms[k].ruler;
            if r == NONE || !self.chars[r].alive {
                let how = if r != NONE { self.chars[r].cause.clone().unwrap_or_default() } else { "the throne lay empty".into() };
                self.succeed(k, &how);
                if self.realms[k].extinct || self.realms[k].ruler == NONE { continue; }
            }
            t_succ += t.elapsed().as_secs_f64();
            let t = std::time::Instant::now();
            self.regency(k);
            // a regent who takes the throne from the cradle may already wear another crown: the two realms are then
            // one (`unite_crowns`), and this one is no more and has no ruler to plot against
            if self.realms[k].extinct || self.realms[k].ruler == NONE { continue; }
            self.plots(k, &mut busy);
            t_plot += t.elapsed().as_secs_f64();
            let r = self.realms[k].ruler;
            if r != NONE && !self.chars[r].alive {
                let how = self.chars[r].cause.clone().unwrap_or_default();
                self.succeed(k, &how);
            }
            // the same after a plot: the plotter crowned may rule elsewhere, or the line may have ended
            if self.realms[k].extinct || self.realms[k].ruler == NONE { continue; }
            let t = std::time::Instant::now();
            self.marriages(k, &market);
            self.princes_errant(k);
            t_marry += t.elapsed().as_secs_f64();
            let t = std::time::Instant::now();
            for c in self.court(k) {
                if !self.chars[c].hero {
                    let xp = if self.chars[c].age(y) < ADULT[self.realms[k].people] as i64 + 20 { 40.0 } else { 8.0 };
                    self.gain_xp(c, xp);
                }
            }
            t_court += t.elapsed().as_secs_f64();
            let h = self.realms[k].house;
            if h != NONE { self.houses[h].prestige += 1.0; self.houses[h].reign_years += 1; }
        }
        for (n, v) in [("dynasty: succession", t_succ), ("dynasty: regency and plots", t_plot), ("dynasty: marriages", t_marry), ("dynasty: court xp", t_court)] {
            match self.phase_times.iter_mut().find(|x| x.0 == n) { Some(x) => x.1 += v, None => self.phase_times.push((n, v)) }
        }
        let t = std::time::Instant::now(); self.councils(); self.council_effects(); self.sub_tick("dynasty: councils", t);
    }

    /// Brave or ambitious young courtiers, neither the ruler nor the heir, leave the court to become heroes
    /// (dynasty.princes_errant).
    fn princes_errant(&mut self, k: usize) {
        let y = self.year;
        let r = self.realms[k].ruler;
        if r == NONE { return; }
        let heir = self.chars[r].children.iter().copied().min_by_key(|&i| self.chars[i].born).unwrap_or(NONE);
        // the realm's heroes are counted when the first courtier fit to go is found: nothing changes before then
        let mut n: Option<usize> = None;
        let adult = ADULT[self.realms[k].people] as i64;
        for c in self.court(k) {
            let cc = &self.chars[c];
            if c == r || c == heir || cc.hero || !cc.adult(y) || cc.age(y) > adult + 25 || !(cc.has_trait("brave") || cc.has_trait("ambitious")) { continue; }
            let n = n.get_or_insert_with(|| self.living.iter().filter(|&&i| self.chars[i].alive && self.chars[i].hero && self.chars[i].realm == k).count());
            if *n < crate::heroes::HERO_CAP + 2 && self.rng.random() < 0.03 {
                self.chars[c].home = NONE;
                let why = format!("leaves the court of {} to seek glory", self.realms[k].name);
                self.start_hero(c, Some(why));
                *n += 1;
            }
        }
    }

    /// A power gene carried unseen wakes (lineage.awaken).
    pub fn awaken(&mut self, cid: usize, why: &str) {
        let mut lat = self.chars[cid].latent.clone();
        if lat.is_empty() { return; }
        lat.sort_by_key(|&g| GENETIC[g]);
        let g = lat[self.rng.integers(0, lat.len() as i64) as usize];
        let fx = GENETIC_FX[g];
        let before_tier = self.tier(&self.chars[cid]);
        let c = &mut self.chars[cid];
        c.latent.retain(|&x| x != g);
        c.genetic.push(g);
        for i in 0..6 { c.attrs[i] += fx[i]; }
        c.prowess += fx[6];
        c.talent = (c.talent + fx[7]).min(10.0);
        c.life *= fx[8];
        let what = POWER_GENES.iter().find(|p| p.0 == GENETIC[g]).map(|p| p.1).unwrap_or("");
        let text = format!("**The {} wakes in {}** {why}. It {what}.", GENETIC[g].replace("blood", " blood"), self.who(cid));
        self.say("magic", text, false);
        self.tier_rose(cid, before_tier);
    }

    fn births(&mut self) {
        let y = self.year;
        let mothers: Vec<usize> = self.living.iter().copied().filter(|&i| {
            let c = &self.chars[i];
            c.alive && c.female && c.spouse != NONE && !c.undead
        }).collect();
        for m in mothers {
            let dad = self.chars[m].spouse;
            if !self.chars[dad].alive { continue; }
            let (mum, d) = (&self.chars[m], &self.chars[dad]);
            let a = mum.age(y);
            let (adult, end) = (ADULT[mum.people] as i64, FERTILE_END[mum.people] as i64);
            if a < adult || a > end { continue; }
            let mut fec = if mum.has(gene("fecund")) || d.has(gene("fecund")) { 1.6 } else { 1.0 };
            if d.house == NONE && mum.house == NONE {
                if mum.children.len() >= 5 { continue; }
                fec *= 0.85;
            }
            let older = if a as f64 > adult as f64 + (end - adult) as f64 * 0.7 { 0.5 } else { 1.0 };
            // each child, by any husband, makes the next less likely (`PARITY`)
            let p = FERTILITY[mum.people] * fec * older * PARITY.powi(mum.children.len() as i32);
            if self.rng.random() >= p { continue; }
            let hs: Vec<(f64, usize)> = [dad, m].iter().filter(|&&p| self.chars[p].house != NONE)
                .map(|&p| (self.houses[self.chars[p].house].prestige, self.chars[p].house)).collect();
            let house = hs.iter().max_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1))).map(|x| x.1).unwrap_or(NONE);
            let pid = if house != NONE && self.chars[dad].house == house { self.chars[dad].realm } else { self.chars[m].realm };
            let kid = self.make_character(pid, y, None, dad, m, house);
            self.assign_origin(kid);
            let (kn, ks) = (self.chars[kid].name.clone(), if self.chars[kid].female { "daughter" } else { "son" });
            self.life(dad, "heart", format!("A {ks}, {kn}, is born."));
            self.life(m, "heart", format!("A {ks}, {kn}, is born."));
            self.heart_on_birth(kid);
            self.born_speaker(kid);
            self.legends_on_birth(kid);
            if !self.chars[m].undead && self.rng.random() < 0.012 { self.kill(m, "died in childbirth".into()); }
            if self.rng.random() < 0.27 { self.kill(kid, "died in infancy".into()); }
            if pid < self.realms.len() {
                let r = self.realms[pid].ruler;
                if r != NONE && (dad == r || m == r) {
                    let rare: Vec<&str> = self.chars[kid].genetic.iter().map(|&g| GENETIC[g])
                        .filter(|g| ["dragonblood", "starblood", "genius", "spellborn"].contains(g)).collect();
                    if !rare.is_empty() {
                        let (kn, parent, gift) = (self.chars[kid].name.clone(), self.who(r), rare.join(", "));
                        let text = match crate::prose::pick(y, kid, r, 3) {
                            0 => format!("A child, {kn}, is born to {parent}; the midwives speak of {gift}."),
                            1 => format!("{parent} has a child, {kn}: {gift}, by the midwives' telling."),
                            _ => format!("{kn}, born this year to {parent}, is marked from the cradle: {gift}, the midwives say."),
                        };
                        self.say("lives", text, false);
                    }
                }
            }
        }
    }

    /// The ruler and those close to the throne: the ones the crown marries off.
    pub fn court(&self, k: usize) -> Vec<usize> {
        let r = self.realms[k].ruler;
        if r == NONE { return vec![]; }
        let rc = &self.chars[r];
        let mut ids = vec![r];
        ids.extend(&rc.children);
        for &kid in &rc.children { ids.extend(&self.chars[kid].children); }
        for p in [rc.father, rc.mother] { if p != NONE { ids.extend(&self.chars[p].children); } }
        ids.sort();
        ids.dedup();
        ids.into_iter().filter(|&i| self.chars[i].alive).collect()
    }

    pub fn adults_of(&self, k: usize, house: usize) -> Vec<usize> {
        let y = self.year;
        self.living.iter().map(|&i| &self.chars[i]).filter(|c| c.alive && c.realm == k && c.adult(y) && (house == NONE || c.house == house)).map(|c| c.id).collect()
    }

    /// The year's marriage market (`MarriageMarket`): one pass over the living and one over the map's owners.
    pub fn marriage_market(&self) -> MarriageMarket {
        let (y, n) = (self.year, self.realms.len());
        let mut free: Vec<[Vec<usize>; 2]> = vec![[vec![], vec![]]; n];
        for &i in &self.living {
            let c = &self.chars[i];
            if !c.alive || c.realm >= n || c.house == NONE || c.hero || c.undead || !c.adult(y) { continue; }
            let open = if c.spouse == NONE { c.age(y) <= FERTILE_END[c.people] as i64 } else { self.wed_odds(i) > 0.0 };
            if open { free[c.realm][c.female as usize].push(i); }
        }
        // two realms touch where a cell of one's towns' land meets a cell of the other's (as `borders_and_diplomacy_with`)
        let (h, w) = (self.map.h, self.map.w);
        let town_realm: Vec<usize> = self.towns.iter().map(|t| t.realm).collect();
        let realm_of = |o: i64| if o < 0 { NONE } else { town_realm.get(o as usize).copied().unwrap_or(NONE) };
        let mut touch = vec![false; n * n];
        for r in 0..h {
            for c in 0..w {
                let a = self.owner.at(r, c);
                if a < 0 { continue; }
                for (rr, cc) in [(r, c + 1), (r + 1, c)] {
                    if rr >= h || cc >= w { continue; }
                    let b = self.owner.at(rr, cc);
                    if b < 0 || b == a { continue; }
                    let (fa, fb) = (realm_of(a), realm_of(b));
                    if fa != fb && fa < n && fb < n { touch[fa * n + fb] = true; touch[fb * n + fa] = true; }
                }
            }
        }
        MarriageMarket { free, touch, n }
    }

    /// The birth year a court looks for in a match for `c`, `d` years either way: their own, or for a widower a bride
    /// about eight years younger than he and young enough to bear. Reading it draws nothing.
    pub fn match_born(&self, c: usize, d: i64) -> i64 {
        let (y, cc) = (self.year, &self.chars[c]);
        if !cc.female && cc.spouse != NONE {
            let (adult, end) = (ADULT[cc.people] as i64, FERTILE_END[cc.people] as i64);
            y - ((cc.age(y) - 8).min(end - 8) + d).max(adult)
        } else { cc.born + d }
    }

    /// The births a match for `c` may have, first and last: about the age sought (`match_born`), a husband up to
    /// `MATCH_HUSBAND_OLDER` years older and a wife up to `MATCH_WIFE_OLDER`, in the seeker's people's years. Reading it
    /// draws nothing.
    pub fn match_births(&self, c: usize) -> (i64, i64) {
        let cc = &self.chars[c];
        let p = cc.people;
        let scale = (FERTILE_END[p] - ADULT[p]) / (FERTILE_END[0] - ADULT[0]);
        let (husband, wife) = ((MATCH_HUSBAND_OLDER * scale).round() as i64, (MATCH_WIFE_OLDER * scale).round() as i64);
        let born = self.match_born(c, 0);
        // the seeker's match is a wife (born up to `wife` years before the age sought, `husband` after) or a husband
        if cc.female { (born - husband, born + wife) } else { (born - wife, born + husband) }
    }

    /// What a match into realm `o`'s royal family is worth to realm `k` (`ALLIANCE_WORTH`). Reading it draws nothing.
    pub fn alliance_worth(&self, k: usize, o: usize, m: &MarriageMarket) -> f64 {
        let (a, b) = (self.realms[k].army_power.max(0.0), self.realms[o].army_power.max(0.0));
        let share = if a + b > 0.0 { b / (a + b) } else { 0.5 };
        ALLIANCE_WORTH * 2.0 * share * if m.touches(k, o) { 1.0 } else { 0.5 }
    }

    /// The pool `c` of realm `k` looks through, ring by ring (#75 part 2): 0, the nobles of the realm's own houses; 1,
    /// those of the realms it can marry into, allied with it, bordering it or of its faith; 2, those of any other realm.
    /// Only realms at peace with it and not hostile to it (`MATCH_RELATION_FLOOR`), and only people of the seeker's own
    /// people, of the other sex, of an age to wed them (`match_births`). Each comes with what the match is worth as an
    /// alliance: something for one of another realm's court (`alliance_worth`), nothing for anyone else. Reading it
    /// draws nothing.
    pub fn match_ring(&self, c: usize, k: usize, ring: usize, m: &MarriageMarket) -> Vec<(usize, f64)> {
        let me = &self.chars[c];
        let p = me.people;
        let (lo, hi) = self.match_births(c);
        let fits = |o: usize| { let oc = &self.chars[o]; oc.people == p && oc.born >= lo && oc.born <= hi };
        if ring == 0 { return m.free_of(k, !me.female).iter().copied().filter(|&o| fits(o)).map(|o| (o, 0.0)).collect(); }
        let mut out = vec![];
        for o in 0..self.realms.len().min(m.n) {
            if o == k || self.realms[o].extinct || self.war[k][o] || self.relation[k][o] <= MATCH_RELATION_FLOOR { continue; }
            let near = self.realms[k].allies.contains(&o) || m.touches(k, o) || self.realms[o].faith == self.realms[k].faith;
            if near != (ring == 1) { continue; }
            let cands: Vec<usize> = m.free_of(o, !me.female).iter().copied().filter(|&x| fits(x)).collect();
            if cands.is_empty() { continue; }
            let (court, worth) = (self.court(o), self.alliance_worth(k, o, m));
            out.extend(cands.into_iter().map(|x| (x, if court.binary_search(&x).is_ok() { worth } else { 0.0 })));
        }
        out
    }

    /// The best match for `c` in `pool` (each with its worth as an alliance), as the house weighs one
    /// (`minds::MATCH_FEATURES`) with the alliance beside it, and a draw of luck, among those who share no ancestor
    /// with `c` within `degrees` generations; NONE when no one in it is free.
    fn find_match(&mut self, c: usize, pool: &[(usize, f64)], degrees: usize) -> usize {
        let y = self.year;
        let mut best = NONE;
        let mut best_r = f64::MIN;
        // what the house weighs in a match (minds::MATCH_FEATURES): renown alone until its mind drifts otherwise
        let ch = self.chars[c].house;
        let mw = self.houses.get(ch).and_then(|h| h.mind.as_ref()).map(|m| m.matches).unwrap_or(crate::minds::MATCH_START);
        let line = self.blood_line(c, degrees);
        for &(o, alliance) in pool {
            let (oc, cc) = (&self.chars[o], &self.chars[c]);
            // never wed and of an age to, or widowed (`wed_odds` holds the widowed to their own ages)
            let free = if oc.spouse == NONE { oc.age(y) <= FERTILE_END[oc.people] as i64 } else { !self.chars[oc.spouse].alive };
            // and not too near in blood (within `degrees` generations) or by marriage (`close_kin`)
            if !(oc.alive && free && oc.female != cc.female && oc.adult(y) && !oc.undead && o != c) || self.close_kin(c, o)
                || self.blood_line(o, degrees).iter().any(|x| line.binary_search(x).is_ok()) { continue; }
            // a widow or widower is sought only as readily as they would wed again of their own accord
            if oc.spouse != NONE {
                let w = self.wed_odds(o);
                if w <= 0.0 || self.rng.random() >= w { continue; }
            }
            let oc = &self.chars[o];
            let prestige = if oc.house != NONE { self.houses[oc.house].prestige / 10.0 } else { 0.0 };
            let youth = (FERTILE_END[oc.people] as i64 - oc.age(y)) as f64 * 20.0;
            let base = mw[0] * oc.renown + mw[1] * prestige + mw[2] * self.opinion(c, o) * 10.0 + mw[3] * youth + alliance;
            let score = base + self.rng.random();
            if best == NONE || score > best_r { best = o; best_r = base.max(score); }
        }
        best
    }

    /// The last resort, when no house of the realm or of a realm it can marry into has a match for `c` (#75 part 2): a
    /// child of the realm's settled townsfolk (`folk.rs`), born about when a made-up spouse used to be. In the seat
    /// first and then the most peopled towns, the couple of most standing (gold) among the townsfolk not yet met who
    /// could have had a child that year (a grown father, a mother in her fertile years) are met, wed to each other, and
    /// given the child, who is raised by the match to a house of their own (`marriages` weds them and tells it). NONE
    /// when no town of the realm has such a couple: the seeker does without this year.
    fn lesser_match(&mut self, c: usize, k: usize) -> usize {
        let y = self.year;
        let d = self.rng.integers(-5, 6);
        let female = !self.chars[c].female;
        let p = self.realms[k].people.min(3);
        let (adult, end) = (ADULT[p] as i64, FERTILE_END[p] as i64);
        // grown, however young the seeker (a spouse made up used to be as young as eight beside a young orc)
        let born = self.match_born(c, d).min(y - adult);
        let seat = self.capital_of(k);
        let mut towns = self.alive_towns_of(k);
        towns.sort_by(|&a, &b| (b == seat).cmp(&(a == seat)).then(self.towns[b].pop.total_cmp(&self.towns[a].pop)).then(a.cmp(&b)));
        // the names worn in each town, from one pass over the living: nothing changes until a couple is found
        let mut names = self.names_at_home(&towns);
        for (i, t) in towns.into_iter().enumerate() {
            let folk = self.folk_of_among(t, std::mem::take(&mut names[i]));
            let then = |f: &crate::folk::Folk| f.age - (y - born);
            let pick = |want: bool| folk.iter().filter(|f| f.slot < crate::folk::SETTLED && f.met.is_none() && f.female == want
                    && then(f) >= adult && (!want || then(f) <= end))
                .max_by(|a, b| a.gold.total_cmp(&b.gold).then(b.slot.cmp(&a.slot))).cloned();
            let (Some(fa), Some(mo)) = (pick(false), pick(true)) else { continue };
            let dad = self.meet_folk(&fa);
            let mum = self.meet_folk(&mo);
            self.wed(dad, mum);
            let mate = self.make_character(k, born, Some(female), dad, mum, NONE);
            self.heart_on_birth(mate);
            let town = self.towns[t].name.clone();
            let (dn, mn) = (self.chars[dad].name.clone(), self.chars[mum].name.clone());
            let ch = &mut self.chars[mate];
            ch.home = t;
            ch.birthplace = t;
            ch.origin = crate::folk::trade_origin(fa.trade);
            ch.origin_story = format!("Born in {town} in year {born}, the child of {dn}, {}, and {mn}, {}.", crate::prose::a(fa.trade), crate::prose::a(mo.trade));
            // raised by the marriage into the noble's house (#77 part 1: a commoner who weds a noble joins their house);
            // one who weds into no house founds their own
            let h = self.chars[c].house;
            if h != NONE { self.chars[mate].house = h; } else { self.new_house(mate, None); }
            self.gain_xp(mate, 500.0);
            return mate;
        }
        NONE
    }

    /// The chronicle tells a match beneath the court's rank (`lesser_match`): who the spouse's father is, and where;
    /// for a widow or widower, whose wedding is told already, only that.
    fn tell_lesser_match(&mut self, c: usize, mate: usize, again: bool) {
        let m = &self.chars[mate];
        let (dad, home, child) = (m.father, m.home, if m.female { "daughter" } else { "son" });
        let (Some(d), Some(t)) = (self.chars.get(dad), self.towns.get(home)) else { return };
        let of = format!("{child} of {} the {} of {}", d.name, d.trade.unwrap_or("townsman"), t.name);
        let text = if again { format!("{} is the {of}: no match of rank was to be had.", m.name) }
                   else { format!("With no match of rank to be had, {} weds {}, {of}.", self.who(c), m.name) };
        let minor = !self.chars[c].ruled.is_some_and(|r| r.2.is_none());
        self.say("heart", text, minor);
    }

    /// Too near in blood or by marriage to wed: parent and child, brother and sister (by either parent), and a
    /// step-parent and step-child (the child of a spouse, living or dead).
    pub fn close_kin(&self, a: usize, b: usize) -> bool {
        let (x, z) = (&self.chars[a], &self.chars[b]);
        let parent_of = |c: &Character, p: usize| p != NONE && (c.father == p || c.mother == p);
        let wed_to = |c: &Character, p: usize| p != NONE && (c.spouse == p || c.former.contains(&p));
        parent_of(x, b) || parent_of(z, a) || [x.father, x.mother].iter().any(|&p| parent_of(z, p))
            || [z.father, z.mother].iter().any(|&p| wed_to(x, p)) || [x.father, x.mother].iter().any(|&p| wed_to(z, p))
    }

    /// `x` and their forebears on record within `degrees` generations, sorted: a person with no parents on record has
    /// no known forebears. Reading it draws nothing.
    pub fn blood_line(&self, x: usize, degrees: usize) -> Vec<usize> {
        let (mut all, mut front) = (vec![x], vec![x]);
        for _ in 0..degrees {
            let mut next = vec![];
            for &f in &front {
                if !self.chars.has(f) { continue; }
                next.extend([self.chars[f].father, self.chars[f].mother].into_iter().filter(|&q| q != NONE));
            }
            all.extend(next.iter().copied());
            front = next;
        }
        all.sort_unstable();
        all.dedup();
        all
    }

    /// Whether `a` and `b` are of one blood within `degrees` generations (`KIN_DEGREES`): one descends from the other
    /// in that many, or both from one forebear in that many (`blood_line`). Reading it draws nothing.
    pub fn blood_kin(&self, a: usize, b: usize, degrees: usize) -> bool {
        let la = self.blood_line(a, degrees);
        self.blood_line(b, degrees).iter().any(|x| la.binary_search(x).is_ok())
    }

    /// The year a spouse made for `c` is born (`shinobi_year`, `tongues_year`), `off` years from `c`'s age. The spouse
    /// is of realm `realm`'s people, as `make_character` makes them, and their age is `c`'s in their own people's years,
    /// never short of grown: taken as `c`'s birth year, an elf's made human husband was born two and a half centuries
    /// ago, and a clan member of sixteen was wed to a made spouse of eleven. Reading it draws nothing.
    pub(crate) fn made_spouse_born(&self, c: usize, realm: usize, off: i64) -> i64 {
        let y = self.year;
        let (cp, mp) = (self.chars[c].people.min(3), self.realms.get(realm).map(|k| k.people).unwrap_or(realm).min(3));
        let age = self.chars[c].age(y) - off;
        let age = if mp == cp { age } else { (age as f64 * LIFESPAN[mp] / LIFESPAN[cp]).round() as i64 };
        y - age.max(ADULT[mp] as i64)
    }

    /// How readily someone weds this year, against one never wed (1): nought while their spouse lives; a widow or
    /// widower after mourning, by sex, age and young children (`WIDOWER`, `WIDOW`, `WIDOW_CHILD`); nought past the
    /// age. A reigning widow or widower with no living child of their people weds as readily as one never wed: the
    /// crown needs an heir. Ages scale with each people's years. Reading it draws nothing.
    pub fn wed_odds(&self, c: usize) -> f64 {
        let cc = &self.chars[c];
        if cc.spouse == NONE { return 1.0; }
        let sp = &self.chars[cc.spouse];
        if sp.alive { return 0.0; }
        let y = self.year;
        let p = cc.people;
        let (a, adult, end) = (cc.age(y) as f64, ADULT[p], FERTILE_END[p]);
        let (mourn, odds) = if cc.female {
            // full to the middle of her fertile years, nought at their end; less for each child still to raise
            let prime = adult + 0.5 * (end - adult);
            let young = cc.children.iter().filter(|&&k| self.chars[k].alive && !self.chars[k].adult(y)).count();
            (WIDOW_MOURNS, WIDOW * ((end - a) / (end - prime)).clamp(0.0, 1.0) * WIDOW_CHILD.powi(young as i32))
        } else {
            // full to the end of a woman's fertile years, nought at four fifths of the lifespan
            let late = 0.8 * LIFESPAN[p];
            (WIDOWER_MOURNS, WIDOWER * ((late - a) / (late - end)).clamp(0.0, 1.0))
        };
        if y - sp.died.unwrap_or(y) < mourn || odds <= 0.0 { return 0.0; }
        if cc.ruled.is_some_and(|r| r.2.is_none()) && !cc.children.iter().any(|&k| self.chars[k].alive && self.chars[k].people == p) { return 1.0; }
        odds
    }

    /// Two people wed: a spouse either had who is dead goes to their `former`, so the record keeps every marriage.
    pub fn wed(&mut self, a: usize, b: usize) {
        for (x, z) in [(a, b), (b, a)] {
            let old = self.chars[x].spouse;
            if old != NONE && old != z && !self.chars[old].alive { self.chars[x].former.push(old); }
            self.chars[x].spouse = z;
        }
    }

    pub(crate) fn marry(&mut self, a: usize, b: usize) {
        let y = self.year;
        // who is widowed, and for how long, before the marriage moves the dead to `former`
        let widowed = |st: &State, x: usize| { let s = st.chars[x].spouse; if s != NONE && !st.chars[s].alive { Some(y - st.chars[s].died.unwrap_or(y)) } else { None } };
        let (wa, wb) = (widowed(self, a), widowed(self, b));
        self.wed(a, b);
        let (an, bn) = (self.who(a), self.who(b));
        let again = |w: Option<i64>| if w.is_some() { "Marries again: " } else { "Marries " };
        self.life(a, "heart", format!("{}{bn}.", again(wa)));
        self.life(b, "heart", format!("{}{an}.", again(wb)));
        if wa.is_some() || wb.is_some() {
            let rules = |x: usize| self.chars[x].ruled.is_some_and(|r| r.2.is_none());
            let minor = !(rules(a) || rules(b));
            let text = match (wa, wb) {
                (Some(_), Some(_)) => format!("**Marries again.** {an} and {bn}, both widowed, are wed."),
                (Some(n), None) | (None, Some(n)) => {
                    let (w, o) = if wa.is_some() { (&an, &bn) } else { (&bn, &an) };
                    let (sex, yrs) = (if self.chars[if wa.is_some() { a } else { b }].female { "a widow" } else { "a widower" }, crate::prose::count(n, "year"));
                    match crate::prose::pick(y, a, b, 2) {
                        0 => format!("**Marries again.** {w}, {sex} of {yrs}, weds {o}."),
                        _ => format!("**Marries again.** After {yrs} as {sex}, {w} weds {o}."),
                    }
                }
                (None, None) => unreachable!(),
            };
            self.say("heart", text, minor);
        }
        self.heart_on_marriage(a, b);
    }

    /// The court weds (#75 part 2). Each of the court free to wed seeks a match on a draw (`wed_odds`, as readily as
    /// they would of their own accord), ring by ring (`match_ring`): the realm's own houses, then the realms it can
    /// marry into, then the rest at peace with it; first outside the degrees of kinship (`KIN_DEGREES`), then among
    /// kin by dispensation (`KIN_DISPENSED`); and only when none has a match, a child of the realm's townsfolk
    /// (`lesser_match`). A match into another realm's court is an alliance, told and warming the two realms. Each
    /// court marriage is counted in `court_weddings`.
    pub(crate) fn marriages(&mut self, k: usize, market: &MarriageMarket) {
        let y = self.year;
        // the court, and the realm's landed families: the lords of its towns and the holders of its duchies, with their
        // grown children. A house a grant founded is noble, and its heirs are married off as the crown's are; married by
        // no one, 91% of the houses of land died out within a century of their first holding (rules 37)
        let mut seekers = self.court(k);
        let mut landed: Vec<usize> = self.alive_towns_of(k).into_iter().map(|t| self.towns[t].lord).filter(|&l| l != NONE && self.chars.has(l)).collect();
        landed.extend(self.duchies.values().map(|d| d.holder).filter(|&h| h != NONE && self.chars.has(h) && self.chars[h].realm == k));
        let heirs: Vec<usize> = landed.iter().flat_map(|&l| self.chars[l].children.iter().copied()).filter(|&i| self.chars.has(i) && self.chars[i].alive).collect();
        seekers.extend(landed);
        seekers.extend(heirs);
        seekers.sort();
        seekers.dedup();
        for c in seekers {
            let cc = &self.chars[c];
            // the dead do not wed (rules 46). A lord or a duke who has died is named by their land until an heir takes it,
            // and their children are a landed family's still; until rules 46 the dead one sought a match with the rest,
            // drew for it, and was wed to the living
            if !cc.alive || !cc.adult(y) || cc.undead || (cc.spouse == NONE && cc.age(y) > FERTILE_END[cc.people] as i64) { continue; }
            // the widowed at their own odds (`wed_odds`), with the same one draw as the never wed
            let w = self.wed_odds(c);
            if w <= 0.0 || self.rng.random() > 0.45 * w { continue; }
            // ring by ring: outside the degrees of kinship, then among the ring's kin of the third and fourth degrees by
            // dispensation (`KIN_DISPENSED`), before the court looks further afield. (Searching every ring outside the
            // degrees first sent more courts abroad, took the matches the realms with none at home needed, and left
            // more spouses to be made up: 9.3% of human court marriages against 7.5% searched ring by ring, over the
            // usual 36 worlds, in a trial that drew again for a widow refused in the first pass.)
            let (mut mate, mut dispensed) = (NONE, false);
            let line = self.blood_line(c, KIN_DEGREES);
            for ring in 0..3 {
                let pool = self.match_ring(c, k, ring, market);
                mate = self.find_match(c, &pool, KIN_DEGREES);
                if mate != NONE { break; }
                let kin: Vec<(usize, f64)> = pool.into_iter().filter(|&(o, _)| self.blood_line(o, KIN_DEGREES).iter().any(|x| line.binary_search(x).is_ok())).collect();
                if kin.is_empty() { continue; }
                mate = self.find_match(c, &kin, KIN_DISPENSED);
                if mate != NONE { dispensed = true; break; }
            }
            let kind = if mate != NONE {
                let o = self.chars[mate].realm;
                if o == k { WED_HOME } else if o < self.realms.len() && self.court(o).binary_search(&mate).is_ok() { WED_ALLIANCE } else { WED_ABROAD }
            } else {
                mate = self.lesser_match(c, k);
                if mate == NONE { self.court_weddings[self.chars[c].people.min(3)][WED_NONE] += 1; continue; }
                WED_LESSER
            };
            let p = self.chars[c].people.min(3);
            self.court_weddings[p][kind] += 1;
            if dispensed { self.court_weddings[p][WED_DISPENSED] += 1; }
            // a widow or widower's wedding is told as one again (`marry`); the match beneath their rank is told beside it
            let again = self.chars[c].spouse != NONE;
            self.marry(c, mate);
            if kind == WED_LESSER { self.tell_lesser_match(c, mate, again); }
            if kind == WED_ALLIANCE {
                let o = self.chars[mate].realm;
                let text = format!("**Alliance.** {} of {} weds {} of {}.", self.who(c), self.realms[k].name, self.who(mate), self.realms[o].name);
                self.say("politics", text, false);
                self.relation[k][o] += 25.0;
                self.relation[o][k] += 25.0;
            }
        }
    }

    fn regency(&mut self, k: usize) {
        let y = self.year;
        let r = self.realms[k].ruler;
        if self.chars[r].adult(y) {
            if self.realms[k].regent != NONE {
                let text = format!("{} comes of age and takes the rule of {} into their own hands.", self.who(r), self.realms[k].name);
                self.say("politics", text, false);
                self.realms[k].regent = NONE;
            }
            return;
        }
        let mut reg = self.realms[k].regent;
        if reg == NONE || !self.chars[reg].alive {
            let cands: Vec<usize> = self.adults_of(k, NONE).into_iter().filter(|&c| c != r).collect();
            if cands.is_empty() { return; }
            let house = self.realms[k].house;
            reg = *cands.iter().max_by(|&&a, &&b| {
                let s = |c: usize| self.chars[c].attr(2, y) + self.chars[c].attr(0, y) + if self.chars[c].house == house { 5.0 } else { 0.0 };
                s(a).total_cmp(&s(b))
            }).unwrap();
            self.realms[k].regent = reg;
            let text = format!("{} is a child; {} rules {} as regent.", self.who(r), self.who(reg), self.realms[k].name);
            self.say("politics", text, false);
        }
        let rc = &self.chars[reg];
        if rc.has_trait("ambitious") && (rc.has_trait("cruel") || rc.has_trait("deceitful")) && self.rng.random() < 0.04 {
            let rf = self.cr(&self.chars[reg], true);
            if self.attempt_on(r, rf, "") { return; }
            let text = format!("The child-ruler {} dies in the night. No one asks the regent, {}, any questions.", self.who(r), self.who(reg));
            self.say("politics", text, false);
            self.kill_by(r, "died in mysterious circumstances".into(), false, reg);
            self.end_reign(k, "died in mysterious circumstances");
            self.realms[k].regent = NONE;
            self.crown(k, reg, "seizing the throne from the cradle");
        }
    }

    fn plots(&mut self, k: usize, busy: &mut Vec<usize>) {
        let y = self.year;
        let r = self.realms[k].ruler;
        let spy = self.realms[k].council[2];
        let mut guard = if spy != NONE { self.chars[spy].attr(3, y) } else { 0.0 } + if self.chars[r].has_trait("paranoid") { 3.0 } else { 0.0 };
        if self.chars[r].undead { guard += 10.0; }
        // a sworn guard at the door: the court's Bodyguard (`court.rs`)
        if self.realms[k].bodyguard { guard += PLOT_BODYGUARD; }
        // the ruler's own watchfulness: two points of guard for each perk of the Shadows path, which the wary and the
        // spymasters take (`court::path_weights`); until rules 32 no rule read it, and its table value was four
        guard += crate::court::perk_value(&self.chars[r], "guard");
        let (house, regent) = (self.realms[k].house, self.realms[k].regent);
        let plotters: Vec<usize> = self.adults_of(k, NONE).into_iter().filter(|&c| {
            let cc = &self.chars[c];
            let vend = cc.vendettas.iter().any(|v| v.0 == r);
            // a played person plots only when their hand says so (`agency`), whatever their nature
            let willing = match self.hands.get(&c) { Some(h) => h.plot, None => cc.has_trait("ambitious") || vend || self.opinion(c, r) < 0.0 };
            c != r && (cc.house == house || cc.renown > 150.0 || c == regent) && willing
        }).collect();
        // a hired knife: an enemy at war, willing to buy a murder and able to pay a year of this realm's revenue, sets the
        // Quiet Hand's best blade on the ruler. It joins this yearly roll with the court's plotters, so the two never
        // stack unseen (#75 part 1); until rules 30 the guild rolled its own contracts on rulers, and about a quarter of
        // the rulers murdered fell to them.
        let knife = self.hired_knife(k, guard, busy);
        if let Some(kn) = knife { busy.push(kn.0); }
        if plotters.is_empty() && knife.is_none() { return; }
        // How dangerous each plotter is: their cunning over the guard, how far they are driven, and whether they are
        // near enough to strike. Dislike alone breeds whispers more than knives; most murdered kings fell to those who
        // stood to gain the crown, their kin and the great of their own court (Eisner 2011 and 2014), and to vendetta
        // and hatred. Those of the court (the regent, the council, the court's officers, and the ruling house where it
        // lives at the ruler's seat) are at hand; kin who keep households of their own elsewhere, cadets in their
        // lordships and daughters in their husbands' towns, must reach the ruler first, as a renowned lord must. Until
        // rules 40 the whole house counted as at court wherever it lived, and once lordships passed to cadets (rules 37)
        // the kin far from court who plotted nearly doubled, and the murders of human kings with them.
        let council = self.realms[k].council;
        let officers: Vec<usize> = self.realms[k].court.as_ref().map(|ct| ct.pos.iter().map(|x| x.1).collect()).unwrap_or_default();
        let seat = self.capital_of(k);
        let reach: Vec<f64> = plotters.iter().map(|&p| {
            let pc = &self.chars[p];
            let at_seat = pc.home != NONE && (pc.home == seat || pc.home == self.chars[r].home);
            if (pc.house == house && at_seat) || p == regent || council.contains(&p) || officers.contains(&p) { 1.0 } else { PLOT_AFAR }
        }).collect();
        let danger: Vec<f64> = plotters.iter().zip(&reach).map(|(&p, &near)| {
            let pc = &self.chars[p];
            let cunning = (pc.attr(3, y) - 0.6 * guard - 2.0).max(1.0) * self.ambition_bias(p, "plot");
            let driven = PLOT_DISLIKE + if pc.has_trait("ambitious") { 0.5 } else { 0.0 } + if pc.house == house { 0.5 } else { 0.0 }
                + if p == regent { 0.75 } else { 0.0 } + if pc.vendettas.iter().any(|v| v.0 == r) { 1.0 } else { 0.0 }
                + ((-self.opinion(p, r) - 50.0) / 50.0).clamp(0.0, 1.0);
            cunning * driven * near
        }).collect();
        let mut plotters = plotters;
        let mut danger = danger;
        let mut reach = reach;
        if let Some((a, _, d)) = knife { plotters.push(a); danger.push(d); reach.push(1.0); }
        // One roll a year for the ruler, not one for each plotter: about one ruler in a hundred is murdered each year
        // (Eisner 2011 and 2014: 1,003 per 100,000 ruler-years, European monarchs 600-1800), most by kin and the great
        // of their own court. The most cunning plotter sets the danger and more plotters raise it with diminishing
        // returns, so a court of enemies is very dangerous but not certain death; a plotter far from court counts as
        // their reach (`PLOT_AFAR`), since kin in their own lordships come to court only at times (rules 40). Until
        // rules 30 each plotter rolled, and human rulers were murdered about three times as often as the record (#75
        // part 1). A people's politics keep the pace of its lives: the long-lived plot over decades, as the demography
        // scales by lifespan.
        let top = danger.iter().copied().fold(0.0, f64::max);
        let crowd = 1.0 + PLOT_CROWD * (reach.iter().sum::<f64>().max(1.0).sqrt() - 1.0);
        let pace = LIFESPAN[0] / LIFESPAN[self.realms[k].people.min(3)];
        // a crowned and anointed ruler is a harder mark than a usurper: the sacredness of kingship, which the long fall
        // of regicide in Europe followed (Eisner 2011), here the ruler's legitimacy
        let sacred = 1.5 - self.chars[r].legitimacy.unwrap_or(50.0).clamp(0.0, 100.0) / 100.0;
        let chance = ((PLOT_ODDS * top).min(PLOT_ONE) * crowd).min(PLOT_MOST) * sacred * pace;
        let mut turned = NONE;
        if self.rng.random() < chance {
            // the hand that strikes: the most dangerous are the likeliest
            let mut pick = self.rng.random() * danger.iter().sum::<f64>();
            let mut p = plotters[plotters.len() - 1];
            for (i, w) in danger.iter().enumerate() { if pick < *w { p = plotters[i]; break; } pick -= w; }
            if let Some((a, client, _)) = knife.filter(|kn| kn.0 == p) {
                if self.knife_strikes(k, a, client) { return; }
                turned = a;
            } else {
                // the blow may be turned: a ruler strong enough outlives the knife (`fates`)
                let pf = self.cr(&self.chars[p], true);
                let by = format!(", and the court whispers the name of {}", self.chars[p].name);
                if !self.attempt_on(r, pf, &by) {
                    let text = format!("{} is murdered. The court whispers the name of {}.", self.who(r), self.who(p));
                    self.say("crime", text, false);
                    self.remember_kin(r, p, "murdered my kin", -80.0);
                    self.kill_by(r, "was murdered".into(), true, p);
                    return;
                }
                self.remember_kin(r, p, "tried to murder me", -80.0);
                turned = p;
            }
        }
        // The spymaster's watch: one roll a year for the court, as for the murder, not one for each plotter. More plotters
        // are more to be found out, with diminishing returns, those at court more than those afar (their reach), and the
        // one found out is likeliest the most dangerous, whose plotting is the busiest. A spymaster may plot like anyone,
        // but does not uncover their own plot (until rules 28 one could, and was then put to death for it, or spared on
        // a hook), nor the one who just struck, nor a hired blade.
        let suspects: Vec<usize> = (0..plotters.len()).filter(|&i| { let p = plotters[i]; p != turned && p != spy && !knife.is_some_and(|kn| kn.0 == p) }).collect();
        if spy != NONE && !suspects.is_empty() && self.rng.random() < uncover_odds(self.chars[spy].attr(3, y), suspects.iter().map(|&i| reach[i]).sum::<f64>()) {
            let p = plotters[pick_one(&danger, &suspects, self.rng.random() * suspects.iter().map(|&i| danger[i]).sum::<f64>())];
            let text = format!("{}, spymaster of {}, uncovers a plot by {}.", self.who(spy), self.realms[k].name, self.who(p));
            self.say("politics", text, false);
            let judge = self.judge_of(r, p);
            if self.rng.random() < self.spare_odds(judge) {
                self.gain_hook(judge, p, "strong", ", sparing a plotter's life in exchange for their loyalty");
                return;
            }
            // the crown sends for them; they answer as they will, and their strength counts (`fates`)
            if self.come_for(p, k, false) != crate::fates::Fate::Dies { return; }
            let text = format!("{} is put to death.", self.who(p));
            self.say("politics", text, false);
            self.remember_kin(p, judge, "executed my kin", -60.0);
            self.reluct(judge, "execute", "an execution");
            let text = format!("was executed for plotting against {} {}", self.chars[r].name, self.chars[r].regnal.clone().unwrap_or_default());
            // a traitor's lands go to the crown, not to their heir (rules 32)
            self.forfeit(p, "plotting against the crown");
            self.kill_by(p, text, true, judge);
            // the judge answers for it: a regent put to death on the crowned child's own judgment is the child's act, and
            // with the regent dead no hand rules for the child but their own (`ruling_hand`)
            self.add_tyranny(judge, crate::governance::ACT_EXECUTION, "the executions");
        }
        // (assassins sent by realms at war join with warfare, slice 4)
    }

    /// Who judges a plotter `p` found out at the court of ruler `r` (rules 46): the hand that rules (`ruling_hand`), unless
    /// the plotter is that hand, a regent plotting against their ward, whom the crowned ruler's own temper judges: a
    /// regent does not sit in judgment on themselves. Until rules 46 the crowned ruler judged, a child of six as a king.
    pub(crate) fn judge_of(&self, r: usize, p: usize) -> usize {
        let h = self.ruling_hand(r);
        if h == p { r } else { h }
    }

    /// The odds that `judge` spares a plotter found out, for a hook on them: a cruel judge seldom, a compassionate or
    /// forgiving one mostly.
    pub(crate) fn spare_odds(&self, judge: usize) -> f64 {
        let c = &self.chars[judge];
        if c.has_trait("cruel") { 0.1 } else if c.has_trait("compassionate") || c.has_trait("forgiving") { 0.85 } else { 0.45 }
    }

    /// The Quiet Hand's best blade not already on a contract this year (`busy`), if an enemy at war with realm `k` would buy
    /// the murder of its ruler and can pay a year
    /// of the realm's revenue for it: (the assassin, the realm that pays, how dangerous the blade is against the court's
    /// `guard`). The walls of a great court keep an outsider further off than a chief's hall (`court_guard`). Reads the
    /// world and draws nothing.
    fn hired_knife(&self, k: usize, guard: f64, busy: &[usize]) -> Option<(usize, usize, f64)> {
        let (r, y) = (self.realms[k].ruler, self.year);
        let fee = (self.realms[k].income * self.realms[k].tax_now).max(5.0);
        let client = (0..self.realms.len().min(self.war.len()))
            .filter(|&i| i != k && !self.realms[i].extinct && self.war[i].get(k).copied().unwrap_or(false) && self.realms[i].gold >= fee && self.buys_murder(i))
            .max_by(|&a, &b| self.realms[a].gold.total_cmp(&self.realms[b].gold).then(b.cmp(&a)))?;
        let blade = |c: &Character| self.skill_val(c, crate::power::skill_ix("Sneak")) + self.skill_val(c, crate::power::skill_ix("Blade")) / 2.0
            + self.skill_val(c, crate::power::skill_ix("Alchemy")) / 3.0;
        let (a, attack) = self.living.iter().map(|&i| &self.chars[i])
            .filter(|c| c.alive && c.profession == Some("assassin") && c.jailed_until <= y && c.id != r && !busy.contains(&c.id))
            .map(|c| (c.id, blade(c))).max_by(|x, z| x.1.total_cmp(&z.1).then(z.0.cmp(&x.0)))?;
        let walls = 60.0 / (60.0 + self.court_guard(k, r));
        Some((a, client, (attack / KNIFE_SCALE - 0.6 * guard - 2.0).max(1.0) * KNIFE_PAID * walls))
    }

    /// Whether realm `i`'s ruler would buy a murder: never the honest, just or compassionate, and otherwise only the
    /// deceitful, cruel, paranoid, vengeful, ambitious or arbitrary. Draws nothing.
    fn buys_murder(&self, i: usize) -> bool {
        let r = self.realms[i].ruler;
        if r == NONE || !self.chars[r].alive { return false; }
        let rc = &self.chars[r];
        !["honest", "just", "compassionate"].iter().any(|t| rc.has_trait(t))
            && ["deceitful", "cruel", "paranoid", "vengeful", "ambitious", "arbitrary"].iter().any(|t| rc.has_trait(t))
    }

    /// The Quiet Hand's blade `a`, paid by realm `client`, strikes at the ruler of realm `k`. True if the ruler dies, which
    /// is told here; false if the blow is turned, and the blade may then be taken in the act.
    fn knife_strikes(&mut self, k: usize, a: usize, client: usize) -> bool {
        let r = self.realms[k].ruler;
        self.use_skill(a, crate::power::skill_ix("Sneak"), 2.0);
        self.use_skill(a, crate::power::skill_ix("Blade"), 1.0);
        let af = self.cr(&self.chars[a], true);
        if self.attempt_on(r, af, ", by the Quiet Hand") {
            if self.rng.random() < 0.3 && self.come_for(a, k, false) == crate::fates::Fate::Dies {
                let t = format!("An assassin of the Quiet Hand, {}, is taken in the act and hanged.", self.who(a));
                self.say("crime", t, true);
                self.kill(a, "was hanged after a failed contract".into());
            }
            return false;
        }
        let fee = (self.realms[k].income * self.realms[k].tax_now).max(5.0);
        self.realms[client].gold -= fee;
        self.books.push((client, "assassins", -fee, "a quiet payment".into(), NONE));
        self.chars[a].gold += fee;
        self.chars[a].bounty += fee;
        self.gain_fame(a, "assassin", 80.0);
        let t = format!("{} is found dead, a black feather on the pillow: the work of the Quiet Hand, paid for with the gold of the {}.", self.who(r), self.pname(client));
        self.say("crime", t, false);
        let by = self.realms[client].ruler;
        self.kill_by(r, "was murdered by the Quiet Hand".into(), true, by);
        self.realms[k].security += 40.0;
        true
    }

    pub fn claim_of(&mut self, c: usize) -> f64 { self.claim_score(c) }
    pub fn civil_war_of(&mut self, k: usize, a: usize, b: usize) -> usize { self.civil_war(k, a, b) }
    pub fn pool_of(&self, k: usize) -> Vec<usize> { self.pool(k) }

    fn claim_score(&mut self, c: usize) -> f64 {
        let y = self.year;
        let cc = &self.chars[c];
        let hp = if cc.house != NONE { self.houses[cc.house].prestige / 100.0 } else { 0.0 };
        let blood = if self.realms[cc.realm].house != NONE && cc.house == self.realms[cc.realm].house { 8.0 } else { 0.0 };
        cc.attr(4, y) + cc.attr(0, y) + 0.5 * cc.attr(1, y) + cc.level as f64 / 6.0 + (cc.renown / 80.0).min(10.0) + hp + blood
            + self.rng.normal(0.0, 3.0)
    }

    fn might_score(&mut self, c: usize) -> f64 {
        let cc = &self.chars[c];
        self.cr(cc, false) / 40.0 + cc.attr(1, self.year) + cc.prowess / 2.0 + self.rng.normal(0.0, 4.0)
    }

    fn pool(&self, k: usize) -> Vec<usize> {
        let house = self.realms[k].house;
        // one pass over the living: the house's adults are the realm's adults of the house, in the same order
        let adults = self.adults_of(k, NONE);
        let mut out: Vec<usize> = if house != NONE { adults.iter().copied().filter(|&c| self.chars[c].house == house).collect() } else { vec![] };
        let mut nobles: Vec<usize> = adults.into_iter()
            .filter(|&c| self.chars[c].house != NONE && self.chars[c].house != house && !self.chars[c].hero).collect();
        nobles.sort_by(|&a, &b| self.houses[self.chars[b].house].prestige.total_cmp(&self.houses[self.chars[a].house].prestige));
        for c in nobles.into_iter().take(4) { if !out.contains(&c) { out.push(c); } }
        out
    }

    fn primo_heir(&self, old: usize) -> usize {
        let f = self.chars[old].people;
        fn line(st: &State, c: usize, skip: usize, f: usize) -> usize {
            let mut kids = st.chars[c].children.clone();
            kids.sort_by_key(|&k| st.chars[k].born);
            for kid in kids {
                if kid == skip { continue; }
                if st.chars[kid].alive && st.chars[kid].people == f { return kid; }
                let got = line(st, kid, skip, f);
                if got != NONE { return got; }
            }
            NONE
        }
        let mut heir = line(self, old, NONE, f);
        let (mut up, mut skip) = (old, old);
        for _ in 0..4 {
            if heir != NONE { break; }
            let mut parent = self.chars[up].father;
            if parent == NONE || (self.chars[old].house != NONE && self.chars[parent].house != self.chars[old].house) {
                parent = self.chars[up].mother;
            }
            if parent == NONE { break; }
            heir = line(self, parent, skip, f);
            up = parent;
            skip = parent;
        }
        heir
    }

    pub fn end_reign(&mut self, k: usize, how: &str) {
        let y = self.year;
        let c = self.realms[k].ruler;
        if c == NONE { return; }
        let start = self.realms[k].reigns.last().map(|r| r.start).unwrap_or(y);
        let yrs = y - start;
        if let Some((rk, s, _)) = self.chars[c].ruled { self.chars[c].ruled = Some((rk, s, Some(y))); }
        let cc = &self.chars[c];
        if cc.epithet.is_none() {
            let (taken, lost) = (self.realms[k].taken, self.realms[k].lost);
            let p = |t: &str| cc.has_trait(t);
            let ep = if cc.undead { Some("the Undying") } else if cc.tyranny >= 60.0 { Some("the Tyrant") }
                else if cc.legitimacy.is_some_and(|l| l < 25.0) && yrs > 3 { Some("the Corrupt") }
                else if yrs <= 1 { Some("the Brief") }
                else if taken >= 5 && taken > lost { Some("the Conqueror") }
                else if lost >= 6 { Some("the Ruinous") }
                else if how == "murdered" && yrs < 6 { Some("the Unlucky") }
                else if p("cruel") && yrs > 10 { Some("the Cruel") }
                else if cc.renown >= 400.0 { Some("the Great") }
                else if yrs as f64 >= LIFESPAN[self.realms[k].people] * 0.5 { Some("the Long-Reigning") }
                else if p("kind") && yrs > 15 { Some("the Good") }
                else if cc.attr(4, y) >= 14.0 { Some("the Wise") }
                else if p("wrathful") { Some("the Wrathful") }
                else if p("paranoid") { Some("the Suspicious") }
                else if p("greedy") { Some("the Grasping") }
                else if p("generous") { Some("the Bountiful") }
                else { None };
            self.chars[c].epithet = ep.map(String::from);
        }
        let (ep, leg, tyr) = (self.chars[c].epithet.clone(), self.chars[c].legitimacy, self.chars[c].tyranny);
        if let Some(r) = self.realms[k].reigns.last_mut() {
            r.end = Some(y);
            r.how = Some(how.to_string());
            r.epithet = ep;
            r.legit = leg;
            r.tyranny = tyr;
        }
        self.realms[k].ruler = NONE;
    }

    pub fn succeed(&mut self, k: usize, how: &str) {
        let old = self.realms[k].ruler;
        if old != NONE { self.end_reign(k, how); }
        let (mut heir, mut rival, mut reason) = (NONE, NONE, String::new());
        let law = self.realms[k].law;
        let house = self.realms[k].house;
        if law == "primogeniture" && old != NONE {
            heir = self.primo_heir(old);
            reason = "by right of birth".into();
        } else if law == "seniority" && house != NONE {
            let elders = self.adults_of(k, house);
            if let Some(&e) = elders.iter().min_by_key(|&&c| self.chars[c].born) {
                heir = e;
                reason = format!("as eldest of {}", self.houses[house].name);
            }
        } else if law == "strongest" {
            let cands = self.pool(k);
            if !cands.is_empty() {
                let mut scored: Vec<(f64, usize)> = cands.iter().map(|&c| (self.might_score(c), c)).collect();
                scored.sort_by(|a, b| b.0.total_cmp(&a.0));
                heir = scored[0].1;
                reason = "by strength of arm".into();
                if scored.len() > 1 && scored[1].0 > 0.85 * scored[0].0 && self.chars[scored[1].1].has_trait("ambitious") { rival = scored[1].1; }
            }
        }
        if heir == NONE {
            let cands = self.pool(k);
            if !cands.is_empty() {
                let mut best = (f64::MIN, NONE);
                for c in cands { let s = self.claim_score(c); if s > best.0 { best = (s, c); } }
                heir = best.1;
                reason = if law == "elective" { "chosen by the great of the realm".into() } else { "raised up when the line failed".into() };
            }
        }
        if heir == NONE {
            let born = self.year - ADULT[self.realms[k].people] as i64 - self.rng.integers(0, 20);
            heir = self.make_character(k, born, None, NONE, NONE, NONE);
            self.gain_xp(heir, 800.0);
            reason = "a nobody raised up out of the ruin of the realm".into();
        }
        if rival == NONE {
            let others: Vec<usize> = self.pool(k).into_iter().filter(|&c| c != heir && self.chars[c].has_trait("ambitious")
                && (self.chars[c].renown >= 300.0 || self.chars[c].house == house)).collect();
            if !others.is_empty() && self.rng.random() < 0.25 {
                let mut best = (f64::MIN, NONE);
                for c in others { let s = self.claim_score(c); if s > best.0 { best = (s, c); } }
                rival = best.1;
            }
        }
        let disputed = rival != NONE;
        if rival != NONE {
            heir = self.civil_war(k, heir, rival);
            reason = "after a war for the throne".into();
        }
        self.crown(k, heir, &reason);
        if old != NONE { self.partition(k, old, heir); }
        // at a warchief's death, or a throne fought over, the restless far dukes go their own way (rules 31)
        if old != NONE && self.realms[k].ruler == heir { self.horde_breaks(k, old, disputed); }
    }

    fn civil_war(&mut self, k: usize, a: usize, b: usize) -> usize {
        let yrs = self.rng.integers(1, 7);
        // the guilds back whoever granted their privileges, or the claimant of the house that did, or their town's lord
        // (`guilds.rs` `guild_backing`)
        let (ga, gb) = self.guild_backing(k, a, b);
        let sa = (self.claim_score(a) + self.might_score(a)) * self.rng.uniform(0.6, 1.4) + ga;
        let sb = (self.claim_score(b) + self.might_score(b)) * self.rng.uniform(0.6, 1.4) + gb;
        let (win, lose) = if sa >= sb { (a, b) } else { (b, a) };
        for t in self.alive_towns_of(k) {
            let f = 1.0 - self.rng.uniform(0.05, 0.15);
            self.towns[t].pop *= f;
            self.towns[t].wealth *= 0.8;
        }
        self.realms[k].civil_wars += 1;
        let slain = self.rng.random() < self.peril(lose, 0.6);
        let fate = if slain { "is slain" } else { "flees into exile" };
        let text = format!("**Succession war.** {} and {} both claim {}. After {yrs} year{} of war {} holds the throne, and {} {fate}.",
                           self.who(a), self.who(b), self.realms[k].name, if yrs > 1 { "s" } else { "" }, self.who(win), self.chars[lose].name);
        self.say("politics", text, false);
        self.guilds_after_war(k, win, lose);
        if slain {
            let why = format!("was slain in the war for the throne of {}", self.realms[k].name);
            self.kill_by(lose, why, false, win);
        } else {
            self.chars[lose].home = NONE;   // (takes up the sword in exile as a hero, slice 6)
        }
        win
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn world(seed: u64, years: i64, w: usize, h: usize) -> State {
        let (s, i) = crate::engine::seed_state(seed);
        let mut st = State::new_world(w, h, s, i);
        st.run_years(years);
        st
    }

    /// A being set down by the gods' hand, of racial line `race`, `age` years old, in the first standing realm.
    fn being(st: &mut State, race: &str, age: i64) -> usize {
        let k = (0..st.realms.len()).find(|&k| st.active(k) && st.capital_of(k) != NONE).unwrap();
        let a = serde_json::json!({"name": format!("One of {race}"), "people": 0, "female": true, "age": age, "realm": k, "race": race});
        st.god_act("create_character", a.as_object().unwrap()).unwrap().parse().unwrap()
    }

    /// The year's death roll honours a line's immunity to disease, and a grown being of an ageless line is not an
    /// infant. Until rules 44 three of the Six Great Gods (a lich, one of the fae-born, one of the elemental-born,
    /// every one of them immune to disease) died "of illness" within eleven years of being set down, the lich at an
    /// infant's rate.
    #[test]
    fn a_line_no_disease_touches_dies_of_no_sickness_and_a_grown_ageless_being_is_no_infant() {
        let mut st = world(44, 30, 120, 68);
        // the ageless and not immune: a grown succubus takes the hazard of the young, not of the cradle
        let s = being(&mut st, "the succubi", 500);
        let q = st.mortality(&st.chars[s], 500);
        let floor = 0.011 * (1.0 + (5.0 - st.chars[s].health).max(0.0) / 3.0);
        assert!(q <= floor + 1e-9, "a grown succubus dies at {q:.4} a year");
        // the immune, ageless or long-lived: a century and a half, and none of them dies of sickness
        let immune: Vec<usize> = ["the liches", "the elemental-born", "the fae-born", "the demons", "the true dragons"].iter().map(|r| being(&mut st, r, 500)).collect();
        for c in &immune { assert!(st.race_immune(*c, "disease")); }
        st.run_years(150);
        for c in immune {
            let ch = &st.chars[c];
            assert!(ch.alive || !ch.cause.as_deref().is_some_and(|w| w.contains("illness") || w.contains("infancy") || w.contains("childhood")),
                    "{} of {:?} {}", ch.name, st.race_of(c), ch.cause.as_deref().unwrap_or("?"));
        }
    }

    /// Living people of the world's courts (or of the whole world), married to a living spouse who rules nothing, whom `pick` takes: their
    /// spouses die now. Returns (the widowed, the dead spouse).
    fn widow(st: &mut State, pick: impl Fn(&Character, i64) -> bool, from_courts: bool) -> Vec<(usize, usize)> {
        let y = st.year;
        let mut who: Vec<usize> = if from_courts { (0..st.realms.len()).filter(|&k| !st.realms[k].extinct).flat_map(|k| st.court(k)).collect() }
                                  else { st.living.clone() };
        who.sort();
        who.dedup();
        let mut out = vec![];
        for c in who {
            let cc = &st.chars[c];
            let sp = cc.spouse;
            if !cc.alive || cc.undead || sp == NONE || !st.chars[sp].alive || st.chars[sp].undead || st.chars[sp].ruled.is_some() || !pick(cc, y) { continue; }
            if out.iter().any(|&(a, b)| a == sp || b == c || b == sp) { continue; }
            st.kill(sp, "died of illness".into());
            out.push((c, sp));
        }
        out
    }

    /// A widow and a widower of an age to wed again do so within a dozen years, most of them; a widow waits out a
    /// year of mourning first; and the chronicle tells each remarriage.
    #[test]
    fn the_widowed_of_an_age_marry_again_within_a_span() {
        let mut st = world(2, 80, 240, 135);
        // a widow to the middle of her fertile years, a widower to their end, as each people counts years
        let young = |c: &Character, y: i64| {
            let (adult, end) = (ADULT[c.people], FERTILE_END[c.people]);
            (c.age(y) as f64) < if c.female { adult + 0.4 * (end - adult) } else { end - 4.0 }
        };
        let widowed = widow(&mut st, young, true);
        assert!(widowed.len() >= 6, "only {} of the courts could be widowed", widowed.len());
        let start = st.year;
        let dead_of = |c: usize| widowed.iter().find(|w| w.0 == c).unwrap().1;
        st.run_years(1);
        for &(c, _) in &widowed {
            if st.chars[c].female { assert!(!st.chars[c].former.contains(&dead_of(c)), "{} wed again within her year of mourning", st.chars[c].name); }
        }
        st.run_years(11);
        let (mut again, mut alive) = (0, 0);
        for &(c, dead) in &widowed {
            let cc = &st.chars[c];
            if cc.former.contains(&dead) {
                again += 1;
                // the record keeps the first marriage, and the chronicle tells the second, naming the widowed
                assert!(cc.spouse != dead && cc.spouse != NONE);
                let name = &cc.name;
                assert!(st.log.iter().any(|e| e.0 > start && e.2.contains("**Marries again.**") && e.2.contains(name.as_str())),
                        "{name} wed again and the chronicle does not tell it");
            }
            if cc.alive || cc.former.contains(&dead) { alive += 1; }
        }
        eprintln!("{again} of {alive} ({} widowed)", widowed.len());
        assert!(2 * again >= alive, "{again} of {alive} widowed of an age to wed again did so in twelve years");
    }

    /// No widow past her fertile years, and no widower past four fifths of his lifespan, weds again.
    #[test]
    fn the_widowed_past_the_age_do_not_marry_again() {
        let mut st = world(3, 120, 240, 135);
        let old = |c: &Character, y: i64| if c.female { c.age(y) as f64 > FERTILE_END[c.people] } else { c.age(y) as f64 >= 0.8 * LIFESPAN[c.people] };
        let widowed = widow(&mut st, old, false);
        assert!(widowed.len() >= 3, "only {} could be widowed", widowed.len());
        eprintln!("{} widowed past the age", widowed.len());
        st.run_years(15);
        for &(c, dead) in &widowed {
            assert!(!st.chars[c].former.contains(&dead) && st.chars[c].spouse == dead, "{}, widowed past the age, wed again", st.chars[c].name);
        }
    }

    /// The spymaster uncovers at most one plot a year (rules 46): one roll for the court, which more plotters raise with
    /// diminishing returns, those afar at half. Until rules 46 each plotter rolled, so a court of twenty plotters gave up
    /// twenty times as many as a court of one, and each was put to death at the crown's cost.
    #[test]
    fn the_spymaster_uncovers_one_plot_a_year_at_most() {
        let one = uncover_odds(10.0, 1.0);
        assert!((one - UNCOVER_ODDS * 10.0).abs() < 1e-12);
        assert!((uncover_odds(10.0, 4.0) - 1.5 * one).abs() < 1e-12, "four plotters at court, half again");
        assert!((uncover_odds(10.0, 9.0) - 2.0 * one).abs() < 1e-12, "nine, twice");
        assert_eq!(uncover_odds(10.0, PLOT_AFAR), one, "one plotter afar is still one plotter");
        // a court where every adult plots, under a sharp spymaster: never more than one plot found out a year
        let mut st = world(5, 30, 120, 68);
        let k = (0..st.realms.len()).filter(|&k| st.active(k) && st.realms[k].council[2] != NONE && st.chars[st.realms[k].council[2]].alive)
            .max_by_key(|&k| st.adults_of(k, NONE).len()).expect("a realm with a spymaster");
        let (r, spy) = (st.realms[k].ruler, st.realms[k].council[2]);
        st.chars[spy].attrs[3] = 40.0;
        let plotters: Vec<usize> = st.adults_of(k, NONE).into_iter().filter(|&c| c != r && c != spy).collect();
        assert!(plotters.len() >= 6, "only {} plotters", plotters.len());
        let y0 = st.year;
        for &c in &plotters { st.chars[c].renown = 200.0; st.chars[c].vendettas.push((r, y0, "a test".into())); }
        let (mut years, mut found) = (0, 0);
        for _ in 0..40 {
            if !st.chars[r].alive || st.realms[k].ruler != r { break; }
            st.year += 1;
            let n = st.log.len();
            st.plots(k, &mut vec![]);
            let now = st.log[n..].iter().filter(|e| e.2.contains("uncovers a plot by")).count();
            assert!(now <= 1, "{now} plots uncovered in one year");
            years += 1;
            found += now;
        }
        eprintln!("{found} plots uncovered in {years} years, {} plotters", plotters.len());
        assert!(years >= 5 && found >= 1, "{found} in {years} years");
    }

    /// How many draws the world's generator made between two of its states.
    fn draws_between(from: u128, to: u128, inc: u128) -> usize {
        let mut g = crate::rng::Pcg64 { state: from, inc };
        for n in 0..100_000 { if g.state == to { return n; } g.next_u64(); }
        panic!("more than 100,000 draws");
    }

    /// The spymaster's watch is one draw a realm-year whatever the number of plotters (rules 46), with one more only
    /// for the plotter it finds; the one found is picked by danger among the suspects only; and a court where no one
    /// plots draws nothing. Until rules 46 each plotter drew.
    #[test]
    fn the_uncovering_is_one_draw_whatever_the_plotters() {
        // the pick: by weight, among the suspects only, the last of them past the sum
        let w = [5.0, 1.0, 3.0];
        assert_eq!(pick_one(&w, &[0, 2], 0.0), 0);
        assert_eq!(pick_one(&w, &[0, 2], 4.9), 0);
        assert_eq!(pick_one(&w, &[0, 2], 5.0), 2);
        assert_eq!(pick_one(&w, &[0, 2], 7.9), 2);
        assert_eq!(pick_one(&w, &[0, 2], 100.0), 2);
        assert_eq!(pick_one(&w, &[1], 0.5), 1);
        // a court whose spymaster finds nothing (no intrigue): the murder roll and the watch, two draws, with a few
        // plotters or with every adult plotting, so long as the murder roll misses
        let mut st = world(5, 30, 120, 68);
        let k = (0..st.realms.len()).filter(|&k| st.active(k) && st.realms[k].council[2] != NONE && st.chars[st.realms[k].council[2]].alive)
            .max_by_key(|&k| st.adults_of(k, NONE).len()).expect("a realm with a spymaster");
        let (r, spy) = (st.realms[k].ruler, st.realms[k].council[2]);
        st.chars[spy].attrs[3] = 0.0;
        st.chars[r].legitimacy = Some(100.0);
        for o in 0..st.war.len() {
            if o < st.war[k].len() { st.war[k][o] = false; }
            if k < st.war[o].len() { st.war[o][k] = false; }
        }
        let adults: Vec<usize> = st.adults_of(k, NONE).into_iter().filter(|&c| c != r && c != spy).collect();
        for &c in &adults { st.chars[c].attrs[3] = 0.0; st.chars[c].vendettas.retain(|v| v.0 != r); }
        let inc = st.rng.inc;
        let before = st.rng.state;
        st.plots(k, &mut vec![]);
        let few = draws_between(before, st.rng.state, inc);
        let y0 = st.year;
        for &c in &adults { st.chars[c].vendettas.push((r, y0, "a test".into())); }
        let before = st.rng.state;
        st.plots(k, &mut vec![]);
        let many = draws_between(before, st.rng.state, inc);
        assert!(st.chars[r].alive);
        assert_eq!(many, 2, "{} plotters: the murder roll and the watch", adults.len());
        assert!(few <= 2, "{few} draws");
        // no one at court of age to plot, and no blade for hire: nothing is drawn
        let y = st.year;
        for &c in &adults { st.chars[c].born = y; }
        st.chars[spy].born = y;
        let before = st.rng.state;
        st.plots(k, &mut vec![]);
        assert_eq!(st.rng.state, before, "a court where no one plots draws nothing");
    }

    /// A widowed ruler's children by the second marriage come after those of the first, the elder, under
    /// primogeniture; a step-mother is too near to wed her step-son; the house is the birth rule's.
    #[test]
    fn the_children_of_a_second_marriage_inherit_after_the_first() {
        // a young human king of a human realm (a child is born of the realm's people, and an heir must be of the
        // king's); any line he already has dies, so the son below is his eldest
        let king = |st: &State| (0..st.realms.len()).find(|&k| {
            let (r, y) = (st.realms[k].ruler, st.year);
            !st.realms[k].extinct && r != NONE && st.chars[r].people == 0 && st.realms[k].people == 0 && !st.chars[r].female && !st.chars[r].undead
                && st.chars[r].adult(y) && st.chars[r].age(y) <= 38
        });
        // the first world whose court finds the widowed king a match within forty years (whether one is to be had, among
        // the nobles of an age and the realm's townsfolk, is the world's own history: under rules 38 the first did not)
        let found = (1..=12).filter_map(|seed| { let st = world(seed, 40, 120, 68); king(&st).map(|k| (st, k)) }).find_map(|(mut st, k)| {
            let y = st.year;
            let r = st.realms[k].ruler;
            let mut line = st.chars[r].children.clone();
            while let Some(d) = line.pop() {
                line.extend(st.chars[d].children.clone());
                if st.chars[d].alive { st.kill(d, "died of illness".into()); }
            }
            st.realms[k].law = "primogeniture";
            let house = st.chars[r].house;
            // his first wife bears a son, and dies
            let w1 = st.make_character(k, y - st.chars[r].age(y) + 2, Some(true), NONE, NONE, NONE);
            st.new_house(w1, None);
            let old = st.chars[r].spouse;
            if old != NONE && st.chars[old].alive { st.kill(old, "died of illness".into()); }
            st.wed(r, w1);
            let a = st.make_character(k, y - 3, Some(false), r, w1, house);
            st.kill(w1, "died in childbirth".into());
            // the court marries him again, and his second wife bears him a living child
            let mut w2 = NONE;
            for _ in 0..40 {
                st.year += 1;
                let market = st.marriage_market();
                st.marriages(k, &market);
                if st.chars[r].spouse != w1 { w2 = st.chars[r].spouse; break; }
            }
            (w2 != NONE).then_some((st, k, r, a, w1, w2))
        });
        let (mut st, k, r, a, w1, w2) = found.expect("a widowed king with a son was not wed again in forty years in any world");
        let _ = k;
        assert_eq!(st.chars[r].former.last(), Some(&w1));
        assert!(st.close_kin(a, w2) && st.close_kin(w2, a), "a step-mother could wed her step-son");
        let mut b = NONE;
        for _ in 0..40 {
            st.year += 1;
            st.births();
            if let Some(&kid) = st.chars[w2].children.iter().find(|&&kid| st.chars[kid].alive && st.chars[kid].father == r) { b = kid; break; }
            if !st.chars[w2].alive || !st.chars[r].alive || !st.chars[a].alive { break; }
        }
        assert!(b != NONE, "the second marriage bore no living child");
        let (hr, hw) = (st.chars[r].house, st.chars[w2].house);
        assert!(st.chars[b].house == hr || st.chars[b].house == hw);
        assert_eq!(st.chars[b].mother, w2);
        assert_eq!(st.primo_heir(r), a, "the first marriage's son is the elder, and the heir");
        assert_eq!(st.heir_of(r), a);
        // the elder's line gone, he and any children he had (the first marriage's son may live to father his own, who
        // come before his half-sister by primogeniture: seed 1 under rules 42), the second marriage's child inherits: the
        // first it bore, or a younger brother where the law puts sons before daughters (a human realm's custom)
        let mut line = vec![a];
        while let Some(d) = line.pop() {
            line.extend(st.chars[d].children.clone());
            if st.chars[d].alive { st.kill(d, "died of illness".into()); }
        }
        let h = st.primo_heir(r);
        assert!(h != NONE && st.chars[h].mother == w2 && st.chars[h].father == r, "with the elder's line gone, the second marriage's child inherits, not {h}");
        assert!(h == b || (!st.chars[h].female && st.chars[b].female), "the second marriage's elder child {b} passed over for {h}");
        assert_eq!(st.heir_of(r), h);
    }

    /// The year's market holds only nobles free to wed, and a seeker's rings hold them by place (#75 part 2): the
    /// realm's own; then the realms it can marry into (allied, bordering or of its faith); then the rest. Never a realm
    /// at war with it or hostile to it, another people, a hero on the road, anyone wed, or anyone not of an age to wed
    /// the seeker; and only a match into another realm's court brings an alliance's worth.
    #[test]
    fn the_rings_hold_the_free_nobles_of_the_right_realms() {
        let st = world(4, 150, 240, 135);
        let y = st.year;
        let m = st.marriage_market();
        let free: usize = (0..st.realms.len()).map(|k| m.free_of(k, false).len() + m.free_of(k, true).len()).sum();
        let mut seen = [0usize; 3];
        for k in (0..st.realms.len()).filter(|&k| !st.realms[k].extinct) {
            for c in st.court(k).into_iter().filter(|&c| st.chars[c].adult(y)) {
                let cc = &st.chars[c];
                let (lo, hi) = st.match_births(c);
                let mut pool = 0;
                for ring in 0..3 {
                    for (o, worth) in st.match_ring(c, k, ring, &m) {
                        let oc = &st.chars[o];
                        seen[ring] += 1;
                        pool += 1;
                        assert!(oc.alive && oc.adult(y) && oc.house != NONE && !oc.hero && oc.female != cc.female && oc.people == cc.people, "{} is no match for {}", oc.name, cc.name);
                        assert!((lo..=hi).contains(&oc.born), "{} (born {}) is not of an age to wed {} ({lo} to {hi})", oc.name, oc.born, cc.name);
                        assert!(oc.spouse == NONE || !st.chars[oc.spouse].alive, "{} is wed", oc.name);
                        let ko = oc.realm;
                        if ring == 0 { assert!(ko == k && worth == 0.0); continue; }
                        assert!(ko != k && !st.war[k][ko] && st.relation[k][ko] > MATCH_RELATION_FLOOR, "{} is of a realm {} cannot marry into", oc.name, st.realms[k].name);
                        let near = st.realms[k].allies.contains(&ko) || m.touches(k, ko) || st.realms[ko].faith == st.realms[k].faith;
                        assert_eq!(near, ring == 1, "{} of {} is in the wrong ring", oc.name, st.realms[ko].name);
                        let royal = st.court(ko).binary_search(&o).is_ok();
                        assert_eq!(worth, if royal { st.alliance_worth(k, ko, &m) } else { 0.0 });
                    }
                }
                assert!(pool <= free, "a pool of {pool} out of a market of {free}");
            }
        }
        assert!(seen[0] > 0 && seen[1] > 0, "the rings held no one: {seen:?}");
    }

    /// Two matches alike but for the alliance one brings: the royal match across a border wins, whichever comes first.
    #[test]
    fn an_alliance_decides_between_matches_alike() {
        let mut st = world(4, 40, 120, 68);
        let (k, y) = ((0..st.realms.len()).find(|&k| st.active(k) && st.realms[k].people == 0).expect("a human realm"), st.year);
        // a seeker of no house (renown alone weighs a match), and two strangers of their age, of houses of their own
        let c = st.make_character(k, y - 20, Some(false), NONE, NONE, NONE);
        let mut alike = vec![];
        for _ in 0..2 {
            let o = st.make_character(k, y - 19, Some(true), NONE, NONE, NONE);
            st.new_house(o, None);
            alike.push(o);
        }
        let (a, b) = (alike[0], alike[1]);
        assert_eq!(st.find_match(c, &[(a, 0.0), (b, ALLIANCE_WORTH)], KIN_DEGREES), b);
        assert_eq!(st.find_match(c, &[(b, ALLIANCE_WORTH), (a, 0.0)], KIN_DEGREES), b);
        // and an alliance with a stronger realm is worth more, with a neighbour twice as much as with one afar
        let m = st.marriage_market();
        let o = (0..st.realms.len()).find(|&o| o != k && st.active(o)).unwrap();
        let (mine, theirs) = (st.realms[k].army_power, st.realms[o].army_power);
        let worth = st.alliance_worth(k, o, &m);
        let share = if mine + theirs > 0.0 { theirs / (mine + theirs) } else { 0.5 };
        assert!((worth - ALLIANCE_WORTH * 2.0 * share * if m.touches(k, o) { 1.0 } else { 0.5 }).abs() < 1e-9);
    }

    /// Kin of the third and fourth degrees wed only by dispensation, first cousins not at all, and fourth cousins are
    /// strangers in law (`KIN_DEGREES`, `KIN_DISPENSED`): a house is no bar, only blood.
    #[test]
    fn kin_wed_by_dispensation_and_first_cousins_never() {
        let mut st = world(5, 20, 120, 68);
        let (k, y) = ((0..st.realms.len()).find(|&k| st.active(k) && st.realms[k].people == 0).expect("a human realm"), st.year);
        // two lines down from one forebear of one house, a generation every 25 years: the last of the one a man and
        // of the other a woman, both twenty
        let mut cousins = |gens: i64| {
            let root = st.make_character(k, y - 20 - 25 * gens, Some(false), NONE, NONE, NONE);
            let house = st.new_house(root, None);
            let mut ends = vec![];
            for line in 0..2 {
                let mut up = root;
                for g in 1..=gens {
                    let female = g == gens && line == 1;
                    up = st.make_character(k, y - 20 - 25 * (gens - g), Some(female), up, NONE, house);
                }
                ends.push(up);
            }
            (ends[0], ends[1])
        };
        let (first, first2) = cousins(2);
        let (third, third2) = cousins(4);
        let (fourth, fourth2) = cousins(5);
        assert!(st.blood_kin(first, first2, KIN_DISPENSED) && st.blood_kin(third, third2, KIN_DEGREES) && !st.blood_kin(third, third2, KIN_DISPENSED));
        assert!(!st.blood_kin(fourth, fourth2, KIN_DEGREES) && st.chars[fourth].house == st.chars[fourth2].house);
        assert_eq!(st.find_match(fourth, &[(fourth2, 0.0)], KIN_DEGREES), fourth2, "fourth cousins of one house may wed");
        assert_eq!(st.find_match(third, &[(third2, 0.0)], KIN_DEGREES), NONE, "third cousins wed without a dispensation");
        assert_eq!(st.find_match(third, &[(third2, 0.0)], KIN_DISPENSED), third2, "third cousins may not wed by dispensation");
        assert_eq!(st.find_match(first, &[(first2, 0.0)], KIN_DISPENSED), NONE, "first cousins wed by dispensation");
    }

    /// A spouse made for a clan's or a tribe's member (`made_spouse_born`) is grown, and as old in their own people's
    /// years as the member is in theirs: of one people and grown, they are born when they always were (the member's
    /// birth year and the offset), so no world without the fault changes.
    #[test]
    fn a_made_spouse_is_grown_and_of_their_own_peoples_years() {
        let mut st = world(1, 5, 240, 135);
        let y = st.year;
        let c = st.living[0];
        let k = st.chars[c].realm;
        let set = |st: &mut State, member: usize, realm: usize, age: i64| { st.chars[c].people = member; st.realms[k].people = realm; st.chars[c].born = y - age; };
        // one people, grown: the member's birth year and the offset, as before
        for p in 0..4 {
            let age = ADULT[p] as i64 + 10;
            set(&mut st, p, p, age);
            for off in -5..=5 { assert_eq!(st.made_spouse_born(c, k, off), y - age + off, "people {p}, offset {off}"); }
        }
        // one people, the member just grown: the spouse is never younger than grown
        for p in 0..4 {
            set(&mut st, p, p, ADULT[p] as i64);
            for off in -5..=5 { assert!(y - st.made_spouse_born(c, k, off) >= ADULT[p] as i64, "people {p}, offset {off}"); }
        }
        // across peoples: an elf of 200 in a human realm weds a human of 25, not one born two centuries ago; a human of
        // 20 in an elven realm weds an elf of 160, not a child of 20
        set(&mut st, 1, 0, 200);
        assert_eq!(y - st.made_spouse_born(c, k, 0), 25);
        set(&mut st, 0, 1, 20);
        assert_eq!(y - st.made_spouse_born(c, k, 0), 160);
        for (m, p) in [(0, 1), (1, 0), (2, 3), (3, 2), (1, 3), (3, 1)] {
            for age in [ADULT[m] as i64, LIFESPAN[m] as i64] {
                set(&mut st, m, p, age);
                let wed = y - st.made_spouse_born(c, k, 5);
                assert!(wed >= ADULT[p] as i64 && (wed as f64) <= LIFESPAN[p] * 1.1, "a member of people {m} aged {age} wed a spouse of people {p} aged {wed}");
            }
        }
    }

    /// With no match of rank to be had, a court weds a child of its realm's townsfolk: two of the settled townsfolk, met
    /// and wed to each other, are the spouse's parents and could have had them; the spouse is grown, lives in their
    /// town, founds a house, and the chronicle tells it. A realm with no town to look in does without.
    #[test]
    fn with_no_match_of_rank_a_court_weds_a_townsfolk_child_with_kin() {
        let mut st = world(6, 80, 240, 135);
        let y = st.year;
        // the first realm with someone grown at court whose towns hold a townsfolk couple to give a child (a realm whose
        // towns have none does without, and the next is asked: rules 36, seed 6's first realm has none)
        let (mut k, mut c, mut met, mut mate) = (NONE, NONE, 0, NONE);
        let realms: Vec<usize> = (0..st.realms.len()).filter(|&kk| st.active(kk) && !st.alive_towns_of(kk).is_empty()).collect();
        for kk in realms {
            let Some(cc) = st.court(kk).into_iter().find(|&x| st.chars[x].adult(y)) else { continue };
            met = st.folk_met.len();
            let m = st.lesser_match(cc, kk);
            if m != NONE { (k, c, mate) = (kk, cc, m); break; }
        }
        assert!(mate != NONE && k != NONE && c != NONE, "no townsfolk couple in any realm's towns");
        let m = &st.chars[mate];
        let (dad, mum) = (m.father, m.mother);
        assert!(dad != NONE && mum != NONE, "{} came with no parents", m.name);
        assert_eq!(st.folk_met.len(), met + 2, "the parents were not met as townsfolk");
        assert!([dad, mum].iter().all(|&p| st.folk_met[met..].iter().any(|f| f.3 == p) && st.chars[p].trade.is_some() && st.chars[p].children.contains(&mate)));
        assert!(st.chars[dad].spouse == mum && st.chars[mum].spouse == dad, "the parents are not husband and wife");
        let p = st.realms[k].people;
        let at = |x: usize| m.born - st.chars[x].born;
        assert!(at(dad) >= ADULT[p] as i64 && (ADULT[p] as i64..=FERTILE_END[p] as i64).contains(&at(mum)), "{} could not have been their child", m.name);
        assert!(m.adult(y) && m.female != st.chars[c].female);
        assert!(m.home != NONE && m.home == st.chars[dad].home && st.towns[m.home].realm == k);
        // raised into the noble's house by the marriage (#77 part 1), or founding one when the noble has none
        assert!(if st.chars[c].house != NONE { m.house == st.chars[c].house } else { m.house != NONE && st.houses[m.house].founder == mate });
        // wed, it is told: who their father is, and where
        let (name, dn) = (m.name.clone(), st.chars[dad].name.clone());
        st.marry(c, mate);
        st.tell_lesser_match(c, mate, false);
        let told = &st.log.last().unwrap().2;
        assert!(told.contains("With no match of rank to be had") && told.contains(&name) && told.contains(&dn), "{told}");
        for t in st.alive_towns_of(k) { st.towns[t].alive = false; }
        assert_eq!(st.lesser_match(c, k), NONE, "a realm with no town found townsfolk");
    }

    /// The dead do not wed (rules 46): no one dead at a year's end is wed to another at the next. A lord or a duke who
    /// had died was still named by their land when the courts sought their matches, and nothing asked whether a seeker
    /// lived: in 12 worlds of 120 x 68 over 300 years, 19 of the dead were wed to the living, each the year after they
    /// died (the first in these four worlds in years 22, 16, 12 and 7).
    #[test]
    fn the_dead_do_not_wed() {
        for seed in [1u64, 3, 11, 12] {
            let mut st = world(seed, 0, 120, 68);
            // the dead at the end of the year before, and whom each was wed to
            let mut dead: std::collections::BTreeMap<usize, usize> = Default::default();
            for _ in 0..40 {
                st.run_years(1);
                for c in st.chars.iter().filter(|c| !c.alive) {
                    let Some(&was) = dead.get(&c.id) else { continue };
                    assert!(c.spouse == was, "seed {seed}, year {}: {}, dead since {:?}, was wed this year to {}", st.year, c.name, c.died, st.who(c.spouse));
                }
                dead = st.chars.iter().filter(|c| !c.alive).map(|c| (c.id, c.spouse)).collect();
            }
        }
    }

    /// Over a grown world the courts wed across borders, few spouses are made up, and the counts agree with the
    /// chronicle and the metrics (#75 part 2).
    #[test]
    fn the_courts_wed_abroad_and_their_marriages_are_counted() {
        // at the size worlds are played at: a smaller map holds fewer realms to marry into (seed 1 at 240 x 135 made up
        // 105 of 299 court spouses in 150 years)
        let st = world(1, 200, 480, 270);
        let sum = |kinds: &[usize]| st.court_weddings.iter().map(|w| kinds.iter().map(|&i| w[i]).sum::<u64>()).sum::<u64>();
        let all = sum(&[WED_HOME, WED_ALLIANCE, WED_ABROAD, WED_LESSER]);
        let (abroad, lesser) = (sum(&[WED_ALLIANCE, WED_ABROAD]), sum(&[WED_LESSER]));
        eprintln!("{all} court marriages: {abroad} between realms ({} alliances), {lesser} made up, {} by dispensation", sum(&[WED_ALLIANCE]), sum(&[WED_DISPENSED]));
        assert!(all >= 400, "only {all} court marriages in 200 years");
        assert!(abroad * 4 > all, "only {abroad} of {all} court marriages crossed a border");
        assert!(lesser * 4 < all, "{lesser} of {all} court spouses were made up");
        let told = |what: &str| st.log.iter().filter(|e| e.2.contains(what)).count() as u64;
        assert_eq!(told("**Alliance.**"), sum(&[WED_ALLIANCE]));
        assert_eq!(told("no match of rank"), lesser);
        let m = st.metrics();
        let num = |n: &str| m.numbers.iter().find(|x| x.0 == n).map(|x| x.1).unwrap();
        assert_eq!((num("court_marriages"), num("marriages_between_realms"), num("spouses_made_up")), (all as f64, abroad as f64, lesser as f64));
    }
}
