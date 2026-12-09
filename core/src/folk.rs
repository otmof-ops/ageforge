//! Townsfolk: the ordinary people of every town, there to be met.
//!
//! The world's named people are the few whose lives it follows: rulers, lords, heroes, guild masters and their kin.
//! The rest of a town is its population, counted and not named. So that a played person can talk with whoever keeps
//! the inn or mends the nets, every living town has townsfolk: an innkeeper, a watchman or a farmer, a temple's
//! acolyte, and more, as many as the square root of its people allows (6 to 28). Each has a name, an age and a trade
//! read from what the town has: a harbour brings fishers and dockhands, a mine miners, a school a schoolmaster;
//! famine or war near brings refugees, poverty beggars, sickness a busy gravedigger. Each place among the townsfolk is
//! held by one person for some years (8 to 20), then by another.
//!
//! **Pure until met.** Who the townsfolk are is a function of the town and the year alone: listing them draws no dice
//! and changes nothing. A townsperson becomes one of the world's named people the first time a played person talks
//! with them (`meet_folk`), made by the same rules as anyone born into the world but from a generator of their own,
//! the world's dice put back as they were. From then on they live, age, love and die as the named do.

use crate::people::NONE;
use crate::rng::Pcg64;
use crate::state::State;
use crate::tables::{ADULT, FERTILE_END, LIFESPAN};

/// The trades of townsfolk: (trade, its work as an activity, the topics they would know more of than most).
pub const TRADES: [(&str, &str, &str); 38] = [
    ("farmer", "farming", "harvest weather famine"),
    ("shepherd", "shepherding", "beast weather road"),
    ("drover", "droving", "road trade beast"),
    ("fisher", "fishing", "sea weather"),
    ("sailor", "seafaring", "sea trade strangers"),
    ("dockhand", "dock work", "sea trade crime"),
    ("innkeeper", "innkeeping", "rumours strangers road gossip crime trade"),
    ("brewer", "brewing", "harvest trade gossip"),
    ("baker", "baking", "famine harvest gossip"),
    ("butcher", "butchery", "trade famine"),
    ("miller", "milling", "harvest famine building"),
    ("smith", "smithing", "war trade work"),
    ("carpenter", "carpentry", "building trade"),
    ("mason", "masonry", "building ruin"),
    ("cooper", "coopering", "trade sea"),
    ("tanner", "tanning", "trade beast"),
    ("potter", "pottery", "trade"),
    ("weaver", "weaving", "trade gossip"),
    ("chandler", "candle-making", "trade sea"),
    ("herbalist", "herb-lore", "plague magic beast"),
    ("midwife", "midwifery", "birth plague gossip"),
    ("acolyte", "temple service", "faith heresy death"),
    ("pilgrim", "pilgrimage", "faith road strangers"),
    ("watchman", "the watch", "crime raid plots"),
    ("veteran", "soldiering", "war history raid"),
    ("scribe", "scribing", "book history council"),
    ("schoolmaster", "teaching", "book history"),
    ("beggar", "begging", "crime gossip poverty"),
    ("refugee", "day labour", "war famine raid road"),
    ("peddler", "peddling", "road trade rumours"),
    ("hunter", "hunting", "beast ruin road"),
    ("woodcutter", "woodcutting", "beast road ruin"),
    ("minstrel", "minstrelsy", "history rumours gossip relic"),
    ("gravedigger", "grave-digging", "death plague history"),
    ("stablehand", "horse-tending", "road strangers"),
    ("ferryman", "the ferry", "road sea strangers"),
    ("miner", "mining", "ruin beast building"),
    ("servant", "service", "gossip plots council"),
];

/// The places of a town's settled townsfolk are numbered below this; those its troubles bring (refugees, beggars, a
/// busy gravedigger) from here on (`folk_of`).
pub const SETTLED: usize = 100;

/// Where a townsperson of a trade comes from, as the world tells origins (`lives::ORIGINS`): the forge, the sea, the
/// temple, trade, the poorest street, a war, or an ordinary hearth.
pub fn trade_origin(trade: &str) -> &'static str {
    match trade {
        "refugee" => "war", "beggar" => "poor", "acolyte" | "pilgrim" => "temple", "smith" => "forge", "peddler" | "drover" => "trade",
        "fisher" | "sailor" | "dockhand" | "ferryman" => "sea", _ => "hearth",
    }
}

