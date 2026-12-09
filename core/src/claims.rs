//! Claims as data (rules 42, #74 step 3): who has a right to which title, how they came by it, and how strong it is.
//!
//! A claim is a record on a person: the title (a lordship, a duchy or a kingdom title), strong or weak, how it was
//! come by (blood, marriage, holding, grant or forgery), how many generations it has come down, and since when. Claims
//! are kept only for the living who have them (`State::claims`, by person), at most `CLAIMS_MOST` a person, the weakest
//! pruned. Nothing reads them yet to choose who succeeds (that is #74 step 4); the books, a played person's dispatch and
//! the tests read them. `research/2026-12-09-claims-and-duchies/` has the record behind each rule.
//!
//! - **Blood.** A child of a title's holder has a strong claim on it, and every child takes their parents' claims a
//!   generation further down. Under an agnatic law (no woman inherits) a claim through a mother is weak, as the French
//!   lawyers held in 1328 that "women cannot transmit a right which they do not possess"; under a cognatic law it is as
//!   good as one through a father (Henry II through the Empress Matilda, 1153). A claim stays strong to the holder's
//!   grandchildren and is weak beyond; none reaches past their great-grandchildren (`FADE`) unless a marriage renews it.
//!   A claimant's claims pass to their children at their death.
//! - **Marriage.** The spouse of a holder, or of one with a strong claim, has a weak claim *jure uxoris* for as long as the
//!   marriage lasts (Philip II's English title ended with Mary I in 1558).
//! - **Holding.** Holding most of the towns of a duchy (its lordships) gives a claim on the duchy, and holding most of the
//!   duchies of a kingdom title a claim on the kingdom title: weak at first, strong after `titles::PRESCRIPTION` years,
//!   when possession had become a right. A weak one ends with the holding. A lord whose land a crown takes without cause
//!   keeps a strong claim on it.
//! - **Grant.** A crown that goes to war to put a claimant on a throne grants them a claim on its crown first, as the
//!   popes granted Sicily to Charles of Anjou (1263) before he won it (1266).
//! - **Forged.** A scheming ruler's spymaster or loremaster (the keeper of the realm's charters) may forge a claim on a
//!   rival's duchy: it costs gold and `FORGE_YEARS`, and uncovered it costs the house prestige and the wronged their
//!   goodwill (`forge_year`).

use std::collections::BTreeMap;

use crate::people::*;
use crate::snapshot::{Bad, Reader, Snap};
use crate::state::State;

/// A title a claim can be on: the lordship of a town (by the town's id), a duchy or a kingdom title (by their keys).
/// Nothing below a lordship is claimed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Title { Lordship(usize), Duchy(DKey), Kingdom(DKey) }

impl Title {
    /// How great a title is: 0 a lordship, 1 a duchy, 2 a kingdom title.
    pub fn rank(self) -> u8 { match self { Title::Lordship(_) => 0, Title::Duchy(_) => 1, Title::Kingdom(_) => 2 } }
}

/// A title is its kind (a byte) and its key.
impl Snap for Title {
    fn put(&self, w: &mut Vec<u8>) {
        match *self {
            Title::Lordship(t) => { 0u8.put(w); t.put(w); }
            Title::Duchy(d) => { 1u8.put(w); d.put(w); }
            Title::Kingdom(k) => { 2u8.put(w); k.put(w); }
        }
    }
    fn get(r: &mut Reader) -> Result<Self, Bad> {
        Ok(match u8::get(r)? {
            0 => Title::Lordship(usize::get(r)?),
            1 => Title::Duchy(<DKey as Snap>::get(r)?),
            2 => Title::Kingdom(<DKey as Snap>::get(r)?),
            _ => return Err(Bad),
        })
    }
}

