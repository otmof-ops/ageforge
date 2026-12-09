//! Opinion after the feudal model (opinion.py): what each person thinks of another, as a sum of named terms and
//! remembered events that fade; dread and boldness; hooks; friendships and rivalries at court, among neighbours, hero
//! comrades and guild fellows, and their ending once their reasons are gone (#73, `research/2026-12-09-relationships`).
//! (Faith's holy wars join with slice 5; how the realm is ruled, court grandeur and perks with slice 4.)

use crate::people::*;
use crate::state::State;
use crate::tables::*;

/// Two people become friends when their opinions of each other sum above this, and rivals below `RIVALS_BELOW`: the
/// court's thresholds (opinion.opinion_year), used everywhere bonds form and end.
pub const FRIENDS_ABOVE: f64 = 60.0;
pub const RIVALS_BELOW: f64 = -40.0;
/// What a friend adds to one's opinion of them, and a rival takes away.
pub const TIE_WEIGHT: f64 = 60.0;

/// The yearly chance of each meeting in a circle (`circles_year`): two of its members meet and take to each other, or
/// against each other, or neither. Lower than the court's 0.3, where the great sit together every day: a town's people
/// of one standing meet in the street and the hall, a hero party's on the road, a guild's (spread over a people's
/// lands) at its gatherings. Design: a pair of neighbours who would be friends find it out in ten years or so.
pub const TOWN_MEET: f64 = 0.1;
pub const PARTY_MEET: f64 = 0.2;
pub const GUILD_MEET: f64 = 0.05;
/// A guild's chapter (rules 40, `guilds.rs`) meets in its hall: its masters and journeymen are a circle of the town, at
/// a town's chance (the guild returns of 1388 tell of their feasts, their altars and their wardens' settling of
/// quarrels).
pub const CHAPTER_MEET: f64 = TOWN_MEET;
/// A circle has one meeting a year, and one more for each this many members: a large town knows more people, but any
/// two of them are less likely to meet.
pub const MEET_PER: usize = 8;
/// No one takes up a new bond from their circles while holding this many living friends and rivals: the support clique,
/// those one would turn to in distress, has a mean of 4.6 (Zhou, Sornette, Hill and Dunbar 2005).
pub const MOST_TIES: usize = 5;
/// The yearly chance that rivals whose grudges have faded make peace (`peace_chance`). Grudges fading is not goodwill
/// returning: revenge and avoidance wane in the weeks after a hurt, benevolence does not reliably come back
/// (McCullough, Fincham and Tsang 2003), so peace is a small chance even then. Design: a generation, alone.
pub const PEACE: f64 = 0.03;
/// What raises it: kin or a spouse (peace is made sooner with those who matter: de Waal and Aureli's valuable
/// relationships), a common foe, a guild in common (whose warden settles quarrels between its brethren: the Cambridge
/// guild returns of 1388), and a shared faith (the Church's peace).
pub const PEACE_KIN: f64 = 0.06;
pub const PEACE_FOE: f64 = 0.04;
pub const PEACE_GUILD: f64 = 0.03;
pub const PEACE_FAITH: f64 = 0.03;
/// The yearly chance that friends whose opinion of each other, the friendship set aside, has fallen below nought part:
/// a fall of more than sixty from what made them friends. Below the rivals' -40 they part as rivals.
pub const DRIFT: f64 = 0.2;

impl State {
    /// `who` remembers something `about` did: the stronger memory of the same name wins.
    pub fn remember(&mut self, who: usize, about: usize, name: &'static str, value: f64, decay: f64) {
        if who == NONE || about == NONE || who == about { return; }
        let y = self.year;
        let mem = &mut self.chars[who].memories;
        if let Some(m) = mem.iter_mut().find(|m| m.0 == about && m.1 == name) {
            if value.abs() > m.2.abs() { m.2 = value; }
            return;
        }
        mem.push((about, name, value, decay, y));
    }