/// The coin a townsperson of a trade keeps, at the low end of what they may have (`folk_of` gives each between 0.6 and
/// 1.6 times it): a beggar's half-penny to an innkeeper's forty.
pub fn trade_purse(trade: &str) -> f64 {
    match trade { "beggar" => 0.5, "refugee" => 2.0, "servant" | "stablehand" => 6.0, "innkeeper" => 40.0, "smith" => 35.0, "miller" => 30.0,
                  "peddler" => 25.0, "scribe" | "schoolmaster" => 20.0, _ => 12.0 }
}

/// Of a household, a spouse is within this share of their people's lifespan of the townsperson's age (eleven years
/// for humans).
pub const SPOUSE_GAP: f64 = 0.15;

/// What a townsperson is on, at the most: the topic of their trade they know more of than most.
pub fn trade_knows(trade: &str, topic: &str) -> bool {
    TRADES.iter().find(|t| t.0 == trade).is_some_and(|t| t.2.split(' ').any(|k| k == topic))
}

/// A townsperson: who holds place `slot` among the townsfolk of `town` in its generation `gen`.
#[derive(Clone, Debug, PartialEq)]
pub struct Folk {
    pub town: usize,
    pub slot: usize,
    pub gen: i64,
    pub name: String,
    pub female: bool,
    pub age: i64,
    pub trade: &'static str,
    pub gold: f64,
    pub seed: u64,
    /// The named person they became when they were met, if they were.
    pub met: Option<usize>,
}

fn fnv(s: &str) -> u64 { s.bytes().fold(0xcbf29ce484222325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3)) }
fn mix(a: u64, b: u64) -> u64 {
    let mut z = a ^ b.wrapping_add(0x9e3779b97f4a7c15).wrapping_add(a << 6).wrapping_add(a >> 2);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
    z ^ (z >> 31)
}

/// A generator of a townsperson's own, from their seed.
fn their_dice(seed: u64) -> Pcg64 {
    Pcg64::from_state(((seed as u128) << 64) | mix(seed, 0x51) as u128, ((mix(seed, 0x77) as u128) << 1) | 1)
}

impl State {
    /// How many townsfolk a town has: the square root of its people, times 0.45, from 6 to 28.
    pub fn folk_count(&self, t: usize) -> usize {
        ((self.towns[t].pop.max(0.0).sqrt() * 0.45).round() as usize).clamp(6, 28)
    }

    /// The town's own seed: its name, its id and its founding, which never change.
    fn folk_seed(&self, t: usize) -> u64 {
        let tw = &self.towns[t];
        mix(fnv(&tw.name), ((t as u64) << 20) ^ tw.founded as u64)
    }

    /// The trades a town's settled townsfolk can hold, each with its weight, read from what the town has (a harbour, a
    /// mine, a mill, a school, walls, a court): what does not change from one year to the next, so no one's trade does.
    fn folk_trades(&self, t: usize) -> Vec<(&'static str, f64)> {
        let s = &self.towns[t];
        let b = |i: usize| s.bld[i] > 0;
        let mut w: Vec<(&'static str, f64)> = vec![
            ("farmer", 3.0), ("shepherd", 1.4), ("drover", 0.6), ("baker", 1.0), ("butcher", 0.8), ("brewer", 0.8), ("carpenter", 1.0),
            ("mason", 0.8), ("cooper", 0.6), ("tanner", 0.6), ("potter", 0.7), ("weaver", 1.0), ("chandler", 0.5), ("herbalist", 0.8),
            ("midwife", 0.6), ("pilgrim", 0.4), ("scribe", 0.3), ("peddler", 0.8), ("hunter", 1.0), ("woodcutter", 0.8), ("minstrel", 0.5),
            ("gravedigger", 0.4), ("stablehand", 0.8), ("servant", 1.0), ("smith", 0.7), ("miller", if b(crate::stewardship::B_MILL) { 1.5 } else { 0.5 }),
            ("watchman", if s.walls >= 2 { 1.5 } else { 0.5 }), ("veteran", 0.6), ("acolyte", 0.8),
        ];
        if s.port || b(crate::stewardship::B_HARBOUR) { w.extend([("fisher", 2.5), ("sailor", 2.0), ("dockhand", 1.5), ("ferryman", 0.6)]); }
        if b(crate::stewardship::B_MINE) { w.push(("miner", 2.5)); }
        if b(crate::stewardship::B_SCHOOL) { w.extend([("schoolmaster", 1.0), ("scribe", 1.0)]); }
        if s.capital { w.extend([("scribe", 1.0), ("servant", 1.5), ("minstrel", 0.5), ("watchman", 1.0)]); }
        w
    }