/// A claim on a title (#74 step 3).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Claim {
    pub title: Title,
    /// A strong claim may be pressed as of right; a weak one only when a crisis makes it worth pressing.
    pub strong: bool,
    /// How it was come by: an index into `HOW`.
    pub how: u8,
    /// For a claim by blood, the parent it came through (`FATHER` or `MOTHER`); 0 for any other.
    pub via: u8,
    /// How many generations it has come down: 0 for a claim its claimant came by themself, 1 for a child of the title's
    /// holder (or of whoever first had the claim), 2 for a grandchild, and so on.
    pub gen: u8,
    /// The year its claimant came by it (renewed by marriage, the year it was renewed).
    pub since: i64,
}

/// How a claim is come by (`Claim::how`).
pub const HOW: [&str; 5] = ["blood", "marriage", "holding", "grant", "forged"];
pub const BLOOD: u8 = 0;
pub const MARRIAGE: u8 = 1;
pub const HOLDING: u8 = 2;
pub const GRANT: u8 = 3;
pub const FORGED: u8 = 4;
/// The parent a claim by blood came through (`Claim::via`).
pub const FATHER: u8 = 1;
pub const MOTHER: u8 = 2;
/// The most claims one person keeps: the issue's "about eight", the weakest pruned (`strength`).
pub const CLAIMS_MOST: usize = 8;
/// A claim by blood is strong down to this many generations from its source (the holder's grandchildren), where every
/// step passed through a parent the law lets it pass through; weak below.
pub const STRONG_DEPTH: u8 = 2;
/// No claim comes down more generations than this: the holder's great-grandchildren have it, theirs do not, unless a
/// marriage renews it. Under tanistry the kin who could claim were "all descended in the male line from a common
/// great-grandfather" (Wikipedia, Tanistry).
pub const FADE: u8 = 3;
/// A scheming ruler with a forger sets their chancery to forge a claim on these odds a year.
pub const FORGE_ODDS: f64 = 0.03;
/// The years a forgery takes, and what it costs: half a year of the crown's revenue, and never less than `FORGE_LEAST`.
pub const FORGE_YEARS: i64 = 3;
pub const FORGE_COST: f64 = 0.5;
pub const FORGE_LEAST: f64 = 20.0;
/// The odds a finished forgery is seen through, for a forger as able as the spymaster of the crown it wrongs; each point
/// of skill the spymaster has over the forger adds a fortieth. Petrarch saw through the Privilegium Maius at once, yet it
/// was confirmed in 1453: most forgeries stood.
pub const FORGE_FOUND: f64 = 0.3;
/// What a forgery uncovered costs: the house's prestige, and the opinion of the title's holder and of the crown wronged.
pub const FORGE_SHAME: f64 = 25.0;
pub const FORGE_WRONG: f64 = -30.0;

/// The order of claims from strongest to weakest: strong before weak; one that lasts before one that lapses (by
/// marriage, or a weak one by holding); fewer generations down; the greater title; the older; and then the title and
/// the road, so two claims never tie.
fn strength(c: &Claim) -> (bool, bool, std::cmp::Reverse<u8>, u8, std::cmp::Reverse<i64>, Title, u8) {
    (c.strong, !lapses(c), std::cmp::Reverse(c.gen), c.title.rank(), std::cmp::Reverse(c.since), c.title, c.how)
}

/// A claim that ends with what made it: one by marriage, or a weak one by holding.
fn lapses(c: &Claim) -> bool { c.how == MARRIAGE || (c.how == HOLDING && !c.strong) }

/// A claim in words, for the books: "strong, by blood through the mother, from a grandparent, since year 212" (a
/// grandparent held the title or first had the claim).
pub fn claim_words(c: &Claim) -> String {
    let how = match (c.how, c.via) {
        (BLOOD, MOTHER) => "by blood through the mother",
        (BLOOD, FATHER) => "by blood through the father",
        (BLOOD, _) => "by blood",
        (MARRIAGE, _) => "by marriage",
        (HOLDING, _) => "by holding",
        (GRANT, _) => "by grant",
        _ => "forged",
    };
    let down = if c.how == BLOOD { [", from its holder", ", from a parent", ", from a grandparent", ", from a great-grandparent"][c.gen.min(3) as usize] } else { "" };
    format!("{}, {how}{down}, since year {}", if c.strong { "strong" } else { "weak" }, c.since)
}

