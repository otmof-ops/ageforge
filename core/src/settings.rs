//! What a player may set when a world is founded (`WorldSettings`), and the part of it that goes on holding for the
//! whole life of the world (`Limits`, kept in `State` and so in the snapshot).
//!
//! The defaults are the world as it has always been founded: `State::new_world` is `State::new_world_with` under
//! `WorldSettings::default()` and grows the same world, draw for draw and to the last bit: a share of a hundred
//! multiplies by exactly one (`share`), and a count of nought is left as the seed drew it. Shares are whole parts of
//! a hundred, so a record never holds a fraction. Away from the defaults a setting scales a number beside a draw
//! wherever it can, so the same draws are made; a few settings change how many are made (how many landmasses and
//! island chains, how many towns a realm starts with, how many monsters there may be, a realm refused by the cap),
//! and from there the world's luck falls otherwise, as it would under another seed.
//!
//! A record (`meta.json`) carries only the settings that differ from the defaults (`to_meta`), so a plain world's
//! record carries none. A key this build does not know is refused (`from_meta`), never passed over: a world founded
//! under a setting must not open as another world. `FIELDS` is the one list of what there is to set; the command
//! line and the new-world form are both drawn from it.

use serde_json::{json, Map, Value};

use crate::memory::HORIZON;

/// A dial with a middle: less or milder, as the world has always been, more or harsher.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dial { Low, Normal, High }

const DIALS: [Dial; 3] = [Dial::Low, Dial::Normal, Dial::High];

/// Where the peoples begin: two sharing the greatest land (as always), each on a land of its own, or all on one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Homelands { Shared, Apart, Together }

const HOMELANDS: [Homelands; 3] = [Homelands::Shared, Homelands::Apart, Homelands::Together];

/// Everything a player may set when founding a world. `Default` is the plain world.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorldSettings {
    /// The share of the map that is land, in parts of a hundred.
    pub land_pct: u32,
    /// How many landmasses the land is shaped from; 0 leaves it to the seed (6 to 8).
    pub landmasses: u32,
    /// Chains of isles: none, as the seed draws them, or twice as many.
    pub island_chains: Dial,
    /// Arid (more desert, less forest and swamp), as always, or lush.
    pub rainfall: Dial,
    /// Few hills and mountains, as always, or many.
    pub mountains: Dial,
    /// The seats each people begins with, at most (humans, elves, dwarves, orcs). A people given none is absent.
    pub seats: [u32; 4],
    /// Where the peoples begin.
    pub homelands: Homelands,
    /// The people of each first seat, in parts of a hundred of the usual.
    pub seat_pop_pct: u32,
    /// The towns each realm begins with, at most; 0 leaves it to the land and the seat's numbers, as always.
    pub towns: u32,
    /// How rich the land is in what can be dug, cut and gathered.
    pub resources_pct: u32,
    /// How many ruins of older ages lie about.
    pub ruins_pct: u32,
    /// The strength of the ley lines and the pools of mana.
    pub magic_pct: u32,
    /// The herds the wilds begin with.
    pub wildlife_pct: u32,
    /// The most realms the world may hold at once; 0 for no limit.
    pub max_realms: u32,
    /// How readily monsters other than dragons appear, and how many the wilds hold.
    pub monsters_pct: u32,
    /// The same for dragons.
    pub dragons_pct: u32,
    /// Mild, as always, or harsh: how hard the harvests swing and how often a mountain veils the sun.
    pub weather: Dial,
    /// How long the dead are remembered, in years; 0 for a world that forgets nothing.
    pub memory_years: i64,
}

impl Default for WorldSettings {
    fn default() -> Self {
        WorldSettings { land_pct: 33, landmasses: 0, island_chains: Dial::Normal, rainfall: Dial::Normal, mountains: Dial::Normal, seats: [8; 4],
                        homelands: Homelands::Shared, seat_pop_pct: 100, towns: 0, resources_pct: 100, ruins_pct: 100, magic_pct: 100,
                        wildlife_pct: 100, max_realms: 0, monsters_pct: 100, dragons_pct: 100, weather: Dial::Normal, memory_years: HORIZON }
    }
}

