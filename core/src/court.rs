//! Education, lifestyles and perks, the royal court, and youth (court.py, youth.py): what a child practises of
//! what their parents were best at, the education they gain at coming of age, the lifestyle they follow after,
//! and the court a kingdom or empire keeps, with its amenities, positions, grandeur and events.

use crate::people::*;
use crate::power::skill_ix;
use crate::state::State;
use crate::tables::*;
use crate::trade::Reads;

/// Grandeur a court gains for each share of its seat's want of luxuries met above the mean court's, and loses below
/// it (rules 15): what the great see on its tables and its people's backs.
pub const GRANDEUR_LUXURY: f64 = 25.0;

const POSITIONS: [&str; 8] = ["Champion", "Court Physician", "Master of the Hunt", "Court Poet", "Royal Architect", "Antiquarian", "Court Tutor", "Bodyguard"];
const EDU_BONUS: [f64; 4] = [1.0, 3.0, 5.0, 7.0];

/// The stations a child is raised for (#75 part 10), by their place in the family when they come of age: the heir (no
/// elder brother or sister of their people living), a younger son, a daughter who is not the heir, and a child of no
/// house. Someone of a house with no parents in the world is the heir if they hold a title, else a younger son or a
/// daughter.
pub const STATIONS: [&str; 4] = ["heirs", "younger sons", "daughters", "of no house"];
pub const HEIR: usize = 0;
pub const YOUNGER_SON: usize = 1;
pub const DAUGHTER: usize = 2;
pub const NO_HOUSE: usize = 3;

/// What each people raises its children in by station: the weight each education (diplomacy, martial, stewardship,
/// intrigue, learning) starts from before the child's nature, gifts, family and the realm's need move it (#75 part
/// 10). Until rules 32 the education was the child's best attribute with two points for each parent's best, and 90%
/// of nobles followed a parent; intrigue, which a third of them were raised in, fed itself down the generations.
///
/// Humans, from the record (`research/2026-12-09-upbringing/`): sons of the nobility were trained at arms, a page at
/// seven in another lord's household, a squire at fourteen, a knight by twenty-one; heirs were also taught to rule (the
/// mirrors for princes were written for them, and Edward IV's ordinances of 1473 set his heir's day of mass, "virtuous
/// learning", "noble stories" and "disports and exercises"); younger sons went to arms, or to the church and the law
/// (the Inns of Court, Fortescue c. 1470); daughters learnt household and estate, letters and piety (Christine de
/// Pizan, 1405: a lady must know her income and the law of fiefs, and visit the fields). Intrigue was learnt at court
/// by grown courtiers, not taught in the nursery. A child of no house learns a trade, mostly the counting-house's and
/// the workshop's. Elves, dwarves and orcs are design: elves raise sons and daughters alike to speech and lore, dwarves
/// to the hall's stewardship and the axe, orcs to war, their daughters too. Until cultures carry customs of their own
/// (#76 phase 3), each people's custom stands for its cultures'.
pub const UPBRINGING: [[[f64; 5]; 4]; 4] = [
    [[0.15, 0.40, 0.30, 0.03, 0.12], [0.08, 0.55, 0.07, 0.03, 0.27], [0.28, 0.03, 0.34, 0.03, 0.32], [0.12, 0.25, 0.38, 0.05, 0.20]],
    [[0.30, 0.20, 0.15, 0.05, 0.30], [0.20, 0.30, 0.10, 0.05, 0.35], [0.25, 0.20, 0.15, 0.05, 0.35], [0.15, 0.15, 0.30, 0.05, 0.35]],
    [[0.10, 0.35, 0.40, 0.03, 0.12], [0.07, 0.45, 0.30, 0.03, 0.15], [0.20, 0.10, 0.45, 0.03, 0.22], [0.08, 0.20, 0.55, 0.03, 0.14]],
    [[0.10, 0.60, 0.15, 0.07, 0.08], [0.07, 0.70, 0.08, 0.07, 0.08], [0.15, 0.45, 0.20, 0.07, 0.13], [0.08, 0.50, 0.25, 0.07, 0.10]],
];

/// How a child's nature moves the weights of their education: the brave to arms, the deceitful and the ambitious to
/// intrigue, the zealous to learning and the church, the greedy and the diligent to stewardship, the sociable to
/// diplomacy. Intrigue is raised mostly where the child is made for it, or the household is (`PARENT_WORK`).
const NATURE: [(&str, [f64; 5]); 23] = [
    ("brave", [1.0, 1.5, 1.0, 1.0, 1.0]), ("craven", [1.0, 0.5, 1.0, 1.2, 1.1]), ("ambitious", [1.2, 1.0, 1.0, 1.7, 1.0]),
    ("zealous", [1.0, 1.0, 1.0, 1.0, 1.6]), ("cynical", [1.0, 1.0, 1.0, 1.2, 0.8]), ("cruel", [1.0, 1.2, 1.0, 1.3, 1.0]),
    ("kind", [1.2, 1.0, 1.0, 0.8, 1.0]), ("greedy", [1.0, 1.0, 1.4, 1.0, 1.0]), ("paranoid", [1.0, 1.0, 1.0, 1.5, 1.0]),
    ("trusting", [1.0, 1.0, 1.0, 0.7, 1.0]), ("wrathful", [1.0, 1.3, 1.0, 1.0, 1.0]), ("calm", [1.2, 1.0, 1.0, 1.0, 1.0]),
    ("honest", [1.0, 1.0, 1.0, 0.5, 1.0]), ("deceitful", [1.0, 1.0, 1.0, 2.5, 1.0]), ("diligent", [1.0, 1.0, 1.3, 1.0, 1.2]),
    ("lazy", [1.0, 0.9, 0.8, 1.0, 0.8]), ("gregarious", [1.4, 1.0, 1.0, 1.0, 1.0]), ("shy", [0.6, 1.0, 1.0, 1.0, 1.3]),
    ("patient", [1.0, 1.0, 1.1, 1.0, 1.1]), ("just", [1.0, 1.0, 1.2, 0.8, 1.0]), ("arbitrary", [1.0, 1.0, 1.0, 1.2, 1.0]),
    ("compassionate", [1.1, 1.0, 1.0, 0.8, 1.2]), ("callous", [1.0, 1.0, 1.0, 1.2, 1.0]),
];