    /// Everyone close to the victim remembers what the culprit did.
    pub fn remember_kin(&mut self, victim: usize, culprit: usize, name: &'static str, value: f64) {
        if culprit == NONE { return; }
        let v = &self.chars[victim];
        let mut kin: Vec<usize> = v.children.clone();
        for p in [v.father, v.mother, v.spouse] { if p != NONE { kin.push(p); } }
        for i in kin { if self.chars[i].alive { self.remember(i, culprit, name, value, 1.0); } }
    }

    pub fn fade(&mut self) {
        // the living only: the list of them, not the roll of everyone ever born
        for i in 0..self.living.len() {
            let id = self.living[i];
            if !self.chars[id].alive || self.chars[id].memories.is_empty() { continue; }
            let mut mem = std::mem::take(&mut self.chars[id].memories);
            for m in mem.iter_mut() {
                if m.2 > 0.0 { m.2 = (m.2 - m.3).max(0.0) } else { m.2 = (m.2 + m.3).min(0.0) }
            }
            mem.retain(|m| m.2.abs() >= 1.0 && self.chars[m.0].alive);
            self.chars[id].memories = mem;
        }
    }

    pub fn opinion(&self, a: usize, b: usize) -> f64 {
        let (ca, cb) = (&self.chars[a], &self.chars[b]);
        let y = self.year;
        let mut t = 0.0;
        for &p in &ca.personality {
            let opp = p ^ 1;   // traits come in pairs: 2k and 2k+1
            if cb.personality.contains(&p) { t += 10.0 } else if cb.personality.contains(&opp) { t -= 10.0 }
        }
        t += ((cb.attr(0, y) - 6.0) * 1.5).round();
        if cb.has(gene("comely")) { t += 5.0; }
        t += if ca.people == cb.people { 5.0 } else { -10.0 };
        t += if ca.religion == cb.religion { 10.0 } else if self.religions[ca.religion].has("holy war") { -30.0 } else { -15.0 };
        let kin = cb.id == ca.father || cb.id == ca.mother || ca.id == cb.father || ca.id == cb.mother
            || (ca.father != NONE && ca.father == cb.father) || (ca.mother != NONE && ca.mother == cb.mother);
        if kin { t += 20.0; }
        if ca.spouse == b { t += 25.0; }
        if ca.house != NONE && ca.house == cb.house { t += 10.0; }
        // a child raised in another house, and that house, hold each other dear for life (`court::foster`)
        if self.fostered_by(a, b) || self.fostered_by(b, a) { t += crate::court::FOSTER_BOND; }
        if let Some(&(_, friend)) = ca.relations.iter().find(|r| r.0 == b) { t += if friend { TIE_WEIGHT } else { -TIE_WEIGHT }; }
        if ca.rival_ruler == b { t -= 40.0; }
        if ca.realm < self.realms.len() && self.realms[ca.realm].ruler == b && a != b {
            let leg = cb.legitimacy.unwrap_or(50.0);
            t += ((leg - 50.0) / 2.5).round();
            if cb.tyranny > 5.0 { t -= (cb.tyranny / 2.0).round(); }
            if let Some((_, start, _)) = cb.ruled { let reign = y - start; if reign < 10 { t -= ((10 - reign) * 2) as f64; } }
            if self.realms[ca.realm].council.contains(&a) { t += 10.0; }
            if let Some(n) = ca.view_noise {
                // how the realm is ruled (civics.agreement), from views already formed
                let cu = &self.cultures[ca.people];
                let k = &self.realms[ca.realm];
                let mut g = GOV_VIEWS[GOVS.iter().position(|x| *x == k.gov).unwrap_or(0)];
                g[0] += 0.15 * (k.crown_law as f64 - 1.0);
                let mut v = cu.trend;
                let p = |x: &str| ca.has_trait(x) as u8 as f64;
                v[0] += 0.3 * p("ambitious") + 0.2 * p("cruel") - 0.3 * p("kind") - 0.2 * p("trusting");
                v[2] += 0.4 * p("zealous") - 0.4 * p("cynical");
                v[3] += 0.3 * p("greedy") - 0.2 * p("generous");
                v[4] += 0.2 * p("content") - 0.3 * p("ambitious") - 0.1 * p("diligent");
                v[1] += if ca.house != NONE && self.houses[ca.house].rulers > 0 { 0.3 } else { -0.1 };
                let agree = 1.0 - (0..5).map(|i| ((v[i] + n[i]).clamp(-1.0, 1.0) - g[i]).abs()).sum::<f64>() / 5.0;
                t += (30.0 * (agree - 0.55)).round();
            }
        }
        for m in &ca.memories { if m.0 == b { t += m.2.round(); } }
        t.trunc()
    }