impl State {
    /// The claims person `c` has, strongest first (none for one who has none).
    pub fn claims_of(&self, c: usize) -> &[Claim] { self.claims.get(&c).map(|v| v.as_slice()).unwrap_or(&[]) }

    /// Who holds a title now: a town's lord, a duchy's holder, or the ruler of the realm that holds a kingdom title.
    /// NONE when no one does. Reads the world and draws nothing.
    pub fn title_holder(&self, t: Title) -> usize {
        match t {
            Title::Lordship(s) => if s < self.towns.len() && self.towns[s].alive { self.towns[s].lord } else { NONE },
            Title::Duchy(dk) => self.duchies.get(&dk).map(|d| d.holder).unwrap_or(NONE),
            Title::Kingdom(kt) => match self.ktitles.get(&kt) {
                Some(kd) if kd.ctrl < self.realms.len() && !self.realms[kd.ctrl].extinct => self.realms[kd.ctrl].ruler,
                _ => NONE,
            },
        }
    }

    /// A title by name: "the lordship of Dolhold", "the Duchy of Marash", "the Kingdom of Grimdum".
    pub fn title_name(&self, t: Title) -> String {
        match t {
            Title::Lordship(s) => format!("the lordship of {}", self.towns.get(s).map(|x| x.name.as_str()).unwrap_or("a fallen town")),
            Title::Duchy(dk) => self.duchies.get(&dk).map(|d| d.name.clone()).unwrap_or_else(|| "a duchy".into()),
            Title::Kingdom(kt) => self.ktitles.get(&kt).map(|k| k.name.clone()).unwrap_or_else(|| "a kingdom".into()),
        }
    }

    /// Whether women inherit a title and pass claims to it through themselves: the law of its duchy (for a lordship, the
    /// duchy its town lies in), and for a kingdom title the custom of the people of the crown that holds it.
    pub fn title_women(&self, t: Title) -> bool {
        match t {
            Title::Lordship(s) => self.towns.get(s).and_then(|x| x.duchy).and_then(|dk| self.duchies.get(&dk)).is_none_or(|d| d.women),
            Title::Duchy(dk) => self.duchies.get(&dk).is_none_or(|d| d.women),
            Title::Kingdom(kt) => match self.ktitles.get(&kt) {
                Some(kd) if kd.ctrl < self.realms.len() => crate::titles::custom_of(self.realms[kd.ctrl].people, self.realms[kd.ctrl].gov).1,
                _ => true,
            },
        }
    }

    /// The title a realm's throne stands for: the kingdom title of its seat when the realm holds it, else the first
    /// kingdom title it holds, else the duchy of its seat. None for a realm with no seat and no kingdom title.
    pub fn crown_title(&self, k: usize) -> Option<Title> {
        let cap = self.capital_of(k);
        let sd = if cap != NONE { self.towns[cap].duchy } else { None };
        if let Some(kt) = sd.and_then(|d| self.duchies.get(&d)).map(|d| d.kt) {
            if self.ktitles.get(&kt).is_some_and(|x| x.ctrl == k) { return Some(Title::Kingdom(kt)); }
        }
        if let Some((kt, _)) = self.ktitles.iter().find(|(_, x)| x.ctrl == k) { return Some(Title::Kingdom(*kt)); }
        sd.map(Title::Duchy)
    }