/// How a parent's work and office pull a child's education toward their own (#75 part 10): a merchant's or a
/// craftsman's child to the counting-house and the workshop, a priest's or a scribe's to letters, a soldier's to arms,
/// a spymaster's or a thief's to intrigue. Professions (`PROFESSIONS`), townsfolk's trades (`folk::TRADES`) and council
/// seats (`agency::COUNCIL_SEATS`) alike; a person with no parents in the world is shaped by their own.
const PARENT_WORK: [(&str, [f64; 5]); 37] = [
    ("merchant", [1.0, 1.0, 2.5, 1.0, 1.0]), ("smith", [1.0, 1.0, 1.6, 1.0, 1.0]), ("enchanter", [1.0, 1.0, 1.3, 1.0, 1.4]),
    ("alchemist", [1.0, 1.0, 1.2, 1.0, 1.6]), ("shipwright", [1.0, 1.0, 1.6, 1.0, 1.0]), ("priest", [1.0, 1.0, 1.0, 1.0, 2.5]),
    ("thief", [1.0, 1.0, 1.0, 2.5, 1.0]), ("assassin", [1.0, 1.0, 1.0, 2.5, 1.0]), ("bandit", [1.0, 1.3, 1.0, 2.0, 1.0]),
    ("captain", [1.0, 1.3, 1.3, 1.0, 1.0]), ("carpenter", [1.0, 1.0, 1.6, 1.0, 1.0]), ("mason", [1.0, 1.0, 1.6, 1.0, 1.0]),
    ("cooper", [1.0, 1.0, 1.6, 1.0, 1.0]), ("tanner", [1.0, 1.0, 1.6, 1.0, 1.0]), ("potter", [1.0, 1.0, 1.6, 1.0, 1.0]),
    ("weaver", [1.0, 1.0, 1.6, 1.0, 1.0]), ("chandler", [1.0, 1.0, 1.6, 1.0, 1.0]), ("brewer", [1.0, 1.0, 1.6, 1.0, 1.0]),
    ("baker", [1.0, 1.0, 1.6, 1.0, 1.0]), ("butcher", [1.0, 1.0, 1.6, 1.0, 1.0]), ("miller", [1.0, 1.0, 1.6, 1.0, 1.0]),
    ("innkeeper", [1.2, 1.0, 1.3, 1.0, 1.0]), ("peddler", [1.2, 1.0, 1.3, 1.0, 1.0]), ("scribe", [1.0, 1.0, 1.0, 1.0, 1.8]),
    ("schoolmaster", [1.0, 1.0, 1.0, 1.0, 1.8]), ("acolyte", [1.0, 1.0, 1.0, 1.0, 1.8]), ("herbalist", [1.0, 1.0, 1.0, 1.0, 1.8]),
    ("midwife", [1.0, 1.0, 1.0, 1.0, 1.8]), ("veteran", [1.0, 1.6, 1.0, 1.0, 1.0]), ("watchman", [1.0, 1.6, 1.0, 1.0, 1.0]),
    ("hunter", [1.0, 1.4, 1.0, 1.0, 1.0]), ("marshal", [1.0, 1.6, 1.0, 1.0, 1.0]), ("steward", [1.0, 1.0, 1.6, 1.0, 1.0]),
    ("spymaster", [1.0, 1.0, 1.0, 3.0, 1.0]), ("court mage", [1.0, 1.0, 1.0, 1.0, 1.4]), ("loremaster", [1.0, 1.0, 1.0, 1.0, 1.6]),
    ("admiral", [1.0, 1.3, 1.0, 1.0, 1.0]),
];
/// The pull of each parent's best attribute: one weight among several, no longer the deciding one.
const PARENT_PULL: f64 = 1.5;
/// The pull of the foster household's own education on a child it raised.
const FOSTER_PULL: f64 = 1.6;
/// How much a point of a child's own attribute above the mean of their five pulls its education toward it (bounded).
const GIFT_PULL: f64 = 0.05;
/// A merchant house raises its children to the counting-house.
const MERCHANT_HOUSE: f64 = 2.0;

/// How often each people sends a noble child from home to be raised in another house (#75 part 10). The English, a
/// Venetian wrote about 1500, kept their children at home "till they arrive at the age of 7 or 9 years at the utmost",
/// then "every one, however rich he may be, sends away his children into the houses of others" for seven or nine
/// years more (the Italian Relation of England, trans. Sneyd 1847, pp. 24-25); in Ireland fosterage was common across
/// classes, and in Scotland it cemented alliances. Half of human noble children go, where a household will take them;
/// the other peoples' custom is design. A daughter goes four times in five as often as a son.
pub const FOSTERING: [f64; 4] = [0.5, 0.3, 0.3, 0.5];
/// What each kind of household weighs in where a child is sent: the liege's hall (a page in their lord's household),
/// a kinsman's, and an ally's or a friend of the family's. A greater household weighs more (`foster_homes`).
const FOSTER_LIEGE: f64 = 3.0;
const FOSTER_KIN: f64 = 2.0;
const FOSTER_ALLY: f64 = 1.5;
/// What a child raised in another house and that house think of each other, for life (`State::opinion`): fosterage
/// "cements bonds that last throughout a lifetime" (O'Donnell, The Affect of Fosterage in Medieval Ireland).
pub const FOSTER_BOND: f64 = 15.0;

/// The age a child of each people is sent to be raised in another household: seven for humans, as a page went to a
/// lord's hall, and the same share of their childhood for the others.
pub fn foster_age(people: usize) -> i64 { (ADULT[people.min(3)] * 7.0 / 16.0).round() as i64 }