    /// Whether `a` was raised as a child in the household of `b`, or of `b`'s house (`court::foster`). Reads the world.
    pub fn fostered_by(&self, a: usize, b: usize) -> bool {
        let f = self.chars[a].fostered;
        f != NONE && (f == b || (self.chars[f].house != NONE && self.chars[f].house == self.chars[b].house))
    }

    pub fn dread(&self, r: usize) -> f64 {
        let c = &self.chars[r];
        // fear saturates (rules 26): past 40 a crown is no more dreaded for being worse
        c.tyranny.min(crate::governance::DREAD_TYR_CAP) * 0.6 + if c.has_trait("cruel") { 15.0 } else { 0.0 } + c.attr(3, self.year)
    }

    pub fn boldness(&self, c: usize) -> f64 {
        let c = &self.chars[c];
        20.0 + if c.has_trait("brave") { 25.0 } else { 0.0 } - if c.has_trait("craven") { 20.0 } else { 0.0 }
            + if c.has_trait("ambitious") { 10.0 } else { 0.0 } + c.attr(1, self.year)
    }

    /// `r` gains a hold over `c`. The stronger of two holds on one person stands: a ruler who spared a plotter for their
    /// loyalty keeps that strong hook when the plotter later becomes their lover, a weak one. Only a real change is told.
    pub fn gain_hook(&mut self, r: usize, c: usize, strength: &'static str, why: &str) {
        let rank = |s: &str| match s { "strong" => 2, "weak" => 1, _ => 0 };
        let hooks = &mut self.chars[r].hooks;
        match hooks.iter_mut().find(|h| h.0 == c) {
            Some(h) if rank(h.1) >= rank(strength) => return,
            Some(h) => h.1 = strength,
            None => hooks.push((c, strength)),
        }
        let text = format!("{} gains a {strength} hook on {}{why}.", self.who(r), self.who(c));
        self.say("politics", text, true);
    }

    /// Friends and rivals at court, and leverage over vassals (opinion.opinion_year); then among neighbours, comrades
    /// and guild fellows (`circles_year`), and the ending of bonds whose reasons are gone (`bonds_end_year`). Vassals
    /// arrive with titles.
    pub fn opinion_year(&mut self) {
        self.fade();
        for k in 0..self.realms.len() {
            if !self.active(k) { continue; }
            let r = self.realms[k].ruler;
            let mut court: Vec<usize> = vec![r];
            for &c in &self.realms[k].council { if c != NONE && self.chars[c].alive && !court.contains(&c) { court.push(c); } }
            if court.len() >= 2 && self.rng.random() < 0.3 {
                let i = self.rng.integers(0, court.len() as i64) as usize;
                let mut j = self.rng.integers(0, court.len() as i64 - 1) as usize;
                if j >= i { j += 1; }
                let (a, b) = (court[i], court[j]);
                let o = self.opinion(a, b) + self.opinion(b, a);
                let known = self.chars[a].relations.iter().any(|x| x.0 == b);
                if !known && (o > FRIENDS_ABOVE || o < RIVALS_BELOW) {
                    let friend = o > FRIENDS_ABOVE;
                    self.chars[a].relations.push((b, friend));
                    self.chars[b].relations.push((a, friend));
                    let text = format!("{} and {} become {}.", self.who(a), self.who(b), if friend { "friends" } else { "rivals" });
                    self.say("heart", text, true);
                }
            }
        }
        self.circles_year();
        self.bonds_end_year();
    }