    /// The titles person `c` holds: their lordships, their duchies, and for a ruler the duchy of their seat and the
    /// kingdom titles their realm holds.
    pub fn held_titles(&self, c: usize) -> Vec<Title> {
        let cc = &self.chars[c];
        let mut v: Vec<Title> = cc.lordships.iter().filter(|&&s| s < self.towns.len() && self.towns[s].alive && self.towns[s].lord == c).map(|&s| Title::Lordship(s)).collect();
        v.extend(cc.duchies.iter().filter(|dk| self.duchies.get(dk).is_some_and(|d| d.holder == c)).map(|&dk| Title::Duchy(dk)));
        if let Some((k, _, None)) = cc.ruled {
            if k < self.realms.len() && self.realms[k].ruler == c {
                for (dk, d) in &self.duchies { if d.holder == c && !v.contains(&Title::Duchy(*dk)) { v.push(Title::Duchy(*dk)); } }
                for (kt, kd) in &self.ktitles { if kd.ctrl == k { v.push(Title::Kingdom(*kt)); } }
            }
        }
        v
    }

    /// Whether a claim to title `t` passes through a parent: always through a father, through a mother only where
    /// women inherit.
    fn passes(&self, t: Title, via: u8) -> bool { via == FATHER || self.title_women(t) }

    /// Person `c` comes by claim `cl`. One of their claims on the same title by the same road gives way to it if it is
    /// stronger or nearer; then the weakest past `CLAIMS_MOST` are pruned. A holder takes no claim on what they hold, and
    /// the dead none at all. Whether the claim is kept. Draws nothing.
    pub fn add_claim(&mut self, c: usize, cl: Claim) -> bool {
        // (most claims offered are on record already: that is settled before asking who holds the title)
        let same = |x: &Claim| x.title == cl.title && x.how == cl.how;
        let better = |x: &Claim| (cl.strong, std::cmp::Reverse(cl.gen)) > (x.strong, std::cmp::Reverse(x.gen));
        if self.claims.get(&c).and_then(|v| v.iter().find(|x| same(x))).is_some_and(|x| !better(x)) { return false; }
        if c == NONE || !self.chars.has(c) || !self.chars[c].alive || self.title_holder(cl.title) == c { return false; }
        let v = self.claims.entry(c).or_default();
        match v.iter_mut().find(|x| same(x)) { Some(x) => *x = cl, None => v.push(cl) }
        v.sort_by_key(|a| std::cmp::Reverse(strength(a)));
        v.truncate(CLAIMS_MOST);
        v.contains(&cl)
    }

    /// What person `p` passes by blood to a child through themself (`via`): a claim on each title they hold (strong
    /// unless the law lets no claim pass through a mother), and each claim they have but those by marriage, a generation
    /// further down: strong while it was strong, may pass through them and is within `STRONG_DEPTH`; none past `FADE`.
    fn blood_from(&self, p: usize, via: u8, since: i64) -> Vec<Claim> {
        let mut out: Vec<Claim> = self.held_titles(p).into_iter().map(|t| Claim { title: t, strong: self.passes(t, via), how: BLOOD, via, gen: 1, since }).collect();
        for cl in self.claims_of(p) {
            if cl.how == MARRIAGE || cl.gen >= FADE { continue; }
            let gen = cl.gen + 1;
            out.push(Claim { title: cl.title, strong: cl.strong && gen <= STRONG_DEPTH && self.passes(cl.title, via), how: BLOOD, via, gen, since });
        }
        out
    }

    /// A child is born to the claims of both parents (`blood_from`). Draws nothing.
    pub fn claims_at_birth(&mut self, kid: usize) {
        let y = self.year;
        let mut got = vec![];
        for p in [self.chars[kid].father, self.chars[kid].mother] {
            if p == NONE || !self.chars.has(p) { continue; }
            let via = if self.chars[p].female { MOTHER } else { FATHER };
            got.extend(self.blood_from(p, via, y));
        }
        for cl in got { self.add_claim(kid, cl); }
    }