    /// The townsfolk of town `t` this year, met or not, in their places: the settled (`folk_count` of them), and those
    /// the town's troubles bring (refugees when famine, war or raiders are near; beggars in a poor town; a gravedigger
    /// busy in sickness), each in a place of their own.
    pub fn folk_of(&self, t: usize) -> Vec<Folk> {
        if t >= self.towns.len() || !self.towns[t].alive || self.towns[t].realm >= self.realms.len() { return vec![]; }
        let names: Vec<String> = self.living.iter().filter(|&&p| self.chars.has(p) && self.chars[p].alive && self.chars[p].home == t).map(|&p| self.chars[p].name.clone()).collect();
        self.folk_of_among(t, names)
    }

    /// The names worn by the living whose home is each of `towns` (`folk_of`'s `names`), in the order of the living: one
    /// pass over the living for a run of `folk_of_among` calls over a world that does not change between them.
    pub(crate) fn names_at_home(&self, towns: &[usize]) -> Vec<Vec<String>> {
        let mut at: Vec<(usize, usize)> = towns.iter().enumerate().map(|(i, &t)| (t, i)).collect();
        at.sort_unstable();
        let mut out = vec![vec![]; towns.len()];
        for &p in &self.living {
            let Some(c) = self.chars.get(p) else { continue };
            if !c.alive { continue; }
            let from = at.partition_point(|x| x.0 < c.home);
            for &(_, i) in at[from..].iter().take_while(|x| x.0 == c.home) { out[i].push(c.name.clone()); }
        }
        out
    }

    /// Which generation holds place `slot` among the townsfolk of the town of seed `seed` in year `y`: each place is held for
    /// 8 to 20 years, then by someone else. It only grows with the year.
    fn generation(seed: u64, slot: usize, y: i64) -> i64 {
        let held = 8 + (mix(seed, slot as u64 * 2 + 1) % 13) as i64;
        (y + (mix(seed, slot as u64 * 2 + 2) % held as u64) as i64).div_euclid(held)
    }

    /// The generation that holds place `slot` of standing town `t` this year (`folk_of`, before a holder met who has died
    /// passes it on).
    pub fn place_generation(&self, t: usize, slot: usize) -> i64 { Self::generation(self.folk_seed(t), slot, self.year) }

    /// Who was met in place (`t`, `slot`, `gen`), as the first entry of `folk_met` for it gives it.
    fn met_in(&self, t: usize, slot: usize, gen: i64) -> Option<usize> {
        if self.scratch.folk_index_n == self.folk_met.len() { return self.scratch.folk_index.get(&(t, slot, gen)).copied(); }
        self.folk_met.iter().find(|m| m.0 == t && m.1 == slot && m.2 == gen).map(|m| m.3)
    }

    /// Bring `Scratch::folk_index` up to `folk_met` (after a world is read, or each time someone is met).
    pub(crate) fn index_folk_met(&mut self) {
        if self.scratch.folk_index_n > self.folk_met.len() { self.scratch.folk_index.clear(); self.scratch.folk_index_n = 0; }
        for &(t, slot, gen, id) in &self.folk_met[self.scratch.folk_index_n..] { self.scratch.folk_index.entry((t, slot, gen)).or_insert(id); }
        self.scratch.folk_index_n = self.folk_met.len();
    }