    /// How many living friends and rivals `c` holds.
    pub fn ties(&self, c: usize) -> usize { self.chars[c].relations.iter().filter(|r| self.chars[r.0].alive).count() }

    /// Friends and rivals among those who share a town, a hero party or a guild, by the court's thresholds (a summed
    /// opinion above +60 or below -40), on a lower chance and under two caps: no one past `MOST_TIES`, and at most four
    /// bonds and one for each hundred living a year. Ties form in the places and groups people share (Feld's foci, in
    /// McPherson, Smith-Lovin and Cook 2001), between people of a kind: a town's circles are its people of a house or
    /// of land, and the rest. Townsfolk not yet met are no one's neighbours: they are not people of the world until met.
    /// The work is the meetings alone, never every pair.
    pub fn circles_year(&mut self) {
        let y = self.year;
        let most = 4 + self.living.len() / 100;
        let open = |st: &State, c: usize| { let ch = &st.chars[c]; ch.alive && ch.adult(y) && st.ties(c) < MOST_TIES };
        // the circles, in a fixed order: the towns by id (the gentle of each before the rest), the parties, the guilds
        let mut homes: Vec<(usize, usize)> = self.living.iter().copied()
            .filter(|&c| { let h = self.chars[c].home; h != NONE && h < self.towns.len() && self.towns[h].alive && open(self, c) })
            .map(|c| { let ch = &self.chars[c]; let gentle = ch.house != NONE || !ch.lordships.is_empty() || !ch.duchies.is_empty(); (2 * ch.home + !gentle as usize, c) })
            .collect();
        homes.sort_by_key(|x| x.0);
        let mut circles: Vec<(usize, usize, Vec<usize>)> = homes.chunk_by(|a, b| a.0 == b.0).filter(|g| g.len() >= 2).map(|g| (0, g[0].0 / 2, g.iter().map(|x| x.1).collect())).collect();
        for p in 0..self.hall.parties.len() {
            let m: Vec<usize> = self.hall.parties[p].members.iter().copied().filter(|&c| open(self, c)).collect();
            if m.len() >= 2 { circles.push((1, p, m)); }
        }
        for g in 0..self.guilds_soc.len() {
            let m: Vec<usize> = self.guilds_soc[g].members.iter().copied().filter(|&c| open(self, c)).collect();
            if m.len() >= 2 { circles.push((2, g, m)); }
        }
        for ch in 0..self.chapters.len() {
            let c = &self.chapters[ch];
            let m: Vec<usize> = c.masters.iter().chain(c.journeymen.iter()).copied().filter(|&p| open(self, p)).collect();
            if m.len() >= 2 { circles.push((3, ch, m)); }
        }
        let mut made = 0;
        for (kind, which, members) in circles {
            let chance = [TOWN_MEET, PARTY_MEET, GUILD_MEET, CHAPTER_MEET][kind];
            for _ in 0..1 + members.len() / MEET_PER {
                if made >= most { return; }
                if self.rng.random() >= chance { continue; }
                let i = self.rng.integers(0, members.len() as i64) as usize;
                let mut j = self.rng.integers(0, members.len() as i64 - 1) as usize;
                if j >= i { j += 1; }
                let (a, b) = (members[i], members[j]);
                // spouses are more than friends or rivals, and a bond made this year may have filled one of the two
                let (ca, cb) = (&self.chars[a], &self.chars[b]);
                if ca.spouse == b || ca.relations.iter().any(|r| r.0 == b) || cb.relations.iter().any(|r| r.0 == a) || self.ties(a) >= MOST_TIES || self.ties(b) >= MOST_TIES { continue; }
                let o = self.opinion(a, b) + self.opinion(b, a);
                if (RIVALS_BELOW..=FRIENDS_ABOVE).contains(&o) { continue; }
                let friend = o > FRIENDS_ABOVE;
                self.chars[a].relations.push((b, friend));
                self.chars[b].relations.push((a, friend));
                made += 1;
                let place = match kind {
                    0 => format!("neighbours in {}", self.towns[which].name),
                    1 => format!("comrades in {}", self.hall.parties[which].name),
                    2 => format!("fellows of {}", self.guilds_soc[which].name),
                    _ => format!("fellows of {}", self.chapter_name(which)),
                };
                let text = format!("{} and {}, {place}, become {}.", self.who(a), self.who(b), if friend { "friends" } else { "rivals" });
                self.say("heart", text, true);
                for (x, z) in [(a, b), (b, a)] {
                    let zn = self.chars[z].name.clone();
                    self.life(x, "heart", if friend { format!("Becomes the friend of {zn}.") } else { format!("Becomes the rival of {zn}.") });
                }
            }
        }
    }