    /// Person `c` dies: their claims (and a claim on each title they held) pass to their living children, as dead lines'
    /// claims passed on by blood; theirs are gone, for only the living keep claims; and their spouse's claims by marriage,
    /// which came through them, end. Draws nothing.
    pub fn claims_at_death(&mut self, c: usize) {
        let kids: Vec<usize> = self.chars[c].children.iter().copied().filter(|&k| self.chars.has(k) && self.chars[k].alive).collect();
        if !kids.is_empty() {
            let via = if self.chars[c].female { MOTHER } else { FATHER };
            let pass = self.blood_from(c, via, self.year);
            for &k in &kids { for &cl in &pass { self.add_claim(k, cl); } }
        }
        self.claims.remove(&c);
        let sp = self.chars[c].spouse;
        if let Some(v) = self.claims.get_mut(&sp) {
            v.retain(|x| x.how != MARRIAGE);
            if v.is_empty() { self.claims.remove(&sp); }
        }
    }

    /// The claims' year (#74 step 3), after the titles have changed hands: each holder's children have their claim, and
    /// the children of a child who died before them; the spouses of holders and of those with a strong claim have one by
    /// marriage; a weak claim by blood is renewed when its claimant is wed to one who holds the title or has a strong
    /// claim on it; whoever holds most of a duchy's towns, or most of a kingdom title's duchies, has a claim by holding,
    /// strong after `titles::PRESCRIPTION` years. Claims by marriage and weak ones by holding that nothing upholds any
    /// more lapse, and so do claims on the lordships of fallen towns. Then the chanceries forge (`forge_year`).
    pub fn claims_year(&mut self) {
        let y = self.year;
        let mut offers: Vec<(usize, Claim)> = vec![];
        let alive = |st: &State, c: usize| c != NONE && st.chars.has(c) && st.chars[c].alive;
        // the holders of titles: their children (a dead child's children in their place) and their spouses
        let mut held: Vec<(Title, usize)> = vec![];
        for t in self.towns.iter().filter(|t| t.alive && t.lord != NONE) { held.push((Title::Lordship(t.id), t.lord)); }
        for (dk, d) in &self.duchies { if d.holder != NONE { held.push((Title::Duchy(*dk), d.holder)); } }
        for (kt, kd) in &self.ktitles { if kd.ctrl < self.realms.len() && self.active(kd.ctrl) { held.push((Title::Kingdom(*kt), self.realms[kd.ctrl].ruler)); } }
        for &(t, h) in &held {
            if !alive(self, h) { continue; }
            let via = if self.chars[h].female { MOTHER } else { FATHER };
            let strong = self.passes(t, via);
            for &kid in &self.chars[h].children {
                if !self.chars.has(kid) { continue; }
                if self.chars[kid].alive { offers.push((kid, Claim { title: t, strong, how: BLOOD, via, gen: 1, since: y })); continue; }
                let v2 = if self.chars[kid].female { MOTHER } else { FATHER };
                for &g in &self.chars[kid].children {
                    if alive(self, g) { offers.push((g, Claim { title: t, strong: strong && self.passes(t, v2), how: BLOOD, via: v2, gen: 2, since: y })); }
                }
            }
            let sp = self.chars[h].spouse;
            if alive(self, sp) { offers.push((sp, Claim { title: t, strong: false, how: MARRIAGE, via: 0, gen: 0, since: y })); }
        }
        // the spouses of strong claimants; weak claims by blood renewed by marriage; and the claims by marriage that the
        // marriage no longer upholds (the spouse neither holds the title nor has a strong claim on it)
        let (mut renew, mut lapsed): (Vec<(usize, Title)>, Vec<(usize, Title)>) = (vec![], vec![]);
        for (&c, v) in &self.claims {
            let sp = self.chars[c].spouse;
            let wed = alive(self, sp);
            let upholds = |t: Title| self.title_holder(t) == sp || self.claims_of(sp).iter().any(|o| o.title == t && o.strong && o.how != MARRIAGE);
            for cl in v {
                match cl.how {
                    MARRIAGE => if !wed || !upholds(cl.title) { lapsed.push((c, cl.title)); },
                    BLOOD if wed && !cl.strong && cl.gen > 1 && upholds(cl.title) => renew.push((c, cl.title)),
                    _ => {}
                }
                if wed && cl.strong && cl.how != MARRIAGE { offers.push((sp, Claim { title: cl.title, strong: false, how: MARRIAGE, via: 0, gen: 0, since: y })); }
            }
        }
        // holding: most of a duchy's standing towns, and most of a kingdom title's duchies that have one
        let mut towns: BTreeMap<DKey, (u32, Vec<(usize, u32)>)> = BTreeMap::new();
        for t in self.towns.iter().filter(|t| t.alive) {
            let Some(dk) = t.duchy else { continue };
            let e = towns.entry(dk).or_default();
            e.0 += 1;
            if t.lord != NONE { match e.1.iter_mut().find(|x| x.0 == t.lord) { Some(x) => x.1 += 1, None => e.1.push((t.lord, 1)) } }
        }
        let mut holding: Vec<(usize, Title)> = vec![];
        let mut kingdoms: BTreeMap<DKey, (u32, Vec<(usize, u32)>)> = BTreeMap::new();
        for (dk, (n, lords)) in &towns {
            let Some(d) = self.duchies.get(dk) else { continue };
            for &(l, m) in lords { if 2 * m > *n && l != d.holder { holding.push((l, Title::Duchy(*dk))); } }
            let e = kingdoms.entry(d.kt).or_default();
            e.0 += 1;
            if d.holder != NONE { match e.1.iter_mut().find(|x| x.0 == d.holder) { Some(x) => x.1 += 1, None => e.1.push((d.holder, 1)) } }
        }
        for (kt, (n, dukes)) in &kingdoms {
            let holder = self.title_holder(Title::Kingdom(*kt));
            for &(h, m) in dukes { if 2 * m > *n && h != holder { holding.push((h, Title::Kingdom(*kt))); } }
        }
        // what nothing upholds lapses: the claims by marriage found above, a weak claim by holding whose holding is gone,
        // a claim on a fallen town's lordship, any claim of one no longer living
        lapsed.sort_unstable();
        holding.sort_unstable();
        let (towns_now, chars) = (&self.towns, &self.chars);
        self.claims.retain(|&c, v| {
            v.retain(|x| match (x.how, x.title) {
                (MARRIAGE, t) => lapsed.binary_search(&(c, t)).is_err(),
                (HOLDING, t) if !x.strong => holding.binary_search(&(c, t)).is_ok(),
                (_, Title::Lordship(s)) => s < towns_now.len() && towns_now[s].alive,
                _ => true,
            });
            !v.is_empty() && chars.has(c) && chars[c].alive
        });
        // a weak claim by blood renewed starts its generations again; a claim by holding on record keeps its year, and is
        // strong once it has stood `PRESCRIPTION` years
        let mut changed: Vec<usize> = vec![];
        for (c, t) in renew {
            if let Some(x) = self.claims.get_mut(&c).and_then(|v| v.iter_mut().find(|x| x.title == t && x.how == BLOOD)) { x.gen = 1; x.since = y; changed.push(c); }
        }
        for (c, t) in holding {
            if let Some(x) = self.claims.get_mut(&c).and_then(|v| v.iter_mut().find(|x| x.title == t && x.how == HOLDING)) {
                if !x.strong && y - x.since >= crate::titles::PRESCRIPTION { x.strong = true; changed.push(c); }
                continue;
            }
            self.add_claim(c, Claim { title: t, strong: false, how: HOLDING, via: 0, gen: 0, since: y });
        }
        for (c, cl) in offers { self.add_claim(c, cl); }
        changed.sort_unstable();
        changed.dedup();
        for c in changed { if let Some(v) = self.claims.get_mut(&c) { v.sort_by_key(|a| std::cmp::Reverse(strength(a))); } }
        self.forge_year();
    }

