//! The common people (populace.py): the estates' moods and risings. Their sicknesses are `disease.rs`'s (rules 34).

use crate::people::*;
use crate::state::State;
use crate::trade::Reads;

/// Mood a burgher town gains for each share of its comforts (wine, spices, furs, silk) its market met above the world's
/// mean, and loses below it; and the smaller the same for wares (rules 15). A good the town had and lost sours it.
pub const COMFORT_MOOD: f64 = 10.0;
pub const WARES_MOOD: f64 = 4.0;

impl State {
    pub fn moods_year(&mut self) {
        let y = self.year;
        // the comforts each town's market met, against the mean town of those whose moods are set this year
        let towns: Vec<usize> = (0..self.realms.len()).filter(|&k| self.active(k)).flat_map(|k| self.alive_towns_of(k)).collect();
        let mut comfort = vec![0.0; self.towns.len()];
        for ((&t, c), w) in towns.iter().zip(self.above_mean(&towns, Reads::Comforts, false)).zip(self.above_mean(&towns, Reads::Wares, false)) {
            comfort[t] = COMFORT_MOOD * c + WARES_MOOD * w;
        }
        for k in 0..self.realms.len() {
            if !self.active(k) { continue; }
            let r = self.realms[k].ruler;
            let (tax, relief, people) = (self.realms[k].tax_now * (1.0 + crate::stewardship::SURTAX_MOOD * self.realms[k].surtax), self.realms[k].tax_relief > y, self.realms[k].people);
            let protect = self.realms[k].trade_protectionist;
            // a law binding the labourers to the old wages chafes where the work wants hands (rules 34)
            let bound = self.realms[k].labour_law > 0;
            let tyranny = self.chars[r].tyranny;
            let at_war = self.war[k].iter().any(|&w| w);
            let rel = self.chars[r].religion;
            for t in self.alive_towns_of(k) {
                let faith_ok = self.faith_of_town(t) == rel;
                let lord_good = self.towns[t].lord != NONE && self.chars[self.towns[t].lord].legitimacy.unwrap_or(0.0) >= 60.0;
                let guild = self.cultures[self.towns[t].culture].innovations.contains("Guild Charters");
                let s = &mut self.towns[t];
                let mp = s.mood_p.unwrap_or(10.0);
                // (a town's faith and its lord join with slices 4 and 5: until then the ruler's faith is the town's)
                let occupied = s.occupied_by != NONE;
                let p = 12.0 - 120.0 * s.famine - if occupied { 20.0 } else { 0.0 } - 60.0 * s.sick_now - 60.0 * (tax - 0.25) - 6.0 * at_war as u8 as f64
                    - tyranny / 3.0 - if faith_ok { 0.0 } else { 10.0 } + if lord_good { 5.0 } else { 0.0 } + if relief { 15.0 } else { 0.0 } + s.econ_mood
                    - if s.culture != people { 12.0 } else { 0.0 } - if bound { crate::disease::LAW_MOOD * crate::disease::want_of_hands(s) } else { 0.0 };
                let b = 10.0 + 3.0 * s.trade.min(10.0) - 40.0 * s.crime - 40.0 * (tax - 0.25) - if protect { 15.0 } else { 0.0 } + comfort[t];
                let mp = mp + 0.3 * (p - mp);
                s.mood_p = Some(mp);
                s.mood_b += 0.3 * (b - s.mood_b);
                let share = 0.06 + 0.04 * s.port as u8 as f64 + 0.04 * guild as u8 as f64;
                s.burghers += 0.05 * (share - s.burghers);
                if s.rising.is_some_and(|ry| y - ry > 30) { s.rising = None; }
                if mp < -15.0 && s.rising.is_none() && s.pop > 200.0 && self.rng.random() < 0.05 * (-mp - 15.0) / 20.0 {
                    self.rise(k, t);
                }
            }
        }
    }

    fn rise(&mut self, k: usize, t: usize) {
        let age = 25 + self.rng.integers(0, 20);
        let leader = self.make_character(k, self.year - age, None, NONE, NONE, NONE);
        self.chars[leader].home = t;
        let brave = crate::tables::PERSONALITY.iter().position(|p| *p == "brave").unwrap();
        if !self.chars[leader].personality.contains(&brave) { self.chars[leader].personality.push(brave); }
        let s = &self.towns[t];
        let why = if s.famine > 0.05 { "bread" } else if s.sick_now > 0.05 { "the plague" }
            else if self.realms[k].tax_now > 0.3 { "the taxes" } else if self.chars[self.realms[k].ruler].tyranny >= 50.0 { "the tyrant" }
            else if self.realms[k].labour_law > 0 && crate::disease::want_of_hands(s) > crate::disease::LAW_END { "the labour laws" }
            else { "their lord" };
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
        self.raise_rebels(k, t, leader, why);
        let text = format!("**A rising.** The peasants of {} rise against {} over {why}, led by {}.",
                           self.towns[t].name, self.realms[k].name, self.chars[leader].name);
        let minor = self.towns[t].pop < 1500.0;
        self.say("people", text, minor);
    }
}