    /// `folk_of` with `names`, the names the living of town `t` wear, given (`names_at_home`).
    pub(crate) fn folk_of_among(&self, t: usize, mut names: Vec<String>) -> Vec<Folk> {
        if t >= self.towns.len() || !self.towns[t].alive || self.towns[t].realm >= self.realms.len() { return vec![]; }
        let y = self.year;
        let s = &self.towns[t];
        let seed = self.folk_seed(t);
        let people = self.realms[s.realm].people.min(3);
        let trades = self.folk_trades(t);
        let total: f64 = trades.iter().map(|x| x.1).sum();
        let k = s.realm;
        let near_trouble = s.famine > 0.0 || (s.raided_year > 0 && y - s.raided_year <= 5) || (0..self.realms.len()).any(|j| self.war[k][j]);
        let mut places: Vec<(usize, Option<&'static str>)> = (0..self.folk_count(t)).map(|slot| (slot, None)).collect();
        if near_trouble { for i in 0..(1 + (s.pop > 2000.0) as usize + (s.famine > 0.0) as usize) { places.push((SETTLED + i, Some("refugee"))); } }
        if s.poverty > 0.3 { for i in 0..(1 + (s.poverty > 0.6) as usize) { places.push((200 + i, Some("beggar"))); } }
        if s.sick_now > 0.0 { places.push((300, Some("gravedigger"))); }
        let mut out: Vec<Folk> = vec![];
        for (slot, fixed) in places {
            let mut gen = Self::generation(seed, slot, y);
            // a holder met who has died leaves the place to a successor
            let mut living_holder = None;
            for _ in 0..4 {
                match self.met_in(t, slot, gen) {
                    Some(id) if self.chars.has(id) && self.chars[id].alive => { living_holder = Some(id); break; }
                    Some(_) => gen += 1 << 32,
                    None => break,
                }
            }
            let h = mix(mix(seed, slot as u64 + 0x100), gen as u64);
            if let Some(id) = living_holder {
                let ch = &self.chars[id];
                out.push(Folk { town: t, slot, gen, name: ch.name.clone(), female: ch.female, age: ch.age(y), trade: ch.trade.unwrap_or("servant"), gold: ch.gold, seed: h, met: Some(id) });
                continue;
            }
            let trade = match (slot, fixed) {
                (_, Some(tr)) => tr,
                (0, _) => "innkeeper",
                (1, _) => if s.walls >= 1 { "watchman" } else { "farmer" },
                (2, _) => "acolyte",
                (3, _) if s.port => "fisher",
                _ => {
                    let mut pick = "farmer";
                    for k in 0..6u64 {
                        let mut r = (mix(h, 0x7a + k) % 1_000_000) as f64 / 1_000_000.0 * total;
                        for &(tr, wt) in &trades { if r < wt { pick = tr; break; } r -= wt; }
                        let cap = match pick { "farmer" => 4, "fisher" | "sailor" => 3, _ => 2 };
                        if out.iter().filter(|f| f.trade == pick).count() < cap { break; }
                    }
                    pick
                }
            };
            let female = mix(h, 0x5e).is_multiple_of(2);
            let adult = ADULT[people];
            let span = (LIFESPAN[people] * 0.8 - adult).max(10.0);
            let frac = (mix(h, 0xa9) % 1000) as f64 / 1000.0;
            let mut age = (adult + 2.0 + frac * span * 0.85) as i64;
            if matches!(trade, "veteran" | "gravedigger" | "midwife" | "schoolmaster") { age = age.max((adult + 15.0) as i64); }
            if matches!(trade, "stablehand" | "servant" | "dockhand") { age = age.min((adult + span * 0.35) as i64); }
            // a name of their people, not one already worn in the town
            let mut name = String::new();
            for k in 0..5u64 {
                let mut dice = their_dice(mix(h, 0xbeef + k));
                name = crate::people::first_name(&mut dice, people, female);
                if !names.contains(&name) { break; }
            }
            names.push(name.clone());
            let gold = (trade_purse(trade) * (0.6 + (mix(h, 0x60) % 100) as f64 / 100.0)).round();
            out.push(Folk { town: t, slot, gen, name, female, age, trade, gold, seed: h, met: None });
        }
        out
    }

    /// The townsperson of `c`'s town called `name`: by their name ("Maren"), their name and trade ("Maren the
    /// fisher"), or their trade alone ("the innkeeper"). One not yet met first, then one met.
    pub fn folk_named(&self, c: usize, name: &str) -> Option<Folk> {
        let home = self.chars.get(c)?.home;
        if home == NONE || home >= self.towns.len() { return None; }
        let want = name.trim().to_lowercase();
        let want = want.trim_start_matches("the ").trim_start_matches("a ").trim_start_matches("an ").trim().to_string();
        let folk = self.folk_of(home);
        let fits = |f: &Folk| {
            let n = f.name.to_lowercase();
            want == n || want == f.trade || want == format!("{n} the {}", f.trade) || want == format!("{n}, the {}", f.trade) || want == format!("{n} ({})", f.trade)
                || (f.trade == "watchman" && f.female && (want == "watchwoman" || want == format!("{n} the watchwoman")))
                || (f.trade == "ferryman" && f.female && (want == "ferrywoman" || want == format!("{n} the ferrywoman")))
        };
        // of several who fit ("the farmer"), the one in the conversation in hand, then one already known, then one not met
        let talked = |id: usize| self.hands.get(&c).is_some_and(|h| h.talked.iter().any(|x| x.0 == id));
        folk.iter().find(|f| fits(f) && f.met.is_some_and(|id| self.sitting_with(c, id).is_some()))
            .or_else(|| folk.iter().find(|f| fits(f) && f.met.is_some_and(talked)))
            .or_else(|| folk.iter().find(|f| fits(f) && f.met.is_none()))
            .or_else(|| folk.iter().find(|f| fits(f)))
            .cloned()
    }

    /// Meet a townsperson: they become one of the world's named people, made by the rules anyone is born by, from
    /// their own generator, with the world's dice put back as they were. Returns who they are now.
    pub(crate) fn meet_folk(&mut self, f: &Folk) -> usize {
        if let Some(id) = f.met { return id; }
        let realm = self.towns[f.town].realm;
        let world = std::mem::replace(&mut self.rng, their_dice(f.seed));
        let id = self.make_character(realm, self.year - f.age, Some(f.female), NONE, NONE, NONE);
        self.rng = world;
        let town = self.towns[f.town].name.clone();
        let ch = &mut self.chars[id];
        ch.name = f.name.clone();
        ch.home = f.town;
        ch.birthplace = if f.trade == "refugee" || f.trade == "pilgrim" { NONE } else { f.town };
        ch.trade = Some(f.trade);
        ch.gold = f.gold;
        ch.origin = trade_origin(f.trade);
        ch.origin_story = format!("{} of {town}", crate::prose::a(f.trade));
        self.folk_met.push((f.town, f.slot, f.gen, id));
        self.index_folk_met();
        id
    }

    /// The household of townsperson `f` among the other townsfolk of their town (`folk`, as `folk_of` gives them) who are
    /// settled there and not yet met: a spouse of the other sex within `SPOUSE_GAP` of their lifespan in age, the
    /// nearest in age; a grown child, born to them (and to that spouse, if there is one) between their coming of age
    /// and the end of their fertile years, the nearest to a generation younger; and, only when there is neither, a
    /// parent as far older. Each is an index into `folk`. Reads the world and draws nothing.
    pub fn household(&self, f: &Folk, folk: &[Folk]) -> (Option<usize>, Option<usize>, Option<usize>) {
        if f.town >= self.towns.len() || self.towns[f.town].realm >= self.realms.len() { return (None, None, None); }
        let p = self.realms[self.towns[f.town].realm].people.min(3);
        let (adult, fertile, span) = (ADULT[p], FERTILE_END[p], LIFESPAN[p]);
        // the settled hold places under 100; those the town's troubles bring are passing through
        let free = |i: &usize| { let o = &folk[*i]; o.slot < 100 && o.met.is_none() && !(o.slot == f.slot && o.gen == f.gen) };
        let kin = |older: i64, younger: i64| { let d = (older - younger) as f64; d > adult && d <= fertile };
        let generation = (adult + fertile) / 2.0;
        let from_gen = |d: i64| ((d as f64) - generation).abs();
        let spouse = (0..folk.len()).filter(free).filter(|&i| folk[i].female != f.female && ((folk[i].age - f.age).abs() as f64) <= SPOUSE_GAP * span)
            .min_by(|&a, &b| (folk[a].age - f.age).abs().cmp(&(folk[b].age - f.age).abs()).then(a.cmp(&b)));
        let child = (0..folk.len()).filter(free).filter(|&i| Some(i) != spouse && kin(f.age, folk[i].age) && spouse.is_none_or(|s| kin(folk[s].age, folk[i].age)))
            .min_by(|&a, &b| from_gen(f.age - folk[a].age).total_cmp(&from_gen(f.age - folk[b].age)).then(a.cmp(&b)));
        let parent = if spouse.is_some() || child.is_some() { None } else {
            (0..folk.len()).filter(free).filter(|&i| kin(folk[i].age, f.age))
                .min_by(|&a, &b| from_gen(folk[a].age - f.age).total_cmp(&from_gen(folk[b].age - f.age)).then(a.cmp(&b)))
        };
        (spouse, child, parent)
    }

    /// Meet townsperson `f` with their household (`household`): each becomes one of the world's named people by
    /// `meet_folk`, and they are joined as the kin they were, the spouse wed, the child theirs (and the spouse's), the
    /// parent theirs, with the love of kin drawn from the townsperson's own dice. So no one met this way comes alone
    /// (#75 part 8). Returns who `f` is now.
    pub(crate) fn meet_household(&mut self, f: &Folk) -> usize {
        if let Some(id) = f.met { return id; }
        let folk = self.folk_of(f.town);
        let (spouse, child, parent) = self.household(f, &folk);
        let id = self.meet_folk(f);
        let mut dice = their_dice(mix(f.seed, 0x6b1d));
        let mate = spouse.map(|i| self.meet_folk(&folk[i]));
        if let Some(m) = mate {
            self.wed(id, m);
            let (a, b) = (dice.uniform(40.0, 80.0), dice.uniform(40.0, 80.0));
            self.love(id, m, "spouse", a);
            self.love(m, id, "spouse", b);
        }
        if let Some(i) = child {
            let c = self.meet_folk(&folk[i]);
            self.kin_of(id, c, &mut dice);
            if let Some(m) = mate { self.kin_of(m, c, &mut dice); }
        }
        if let Some(i) = parent {
            let q = self.meet_folk(&folk[i]);
            self.kin_of(q, id, &mut dice);
        }
        id
    }

    /// `parent` is `kid`'s father or mother, and they love each other as kin do (`heart_on_birth`'s bonds).
    fn kin_of(&mut self, parent: usize, kid: usize, dice: &mut Pcg64) {
        if self.chars[parent].female { self.chars[kid].mother = parent } else { self.chars[kid].father = parent }
        if !self.chars[parent].children.contains(&kid) { self.chars[parent].children.push(kid); }
        let (a, b) = (dice.uniform(55.0, 95.0), dice.uniform(50.0, 90.0));
        if !self.chars[parent].has_trait("callous") { self.love(parent, kid, "child", a); }
        self.love(kid, parent, "parent", b);
    }

    /// What is on a townsperson's mind, as anyone passing could tell, and the topic it is: the town's troubles first,
    /// then their trade.
    pub fn folk_mind(&self, t: usize, trade: &str) -> (&'static str, &'static str) {
        let s = &self.towns[t];
        if s.famine > 0.0 { return ("worries about bread", "famine"); }
        if s.sick_now > 0.0 { return ("fears the sickness", "plague"); }
        if s.raided_year > 0 && self.year - s.raided_year <= 3 { return ("is shaken by the raid", "raid"); }
        match trade {
            "innkeeper" => ("hears every rumour that passes the door", "rumours"),
            "fisher" | "sailor" | "dockhand" | "ferryman" => ("watches the weather over the water", "sea"),
            "chandler" | "cooper" if s.port => ("watches the weather over the water", "sea"),
            "farmer" | "shepherd" | "drover" | "miller" | "baker" | "brewer" => ("talks of the harvest", "harvest"),
            "hunter" | "woodcutter" | "tanner" => ("knows the woods and what walks in them", "beast"),
            "acolyte" | "pilgrim" => ("speaks readily of the gods", "faith"),
            "watchman" | "veteran" => ("keeps an eye on the road", "crime"),
            "peddler" => ("knows the roads and the prices", "trade"),
            "minstrel" => ("has songs and news to share", "rumours"),
            "beggar" => ("asks passers-by for a coin", "poverty"),
            "refugee" => ("has come from troubled country", "strangers"),
            "scribe" | "schoolmaster" => ("is never far from a book", "book"),
            "gravedigger" => ("has buried half the town's secrets", "death"),
            "midwife" | "herbalist" | "servant" => ("knows every household's business", "gossip"),
            "miner" | "mason" => ("talks of what lies under the hills", "ruin"),
            _ => ("goes about their work", "work"),
        }
    }
}

/// The one `&'static str` for a calling's name, kept once for the life of the program.
pub(crate) fn interned(s: &str) -> &'static str {
    use std::collections::BTreeSet;
    use std::sync::Mutex;
    static SEEN: Mutex<BTreeSet<&'static str>> = Mutex::new(BTreeSet::new());
    let mut seen = SEEN.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(&k) = seen.get(s) { return k; }
    let k: &'static str = Box::leak(s.to_owned().into_boxed_str());
    seen.insert(k);
    k
}