/// Points each perk of a person's first lifestyle path takes (#75 part 10). A titled noble gains about 26 a year (12,
/// their focus attribute and four for each tier of education), so the first path's three perks come in about twenty
/// years (thirteen for the gifted, thirty for the dull), as a life of rule or service allows. Until rules 32 each perk
/// took 120 points more than the last: the first path took about 28 years, and the third began only after 60 to 120,
/// a span only elves and dwarves live.
pub const PERK_POINTS: f64 = 175.0;
/// How much dearer a perk is for each path already finished: for a human the second path is done after about 45 years
/// of the life, the third begun after about 55 and finished after about 75. The other peoples gain points at the pace
/// they grow up (`ADULT`), so all nine stay a feat for the long-lived: a dwarf finishes the third path after about 140
/// years, an elf after about 240 (until rules 32 every people took some 200 years over all nine, and many elves and
/// dwarves reached them while no human began a third path).
pub const PATH_STEP: f64 = 0.25;

/// The points the next lifestyle perk takes, for someone holding `held` of them.
pub fn perk_points(held: usize) -> f64 { PERK_POINTS * (1.0 + PATH_STEP * (held / 3) as f64) }

fn expected(rank: &str) -> Option<f64> { match rank { "kingdom" => Some(30.0), "empire" => Some(50.0), "hegemony" => Some(70.0), _ => None } }

pub fn perk_value(c: &Character, effect: &str) -> f64 {
    let v = PERK_VALUE.iter().find(|p| p.0 == effect).map(|p| p.1).unwrap_or(0.0);
    c.perk_list.iter().filter(|p| p.1 == effect).count() as f64 * v
}

impl State {
    /// The parts of the six stats that come from legacy, class effects, education and perks (Character._attr),
    /// refreshed once a year for the living.
    pub fn refresh_stats(&mut self) {
        for i in self.living.clone() {
            if !self.chars[i].alive { continue; }
            let c = &self.chars[i];
            let m = self.mods(c);
            let mut e = [0.0; 6];
            e[0] += self.legacy_bonus(c, "dip").floor();
            e[1] += self.legacy_bonus(c, "mar").floor() + m[9];
            e[3] += m[10];
            if let Some((f, t)) = c.education { e[f] += EDU_BONUS[t]; }
            e[0] += perk_value(c, "dip");
            e[3] += perk_value(c, "intr");
            self.chars[i].extra = e;
        }
    }

    /// `c`'s station (`STATIONS`) as it stood in year `at`: an elder brother or sister of their people (by either parent)
    /// alive then makes a younger son or a daughter of them. Read by the education at coming of age and by the
    /// calibration book on the year each came of age. Reads the world and draws nothing.
    pub fn station(&self, c: usize, at: i64) -> usize {
        let cc = &self.chars[c];
        if cc.house == NONE { return NO_HOUSE; }
        let parents = [cc.father, cc.mother];
        if parents.iter().all(|&p| p == NONE) {
            let titled = cc.ruled.is_some() || !cc.duchies.is_empty() || !cc.lordships.is_empty();
            return if titled { HEIR } else if cc.female { DAUGHTER } else { YOUNGER_SON };
        }
        let elder = parents.iter().filter(|&&p| p != NONE).flat_map(|&p| self.chars[p].children.iter()).any(|&s| {
            let sc = &self.chars[s];
            s != c && sc.people == cc.people && (sc.born, s) < (cc.born, c) && sc.born <= at && sc.died.is_none_or(|d| d > at)
        });
        if !elder { HEIR } else if cc.female { DAUGHTER } else { YOUNGER_SON }
    }

    /// The weight of each education (diplomacy, martial, stewardship, intrigue, learning) for `c` as they come of age
    /// (#75 part 10): their people's custom for their station (`UPBRINGING`), moved by their nature (`NATURE`), their
    /// gifts, their family (each parent's best attribute, a parent's work and office, a merchant house, the household
    /// that fostered them, a court tutor) and the realm's need (sons at arms in a war, stewards in debt). Reads the
    /// world and draws nothing.
    pub fn education_weights(&self, c: usize) -> [f64; 5] {
        let cc = &self.chars[c];
        let station = self.station(c, self.year);
        let mut w = UPBRINGING[cc.people.min(3)][station];
        let mul = |w: &mut [f64; 5], f: &[f64; 5]| for (x, m) in w.iter_mut().zip(f) { *x *= m; };
        for &p in &cc.personality {
            if let Some(n) = NATURE.iter().find(|n| n.0 == PERSONALITY[p]) { mul(&mut w, &n.1); }
        }
        let mean = cc.attrs[..5].iter().sum::<f64>() / 5.0;
        for (a, x) in w.iter_mut().enumerate() { *x *= (1.0 + GIFT_PULL * (cc.attrs[a] - mean)).clamp(0.6, 1.6); }
        // the work and office of each parent; one with no parents in the world is shaped by their own
        let parents: Vec<usize> = [cc.father, cc.mother].into_iter().filter(|&p| p != NONE).collect();
        let workers = if parents.is_empty() { vec![c] } else { parents.clone() };
        for p in workers {
            for work in self.work_of(p) {
                if let Some(pw) = PARENT_WORK.iter().find(|x| x.0 == work) { mul(&mut w, &pw.1); }
            }
        }
        for &p in &parents {
            let pc = &self.chars[p];
            let best = (0..5).max_by(|&a, &b| pc.attrs[a].total_cmp(&pc.attrs[b])).unwrap();
            w[best] *= PARENT_PULL;
        }
        if cc.house != NONE && self.houses[cc.house].merchant.1 != NONE { w[2] *= MERCHANT_HOUSE; }
        if cc.fostered != NONE {
            let fc = &self.chars[cc.fostered];
            let way = fc.education.map(|e| e.0).unwrap_or_else(|| (0..5).max_by(|&a, &b| fc.attrs[a].total_cmp(&fc.attrs[b])).unwrap());
            w[way] *= FOSTER_PULL;
        }
        // a court tutor: letters, speech, and the ways of a court
        if cc.tutored > 0.0 { w[0] *= 1.2; w[3] *= 1.3; w[4] *= 1.3; }
        let k = cc.realm;
        if k < self.realms.len() && !self.realms[k].extinct {
            if station != DAUGHTER && self.war.get(k).is_some_and(|row| row.iter().any(|&b| b)) { w[1] *= 1.3; }
            if self.realms[k].gold < 0.0 { w[2] *= 1.3; }
        }
        w
    }