    /// A ruler backs a claimant: `c` is granted a weak claim on title `t` by `by`, which is told. Draws nothing.
    pub fn grant_claim(&mut self, by: usize, c: usize, t: Title) {
        let y = self.year;
        if !self.add_claim(c, Claim { title: t, strong: false, how: GRANT, via: 0, gen: 0, since: y }) { return; }
        let text = format!("{} grants {} a claim on {}.", self.who(by), self.who(c), self.title_name(t));
        self.say("politics", text, true);
    }

    /// The forger a realm's chancery has, and their skill: its spymaster (by intrigue) or its loremaster, who keeps the
    /// realm's charters (by lore), whichever is the abler. None when it has neither. Draws nothing.
    pub fn forger(&self, k: usize) -> Option<(usize, f64)> {
        let y = self.year;
        let [_, _, spy, _, lore, _] = self.realms[k].council;
        let mut best: Option<(usize, f64)> = None;
        for (c, a) in [(spy, 3), (lore, 5)] {
            if c == NONE || !self.chars.has(c) || !self.chars[c].alive { continue; }
            let s = self.chars[c].attr(a, y);
            if best.is_none_or(|b| s > b.1) { best = Some((c, s)); }
        }
        best
    }

    /// The chanceries' forgeries (#74 step 3). A forgery due this year is finished (`forgery_done`). A scheming ruler
    /// (ambitious or deceitful, neither honest nor just) with a forger and the gold sets their chancery on the odds of
    /// `FORGE_ODDS` a year to forge a claim for themself on the duchy nearest their seat of the realm in touch with
    /// theirs they are on the worst terms with (no ally): half a year of revenue spent now, done in `FORGE_YEARS`.
    pub fn forge_year(&mut self) {
        let y = self.year;
        for k in 0..self.realms.len() {
            if !self.active(k) { continue; }
            if let Some((t, whom, due)) = self.realms[k].forgery {
                if y >= due { self.realms[k].forgery = None; self.forgery_done(k, t, whom); }
                continue;
            }
            let r = self.realms[k].ruler;
            let rc = &self.chars[r];
            let scheming = (rc.has_trait("ambitious") || rc.has_trait("deceitful")) && !rc.has_trait("honest") && !rc.has_trait("just");
            if !scheming || !rc.adult(y) || rc.undead { continue; }
            let Some((forger, _)) = self.forger(k) else { continue };
            let realm = &self.realms[k];
            let cost = (FORGE_COST * realm.income * realm.tax_now * realm.collect).max(FORGE_LEAST);
            if realm.gold < cost { continue; }
            let rival = (0..self.realms.len()).filter(|&o| o != k && self.active(o) && !self.realms[k].allies.contains(&o) && self.contact(k, o))
                .min_by(|&a, &b| self.relation[k][a].total_cmp(&self.relation[k][b]).then(a.cmp(&b)));
            let Some(dk) = rival.and_then(|o| self.nearest_duchy(k, o)) else { continue };
            let t = Title::Duchy(dk);
            if self.title_holder(t) == r || self.claims_of(r).iter().any(|c| c.title == t) { continue; }
            if self.rng.random() >= FORGE_ODDS { continue; }
            self.realms[k].gold -= cost;
            self.books.push((k, "the chancery", -cost, String::new(), forger));
            self.realms[k].forgery = Some((t, r, y + FORGE_YEARS));
        }
    }