/// What goes on holding after the founding, for the whole life of the world. It is part of `State`, so a snapshot
/// carries it and a world read back from one is held to it without its record being read again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    /// The most realms the world may hold at once; 0 for no limit. A world founded with more keeps them.
    pub max_realms: u32,
    /// The chance of a monster that is not a dragon appearing and the number the wilds hold, in parts of a hundred.
    pub monsters_pct: u32,
    /// The same for dragons.
    pub dragons_pct: u32,
    /// The chance of a calamity rising.
    pub calamity_pct: u32,
    /// The chance of a mountain veiling the sun in a year.
    pub eruption_pct: u32,
    /// How hard the year's warmth and rain swing.
    pub weather_pct: u32,
}

impl Default for Limits {
    fn default() -> Self { Limits { max_realms: 0, monsters_pct: 100, dragons_pct: 100, calamity_pct: 100, eruption_pct: 100, weather_pct: 100 } }
}

/// So many parts of a hundred, as a number to multiply by: exactly 1.0 at a hundred, so the plain world is untouched.
pub fn share(pct: u32) -> f64 { pct as f64 / 100.0 }

/// What kind of value a setting holds, and what it may be.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A whole number from `min` to `max`. Where 0 stands for something outside that range, `zero` is what it means
    /// ("no limit"); `unit` is written after the number ("%").
    Whole { min: i64, max: i64, zero: Option<&'static str>, unit: &'static str },
    /// One of three words.
    Words([&'static str; 3]),
    /// Four whole numbers from 0 to `max`, one for each people, not all of them 0.
    Peoples { max: i64 },
}

/// The settings that only shape the land a seed grows. A world founded on a land of its own takes none of them.
pub const SHAPING: [&str; 5] = ["land_pct", "landmasses", "island_chains", "rainfall", "mountains"];

/// Those of `SHAPING` that also change how many draws the shaping of a seed's land takes. A land grown under one of
/// them and given back as it was written is the same land and founds another world: a world on a land of its own is
/// founded without them, so the draws after the land fall differently. The other three shape the land and take no
/// draw, and a land grown under them founds the world it was grown in.
pub const SHAPING_DRAWS: [&str; 2] = ["landmasses", "island_chains"];

/// A setting as the record, the command line and the new-world form know it.
pub struct Field {
    /// Its key in a record's `settings`, and in `--set KEY=VALUE`.
    pub key: &'static str,
    /// What the player reads beside it.
    pub label: &'static str,
    /// The heading it stands under (one of `GROUPS`).
    pub group: &'static str,
    pub kind: Kind,
    /// True for a setting that goes on acting after the founding.
    pub whole_life: bool,
}

/// The headings the settings stand under, in order.
pub const GROUPS: [&str; 5] = ["World", "Peoples", "Realms and towns", "Wildlife and magic", "Limits, for the whole life of the world"];

const fn whole(key: &'static str, label: &'static str, group: usize, min: i64, max: i64, zero: Option<&'static str>, unit: &'static str) -> Field {
    Field { key, label, group: GROUPS[group], kind: Kind::Whole { min, max, zero, unit }, whole_life: group == 4 }
}
const fn words(key: &'static str, label: &'static str, group: usize, w: [&'static str; 3]) -> Field {
    Field { key, label, group: GROUPS[group], kind: Kind::Words(w), whole_life: group == 4 }
}

/// Every setting, in the order of `WorldSettings` and of the form.
pub const FIELDS: [Field; 18] = [
    whole("land_pct", "Land (share of the map)", 0, 15, 60, None, "%"),
    whole("landmasses", "Landmasses", 0, 1, 16, Some("random"), ""),
    words("island_chains", "Island chains", 0, ["none", "normal", "many"]),
    words("rainfall", "Rainfall", 0, ["arid", "normal", "lush"]),
    words("mountains", "Hills and mountains", 0, ["few", "normal", "many"]),
    Field { key: "seats", label: "Starting realms, at most (humans, elves, dwarves, orcs)", group: GROUPS[1], kind: Kind::Peoples { max: 16 }, whole_life: false },
    words("homelands", "Homelands", 1, ["shared", "apart", "together"]),
    whole("seat_pop_pct", "Starting population", 2, 25, 400, None, "%"),
    whole("towns", "Starting towns in each realm, at most", 2, 1, 32, Some("as the land allows"), ""),
    whole("resources_pct", "Resources", 3, 0, 300, None, "%"),
    whole("ruins_pct", "Ruins", 3, 0, 400, None, "%"),
    whole("magic_pct", "Magic in the land", 3, 25, 300, None, "%"),
    whole("wildlife_pct", "Wildlife at the start", 3, 25, 150, None, "%"),
    whole("max_realms", "Most realms at once", 4, 2, 500, Some("no limit"), ""),
    whole("monsters_pct", "Monsters", 4, 0, 300, None, "%"),
    whole("dragons_pct", "Dragons", 4, 0, 300, None, "%"),
    words("weather", "Weather", 4, ["mild", "normal", "harsh"]),
    whole("memory_years", "Years the chronicle remembers", 4, 200, 10_000, Some("everything"), ""),
];

/// The setting called `key`, if there is one.
pub fn field(key: &str) -> Option<&'static Field> { FIELDS.iter().find(|f| f.key == key) }

/// The most characters of what was given that a refusal says back.
const SAID_BACK: usize = 60;

/// What was given for a setting, as a refusal says it back. It may come from a file someone else wrote, and it is
/// printed: a control character, which a terminal would obey, is shown as its escape, and a long value is cut short.
pub fn given(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars().take(SAID_BACK) { if c.is_control() { out.extend(c.escape_default()); } else { out.push(c); } }
    if text.chars().nth(SAID_BACK).is_some() { out.push_str("..."); }
    out
}

/// The presets: the name the command line takes, and the name the form shows.
pub const PRESETS: [(&str, &str); 8] = [
    ("standard", "Standard"), ("crowded", "Crowded"), ("sparse", "Sparse"), ("many-small-realms", "Many small realms"),
    ("few-great-realms", "Few great realms"), ("archipelago", "Archipelago"), ("one-great-land", "One great land"), ("wild-and-magical", "Wild and magical"),
];

/// The settings of a preset, by either of its names. A world's record holds the values, never the name, so a preset
/// that is changed later cannot change a world already founded under it.
pub fn preset(name: &str) -> Option<WorldSettings> {
    let i = PRESETS.iter().position(|p| p.0.eq_ignore_ascii_case(name) || p.1.eq_ignore_ascii_case(name))?;
    let d = WorldSettings::default();
    Some(match i {
        0 => d,
        1 => WorldSettings { seats: [12; 4], seat_pop_pct: 150, towns: 12, land_pct: 38, ..d },
        2 => WorldSettings { seats: [2; 4], seat_pop_pct: 60, towns: 2, land_pct: 28, ruins_pct: 200, monsters_pct: 150, ..d },
        3 => WorldSettings { seats: [16; 4], seat_pop_pct: 50, towns: 2, ..d },
        4 => WorldSettings { seats: [1; 4], seat_pop_pct: 300, towns: 24, max_realms: 12, ..d },
        5 => WorldSettings { land_pct: 25, landmasses: 14, island_chains: Dial::High, homelands: Homelands::Apart, ..d },
        6 => WorldSettings { landmasses: 2, land_pct: 45, homelands: Homelands::Together, ..d },
        _ => WorldSettings { magic_pct: 200, monsters_pct: 200, dragons_pct: 200, ruins_pct: 200, ..d },
    })
}

impl WorldSettings {
    /// A whole-number setting, by its key.
    fn number(&self, key: &str) -> Option<i64> {
        Some(match key {
            "land_pct" => self.land_pct as i64, "landmasses" => self.landmasses as i64, "seat_pop_pct" => self.seat_pop_pct as i64,
            "towns" => self.towns as i64, "resources_pct" => self.resources_pct as i64, "ruins_pct" => self.ruins_pct as i64,
            "magic_pct" => self.magic_pct as i64, "wildlife_pct" => self.wildlife_pct as i64, "max_realms" => self.max_realms as i64,
            "monsters_pct" => self.monsters_pct as i64, "dragons_pct" => self.dragons_pct as i64, "memory_years" => self.memory_years,
            _ => return None,
        })
    }

    /// Which of its three words a word setting stands at.
    fn word(&self, key: &str) -> Option<usize> {
        Some(match key {
            "island_chains" => self.island_chains as usize, "rainfall" => self.rainfall as usize, "mountains" => self.mountains as usize,
            "weather" => self.weather as usize, "homelands" => self.homelands as usize,
            _ => return None,
        })
    }

    /// The setting `key` as a record holds it: a number, a word, or four numbers. None when there is no such setting.
    pub fn get(&self, key: &str) -> Option<Value> {
        match field(key)?.kind {
            Kind::Whole { .. } => self.number(key).map(|n| json!(n)),
            Kind::Words(w) => self.word(key).map(|i| json!(w[i])),
            Kind::Peoples { .. } => Some(json!(self.seats)),
        }
    }

    /// Set `key` from a record's value. Refused, with the reason: a key there is no setting of, a value of the wrong
    /// kind, a value outside what the setting may be.
    pub fn set(&mut self, key: &str, v: &Value) -> Result<(), String> {
        let Some(f) = field(key) else { return Err(format!("there is no setting called {}", given(key))) };
        // what was given is said back through `given`; the key is one of `FIELDS` from here on
        let v_said = || given(&v.to_string());
        match f.kind {
            Kind::Whole { min, max, zero, unit } => {
                let Some(n) = v.as_i64() else { return Err(format!("{key} is a whole number, not {}", v_said())) };
                if !((min..=max).contains(&n) || (n == 0 && zero.is_some())) {
                    let or = zero.map(|z| format!(", or 0 for {z}")).unwrap_or_default();
                    return Err(format!("{key} is from {min}{unit} to {max}{unit}{or}, not {n}"));
                }
                // within its range, so it fits the field
                let u = n as u32;
                match key {
                    "land_pct" => self.land_pct = u, "landmasses" => self.landmasses = u, "seat_pop_pct" => self.seat_pop_pct = u, "towns" => self.towns = u,
                    "resources_pct" => self.resources_pct = u, "ruins_pct" => self.ruins_pct = u, "magic_pct" => self.magic_pct = u,
                    "wildlife_pct" => self.wildlife_pct = u, "max_realms" => self.max_realms = u, "monsters_pct" => self.monsters_pct = u,
                    "dragons_pct" => self.dragons_pct = u, _ => self.memory_years = n,
                }
            }
            Kind::Words(w) => {
                let Some(i) = v.as_str().and_then(|s| w.iter().position(|x| *x == s)) else { return Err(format!("{key} is one of {}, not {}", w.join(", "), v_said())) };
                match key {
                    "island_chains" => self.island_chains = DIALS[i], "rainfall" => self.rainfall = DIALS[i], "mountains" => self.mountains = DIALS[i],
                    "weather" => self.weather = DIALS[i], _ => self.homelands = HOMELANDS[i],
                }
            }
            Kind::Peoples { max } => {
                // four of them, before any is looked at: a list of any length is not gone through to be refused
                let four = v.as_array().filter(|a| a.len() == 4).map(|a| a.iter().filter_map(|x| x.as_i64()).collect::<Vec<i64>>()).filter(|ns| ns.len() == 4);
                let Some(ns) = four else { return Err(format!("{key} is four whole numbers, one for each people (humans, elves, dwarves, orcs), not {}", v_said())) };
                if ns.iter().any(|n| !(0..=max).contains(n)) { return Err(format!("{key} is from 0 to {max} for each people, not {}", v_said())); }
                if ns.iter().all(|&n| n == 0) { return Err(format!("{key} leaves no people a seat: at least one of the four must be more than 0")); }
                for (seat, n) in self.seats.iter_mut().zip(ns) { *seat = n as u32; }
            }
        }
        Ok(())
    }

    /// Set `key` from what a player typed: a number (with or without its %), the word for nought ("random", "no
    /// limit"), one of the setting's three words, or four numbers with commas between.
    pub fn set_text(&mut self, key: &str, text: &str) -> Result<(), String> {
        let Some(f) = field(key) else { return Err(format!("there is no setting called {}", given(key))) };
        let t = text.trim();
        if t.is_empty() { return Err(format!("{key} was given no value")); }
        let v = match f.kind {
            Kind::Whole { zero, .. } if zero.is_some_and(|z| z.eq_ignore_ascii_case(t)) => json!(0),
            Kind::Whole { .. } => json!(t.trim_end_matches('%').trim_end().parse::<i64>().map_err(|_| format!("{key} is a whole number, not {}", given(t)))?),
            Kind::Words(_) => json!(t.to_ascii_lowercase()),
            Kind::Peoples { .. } => {
                // four numbers and three commas are a few characters: a longer text is not gone through to be refused
                let ns: Result<Vec<i64>, ()> = if t.len() > SAID_BACK { Err(()) } else { t.split(',').map(|x| x.trim().parse::<i64>().map_err(|_| ())).collect() };
                json!(ns.map_err(|_| format!("{key} is four whole numbers with commas between (humans, elves, dwarves, orcs), not {}", given(t)))?)
            }
        };
        self.set(key, &v)
    }

    /// The setting `key` as a player reads it: "45%", "random", "lush", "12, 12, 0, 12". Empty when there is no such setting.
    pub fn text(&self, key: &str) -> String {
        let Some(f) = field(key) else { return String::new() };
        match f.kind {
            Kind::Whole { zero, unit, .. } => match (self.number(key).unwrap_or(0), zero) { (0, Some(z)) => z.to_string(), (n, _) => format!("{n}{unit}") },
            Kind::Words(w) => w[self.word(key).unwrap_or(1)].to_string(),
            Kind::Peoples { .. } => self.seats.iter().map(|n| n.to_string()).collect::<Vec<_>>().join(", "),
        }
    }

    /// Every setting within what it may be: what `set` checks one at a time, for settings made in code.
    pub fn check(&self) -> Result<(), String> {
        let mut probe = self.clone();
        for f in &FIELDS { if let Some(v) = self.get(f.key) { probe.set(f.key, &v)?; } }
        Ok(())
    }

    /// The keys of the settings that differ from the plain world's, in the order of `FIELDS`.
    pub fn differing(&self) -> Vec<&'static str> {
        let plain = WorldSettings::default();
        FIELDS.iter().filter(|f| self.get(f.key) != plain.get(f.key)).map(|f| f.key).collect()
    }

    /// The settings that differ from the plain world's, as a record holds them; None for the plain world.
    pub fn to_meta(&self) -> Option<Value> {
        let m: Map<String, Value> = self.differing().into_iter().filter_map(|k| Some((k.to_string(), self.get(k)?))).collect();
        (!m.is_empty()).then_some(Value::Object(m))
    }

    /// The settings a record holds: nothing at all for the plain world. A setting this build does not know is
    /// refused, because the world it was founded under is not one this build can found again.
    pub fn from_meta(v: &Value) -> Result<WorldSettings, String> {
        let mut s = WorldSettings::default();
        match v {
            Value::Null => {}
            Value::Object(m) => {
                for (k, x) in m {
                    if field(k).is_none() { return Err(format!("it was founded under a setting this build does not know ({})", given(k))); }
                    s.set(k, x)?;
                }
            }
            other => return Err(format!("its settings are not a list of settings ({})", given(&other.to_string()))),
        }
        Ok(s)
    }

    /// These settings for a world founded on a land of its own: the ones that only shape the land a seed grows
    /// (`SHAPING`) put back to the plain world's, and the keys of those that were. On a given land they would shape
    /// nothing and still move the dice, so a world on a land of its own is never founded under them.
    pub fn on_given_land(&self) -> (WorldSettings, Vec<&'static str>) {
        let plain = WorldSettings::default();
        let mut kept = self.clone();
        let mut dropped = vec![];
        for k in SHAPING {
            if self.get(k) == plain.get(k) { continue; }
            if let Some(v) = plain.get(k) { if kept.set(k, &v).is_ok() { dropped.push(k); } }
        }
        (kept, dropped)
    }

    /// The differing settings in words, one to a line's worth: "Land (share of the map): 45%".
    pub fn told(&self) -> Vec<String> {
        self.differing().into_iter().filter_map(|k| field(k).map(|f| format!("{}: {}", f.label, self.text(k)))).collect()
    }

    /// The part of the settings that goes on holding after the founding.
    pub fn limits(&self) -> Limits {
        let (eruption_pct, weather_pct) = match self.weather { Dial::Low => (50, 70), Dial::Normal => (100, 100), Dial::High => (200, 140) };
        Limits { max_realms: self.max_realms, monsters_pct: self.monsters_pct, dragons_pct: self.dragons_pct, calamity_pct: self.monsters_pct, eruption_pct, weather_pct }
    }
}