    /// The work and offices `c` holds: their profession, their trade as a townsperson, and their council seats.
    fn work_of(&self, c: usize) -> Vec<&'static str> {
        let cc = &self.chars[c];
        let mut out: Vec<&'static str> = cc.profession.into_iter().chain(cc.trade).collect();
        if cc.alive && cc.realm < self.realms.len() {
            for (seat, &h) in self.realms[cc.realm].council.iter().enumerate() { if h == c { out.push(crate::agency::COUNCIL_SEATS[seat]); } }
        }
        out
    }

    fn educate(&mut self, c: usize) {
        if self.chars[c].education.is_some() { return; }
        // one draw for the education, by its weight (until rules 32, one for each of the five, and the best won)
        let w = self.education_weights(c);
        let mut pick = self.rng.random() * w.iter().sum::<f64>();
        let mut focus = 4;
        for (a, &x) in w.iter().enumerate() { if pick < x { focus = a; break; } pick -= x; }
        let cc = &self.chars[c];
        let roll = self.rng.random() * 3.0 + cc.practice as f64 * 0.25 + if cc.has_trait("diligent") { 1.0 } else { 0.0 } - if cc.has_trait("lazy") { 1.0 } else { 0.0 }
            + if cc.has(gene("genius")) { 0.5 } else { 0.0 } + cc.tutored;
        let tier = if roll < 1.6 { 0 } else if roll < 3.0 { 1 } else if roll < 4.3 { 2 } else { 3 };
        let cc = &mut self.chars[c];
        cc.education = Some((focus, tier));
        cc.ls_xp = 0.0;
        cc.perk_list.clear();
    }

    /// The households that would take `c` to raise (#75 part 10), each with its weight and how it stands to the child:
    /// the liege of a parent (the ruler of their realm, or the overlord's when the parent rules), a parent's brother or
    /// sister, a friend of a parent, and the ruler of a realm allied to a parent's. A household is a grown noble of the
    /// child's people, wed or holding a title; one that rules weighs twice, a duke half again, a lord a quarter. Reads
    /// the world and draws nothing.
    pub fn foster_homes(&self, c: usize) -> Vec<(usize, f64, &'static str)> {
        let y = self.year;
        let cc = &self.chars[c];
        let parents: Vec<usize> = [cc.father, cc.mother].into_iter().filter(|&p| p != NONE).collect();
        let mut out: Vec<(usize, f64, &'static str)> = vec![];
        let mut add = |h: usize, w: f64, how: &'static str| {
            if h == NONE || h == c || parents.contains(&h) { return; }
            let hc = &self.chars[h];
            if !hc.alive || !hc.adult(y) || hc.people != cc.people || hc.house == NONE || hc.undead { return; }
            let rules = hc.ruled.is_some_and(|r| r.2.is_none());
            if hc.spouse == NONE && !rules && hc.duchies.is_empty() && hc.lordships.is_empty() { return; }
            let w = w * if rules { 2.0 } else if !hc.duchies.is_empty() { 1.5 } else if !hc.lordships.is_empty() { 1.25 } else { 1.0 };
            match out.iter_mut().find(|x| x.0 == h) { Some(x) => if w > x.1 { *x = (h, w, how); }, None => out.push((h, w, how)) }
        };
        for &p in &parents {
            let pc = &self.chars[p];
            let k = pc.realm;
            if k < self.realms.len() && !self.realms[k].extinct {
                let r = self.realms[k].ruler;
                if r != p { add(r, FOSTER_LIEGE, "their liege"); }
                else if self.realms[k].overlord != NONE { add(self.realms[self.realms[k].overlord].ruler, FOSTER_LIEGE, "their liege"); }
                for &a in &self.realms[k].allies { if a < self.realms.len() && !self.realms[a].extinct { add(self.realms[a].ruler, FOSTER_ALLY, "an ally of their house"); } }
            }
            for gp in [pc.father, pc.mother] {
                if gp == NONE { continue; }
                for &s in &self.chars[gp].children { add(s, FOSTER_KIN, "their kin"); }
            }
            for &(o, friend) in &pc.relations { if friend { add(o, FOSTER_ALLY, "a friend of their family"); } }
        }
        out
    }

    /// A noble child sent from home at the age a page went to a lord's household, to be raised in another house: one
    /// draw for whether they go, by their people's custom (`FOSTERING`), and one for where (`foster_homes`), made only
    /// when some household would take them. Their parents and the head of the household remember it, and the child
    /// and that house hold each other dear for life (`FOSTER_BOND`).
    fn foster(&mut self, c: usize) {
        let homes = self.foster_homes(c);
        if homes.is_empty() { return; }
        let cc = &self.chars[c];
        let chance = FOSTERING[cc.people.min(3)] * if self.station(c, self.year) == DAUGHTER { 0.8 } else { 1.0 };
        if self.rng.random() >= chance { return; }
        let mut pick = self.rng.random() * homes.iter().map(|h| h.1).sum::<f64>();
        let mut home = homes[homes.len() - 1];
        for &h in &homes { if pick < h.1 { home = h; break; } pick -= h.1; }
        let (f, _, how) = home;
        self.chars[c].fostered = f;
        for p in [self.chars[c].father, self.chars[c].mother] {
            if p == NONE || !self.chars[p].alive { continue; }
            self.remember(p, f, "raises our child in their house", 20.0, 0.5);
            self.remember(f, p, "gave me their child to raise", 15.0, 0.5);
        }
        let (age, great) = (self.chars[c].age(self.year), [self.chars[c].father, self.chars[c].mother].iter().any(|&p| p != NONE && (self.chars[p].ruled.is_some_and(|r| r.2.is_none()) || !self.chars[p].duchies.is_empty())));
        let t = format!("{}, aged {age}, is sent to be raised in the household of {}, {how}.", self.who(c), self.who(f));
        if great { self.say("lives", t, true); }
        self.life(c, "lives", format!("Is sent at {age} to be raised in the household of {}.", self.who(f)));
        self.life(f, "lives", format!("Takes {} into their household to raise.", self.who(c)));
    }

    /// How well each path of `c`'s education fits who they are and what they need (#75 part 10), as the weight of each
    /// of the three when they begin a path: Majesty for a ruler whose legitimacy is low, Commerce for a noble with towns
    /// and markets or of a merchant house, Medicine for the compassionate or in a plague year, Chivalry for the brave,
    /// Family for one with children to marry, Fear for the cruel, Schemes for the ambitious and the deceitful, Shadows
    /// for the wary and the spymaster, Faith for the zealous and the priest, and so on. Every path keeps a weight of its
    /// own. Reads the world and draws nothing.
    pub fn path_weights(&self, c: usize) -> [f64; 3] {
        let cc = &self.chars[c];
        let Some((focus, _)) = cc.education else { return [1.0; 3] };
        let t = |x: &str| cc.has_trait(x) as u8 as f64;
        let k = self.realm_ruled_by(c);
        let realm = if cc.realm < self.realms.len() && !self.realms[cc.realm].extinct { Some(cc.realm) } else { None };
        let seat = |i: usize| realm.is_some_and(|r| self.realms[r].council[i] == c) as u8 as f64;
        let at_war = realm.is_some_and(|r| self.war.get(r).is_some_and(|row| row.iter().any(|&b| b))) as u8 as f64;
        let ruler = k.is_some() as u8 as f64;
        let w: [f64; 3] = match focus {
            // Statecraft, Family, Majesty
            0 => {
                let unwed = cc.children.iter().filter(|&&k| self.chars[k].alive && self.chars[k].spouse == NONE).count() as f64;
                let legit = if k.is_some() { cc.legitimacy.unwrap_or(50.0) } else { 50.0 };
                [1.0 + t("gregarious") + 0.5 * t("calm") + 0.5 * realm.map_or(0.0, |r| self.realms[r].allies.len().min(2) as f64),
                 1.0 + (0.6 * (unwed - 1.0)).clamp(0.0, 3.0),
                 1.0 + ((50.0 - legit) / 10.0).max(0.0) + 0.5 * t("arrogant")]
            }
            // Strategy, Chivalry, Authority
            1 => {
                let factions = k.is_some_and(|r| !self.realms[r].factions.is_empty()) as u8 as f64;
                [1.0 + 1.5 * at_war + seat(0) + 0.5 * t("patient"),
                 1.0 + 2.0 * t("brave") + cc.hero as u8 as f64 + 0.5 * cc.has(gene("strong")) as u8 as f64,
                 1.0 + 2.0 * factions + 0.5 * t("stubborn") + 0.5 * t("wrathful")]
            }
            // Administration, Domain, Commerce
            2 => {
                let over = k.is_some_and(|r| self.realms[r].over_vassals > 0.0) as u8 as f64;
                let domain = k.is_some_and(|r| self.realms[r].domain_penalty > 0.0) as u8 as f64;
                let markets = cc.lordships.iter().filter(|&&tw| self.trade.markets.iter().any(|m| m.town == tw)).count() as f64
                    + k.map_or(0.0, |r| { let cap = self.capital_of(r); (cap != NONE && self.trade.markets.iter().any(|m| m.town == cap)) as u8 as f64 });
                let merchant = (cc.profession == Some("merchant") || (cc.house != NONE && self.houses[cc.house].merchant.1 != NONE)) as u8 as f64;
                [1.0 + 2.0 * over + seat(1) + 0.5 * t("diligent"),
                 1.0 + 2.0 * domain + (0.3 * cc.lordships.len() as f64).min(1.5),
                 1.0 + 3.0 * merchant + (0.5 * markets).min(2.0) + t("greedy")]
            }
            // Shadows, Schemes, Fear
            3 => [1.0 + 2.0 * t("paranoid") + 1.5 * seat(2) + ruler,
                  1.0 + 1.5 * t("ambitious") + 1.5 * t("deceitful"),
                  1.0 + 2.5 * t("cruel") + ruler * (t("cruel") + (cc.tyranny / 25.0).min(2.0))],
            // Lore, Faith, Medicine
            _ => {
                let home = cc.home;
                let plague = self.epidemics.iter().any(|e| e.end.is_none() && home != NONE && e.towns.contains(&home)) as u8 as f64;
                let healer = (matches!(cc.trade, Some("herbalist") | Some("midwife")) || realm.is_some_and(|r| self.realms[r].court.as_ref()
                    .is_some_and(|ct| ct.pos.iter().any(|p| p.0 == "Court Physician" && p.1 == c)))) as u8 as f64;
                [1.0 + 0.5 * t("diligent") + 1.5 * seat(4) + seat(3) + cc.has(gene("genius")) as u8 as f64,
                 1.0 + 2.5 * t("zealous") + 2.5 * (cc.profession == Some("priest")) as u8 as f64 - 0.5 * t("cynical"),
                 1.0 + 2.0 * t("compassionate") + 2.0 * plague + 2.0 * healer]
            }
        };
        w
    }

    /// The path of `c`'s education (a place in `LIFESTYLES[focus]`) their next perk is taken in: the one their hand
    /// orders while it has perks to give, else the one they are on, else (at the start, and each time a path is
    /// finished) a new one drawn by how well each fits them (`path_weights`, one draw).
    fn next_path(&mut self, c: usize, focus: usize) -> usize {
        let taken = |st: &State, t: usize| st.chars[c].perk_list.iter().filter(|p| p.0 == LIFESTYLES[focus][t].0).count();
        if let Some(i) = self.hands.get(&c).and_then(|h| h.path).map(|i| i as usize) { if i < 3 && taken(self, i) < 3 { return i; } }
        if let Some(i) = (0..3).filter(|&t| (1..3).contains(&taken(self, t))).max_by_key(|&t| (taken(self, t), std::cmp::Reverse(t))) { return i; }
        let mut w = self.path_weights(c);
        for (t, x) in w.iter_mut().enumerate() { if taken(self, t) >= 3 { *x = 0.0; } }
        let mut pick = self.rng.random() * w.iter().sum::<f64>();
        let mut path = (0..3).rev().find(|&t| w[t] > 0.0).unwrap_or(0);
        for (t, &x) in w.iter().enumerate() { if x > 0.0 && pick < x { path = t; break; } pick -= x; }
        path
    }

    fn lifestyle_year(&mut self, c: usize) {
        let Some((focus, tier)) = self.chars[c].education else { return };
        if self.chars[c].perk_list.len() >= 9 { return; }
        let cc = &mut self.chars[c];
        // a people learns the ways of its life at the pace it grows up (`ADULT`): an elf, a child for fifty years, takes
        // three times as long as a man over a path, a dwarf nearly twice, an orc a fifth less
        cc.ls_xp += (12.0 + cc.attrs[focus] + 4.0 * tier as f64) * ADULT[0] / ADULT[cc.people.min(3)];
        let need = perk_points(cc.perk_list.len());
        if cc.ls_xp < need { return; }
        cc.ls_xp -= need;
        let path = self.next_path(c, focus);
        let (tree, eff, perks) = LIFESTYLES[focus][path];
        let held: Vec<&str> = self.chars[c].perk_list.iter().map(|p| p.2).collect();
        let nxt: Vec<&str> = perks.iter().copied().filter(|p| !held.contains(p)).collect();
        let Some(&p) = nxt.first() else { return };
        self.chars[c].perk_list.push((tree, eff, p));
        if nxt.len() == 1 {
            let name = ["Diplomacy", "Martial", "Stewardship", "Intrigue", "Learning"][focus];
            let t = format!("{} completes the {tree} path of the {name} lifestyle: {p}.", self.who(c));
            self.life(c, "lives", format!("Completes the {tree} path of the {name} lifestyle: {p}."));
            if self.chars[c].ruled.is_some() { self.say("culture", t, true); }
        }
    }

    fn people_year(&mut self) {
        let y = self.year;
        for i in self.living.clone() {
            let c = &self.chars[i];
            if !c.alive || !c.adult(y) { continue; }
            if c.education.is_none() { self.educate(i); }
            let c = &self.chars[i];
            if c.ruled.is_some() || c.hero || !c.duchies.is_empty() || !c.lordships.is_empty() || c.profession.is_some() { self.lifestyle_year(i); }
        }
    }

    fn court_year(&mut self) {
        let y = self.year;
        // the luxuries each court's seat was supplied with, against the mean court's
        let keeps = |st: &State, k: usize| st.active(k) && expected(st.realms[k].rank).is_some() && !matches!(st.realms[k].gov, "tribal" | "republic" | "theocracy");
        let courts: Vec<usize> = (0..self.realms.len()).filter(|&k| keeps(self, k)).collect();
        let seats: Vec<usize> = courts.iter().map(|&k| self.capital_of(k)).collect();
        let mut shown = vec![0.0; self.realms.len()];
        for ((&k, &cap), l) in courts.iter().zip(&seats).zip(self.above_mean(&seats, Reads::Luxuries, false)) {
            if cap != NONE { shown[k] = GRANDEUR_LUXURY * l; }
        }
        for k in 0..self.realms.len() {
            if !keeps(self, k) { continue; }
            let Some(exp) = expected(self.realms[k].rank) else { continue };
            let r = self.realms[k].ruler;
            if self.realms[k].court.is_none() {
                self.realms[k].court = Some(Court { since: y, grandeur: 20.0, amen: [1; 4], pos: vec![], kind: "", events: vec![] });
                let cap = self.capital_of(k);
                let place = if cap != NONE { self.towns[cap].name.clone() } else { self.realms[k].name.clone() };
                let t = format!("**A royal court.** {} gathers a royal court at {place}.", self.who(r));
                self.say("politics", t, false);
            }
            let focus = (0..5).max_by(|&a, &b| self.chars[r].attr(a, y).total_cmp(&self.chars[r].attr(b, y))).unwrap();
            let realm = &mut self.realms[k];
            let revenue = realm.income * realm.tax_now * realm.collect;
            let ct = realm.court.as_mut().unwrap();
            ct.kind = ["Diplomatic", "Warlike", "Administrative", "Intrigue", "Scholarly"][focus];
            let cost = (1.0f64).min(crate::stewardship::COURT_FLOOR_SHARE * revenue) + ct.amen.iter().map(|&v| (v as f64).powf(1.5)).sum::<f64>() / 4.0 * 0.08 * revenue;
            realm.gold -= cost;
            self.books.push((k, "court", -cost, String::new(), NONE));
            if realm.gold > cost * 6.0 { let i = (0..4).min_by_key(|&a| ct.amen[a]).unwrap(); ct.amen[i] = (ct.amen[i] + 1).min(5); }
            else if realm.gold < 0.0 { let i = (0..4).max_by_key(|&a| ct.amen[a]).unwrap(); ct.amen[i] = (ct.amen[i].max(2)) - 1; }
            // positions
            let pool: Vec<usize> = self.living.iter().map(|&i| &self.chars[i]).filter(|c| c.alive && c.realm == k && c.adult(y) && c.id != r).map(|c| c.id).collect();
            let mut used: Vec<usize> = vec![];
            for pos in POSITIONS {
                let cur = self.realms[k].court.as_ref().unwrap().pos.iter().find(|p| p.0 == pos).map(|p| p.1);
                if let Some(cur) = cur { if self.chars[cur].alive && self.chars[cur].realm == k { used.push(cur); continue; } }
                let cands: Vec<usize> = pool.iter().copied().filter(|c| !used.contains(c)).collect();
                let ct = self.realms[k].court.as_mut().unwrap();
                ct.pos.retain(|p| p.0 != pos);
                if cands.is_empty() { continue; }
                let score = |c: &Character| -> f64 { match pos {
                    "Champion" => self.eff_prowess(c) + c.level as f64 / 3.0,
                    "Court Physician" => c.skills[skill_ix("Restoration")] + c.attr(4, y),
                    "Master of the Hunt" => c.skills[skill_ix("Archery")] + c.skills[skill_ix("Beast Taming")],
                    "Court Poet" => c.attr(5, y) * 5.0, "Royal Architect" => c.attr(2, y) * 5.0, "Antiquarian" => c.attr(4, y) * 4.0,
                    "Court Tutor" => c.attr(4, y) * 3.0 + c.attr(0, y) * 2.0, _ => self.eff_prowess(c) * 2.0 } };
                let best = *cands.iter().max_by(|&&a, &&b| score(&self.chars[a]).total_cmp(&score(&self.chars[b]))).unwrap();
                self.realms[k].court.as_mut().unwrap().pos.push((pos, best));
                used.push(best);
                let t = format!("{pos} of {} from year {y}", self.realms[k].name);
                self.chars[best].titles.push(t);
                self.remember(best, r, "made me a court officer", 12.0, 0.5);
                self.realms[k].gold -= 5.0;
            }
            let arts: Vec<usize> = self.realms[k].treasury.iter().chain(self.chars[r].items.iter()).copied().filter(|&i| self.items[i].rarity >= 3).collect();
            let art_g: f64 = arts.iter().map(|&i| (self.items[i].rarity as f64).powf(1.4).min(8.0)).sum();
            let art_g = art_g + self.court_art(k);
            let ct = self.realms[k].court.as_mut().unwrap();
            let g = ct.amen.iter().sum::<u32>() as f64 * 3.5 + 2.5 * ct.pos.len() as f64 + art_g + 0.05 * (y - ct.since) as f64;
            ct.grandeur = 0.8 * ct.grandeur + 0.2 * (g + shown[k]).min(100.0);
            let diff = ct.grandeur - exp;
            let l = self.chars[r].legitimacy.unwrap_or(50.0);
            self.chars[r].legitimacy = Some((l + diff / 40.0).clamp(0.0, 100.0));
            self.realms[k].court_mod = diff / 4.0;
            self.court_events(k, r);
            let pos = self.realms[k].court.as_ref().unwrap().pos.clone();
            let get = |n: &str| pos.iter().find(|p| p.0 == n).map(|p| p.1);
            self.realms[k].physician = get("Court Physician").is_some_and(|c| self.chars[c].alive);
            self.realms[k].bodyguard = get("Bodyguard").is_some();
            if let Some(tutor) = get("Court Tutor") {
                let t = 1.0 + self.chars[tutor].attr(4, y) / 20.0;
                for kid in self.chars[r].children.clone() { if self.chars[kid].alive && !self.chars[kid].adult(y) { self.chars[kid].tutored = t; } }
            }
        }
    }

    fn court_events(&mut self, k: usize, r: usize) {
        let y = self.year;
        let roll = self.rng.random();
        let pos = self.realms[k].court.as_ref().unwrap().pos.clone();
        let get = |n: &str| pos.iter().find(|p| p.0 == n).map(|p| p.1);
        let food = self.realms[k].court.as_ref().unwrap().amen[0];
        let name = self.realms[k].name.clone();
        let mut event = None;
        if roll < 0.04 && food >= 3 {
            let l = self.chars[r].legitimacy.unwrap_or(50.0);
            self.chars[r].legitimacy = Some((l + 5.0).min(100.0));
            event = Some("a grand feast".to_string());
            let t = format!("{} holds a grand feast at court; the great of {name} eat and remember.", self.who(r));
            self.say("culture", t, true);
            self.reluct(r, "feast", "a feast");
        } else if roll < 0.08 && get("Champion").is_some() {
            let champ = get("Champion").unwrap();
            self.chars[champ].renown += 40.0;
            self.chars[r].renown += 20.0;
            event = Some(format!("a tournament won by {}", self.chars[champ].name));
            let t = format!("A great tournament at the court of {name}: {} carries the day.", self.who(champ));
            self.say("culture", t, true);
        } else if roll < 0.11 && get("Master of the Hunt").is_some() {
            self.chars[r].renown += 25.0;
            event = Some("a royal hunt".into());
        } else if roll < 0.14 && get("Court Poet").is_some() {
            self.gain_legacy(r, "ruler", 60.0);
            event = Some("a court poet sings of the ruler".into());
        } else if roll < 0.17 {
            let smiths: Vec<usize> = self.living.iter().map(|&i| &self.chars[i]).filter(|c| c.alive && c.realm == k && matches!(c.profession, Some("smith") | Some("enchanter"))).map(|c| c.id).collect();
            if !smiths.is_empty() && self.realms[k].gold > 150.0 {
                let sm = *smiths.iter().max_by(|&&a, &&b| {
                    let s = |c: usize| self.chars[c].skills[skill_ix("Smithing")] + self.chars[c].skills[skill_ix("Enchanting")];
                    s(a).total_cmp(&s(b))
                }).unwrap();
                let smith = self.chars[sm].skills[skill_ix("Smithing")];
                let nm = self.master_name();
                let mut it = Item::new(nm.clone(), if smith < 80.0 { 4 } else { 5 }, y, format!("made by {} for the court of {name}", self.chars[sm].name));
                it.bonus = 0.5 + smith / 200.0;
                let id = self.new_item(it);
                self.realms[k].gold -= 150.0;
                self.realms[k].treasury.push(id);
                self.gain_fame(sm, "Smithing", 80.0);
                event = Some(format!("{} is inspired: {nm}", self.chars[sm].name));
                let t = format!("{}, inspired at the court of {name}, makes {nm} for the throne.", self.who(sm));
                self.say("culture", t, false);
            }
        }
        if let Some(e) = event { self.realms[k].court.as_mut().unwrap().events.push((y, e)); }
    }

    pub fn courts_and_people_year(&mut self) {
        self.people_year();
        self.court_year();
    }

    fn marked(c: &Character) -> bool { c.marks.iter().any(|m| *m == HERO_MARK[0] || *m == SEER_GIFT[0]) }

    /// What a child does with what was handed down to them (youth.youth_year).
    pub fn youth_year(&mut self) {
        let y = self.year;
        for i in self.living.clone() {
            let c = &self.chars[i];
            if !c.alive { continue; }
            let age = c.age(y);
            let adult = ADULT[c.people] as i64;
            if age < 6 || age > adult { continue; }
            let parents: Vec<usize> = [c.father, c.mother].into_iter().filter(|&p| p != NONE).collect();
            let marked = Self::marked(c);
            if parents.is_empty() && !marked { continue; }
            if age == adult { self.come_of_age(i, &parents); continue; }
            // a noble child of the age a page left home may be sent to be raised in another house
            if age == foster_age(c.people) && c.house != NONE && c.fostered == NONE && !parents.is_empty() { self.foster(i); }
            let c = &self.chars[i];
            let mut p = 0.6 + 0.25 * c.has_trait("diligent") as u8 as f64 - 0.35 * c.has_trait("lazy") as u8 as f64 + 0.1 * c.has_trait("ambitious") as u8 as f64;
            let mult = if marked { 2.0 } else { 1.0 };
            if marked { p += 0.3; }
            if self.rng.random() > p { continue; }
            self.chars[i].practice += 1;
            let rate = 0.05 * mult * (20.0 / ((adult - 6) as f64).max(10.0));
            // a fostered child learns in the household that raises them as well as from their parents
            let f = self.chars[i].fostered;
            let mut teachers = parents.clone();
            if f != NONE && self.chars[f].alive { teachers.push(f); }
            for &par in &teachers {
                let mut top: Vec<(f64, usize)> = self.chars[par].skills.iter().enumerate().map(|(s, &v)| (v, s)).collect();
                top.sort_by(|a, b| b.0.total_cmp(&a.0).then(b.1.cmp(&a.1)));
                for &(v, s) in top.iter().take(4) { if v > self.chars[i].skills[s] { let d = (v - self.chars[i].skills[s]) * rate; self.chars[i].skills[s] += d; } }
                let mut at: Vec<usize> = (0..8).collect();
                at.sort_by(|&a, &b| self.chars[par].attributes[b].total_cmp(&self.chars[par].attributes[a]));
                for &a in at.iter().take(2) {
                    let (pv, cv) = (self.chars[par].attributes[a], self.chars[i].attributes[a]);
                    if pv > cv { self.chars[i].attributes[a] += ((pv - cv) * rate).floor().max(1.0); }
                }
                for a in 0..6 {
                    if self.chars[par].attrs[a] > self.chars[i].attrs[a] && self.rng.random() < rate * 2.0 { self.chars[i].attrs[a] += 1.0; }
                }
            }
            if marked { self.fight_skills(i, 1.0); }
            self.gain_xp(i, (30.0 + 4.0 * age as f64) * mult);
        }
    }

    pub fn fight_skills(&mut self, c: usize, amount: f64) {
        let cls = self.chars[c].classes[0].0;
        self.use_skill(c, weapon_skill(cls), amount);
        let armor = if matches!(CLASSES[cls].name, "Warrior" | "Knight" | "Runesmith") { "Heavy Armor" } else { "Light Armor" };
        self.use_skill(c, skill_ix(armor), amount * 0.7);
        self.use_skill(c, skill_ix("Block"), amount * 0.4);
        if let Some(s) = self.school(&self.chars[c]) { self.use_skill(c, SCHOOL_SKILL[s], amount); }
    }

    fn come_of_age(&mut self, c: usize, parents: &[usize]) {
        self.educate(c);
        let years = self.chars[c].practice;
        if years > 0 && !parents.is_empty() {
            let best = (0..self.chars[c].skills.len()).max_by(|&a, &b| self.chars[c].skills[a].total_cmp(&self.chars[c].skills[b]));
            self.chars[c].trained_in = best;
        }
        self.choose_ambition(c);
        if !self.chars[c].in_trust.is_empty() { self.take_up_trust(c); }
        if !Self::marked(&self.chars[c]) { return; }
        self.chars[c].renown += 80.0 + 25.0 * years as f64;
        let spec = self.chars[c].trained_in.map(|s| SKILLS[s]).unwrap_or("Blade");
        self.gain_fame(c, spec, 30.0 * years as f64);
        let who = if parents.is_empty() { "no one living".to_string() } else { parents.iter().map(|&p| self.chars[p].name.clone()).collect::<Vec<_>>().join(" and ") };
        let mark = if self.chars[c].marks.contains(&HERO_MARK[0]) { HERO_MARK[0] } else { SEER_GIFT[0] };
        let t = format!("{}, who bears {mark}, comes of age after {years} years of practice in what {who} passed down to them; the songs already speak of them (renown {}).",
                        self.who(c), crate::economy::thousands(self.chars[c].renown));
        self.say("lives", t, years < 5);
    }
}