    /// A finished forgery of realm `k`'s chancery: seen through on the odds of `FORGE_FOUND` (more against a watchful
    /// spymaster of the crown that holds the land, less for an able forger), which costs the house of the one it was for
    /// `FORGE_SHAME` prestige and the goodwill of the title's holder and of the crown wronged, and is told; else they bring
    /// out the charters and have a weak claim. One it was for who has died has nothing, and nothing is drawn.
    fn forgery_done(&mut self, k: usize, t: Title, whom: usize) {
        let y = self.year;
        if !self.chars.has(whom) || !self.chars[whom].alive { return; }
        let skill = self.forger(k).map(|f| f.1).unwrap_or(0.0);
        let o = match t { Title::Duchy(dk) => self.duchies.get(&dk).map(|d| d.ctrl).unwrap_or(NONE), Title::Kingdom(kt) => self.ktitles.get(&kt).map(|x| x.ctrl).unwrap_or(NONE),
                          Title::Lordship(s) => self.towns.get(s).map(|x| x.realm).unwrap_or(NONE) };
        let spy = if o < self.realms.len() && o != k { self.realms[o].council[2] } else { NONE };
        let watch = if spy != NONE && self.chars.has(spy) && self.chars[spy].alive { self.chars[spy].attr(3, y) } else { 0.0 };
        let found = (FORGE_FOUND + (watch - skill) / 40.0).clamp(0.05, 0.75);
        let name = self.title_name(t);
        if self.rng.random() < found {
            let h = self.chars[whom].house;
            if h != NONE { self.houses[h].prestige -= FORGE_SHAME; }
            let holder = self.title_holder(t);
            self.remember(holder, whom, "forged a claim on my land", FORGE_WRONG, 0.5);
            if o < self.realms.len() && o != k && !self.realms[o].extinct {
                let or = self.realms[o].ruler;
                if or != holder { self.remember(or, whom, "forged a claim on my land", FORGE_WRONG, 0.5); }
                self.relation[o][k] -= 20.0;
            }
            let text = format!("**A forgery uncovered.** The old charters by which {} would claim {name} are shown to be forged, and {} is shamed.", self.who(whom),
                               if h != NONE { self.houses[h].name.clone() } else { self.chars[whom].name.clone() });
            self.say("politics", text, false);
            return;
        }
        if !self.add_claim(whom, Claim { title: t, strong: false, how: FORGED, via: 0, gen: 0, since: y }) { return; }
        let text = format!("{} brings out old charters that give them a claim on {name}.", self.who(whom));
        self.say("politics", text, true);
    }