    /// Whether `a` and `b` are close kin: a parent or child, a brother or sister by either parent, or a spouse.
    fn close_kin_or_spouse(&self, a: usize, b: usize) -> bool {
        let (ca, cb) = (&self.chars[a], &self.chars[b]);
        ca.father == b || ca.mother == b || cb.father == a || cb.mother == a || ca.spouse == b || cb.spouse == a
            || (ca.father != NONE && ca.father == cb.father) || (ca.mother != NONE && ca.mother == cb.mother)
    }

    /// The living `c` counts a foe, `but` aside: a rival, someone they have sworn vengeance on, someone they bear a grudge
    /// of -30 or worse.
    fn foes(&self, c: usize, but: usize) -> Vec<usize> {
        let ch = &self.chars[c];
        let mut v: Vec<usize> = ch.relations.iter().filter(|r| !r.1).map(|r| r.0).chain(ch.vendettas.iter().map(|v| v.0))
            .chain(ch.memories.iter().filter(|m| m.2 <= -30.0).map(|m| m.0))
            .filter(|&f| f != but && f != c && f != NONE && self.chars[f].alive).collect();
        v.sort_unstable();
        v.dedup();
        v
    }

    /// The yearly chance that rivals `a` and `b` make peace, what brings it ("kin", "foe", "guild", "chapter", "faith",
    /// or "" for nothing but time) and whom or which (the foe, the guild, the chapter): nought while either remembers a
    /// wrong of the other or has sworn vengeance on them, for the reasons for the rivalry still stand. Reads the world
    /// and draws nothing.
    pub fn peace_chance(&self, a: usize, b: usize) -> (f64, &'static str, usize) {
        let (ca, cb) = (&self.chars[a], &self.chars[b]);
        if ca.memories.iter().any(|m| m.0 == b && m.2 < 0.0) || cb.memories.iter().any(|m| m.0 == a && m.2 < 0.0)
            || ca.vendettas.iter().any(|v| v.0 == b) || cb.vendettas.iter().any(|v| v.0 == a) { return (0.0, "", NONE); }
        let (mut p, mut why) = (PEACE, ("", NONE));
        if ca.religion == cb.religion { p += PEACE_FAITH; why = ("faith", ca.religion); }
        if let Some(&g) = ca.guilds.iter().find(|g| cb.guilds.contains(g)) { p += PEACE_GUILD; why = ("guild", g); }
        else if let (Some((x, _)), Some((z, _))) = (self.chapter_of(a), self.chapter_of(b)) { if x == z { p += PEACE_GUILD; why = ("chapter", x); } }
        let theirs = self.foes(b, a);
        if let Some(f) = self.foes(a, b).into_iter().find(|f| theirs.contains(f)) { p += PEACE_FOE; why = ("foe", f); }
        if self.close_kin_or_spouse(a, b) { p += PEACE_KIN; why = ("kin", NONE); }
        (p, why.0, why.1)
    }