    /// Person `c`'s titles and claims in their own words, for their dispatch (#74 step 7 will add more): what they hold,
    /// how much of a duchy's towns they hold, and each claim and how it came to them.
    pub fn claims_said(&self, c: usize) -> Vec<String> {
        let mut out = vec![];
        for t in self.held_titles(c) {
            let law = match t {
                Title::Duchy(dk) => self.duchies.get(&dk).map(|d| format!(", under the law of {}{}", d.law, if d.women { "" } else { " that no woman inherits" })).unwrap_or_default(),
                _ => String::new(),
            };
            out.push(format!("You hold {}{law}.", self.title_name(t)));
        }
        for cl in self.claims_of(c) {
            let s = if cl.strong { "a strong" } else { "a weak" };
            let name = self.title_name(cl.title);
            out.push(match (cl.how, cl.via) {
                (BLOOD, MOTHER) => format!("Through your mother you have {s} claim on {name}."),
                (BLOOD, _) => format!("Through your father you have {s} claim on {name}."),
                (MARRIAGE, _) => format!("By your marriage you have {s} claim on {name}."),
                (HOLDING, _) => {
                    let held = match cl.title {
                        Title::Duchy(dk) => {
                            let (all, mine) = self.towns.iter().filter(|t| t.alive && t.duchy == Some(dk)).fold((0, 0), |a, t| (a.0 + 1, a.1 + (t.lord == c) as i64));
                            let some = crate::prose::count_words(mine, "town");
                            match (mine, all) {
                                (0, _) => String::new(),
                                (m, n) if m == n => format!("You hold every town of {name}"),
                                _ => format!("You hold {} of the {} of {name}", some.split(' ').next().unwrap_or(""), crate::prose::count_words(all, "town")),
                            }
                        }
                        _ => String::new(),
                    };
                    if held.is_empty() { format!("By holding its lands you have {s} claim on {name}.") } else { format!("{held}, and it gives you {s} claim on it.") }
                }
                (GRANT, _) => format!("By grant you have {s} claim on {name}."),
                _ => format!("By charters your chancery made you have {s} claim on {name}."),
            });
        }
        out
    }
}