    /// Rivalries and friendships ending by themselves once their reasons are gone (#73), each living pair once a year.
    /// Rivals make peace on `peace_chance` once neither remembers a wrong of the other and their opinions of each other,
    /// the rivalry set aside, are back above the `RIVALS_BELOW` that made them rivals: they would not become rivals
    /// today. Each remembers the peace made, as a loveday ended in a feast, and they may fall out again. Rivals whose
    /// dislike stands without a grudge (two peoples, two faiths) stay rivals. Friends whose opinions, the friendship set
    /// aside, sum below nought drift apart on `DRIFT` a year, and part as rivals below `RIVALS_BELOW`.
    pub fn bonds_end_year(&mut self) {
        // each pair from the first of the two who holds the tie
        let mut pairs: Vec<(usize, usize, bool)> = vec![];
        for &a in &self.living {
            if !self.chars[a].alive { continue; }
            for &(b, friend) in &self.chars[a].relations {
                if b != a && self.chars[b].alive && (a < b || !self.chars[b].relations.iter().any(|r| r.0 == a)) { pairs.push((a, b, friend)); }
            }
        }
        // a tie written twice on one side (the court once wrote one without looking at the other's) is weighed once
        pairs.sort_unstable();
        pairs.dedup();
        for (a, b, friend) in pairs {
            if !self.chars[a].relations.iter().any(|r| r.0 == b && r.1 == friend) { continue; }
            // the opinion the tie itself adds, on each side that holds it
            let held = |st: &State, x: usize, z: usize| st.chars[x].relations.iter().any(|r| r.0 == z && r.1 == friend) as u8 as f64;
            let weight = TIE_WEIGHT * (held(self, a, b) + held(self, b, a));
            let (an, bn) = (self.chars[a].name.clone(), self.chars[b].name.clone());
            if friend {
                let left = self.opinion(a, b) + self.opinion(b, a) - weight;
                if left >= 0.0 || self.rng.random() >= DRIFT { continue; }
                let rivals = left < RIVALS_BELOW;
                for (x, z) in [(a, b), (b, a)] {
                    self.chars[x].relations.retain(|r| r.0 != z);
                    if rivals { self.chars[x].relations.push((z, false)); }
                }
                let text = if rivals { format!("{} and {} fall out; the old friends are rivals now.", self.who(a), self.who(b)) }
                           else { format!("{} and {} drift apart; they are friends no more.", self.who(a), self.who(b)) };
                self.say("heart", text, true);
                for (x, zn) in [(a, &bn), (b, &an)] { self.life(x, "heart", if rivals { format!("Falls out with {zn}.") } else { format!("Drifts apart from {zn}.") }); }
            } else {
                let (chance, why, whom) = self.peace_chance(a, b);
                if chance <= 0.0 || self.opinion(a, b) + self.opinion(b, a) + weight < RIVALS_BELOW || self.rng.random() >= chance { continue; }
                for (x, z) in [(a, b), (b, a)] {
                    self.chars[x].relations.retain(|r| r.0 != z);
                    self.remember(x, z, "made peace with me", 10.0, 1.0);
                }
                let (wa, wb) = (self.who(a), self.who(b));
                let text = match why {
                    "kin" => format!("{wa} and {wb} make peace, as kin should; they are rivals no more."),
                    "foe" => format!("{wa} and {wb} put their quarrel aside against a common foe, {}; they are rivals no more.", self.chars[whom].name),
                    "guild" => format!("The masters of {} settle the quarrel between {wa} and {wb}; they are rivals no more.", self.guilds_soc[whom].name),
                    "chapter" => format!("The wardens of {} settle the quarrel between {wa} and {wb}; they are rivals no more.", self.chapter_name(whom)),
                    "faith" => format!("{wa} and {wb} make peace in the sight of {}; they are rivals no more.", self.religions[whom].deity),
                    _ => format!("{wa} and {wb} make peace; they are rivals no more."),
                };
                self.say("heart", text, true);
                for (x, zn) in [(a, &bn), (b, &an)] { self.life(x, "heart", format!("Makes peace with {zn}.")); }
            }
        }
    }
}
