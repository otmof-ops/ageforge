//! The spellbook: the world's catalogue of spells, who knows which, what casting costs, and what each working does.
//!
//! **The catalogue** is fixed, as a world's laws are: built once from `EFFECTS` (what a spell can do, the tiers it
//! appears at, the schools that hold it and what it is cast on) crossed with the six schools and their elements, and
//! named in each school's own words. It holds some two thousand spells from cantrips to the tenth circle, and the
//! workings beyond the circles. The names are this world's own.
//!
//! **Who knows what.** A caster knows the spells of their schools up to their own circle, as many as their level and
//! talent allow (`known_cap`): the strongest of each kind first, so a great caster knows the summit of every working
//! their school holds before its lesser forms. A played caster can learn more (`learn`).
//!
//! **Mana.** A year's casting is paid from a pool set by level, talent and circle (`mana_max`); a spell's cost grows
//! with the square of its tier, and each enhancement multiplies it. Workings beyond the circles are not paid in mana
//! but in years of the caster's own life, and come again only after `SUPER_YEARS`.
//!
//! **What it does.** Every effect lands where the world keeps the thing it changes: a person's life and wounds, their
//! memories and opinions, a town's walls, soil, food and sickness, a realm's wars, a monster's strength and sleep, the
//! dead. What lasts (a ward, a boon, a bane, a doom) is a `Mark`, read where it matters (`spell_mult` in a fight,
//! `seen_mult` in the dark, `marked_town` in a raid) and kept until it runs out (`spells_year`). A world where no one
//! has cast holds no marks and runs exactly as before.

use std::collections::HashMap;
use std::sync::OnceLock;

use serde_json::{json, Map, Value};

use crate::fates::odds;
use crate::people::*;
use crate::state::State;
use crate::tables::*;

/// The tier of the workings beyond the circles.
pub const BEYOND: u8 = 11;
/// How many years a caster waits between workings beyond the circles.
pub const SUPER_YEARS: i64 = 7;

/// A spell of the catalogue.
#[derive(Clone, Debug)]
pub struct Spell {
    pub id: usize,
    pub name: String,
    pub tier: u8,
    pub school: u8,
    pub effect: &'static str,
    pub element: &'static str,
    /// How hard it bites or how far it reaches, against others of its effect: 1 for the plain form.
    pub power: f64,
}

/// What a spell is cast on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum On { Foe, Ally, Caster, Town, Beast, Dead, Thing, Realm, World }

/// The effects: (id, lowest tier, highest tier, cast on, the schools that hold it (bits of `SCHOOLS`), in words).
pub const EFFECTS: [(&str, u8, u8, On, u8, &str); 86] = [
    ("strike", 0, 10, On::Foe, 0b111111, "harm one foe, person or beast"),
    ("burst", 3, 10, On::Foe, 0b111111, "harm a foe and all who stand with them"),
    ("cataclysm", 8, 11, On::Town, 0b111111, "lay waste to a town"),
    ("death", 5, 10, On::Foe, 0b010011, "slay outright, if the foe cannot withstand it"),
    ("doom", 6, 10, On::Foe, 0b110000, "lay a death on someone that comes within years, unless lifted"),
    ("drain", 4, 10, On::Foe, 0b010000, "draw the life out of a foe into yourself"),
    ("paralyse", 2, 9, On::Foe, 0b011011, "hold a foe so they cannot act"),
    ("sleep", 1, 7, On::Foe, 0b100101, "cast a foe into sleep"),
    ("fear", 1, 8, On::Foe, 0b110011, "break a foe's nerve"),
    ("charm", 1, 9, On::Foe, 0b100001, "make someone fond of you"),
    ("blind", 2, 7, On::Foe, 0b010011, "take a foe's sight"),
    ("silence", 3, 8, On::Foe, 0b001011, "stop a foe's spells"),
    ("slow", 3, 8, On::Foe, 0b001101, "slow a foe"),
    ("confuse", 2, 7, On::Foe, 0b100001, "cloud a foe's mind"),
    ("petrify", 6, 10, On::Foe, 0b001101, "turn a foe to stone for years"),
    ("madness", 5, 10, On::Foe, 0b110000, "break a mind"),
    ("pestilence", 4, 9, On::Town, 0b010000, "send sickness on a town"),
    ("strengthen", 1, 8, On::Ally, 0b101110, "make someone stronger"),
    ("haste", 3, 9, On::Ally, 0b101001, "quicken someone"),
    ("flight", 3, 8, On::Caster, 0b101001, "take to the air: no sea or wall stops you"),
    ("invisibility", 2, 8, On::Caster, 0b110001, "pass unseen"),
    ("resist", 2, 8, On::Ally, 0b001111, "armour someone against harm"),
    ("deathward", 6, 10, On::Ally, 0b100110, "turn aside one death"),
    ("regenerate", 5, 10, On::Ally, 0b000110, "heal of itself, year by year"),
    ("foresight", 7, 10, On::Ally, 0b100011, "see every blow before it falls"),
    ("shapechange", 5, 10, On::Caster, 0b100101, "take a greater form"),
    ("true_sight", 4, 9, On::Caster, 0b100011, "see through veils, disguises and lies"),
    ("mind_shield", 3, 9, On::Ally, 0b101011, "shut the mind against charm and scrying"),
    ("nondetection", 5, 10, On::Caster, 0b110001, "hide from every scrying"),
    ("mend", 0, 8, On::Ally, 0b100110, "close wounds"),
    ("restore", 4, 10, On::Ally, 0b100110, "make whole in body and mind"),
    ("cure_disease", 3, 9, On::Town, 0b000110, "lift sickness from a town"),
    ("cure_poison", 1, 6, On::Ally, 0b000110, "draw out poison"),
    ("uncurse", 5, 10, On::Town, 0b001110, "break the curses on a land or a house"),
    ("revive", 7, 9, On::Dead, 0b010010, "call back one lately dead, at a cost to them"),
    ("resurrect", 9, 10, On::Dead, 0b000010, "raise one long dead, whole"),
    ("summon_beast", 1, 7, On::Caster, 0b100100, "call a beast to serve you"),
    ("summon_elemental", 3, 9, On::Caster, 0b101101, "call an elemental to serve you"),
    ("summon_angel", 4, 10, On::Caster, 0b000010, "call a servant of the heavens"),
    ("summon_fiend", 5, 10, On::Caster, 0b010001, "call a fiend to serve you"),
    ("summon_dead", 2, 9, On::Caster, 0b010000, "raise the dead to fight for you a while"),
    ("raise_undead", 5, 10, On::Caster, 0b010000, "make a lasting undead servant"),
    ("summon_spirit", 3, 10, On::Caster, 0b100000, "call an ancestral spirit"),
    ("summon_construct", 4, 10, On::Caster, 0b001000, "wake a rune-bound guardian"),
    ("blink", 2, 5, On::Caster, 0b000001, "step out of danger"),
    ("teleport", 5, 9, On::Town, 0b001011, "go at once to a town you name"),
    ("mass_teleport", 7, 10, On::Town, 0b000011, "go at once to a town, with your friends"),
    ("gate", 9, 11, On::Town, 0b000001, "open a way to any town in the world"),
    ("detect", 0, 4, On::Caster, 0b111111, "sense beasts, ruins and things of power near you"),
    ("scry_person", 4, 9, On::Foe, 0b100011, "see someone from afar: where they are and what they carry"),
    ("scry_place", 3, 8, On::Town, 0b100111, "see a town from afar"),
    ("scry_thing", 5, 9, On::Thing, 0b100011, "learn where a thing lies"),
    ("read_mind", 4, 9, On::Foe, 0b100001, "read what someone thinks and intends"),
    ("divine_future", 7, 10, On::Realm, 0b100010, "foresee what is coming to a realm"),
    ("disguise", 2, 7, On::Caster, 0b100001, "wear another face"),
    ("phantom_host", 5, 9, On::Realm, 0b100001, "send an army of phantoms into your realm's wars"),
    ("veil_town", 7, 10, On::Town, 0b001001, "hide a town from all who would harm it"),
    ("alter_memory", 6, 10, On::Foe, 0b100001, "take from someone their grudges against you"),
    ("dominate", 7, 10, On::Foe, 0b110001, "bind someone's will to yours"),
    ("mass_charm", 8, 11, On::Town, 0b100001, "enthral a whole town"),
    ("wall", 3, 9, On::Town, 0b001101, "raise a wall of force or stone about a town"),
    ("ward", 4, 10, On::Town, 0b001011, "ward a town for years"),
    ("sanctuary", 5, 9, On::Town, 0b000010, "make a town a place no blood may be shed"),
    ("anti_magic", 8, 11, On::Town, 0b001001, "a field where no magic works"),
    ("dispel", 3, 10, On::Foe, 0b001011, "unmake the workings on someone or a town"),
    ("time_stop", 9, 10, On::Caster, 0b000001, "stop time for the next blow you strike"),
    ("accelerate", 8, 11, On::Caster, 0b000001, "pass a year of work in a season"),
    ("rain", 2, 7, On::Town, 0b100110, "call rain on a dry land"),
    ("fertility", 4, 9, On::Town, 0b000110, "make the fields about a town rich"),
    ("blight", 4, 9, On::Town, 0b010100, "blight the fields about a town"),
    ("storm_army", 5, 10, On::Realm, 0b100101, "turn storms on your realm's enemies in the field"),
    ("earthquake", 7, 11, On::Town, 0b001100, "shake a town's walls down"),
    ("meteor", 9, 11, On::Town, 0b000001, "bring fire from the sky on a town"),
    ("create_food", 1, 6, On::Town, 0b000110, "feed a town"),
    ("create_fortress", 8, 11, On::Town, 0b001001, "raise great walls about a town"),
    ("create_item", 6, 10, On::Caster, 0b001001, "make a thing of power"),
    ("polymorph", 6, 10, On::Foe, 0b100101, "turn a foe into a beast for years"),
    ("seal_beast", 7, 11, On::Beast, 0b101011, "seal a beast into a long sleep"),
    ("imprison", 8, 11, On::Foe, 0b001011, "shut someone away for years"),
    ("sending", 2, 6, On::Foe, 0b100011, "send words to someone far off"),
    ("dream", 5, 9, On::Foe, 0b110001, "walk into someone's dreams and haunt them"),
    ("world_renewal", 11, 11, On::Realm, 0b000110, "renew every field and granary of a realm"),
    ("world_aegis", 11, 11, On::Realm, 0b001011, "ward every town of a realm"),
    ("fall_of_stars", 11, 11, On::Realm, 0b000001, "bring the sky down on a realm's towns"),
    ("mass_resurrection", 11, 11, On::Realm, 0b000010, "raise a realm's dead of the last years"),
    ("summon_host", 11, 11, On::Realm, 0b110001, "call a host from beyond into your realm's wars"),
];

/// The elements, each with its words.
const ELEMENTS: [(&str, [&str; 6]); 12] = [
    ("fire", ["Ember", "Cinder", "Pyre", "Kindling", "Forgeflame", "Brand"]),
    ("frost", ["Rime", "Sleet", "Hoarfrost", "Icebound", "Winterlight", "Glacial"]),
    ("storm", ["Squall", "Levin", "Gale", "Thunderhead", "Stormwrack", "Skyfire"]),
    ("acid", ["Caustic", "Galling", "Etching", "Bitterwater", "Corroding", "Dissolving"]),
    ("force", ["Hammering", "Battering", "Unyielding", "Crushing", "Sundering", "Breaking"]),
    ("radiant", ["Dawn", "Candle", "Halo", "Lantern", "Zenith", "Morning"]),
    ("shadow", ["Dusk", "Gloam", "Umbral", "Eclipse", "Veiled", "Midnight"]),
    ("necrotic", ["Withering", "Barrow", "Ashen", "Marrow", "Rotting", "Charnel"]),
    ("mind", ["Whisper", "Dread", "Dreaming", "Mazed", "Thought", "Haunting"]),
    ("thunder", ["Booming", "Drumming", "Clarion", "Quaking", "Roaring", "Bellowing"]),
    ("venom", ["Adder", "Nettle", "Fester", "Wasp", "Nightshade", "Hemlock"]),
    ("stone", ["Flint", "Granite", "Basalt", "Cairn", "Boulder", "Bedrock"]),
];

/// The elements each school works in.
const SCHOOL_ELEMENTS: [&[&str]; 6] = [
    &["fire", "frost", "storm", "acid", "force", "mind"],
    &["radiant", "thunder", "fire", "force"],
    &["storm", "stone", "venom", "frost"],
    &["fire", "force", "stone", "thunder", "frost"],
    &["necrotic", "shadow", "venom", "mind", "frost"],
    &["storm", "thunder", "mind", "shadow", "radiant"],
];

const STRIKE: [&str; 11] = ["Flick", "Dart", "Bolt", "Shaft", "Lance", "Spear", "Javelin", "Ray", "Torrent", "Judgement", "Last Word"];
const BURST: [&str; 8] = ["Burst", "Bloom", "Wave", "Ring", "Storm", "Deluge", "Maelstrom", "Ruin"];
const CATACLYSM: [&str; 4] = ["Fall", "Downpour", "Reckoning", "Ending"];

/// The base words of each effect that is not a harm, by how high in its range a spell stands.
fn base_words(effect: &str) -> &'static [&'static str] {
    match effect {
        "death" => &["Final Breath", "Severing", "Unliving Touch", "Death's Door", "Cutting of the Thread", "End of Days"],
        "doom" => &["Sealed Fate", "Hourglass", "Black Writ", "Appointed Hour", "Last Reckoning"],
        "drain" => &["Leech", "Thirst", "Draw of Life", "Hollowing", "Feast of Years", "Devouring"],
        "paralyse" => &["Stiffen", "Hold", "Bind Limb", "Stillbound", "Frozen Will", "Iron Grip", "Statue's Lock", "Total Hold"],
        "sleep" => &["Drowse", "Slumber", "Lullaby", "Deep Sleep", "Hundred-Year Sleep", "Endless Rest"],
        "fear" => &["Shudder", "Dread", "Terror", "Horror", "Rout", "Abject Terror", "Unmaking Fear"],
        "charm" => &["Fond Word", "Charm", "Glamour", "Enthral", "Heart's Leash", "Adoration", "Worship", "Unbreakable Love"],
        "blind" => &["Dazzle", "Blind", "Veil Eyes", "Darkened Sight", "Eternal Night"],
        "silence" => &["Hush", "Silence", "Still Tongue", "Muting", "Severed Voice", "Great Silence"],
        "slow" => &["Drag", "Slow", "Mire", "Lead Limbs", "Crawling Time", "Leaden Age"],
        "confuse" => &["Muddle", "Confusion", "Maze of Mind", "Bewilderment", "Lost Self"],
        "petrify" => &["Stone Skin", "Petrify", "Statue", "Stone Ages", "Eternal Stone"],
        "madness" => &["Unravel", "Madness", "Broken Mind", "Howling Thoughts", "Unmade Reason", "Shattered Self"],
        "pestilence" => &["Fever", "Contagion", "Plague Wind", "Black Breath", "Pestilence", "Great Dying"],
        "strengthen" => &["Vigour", "Might", "Bull's Strength", "Giant's Might", "Titan's Vigour", "Heroic Might", "Unbound Might", "Godlike Strength"],
        "haste" => &["Quickstep", "Haste", "Swiftness", "Lightning Reflexes", "Racing Time", "Timeless Speed", "Blur"],
        "flight" => &["Lift", "Flight", "Wings", "Wind Rider", "Sky Walk", "Eagle's Way"],
        "invisibility" => &["Fade", "Unseen", "Vanish", "Hidden Way", "Greater Vanishing", "Absolute Unseeing", "Shadow Self"],
        "resist" => &["Shield", "Ward Skin", "Iron Hide", "Adamant Skin", "Bulwark", "Unbreakable Ward", "Fortress Self"],
        "deathward" => &["Death's Refusal", "Second Life", "Unwritten End", "Spared Hour", "Life's Anchor"],
        "regenerate" => &["Knitting", "Regrowth", "Renewal", "Undying Flesh", "Endless Mending", "Phoenix Blood"],
        "foresight" => &["Foresight", "Second Sight", "Seer's Eye", "All-Seeing"],
        "shapechange" => &["Beast Form", "Wyrm Form", "Giant Form", "Titan Form", "Elder Form", "Primal Form"],
        "true_sight" => &["Clear Eye", "True Sight", "Piercing Gaze", "Unveiling", "Eye of Truth", "All-Piercing Sight"],
        "mind_shield" => &["Closed Mind", "Mind Ward", "Iron Will", "Mind Fortress", "Sealed Thought", "Inviolate Mind", "Locked Soul"],
        "nondetection" => &["Blur Trail", "Nondetection", "No Shadow", "Unscryable", "Forgotten Name", "Unfound"],
        "mend" => &["Soothe", "Mend", "Knit Flesh", "Healing", "Greater Healing", "Restoring Hand", "Full Mending", "Wholeness", "Perfect Mending"],
        "restore" => &["Restoration", "Wholeness of Body", "Clear Mind", "Greater Restoration", "Renewing", "Complete Renewal", "Utter Restoration"],
        "cure_disease" => &["Cleanse", "Cure Disease", "Purge Fever", "Healing Breath", "End of Plague", "Pure Air", "Great Cleansing"],
        "cure_poison" => &["Purge Venom", "Neutralize", "Cleansed Blood", "Antivenom", "Pure Blood", "Untainting"],
        "uncurse" => &["Lift Curse", "Break Hex", "Unbinding", "Clean Slate", "Breaking of Bonds", "Great Unbinding"],
        "revive" => &["Call Back", "Raise", "Return"],
        "resurrect" => &["Resurrection", "True Return"],
        "summon_beast" => &["Call Hound", "Call Wolf", "Call Bear", "Call Great Cat", "Call Wyvern", "Call Roc", "Call Behemoth"],
        "summon_elemental" => &["Call Mote", "Lesser Elemental", "Elemental", "Greater Elemental", "Elder Elemental", "Primal Elemental", "Elemental Lord"],
        "summon_angel" => &["Call Herald", "Call Watcher", "Call Seraph", "Call Throne", "Call Dominion", "Call Archon", "Call Host-Captain"],
        "summon_fiend" => &["Call Imp", "Call Fiend", "Call Hellhound", "Call Pit-Lord", "Call Fiend-Prince", "Call Abyssal Duke"],
        "summon_dead" => &["Raise Bones", "Skeletal Band", "Grave Guard", "Barrow Knights", "Death Legion", "Army of Graves", "Host of the Fallen", "Endless Dead"],
        "raise_undead" => &["Bound Corpse", "Grave Knight", "Death Captain", "Lich-Thrall", "Bone Colossus", "Dread Lord"],
        "summon_spirit" => &["Call Ancestor", "Spirit Guide", "Spirit Warrior", "Elder Spirit", "Spirit King", "Spirit Host", "Ancestral Titan", "First Father"],
        "summon_construct" => &["Wake Warden", "Iron Sentinel", "Stone Keeper", "Rune Colossus", "Forge Titan", "Mountain Guard", "World-Anvil Guard"],
        "blink" => &["Blink", "Step Away", "Slip", "Vanishing Step"],
        "teleport" => &["Waystep", "Teleport", "Long Step", "Far Walk", "Greater Teleport"],
        "mass_teleport" => &["Company Walk", "Mass Teleport", "Host's Road", "Army Step"],
        "gate" => &["Gate", "World Door", "Gate of Ways"],
        "detect" => &["Sense Magic", "Detect", "Hunter's Sense", "Wide Sense", "Far Sense"],
        "scry_person" => &["Far Glance", "Scrying", "Greater Scrying", "All-Seeing Eye", "True Scrying", "Unhindered Sight"],
        "scry_place" => &["Window", "Clairvoyance", "Far Window", "Bird's Eye", "Greater Clairvoyance", "Eye Over All"],
        "scry_thing" => &["Seek Thing", "Locate", "Finder's Thread", "Greater Locating", "Thread of Fate"],
        "read_mind" => &["Surface Thoughts", "Read Mind", "Deep Reading", "Open Book", "Soul Reading", "Naked Mind"],
        "divine_future" => &["Augury", "Divination", "Prophecy", "Sight of Ages"],
        "disguise" => &["Borrowed Face", "Disguise", "Mask of Other", "Seeming", "Perfect Seeming", "Thousand Faces"],
        "phantom_host" => &["Phantom Company", "Phantom Host", "Mirage Legion", "Army of Dreams", "Endless Phantoms"],
        "veil_town" => &["Veil", "Hidden Town", "Unseen Walls", "Forgotten Place"],
        "alter_memory" => &["Forgetting", "Altered Memory", "Rewritten Past", "Clean Mind", "Unremembering"],
        "dominate" => &["Command", "Dominate", "Bound Will", "Puppet Strings"],
        "mass_charm" => &["Beloved", "Adored", "Worshipped", "Ruler of Hearts"],
        "wall" => &["Wall of Thorns", "Wall of Force", "Wall of Stone", "Wall of Iron", "Bastion", "Great Wall", "Wall of Ages"],
        "ward" => &["Ward", "Greater Ward", "Abiding Ward", "Ward of Years", "Unbroken Ward", "Ward of Ages", "Eternal Ward"],
        "sanctuary" => &["Sanctuary", "Holy Ground", "Peace of the Gods", "Inviolate Ground", "Eternal Peace"],
        "anti_magic" => &["Null Field", "Dead Ground", "Silence of Magic", "World's Deafness"],
        "dispel" => &["Undo", "Dispel", "Unweave", "Greater Dispel", "Unmaking", "Utter Dispelling", "Great Unweaving", "Clean World"],
        "time_stop" => &["Still Moment", "Time Stopped"],
        "accelerate" => &["Quick Seasons", "Swift Years", "Folded Year", "Hours Without End"],
        "rain" => &["Drizzle", "Rain", "Rains of Plenty", "Monsoon", "Flood of Plenty", "Endless Rain"],
        "fertility" => &["Green Fields", "Fruitful Land", "Bounty", "Golden Harvest", "Land of Plenty", "Eden"],
        "blight" => &["Mildew", "Blight", "Rot of Fields", "Barren Earth", "Salted Land", "Dead Land"],
        "storm_army" => &["Squall on the Field", "Storm Host", "Wrath of Skies", "Tempest on the March", "Storm of Ages", "Skies Unleashed"],
        "earthquake" => &["Tremor", "Earthquake", "Ground Split", "World Shaker", "Mountain Fall"],
        "meteor" => &["Falling Star", "Starfall", "Sky Hammer"],
        "create_food" => &["Bread", "Feast", "Table of Plenty", "Granary", "Bottomless Store", "Endless Feast"],
        "create_fortress" => &["Raise Keep", "Instant Fortress", "Citadel", "Mountain Hold"],
        "create_item" => &["Make Wonder", "Forge of Will", "Artificer's Dream", "Wondrous Making", "Thing of Legend"],
        "polymorph" => &["Beastbane", "Polymorph", "Greater Change", "Unmaking of Shape", "Eternal Change"],
        "seal_beast" => &["Bind Beast", "Seal", "Long Sleep", "Sealed in Ages", "Eternal Seal"],
        "imprison" => &["Bindings", "Prison", "Sealed Cell", "Imprisonment"],
        "sending" => &["Whisper Afar", "Sending", "Message", "Voice in the Head", "Far Speech"],
        "dream" => &["Dream", "Nightmare", "Dream Walk", "Haunting", "Dream Prison"],
        "world_renewal" => &["Renewal of the World"],
        "world_aegis" => &["Aegis of Realms"],
        "fall_of_stars" => &["Fall of Stars"],
        "mass_resurrection" => &["Rising of the Fallen"],
        "summon_host" => &["Host from Beyond"],
        _ => &["Working"],
    }
}

/// How a school names a spell: its own way of speaking of magic.
fn school_name(school: u8, base: &str, q: &str) -> String {
    let b = if q.is_empty() { base.to_string() } else { format!("{q} {base}") };
    match school {
        0 => b,
        1 => format!("{b} of Grace"),
        2 => format!("{b} of the Grove"),
        3 => format!("Rune of {b}"),
        4 => format!("{b} of the Barrow"),
        _ => format!("{b} of the Ancestors"),
    }
}

fn harm_name(school: u8, word: &str, form: &str) -> String {
    match school {
        0 => format!("{word} {form}"),
        1 => format!("{form} of the {word}"),
        2 => format!("Wild {word} {form}"),
        3 => format!("Rune of the {word} {form}"),
        4 => format!("Grave {word} {form}"),
        _ => format!("Ancestral {word} {form}"),
    }
}

// Named spells from the world of YGGDRASIL, added to the catalogue alongside the procedural ones.
// (name, tier, school, effect, element, power)
const YGGDRASIL_SPELLS: [(&str, u8, u8, &str, &str, f64); 130] = [
    // ---- Ainz Ooal Gown ----
    ("Grasp Heart", 9, 4, "death", "necrotic", 2.0),
    ("Reality Slash", 10, 0, "strike", "force", 3.0),
    ("The Goal of All Life is Death", 11, 4, "death", "necrotic", 5.0),
    ("Fallen Down", 11, 0, "cataclysm", "radiant", 4.0),
    ("Ia Shub-Niggurath", 11, 4, "summon_dead", "necrotic", 5.0),
    ("Wish Upon a Star", 11, 0, "create_item", "force", 5.0),
    ("Pantheon", 11, 4, "summon_dead", "shadow", 4.0),
    ("Thousand Bone Lance", 7, 4, "strike", "necrotic", 1.5),
    ("Cry of the Banshee", 8, 4, "fear", "necrotic", 2.0),
    ("Touch of Undeath", 6, 4, "drain", "necrotic", 1.5),
    ("Negative Burst", 7, 4, "burst", "necrotic", 1.5),
    ("Black Hole", 10, 0, "burst", "force", 3.0),
    ("Body of Effulgent Beryl", 10, 3, "resist", "stone", 2.5),
    ("Perfect Warrior", 9, 0, "strengthen", "force", 2.0),
    ("Undeath Army", 7, 4, "summon_dead", "necrotic", 1.5),
    ("Create Undead", 6, 4, "raise_undead", "necrotic", 1.5),
    ("Maximize Magic", 9, 0, "strengthen", "mind", 2.0),
    ("Triplet Magic", 10, 0, "haste", "force", 2.5),
    ("Mist of Super Acid", 10, 0, "burst", "acid", 2.5),
    ("True Death", 9, 4, "death", "necrotic", 2.5),
    ("Control Amnesia", 10, 0, "alter_memory", "mind", 2.5),
    ("Delay Teleportation", 6, 0, "ward", "force", 1.5),
    ("Wall of Skeleton", 5, 4, "wall", "necrotic", 1.0),
    ("Energy Drain", 8, 4, "drain", "necrotic", 2.0),
    ("Vermilion Nova", 9, 0, "burst", "fire", 2.5),
    ("Chain Dragon Lightning", 7, 0, "burst", "storm", 1.8),
    ("Greater Break Item", 5, 3, "dispel", "force", 1.0),
    ("Draconic Power", 8, 0, "strengthen", "force", 1.8),
    ("Create Greater Item", 8, 3, "create_item", "force", 2.0),
    ("Summon Undead", 5, 4, "summon_dead", "necrotic", 1.0),
    ("Paranormal Intuition", 8, 5, "true_sight", "mind", 2.0),
    ("Obsidian Sword", 10, 4, "strike", "shadow", 2.5),
    ("Astral Smite", 8, 1, "strike", "radiant", 2.0),
    ("Despair Aura", 8, 4, "fear", "shadow", 2.0),
    ("Negative Touch", 5, 4, "strike", "necrotic", 1.0),
    // ---- Shalltear Bloodfallen ----
    ("Blood Frenzy", 8, 4, "strengthen", "necrotic", 2.0),
    ("Einherjar", 10, 1, "summon_construct", "radiant", 3.0),
    ("Implosion", 10, 1, "death", "radiant", 3.0),
    ("Purifying Javelin", 7, 1, "strike", "radiant", 1.8),
    ("Animate Dead", 3, 4, "raise_undead", "necrotic", 0.5),
    ("Charm Species", 4, 0, "charm", "mind", 0.8),
    ("Force Sanctuary", 7, 1, "sanctuary", "radiant", 1.5),
    ("Blood Pool", 6, 4, "drain", "necrotic", 1.2),
    ("Brilliant Radiance", 8, 1, "burst", "radiant", 2.0),
    ("Summon Household", 7, 4, "summon_dead", "shadow", 1.5),
    ("Greater Heal", 7, 1, "mend", "radiant", 1.8),
    ("Mass Hold Species", 9, 0, "paralyse", "mind", 2.5),
    // ---- Albedo ----
    ("Walls of Jericho", 10, 1, "ward", "radiant", 3.0),
    ("Aegis", 8, 1, "resist", "radiant", 2.0),
    ("Summon Bicorn", 7, 4, "summon_beast", "shadow", 1.5),
    // ---- Demiurge ----
    ("Hellfire Wall", 8, 4, "wall", "fire", 2.0),
    ("Command Mantra", 9, 4, "dominate", "mind", 2.5),
    ("Aspect of the Devil: Hellfire Mantle", 9, 4, "burst", "fire", 2.5),
    ("Aspect of the Devil: Razor Sharp Claw", 8, 4, "strike", "necrotic", 2.0),
    ("Dimensional Lock", 9, 0, "anti_magic", "force", 2.0),
    ("Flames of Gehenna", 10, 4, "cataclysm", "fire", 3.0),
    ("Greater Domination", 9, 4, "dominate", "mind", 2.5),
    // ---- Cocytus ----
    ("Piercing Icicle", 6, 2, "strike", "frost", 1.5),
    ("Frost Aura", 7, 2, "burst", "frost", 1.5),
    ("Acalanatha Strike", 9, 0, "strike", "force", 2.5),
    ("Kulika Blade", 8, 0, "strike", "frost", 2.0),
    ("Nihil Blade", 10, 0, "strike", "force", 3.0),
    ("Ice Pillar", 5, 2, "wall", "frost", 1.0),
    // ---- Mare Bello Fiore ----
    ("Nature's Shelter", 7, 2, "ward", "stone", 1.5),
    ("Woodland Stride", 5, 2, "teleport", "stone", 1.0),
    ("Quicksand", 6, 2, "paralyse", "stone", 1.2),
    ("Fissure", 9, 2, "cataclysm", "stone", 2.5),
    ("Storm of Thorns", 7, 2, "burst", "venom", 1.5),
    ("Greater Earth Surge", 10, 2, "cataclysm", "stone", 3.0),
    ("Mantle of Chaos", 10, 2, "strengthen", "stone", 2.5),
    // ---- Aura Bella Fiora ----
    ("Breath of the Wild", 7, 2, "charm", "mind", 1.5),
    ("Beast Taming", 6, 2, "dominate", "mind", 1.5),
    ("Pack Leader", 8, 2, "strengthen", "mind", 2.0),
    ("Sky Eye", 5, 2, "scry_place", "mind", 1.0),
    // ---- Sebas Tian ----
    ("Dragon Form", 10, 0, "shapechange", "force", 3.0),
    ("Ki Strike", 7, 0, "strike", "force", 1.8),
    ("Iron Skin", 6, 0, "resist", "force", 1.5),
    ("Healing Hands", 5, 1, "mend", "radiant", 1.0),
    // ---- Pandora's Actor ----
    ("Doppelganger", 10, 0, "shapechange", "mind", 3.0),
    ("Greater Perfect Warrior", 10, 0, "strengthen", "force", 3.0),
    ("Copy Magic", 9, 0, "dispel", "force", 2.0),
    // ---- Narberal Gamma ----
    ("Electrosphere", 6, 0, "burst", "storm", 1.5),
    ("Lightning Strike", 5, 0, "strike", "storm", 1.0),
    ("Crystal Dagger", 4, 0, "strike", "frost", 0.8),
    // ---- Lupusregina Beta ----
    ("Poison Arrow", 4, 2, "strike", "venom", 0.8),
    ("Regeneration Field", 7, 1, "regenerate", "radiant", 1.5),
    // ---- Entoma Vasilissa Zeta ----
    ("Thousand Swarm", 7, 2, "burst", "venom", 1.5),
    ("Talismanic Arrow", 5, 5, "strike", "shadow", 1.0),
    ("Bug Shower", 6, 2, "burst", "venom", 1.2),
    // ---- Solution Epsilon ----
    ("Acid Splash", 3, 0, "strike", "acid", 0.5),
    ("Greater Invisibility", 6, 0, "invisibility", "shadow", 1.5),
    // ---- Yuri Alpha ----
    ("Paralyzing Touch", 5, 4, "paralyse", "necrotic", 1.0),
    ("Death Scythe", 6, 4, "strike", "necrotic", 1.5),
    // ---- Eight Greed Kings ----
    ("World Break", 11, 0, "strike", "force", 5.0),
    ("Continental Slash", 10, 0, "cataclysm", "force", 3.0),
    ("Storm of Conquest", 9, 0, "burst", "storm", 2.5),
    ("Rune of Domination", 10, 3, "dominate", "force", 3.0),
    ("Grand Crucible", 10, 3, "create_item", "fire", 3.0),
    ("Runic Disintegration", 9, 3, "dispel", "force", 2.5),
    ("Soul Forge", 10, 3, "create_item", "force", 3.0),
    ("Bone Tide", 10, 4, "summon_dead", "necrotic", 3.0),
    ("Plague of Ages", 9, 4, "pestilence", "necrotic", 2.5),
    ("Deathless Army", 10, 4, "raise_undead", "necrotic", 3.0),
    ("Wrath of the Heavens", 10, 1, "cataclysm", "radiant", 3.0),
    ("Absolution", 10, 1, "restore", "radiant", 3.0),
    ("Divine Bulwark", 9, 1, "ward", "radiant", 2.5),
    ("Phase Blade", 8, 0, "strike", "shadow", 2.0),
    ("Void Step", 9, 0, "teleport", "shadow", 2.5),
    ("Annihilation", 10, 0, "death", "force", 3.0),
    ("Primal Storm", 10, 2, "cataclysm", "storm", 3.0),
    ("Spirit Covenant", 9, 5, "summon_spirit", "mind", 2.5),
    ("World Tree's Blessing", 10, 2, "fertility", "stone", 3.0),
    ("Breath of Damnation", 9, 4, "burst", "fire", 2.5),
    // ---- Six Great Gods ----
    ("Downfall of Castle and Country", 11, 0, "dominate", "mind", 5.0),
    ("Holy Smite", 8, 1, "strike", "radiant", 2.0),
    ("Resurrection", 9, 1, "resurrect", "radiant", 2.5),
    ("Sacred Barrier", 9, 1, "ward", "radiant", 2.5),
    ("Foundation of Stone", 9, 3, "create_fortress", "stone", 2.5),
    ("Molten Core", 9, 0, "burst", "fire", 2.5),
    ("Tidal Mirror", 8, 0, "scry_person", "mind", 2.0),
    ("Storm Lance", 8, 0, "strike", "storm", 2.0),
    ("Death God's Embrace", 10, 4, "death", "necrotic", 3.0),
    ("Undying Sovereign", 10, 4, "raise_undead", "necrotic", 3.0),
    // ---- New World characters ----
    ("Wild Magic: Soulbreaker Breath", 11, 5, "cataclysm", "radiant", 5.0),
    ("Wild Magic: Temporal Lock", 10, 5, "anti_magic", "mind", 3.0),
    ("Floating Board", 1, 0, "flight", "force", 0.3),
    ("Detect Magic", 2, 0, "detect", "mind", 0.5),
    ("Fireball", 3, 0, "burst", "fire", 0.5),
    ("Fly", 3, 0, "flight", "force", 0.6),
    ("True Resurrection", 10, 1, "resurrect", "radiant", 3.0),
];

/// The world's catalogue of spells, built once.
pub fn catalogue() -> &'static [Spell] {
    static CAT: OnceLock<Vec<Spell>> = OnceLock::new();
    CAT.get_or_init(|| {
        let mut out: Vec<Spell> = vec![];
        let mut seen: std::collections::HashSet<String> = Default::default();
        let mut push = |name: String, tier: u8, school: u8, effect: &'static str, element: &'static str, power: f64, out: &mut Vec<Spell>| {
            let name = if seen.contains(&name) { format!("{name} ({})", TIER_WORDS[(tier as usize).min(10)]) } else { name };
            if !seen.insert(name.clone()) { return; }
            out.push(Spell { id: out.len(), name, tier, school, effect, element, power });
        };
        for &(effect, lo, hi, _, schools, _) in EFFECTS.iter() {
            for school in 0..6u8 {
                if schools & (1 << school) == 0 { continue; }
                match effect {
                    "strike" | "burst" | "cataclysm" => {
                        for &el in SCHOOL_ELEMENTS[school as usize] {
                            let words = ELEMENTS.iter().find(|e| e.0 == el).unwrap().1;
                            for t in lo..=hi {
                                let i = (t - lo) as usize;
                                let form = match effect { "strike" => STRIKE[i.min(10)], "burst" => BURST[i.min(7)], _ => CATACLYSM[i.min(3)] };
                                // two forms a tier for the strikes: a lighter and a heavier
                                let variants: &[(usize, f64)] = if effect == "strike" { &[(0, 1.0), (3, 1.25)] } else { &[(1, 1.0)] };
                                for &(v, p) in variants {
                                    let word = words[(t as usize + v + school as usize) % 6];
                                    push(harm_name(school, word, form), t, school, effect, el, p, &mut out);
                                }
                            }
                        }
                    }
                    _ => {
                        let words = base_words(effect);
                        let span = (hi - lo) as usize + 1;
                        for t in lo..=hi {
                            let i = (t - lo) as usize;
                            let w = (i * words.len()) / span;
                            let base = words[w.min(words.len() - 1)];
                            // the tiers that share a word are told apart by how great they are
                            let same = (lo..=hi).filter(|&u| ((u - lo) as usize * words.len()) / span == w).count();
                            let rank = (lo..t).filter(|&u| ((u - lo) as usize * words.len()) / span == w).count();
                            let q = if same <= 1 { "" } else { ["Lesser", "", "Greater", "Grand"][(rank + if same == 2 { 1 } else { 0 }).min(3)] };
                            let el = SCHOOL_ELEMENTS[school as usize][0];
                            push(school_name(school, base, q), t, school, effect, el, 1.0, &mut out);
                        }
                    }
                }
            }
        }
        for &(name, tier, school, effect, element, power) in &YGGDRASIL_SPELLS {
            let n = name.to_string();
            if !seen.insert(n.clone()) { continue; }
            out.push(Spell { id: out.len(), name: n, tier, school, effect, element, power });
        }
        out
    })
}

/// A spell by its name, the case aside.
pub fn spell_named(name: &str) -> Option<&'static Spell> {
    static BY: OnceLock<HashMap<String, usize>> = OnceLock::new();
    let by = BY.get_or_init(|| catalogue().iter().map(|s| (s.name.to_lowercase(), s.id)).collect());
    let n = name.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase();
    by.get(&n).map(|&i| &catalogue()[i])
}

/// An effect's row in `EFFECTS`.
pub fn effect_of(effect: &str) -> &'static (&'static str, u8, u8, On, u8, &'static str) {
    EFFECTS.iter().find(|e| e.0 == effect).unwrap_or(&EFFECTS[0])
}

/// What a spell's tier is called.
pub fn tier_words(t: u8) -> &'static str { if t >= BEYOND { "beyond the circles" } else { TIER_WORDS[t as usize] } }

/// A spell's cost in mana, before enhancements.
pub fn cost(tier: u8) -> f64 { 1.0 + 1.2 * (tier as f64).powi(2) }

/// The enhancements a caster may lay on a spell, and what each multiplies its cost by.
pub const BOOSTS: [(&str, f64, &str); 6] = [
    ("amplify", 1.5, "half again the power"), ("widen", 1.5, "the nearby towns or companions as well"), ("extend", 1.5, "twice as long"),
    ("silent", 1.3, "cast without sign, so it is not traced to you"), ("twin", 2.0, "a second target as well (`also`)"), ("quicken", 2.0, "takes no time from the year"),
];

/// A working that lasts: a ward on a town, a boon or a bane on a person, a doom.
#[derive(Clone, Debug, PartialEq)]
pub struct Mark {
    /// The effect (`EFFECTS`).
    pub kind: String,
    /// What it lies on: a person (`town` is NONE) or a town (`person` is NONE).
    pub person: usize,
    pub town: usize,
    pub until: i64,
    pub power: f64,
    pub by: usize,
}

const BOONS: [&str; 6] = ["strengthen", "haste", "foresight", "shapechange", "resist", "flight"];
const BANES: [&str; 7] = ["paralyse", "sleep", "fear", "blind", "slow", "confuse", "madness"];
/// Marks that keep a person from acting.
pub const BOUND: [&str; 4] = ["petrify", "polymorph", "imprison", "sleep"];
/// Effects the undead and the mindless are immune to.
const MIND: [&str; 10] = ["sleep", "fear", "charm", "confuse", "madness", "dominate", "alter_memory", "read_mind", "dream", "paralyse"];

impl State {
    // ---------------------------------------------------------------- knowing and paying

    /// The schools person `c` casts in, strongest first.
    pub fn schools_of(&self, c: usize) -> Vec<usize> {
        let mut by: Vec<(u32, usize)> = vec![];
        for &(cls, lv) in &self.chars[c].classes {
            let s = CLASSES[cls].school;
            if s < 0 { continue; }
            match by.iter_mut().find(|x| x.1 == s as usize) { Some(x) => x.0 += lv, None => by.push((lv, s as usize)) }
        }
        by.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
        by.into_iter().map(|x| x.1).collect()
    }

    /// How many spells person `c` can hold in mind: three a level, ten for each measure of talent, more for a genius.
    pub fn known_cap(&self, c: usize) -> usize {
        let ch = &self.chars[c];
        (3 * ch.level as usize + (10.0 * ch.talent) as usize + if ch.has(gene("genius")) { 30 } else { 0 }).max(1)
    }

    /// The spells person `c` knows: of their schools, up to their circle, the strongest of each kind first; and what
    /// they have learnt beyond that.
    pub fn known_spells(&self, c: usize) -> Vec<usize> {
        let tier = self.tier(&self.chars[c]);
        if tier < 0 { return self.hands.get(&c).map(|h| h.learned.iter().map(|&i| i as usize).collect()).unwrap_or_default(); }
        let schools = self.schools_of(c);
        let beyond = tier >= 10 && self.chars[c].custom;
        let mut cands: Vec<(usize, usize)> = vec![]; // (rank within its effect and element, id)
        let mut rank: HashMap<(&str, &str, u8), usize> = HashMap::new();
        let mut pool: Vec<&Spell> = catalogue().iter().filter(|s| schools.contains(&(s.school as usize)) && ((s.tier as i64) <= tier || (s.tier == BEYOND && beyond))).collect();
        pool.sort_by(|a, b| b.tier.cmp(&a.tier).then(b.power.total_cmp(&a.power)).then(a.id.cmp(&b.id)));
        for s in pool {
            let r = rank.entry((s.effect, s.element, s.school)).or_insert(0);
            cands.push((*r, s.id));
            *r += 1;
        }
        cands.sort();
        let mut known: Vec<usize> = cands.into_iter().take(self.known_cap(c)).map(|x| x.1).collect();
        if let Some(h) = self.hands.get(&c) { for &i in &h.learned { if !known.contains(&(i as usize)) { known.push(i as usize); } } }
        known
    }

    pub fn knows(&self, c: usize, id: usize) -> bool { self.known_spells(c).contains(&id) }

    /// A year's mana.
    pub fn mana_max(&self, c: usize) -> f64 {
        let ch = &self.chars[c];
        let tier = self.tier(ch).max(0) as f64;
        10.0 + 2.0 * ch.level as f64 + 8.0 * ch.talent + 12.0 * tier
    }

    /// Mana left this year.
    pub fn mana_left(&self, c: usize) -> f64 {
        let used = match self.hands.get(&c) { Some(h) if h.mana_year == self.year => h.mana_used, _ => 0.0 };
        (self.mana_max(c) - used).max(0.0)
    }

    // ---------------------------------------------------------------- marks

    pub(crate) fn mark(&mut self, kind: &str, person: usize, town: usize, years: i64, power: f64, by: usize) {
        let until = self.year + years.max(1);
        self.spell_marks.retain(|m| !(m.kind == kind && m.person == person && m.town == town));
        self.spell_marks.push(Mark { kind: kind.to_string(), person, town, until, power, by });
    }

    pub fn spell_on(&self, c: usize, kind: &str) -> Option<&Mark> {
        if self.spell_marks.is_empty() { return None; }
        self.spell_marks.iter().find(|m| m.person == c && m.kind == kind && m.until >= self.year)
    }

    pub fn marked_town(&self, t: usize, kind: &str) -> Option<&Mark> {
        if self.spell_marks.is_empty() { return None; }
        self.spell_marks.iter().find(|m| m.town == t && m.kind == kind && m.until >= self.year)
    }

    /// What the workings on person `c` do to their strength in a fight: boons raise it, banes lower it. 1 with none.
    pub fn spell_mult(&self, c: usize) -> f64 {
        if self.spell_marks.is_empty() { return 1.0; }
        let mut m = 1.0;
        for mk in self.spell_marks.iter().filter(|x| x.person == c && x.until >= self.year) {
            if BOONS.contains(&mk.kind.as_str()) { m *= 1.0 + 0.15 * mk.power; }
            if BANES.contains(&mk.kind.as_str()) { m /= 1.0 + 0.25 * mk.power; }
        }
        m
    }

    /// How likely person `c` is to be seen at dark work: invisibility and disguise halve it and more.
    pub fn seen_mult(&self, c: usize) -> f64 {
        if self.spell_marks.is_empty() { return 1.0; }
        let mut m = 1.0;
        if self.spell_on(c, "invisibility").is_some() { m *= 0.35; }
        if self.spell_on(c, "disguise").is_some() { m *= 0.6; }
        m
    }

    /// A death turned aside by a ward against it: true (and the ward spent) if person `c` had one.
    pub fn death_turned(&mut self, c: usize) -> bool {
        if self.spell_marks.is_empty() { return false; }
        let y = self.year;
        let Some(i) = self.spell_marks.iter().position(|m| m.person == c && m.kind == "deathward" && m.until >= y) else { return false };
        self.spell_marks.remove(i);
        let w = self.who(c);
        self.say("magic", format!("A death meant for {w} is turned aside by a ward."), true);
        self.life(c, "lives", "A ward turned aside a death meant for them.".into());
        true
    }

    /// What can keep person `c` from acting this year: stone, a beast's shape, a prison, an enchanted sleep.
    pub fn spell_bound(&self, c: usize) -> Option<&'static str> {
        if self.spell_marks.is_empty() { return None; }
        BOUND.iter().copied().find(|k| self.spell_on(c, k).is_some())
    }

    /// The marks' year: dooms fall, the regenerating heal, the warded towns are guarded, and what has run out ends.
    /// Draws nothing, and does nothing in a world with no marks.
    pub fn spells_year(&mut self) {
        if self.spell_marks.is_empty() { return; }
        let y = self.year;
        let marks = self.spell_marks.clone();
        for m in &marks {
            if m.until < y { continue; }
            match m.kind.as_str() {
                "doom" if m.until == y && m.person != NONE && self.chars[m.person].alive => {
                    let by = if m.by != NONE { self.chars[m.by].name.clone() } else { "a curse".into() };
                    if !self.death_turned(m.person) { self.kill_by(m.person, format!("died of a doom laid by {by}"), false, m.by); }
                }
                "regenerate" if m.person != NONE && self.chars[m.person].alive => { self.chars[m.person].hp = 100.0; }
                _ => {}
            }
        }
        self.spell_marks.retain(|m| m.until >= y && (m.person == NONE || (self.chars.has(m.person) && self.chars[m.person].alive)) && (m.town == NONE || self.towns[m.town].alive));
    }

    /// What the wards, walls and veils on towns add to their guard this year (after the guard is reset).
    pub(crate) fn wards_guard(&mut self) {
        if self.spell_marks.is_empty() { return; }
        let y = self.year;
        for m in &self.spell_marks {
            if m.town == NONE || m.until < y { continue; }
            let g = match m.kind.as_str() { "ward" => 400.0, "wall" => 250.0, "veil_town" => 4000.0, "sanctuary" => 300.0, "world_aegis" => 600.0, _ => 0.0 };
            self.towns[m.town].guard += g * m.power;
        }
    }

    // ---------------------------------------------------------------- casting

    /// Casting by a played person (`acts`): a spell they know, on what it is cast on, with enhancements. Returns what
    /// came of it. Refusals change nothing.
    pub(crate) fn cast(&mut self, c: usize, a: &Map<String, Value>) -> Result<(String, bool), String> {
        let y = self.year;
        let name = a.get("spell").and_then(|v| v.as_str()).ok_or("cast which spell? name it")?;
        let sp = spell_named(name).ok_or_else(|| format!("there is no spell called {name}"))?;
        if !self.knows(c, sp.id) { return Err(format!("{} does not know {}", self.chars[c].name, sp.name)); }
        if self.spell_on(c, "silence").is_some() { return Err(format!("{} is silenced and can cast nothing", self.chars[c].name)); }
        let home = self.chars[c].home;
        if home != NONE && home < self.towns.len() && self.marked_town(home, "anti_magic").is_some_and(|m| m.by != c) {
            return Err("no magic works where they stand: a null field lies on the town".into());
        }
        let boosts: Vec<String> = match a.get("boost") {
            Some(Value::String(s)) => s.split([',', ' ']).filter(|x| !x.is_empty()).map(|x| x.to_lowercase()).collect(),
            Some(Value::Array(v)) => v.iter().filter_map(|x| x.as_str().map(|s| s.to_lowercase())).collect(),
            _ => vec![],
        };
        let mut mult = 1.0;
        for b in &boosts { mult *= BOOSTS.iter().find(|x| x.0 == b).ok_or_else(|| format!("unknown enhancement {b}; they are {}", BOOSTS.iter().map(|x| x.0).collect::<Vec<_>>().join(", ")))?.1; }
        let has = |b: &str| boosts.iter().any(|x| x == b);
        let beyond = sp.tier >= BEYOND;
        let price = cost(sp.tier.min(10)) * mult;
        if beyond {
            let last = self.hands.get(&c).map(|h| h.super_year).unwrap_or(i64::MIN);
            if last != i64::MIN && y - last < SUPER_YEARS { return Err(format!("a working beyond the circles cannot be done again before year {}", last + SUPER_YEARS)); }
        } else if price > self.mana_left(c) {
            return Err(format!("{} has not the mana left this year ({:.0} of the {:.0} it needs)", self.chars[c].name, self.mana_left(c), price));
        }
        let power = sp.power * if has("amplify") { 1.5 } else { 1.0 };
        let years = (sp.tier as i64).max(1) * if has("extend") { 2 } else { 1 };
        let (_, _, _, on, _, _) = *effect_of(sp.effect);
        let target = self.spell_target(c, on, a, "on")?;
        let also = if has("twin") { Some(self.spell_target(c, on, a, "also")?) } else { None };
        // paid: mana now, and for a working beyond the circles years of life and the wait
        if beyond {
            let h = self.hands.get_mut(&c).unwrap();
            h.super_year = y;
            let cost_years = match sp.effect { "fall_of_stars" | "mass_resurrection" | "summon_host" => 30.0, _ => 15.0 };
            self.chars[c].life = (self.chars[c].life - cost_years).max(self.chars[c].age(y) as f64 + 1.0);
        } else {
            let h = self.hands.get_mut(&c).unwrap();
            if h.mana_year != y { h.mana_year = y; h.mana_used = 0.0; }
            h.mana_used += price;
        }
        self.use_skill(c, crate::power::skill_ix(match sp.school { 1 => "Restoration", 2 => "Alteration", 3 => "Enchanting", 4 => "Conjuration", 5 => "Illusion", _ => "Destruction" }), 1.0 + sp.tier as f64 * 0.3);
        let silent = has("silent");
        let mut told = self.working(c, sp, target, power, years, silent, has("widen"))?;
        if let Some(t2) = also { told.push(' '); told += &self.working(c, sp, t2, power, years, silent, false)?; }
        if sp.tier >= 8 && !silent {
            let w = self.who(c);
            self.say("magic", format!("{w} casts {}, a working of the {} circle.", sp.name, tier_words(sp.tier)), sp.tier < 10);
        }
        Ok((told, has("quicken")))
    }

    /// What a spell is cast on, from the order's argument `key` (or the argument the kind of target names).
    fn spell_target(&self, c: usize, on: On, a: &Map<String, Value>, key: &str) -> Result<usize, String> {
        let v = |k: &str| a.get(key).or_else(|| a.get(k));
        match on {
            On::Caster => Ok(c),
            On::Ally => match v("whom") {
                None | Some(Value::Null) => Ok(c),
                Some(Value::String(s)) if matches!(s.to_lowercase().as_str(), "me" | "myself" | "self") => Ok(c),
                Some(x) => self.person_of(c, x),
            },
            On::Foe => {
                let x = v("whom").or_else(|| v("beast")).ok_or("cast it on whom?")?;
                if let Value::String(s) = x { if let Some(m) = self.beast_named(c, s) { return Ok(m + BEAST_BASE); } }
                self.person_of(c, x)
            }
            On::Town => {
                let x = v("town").or_else(|| v("to")).ok_or("cast it on which town?")?;
                match x { Value::String(s) => self.town_named(c, s).ok_or_else(|| format!("there is no town called {s}")),
                          Value::Number(n) => n.as_u64().map(|t| t as usize).filter(|&t| t < self.towns.len() && self.towns[t].alive).ok_or_else(|| "no such town".into()),
                          _ => Err("a town, by name".into()) }
            }
            On::Beast => {
                let x = v("beast").ok_or("cast it on which beast?")?;
                match x { Value::String(s) => self.beast_named(c, s).ok_or_else(|| format!("no beast called {s} is abroad")),
                          Value::Number(n) => n.as_u64().map(|m| m as usize).filter(|&m| m < self.monsters.len() && self.monsters[m].alive).ok_or_else(|| "no such beast".into()),
                          _ => Err("a beast, by name".into()) }
            }
            On::Dead => {
                let x = v("whom").ok_or("raise whom?")?;
                match x { Value::String(s) => self.dead_named(c, s).ok_or_else(|| format!("no one called {s} lies dead within reach of the working")),
                          Value::Number(n) => n.as_u64().map(|d| d as usize).filter(|&d| self.chars.has(d) && !self.chars[d].alive).ok_or_else(|| "no such dead".into()),
                          _ => Err("the dead, by name".into()) }
            }
            On::Thing => {
                let x = v("thing").ok_or("which thing?")?;
                match x { Value::String(s) => self.thing_named(c, s).ok_or_else(|| format!("no thing called {s} is known")),
                          Value::Number(n) => n.as_u64().map(|i| i as usize).filter(|&i| self.items.has(i)).ok_or_else(|| "no such thing".into()),
                          _ => Err("a thing, by name".into()) }
            }
            On::Realm => match v("realm") {
                None | Some(Value::Null) => { let k = self.chars[c].realm; if k < self.realms.len() && self.active(k) { Ok(k) } else { Err("they belong to no realm".into()) } }
                Some(Value::String(s)) => {
                    let want = s.trim().to_lowercase();
                    (0..self.realms.len()).find(|&k| self.active(k) && self.realms[k].name.to_lowercase() == want).ok_or_else(|| format!("there is no realm called {s}"))
                }
                Some(Value::Number(n)) => n.as_u64().map(|k| k as usize).filter(|&k| k < self.realms.len() && self.active(k)).ok_or_else(|| "no such realm".into()),
                _ => Err("a realm, by name".into()),
            },
            On::World => Ok(0),
        }
    }

    fn person_of(&self, c: usize, x: &Value) -> Result<usize, String> {
        let o = match x {
            Value::Number(n) => n.as_u64().map(|i| i as usize).ok_or("no such person")?,
            Value::String(s) => self.person_named(c, s).ok_or_else(|| format!("no one called {s} is known to {}", self.chars[c].name))?,
            _ => return Err("a person, by name".into()),
        };
        if !self.chars.has(o) || !self.chars[o].alive { return Err("they are not among the living".into()); }
        Ok(o)
    }

    /// The dead person called `name` whom a raising could reach: the most lately dead first.
    pub fn dead_named(&self, c: usize, name: &str) -> Option<usize> {
        let want: String = name.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase();
        let close = |x: usize| { let cc = &self.chars[c]; (cc.spouse == x || cc.children.contains(&x) || cc.father == x || cc.mother == x || cc.relations.iter().any(|r| r.0 == x)) as u8 };
        self.chars.ids().filter(|&x| { let p = &self.chars[x]; !p.alive && (p.name.to_lowercase() == want || self.who(x).to_lowercase() == want) })
            .max_by_key(|&x| (close(x), self.chars[x].died.unwrap_or(i64::MIN), x))
    }

    /// The working itself: what spell `sp` does to `target` (a person, a town, a beast as `BEAST_BASE + id`, a thing,
    /// a realm or the dead, as its effect names). Told as the caster did it.
    #[allow(clippy::too_many_arguments)]
    fn working(&mut self, c: usize, sp: &Spell, target: usize, power: f64, years: i64, silent: bool, widen: bool) -> Result<String, String> {
        let y = self.year;
        let cn = self.chars[c].name.clone();
        let mine = self.cr(&self.chars[c], true).max(1.0) * self.spell_mult(c);
        let tier = sp.tier.min(10) as f64;
        let sname = sp.name.clone();
        // a beast as the target of a spell for foes
        if target >= BEAST_BASE {
            let m = target - BEAST_BASE;
            let mname = self.monsters[m].name.clone();
            return match sp.effect {
                "strike" | "burst" | "death" | "drain" | "cataclysm" => {
                    let force = mine * (0.3 + 0.12 * tier) * power * if sp.effect == "burst" { 1.3 } else { 1.0 };
                    self.hit(m, force);
                    if self.monsters[m].power <= 0.0 && self.monsters[m].alive {
                        self.monsters[m].alive = false;
                        let hoard = self.monsters[m].hoard;
                        self.chars[c].gold += hoard * 0.5;
                        let kind = self.monsters[m].kind;
                        self.deed(c, kind);
                        self.on_monster_slain(m, c, "spell");
                        let w = self.who(c);
                        self.say("heroes", format!("{w} slays {mname} with {sname}."), false);
                        Ok(format!("{cn} casts {sname} on {mname}, and slays it."))
                    } else { Ok(format!("{cn} casts {sname} on {mname}, and wounds it.")) }
                }
                "paralyse" | "sleep" | "slow" | "petrify" | "polymorph" | "imprison" => {
                    self.monsters[m].sleep_until = self.monsters[m].sleep_until.max(y + years);
                    Ok(format!("{cn} casts {sname} on {mname}; it lies still until year {}.", y + years))
                }
                _ => Err(format!("{sname} has no hold on a beast")),
            };
        }
        // the target's defence against a working laid on them
        let resists = |st: &State, o: usize| -> Option<&'static str> {
            let oc = &st.chars[o];
            if oc.undead && (MIND.contains(&sp.effect) || matches!(sp.effect, "death" | "drain" | "doom")) { return Some("the dead are beyond its reach"); }
            if MIND.contains(&sp.effect) && st.race_immune(o, "mind") { return Some("there is no mind in them it can take hold of"); }
            if st.race_immune(o, sp.effect) { return Some("their kind is untouched by it"); }
            if matches!(sp.effect, "death" | "doom" | "drain") && st.race_immune(o, "death") { return Some("death has no hold on their kind"); }
            if matches!(sp.effect, "strike" | "burst") && st.race_immune(o, sp.element) { return Some(if sp.element == "fire" { "fire does not burn their kind" } else { "their kind is untouched by it" }); }
            if st.spell_on(o, "mind_shield").is_some() && MIND.contains(&sp.effect) { return Some("a ward on their mind turns it aside"); }
            if st.tier(oc) >= sp.tier as i64 + 3 { return Some("their own power is far beyond the working"); }
            None
        };
        let told = match sp.effect {
            "strike" | "burst" | "death" | "drain" => {
                let o = target;
                if o == c { return Err("they will not cast it on themself".into()); }
                if let Some(why) = resists(self, o) { return Ok(format!("{cn} casts {sname} on {}, but {why}.", self.who(o))); }
                let theirs = self.cr(&self.chars[o], true).max(1.0) * self.spell_mult(o) * if self.spell_on(o, "resist").is_some() { 1.5 } else { 1.0 };
                let still = self.take_stillness(c);
                let theirs = if still { theirs * 0.05 } else { theirs };
                let force = mine * (0.3 + 0.1 * tier) * power * if self.race_weak(o, sp.element) { 2.0 } else { 1.0 };
                let on = self.who(o);
                let lands = self.rng.random() < odds(force, theirs);
                let mut t = if !lands { format!("{cn} casts {sname} on {on}, who withstands it.") } else {
                    match sp.effect {
                        "death" => {
                            if self.death_turned(o) { format!("{cn} casts {sname} on {on}; a ward turns the death aside.") } else {
                                self.kill_by(o, format!("was slain by {cn}'s sorcery"), false, c);
                                format!("{cn} casts {sname} on {on}, who falls dead.")
                            }
                        }
                        _ => {
                            let dmg = (20.0 + 12.0 * tier) * power * if sp.effect == "burst" { 1.2 } else { 1.0 };
                            if sp.effect == "drain" { self.chars[c].hp = (self.chars[c].hp + dmg / 2.0).min(100.0); }
                            let lethal = self.chars[o].hp <= dmg / self.hp_mult(&self.chars[o]).max(0.3);
                            if lethal && self.death_turned(o) { self.chars[o].hp = 10.0; format!("{cn} casts {sname} on {on}; a ward keeps them alive.") } else {
                                self.hurt(o, dmg, format!("was slain by {cn}'s {sname}"), NONE, c);
                                if self.chars[o].alive { format!("{cn} casts {sname} on {on}, and wounds them.") } else { format!("{cn} casts {sname} on {on}, and kills them.") }
                            }
                        }
                    }
                };
                // a burst takes those who stand with the target as well
                if sp.effect == "burst" && lands {
                    let home = self.chars[o].home;
                    let near: Vec<usize> = self.chars[o].relations.iter().filter(|r| r.1).map(|r| r.0).chain([self.chars[o].spouse])
                        .filter(|&x| x != NONE && x != c && self.chars.has(x) && self.chars[x].alive && self.chars[x].home == home).take(3).collect();
                    for x in near { let d = (10.0 + 8.0 * tier) * power; self.hurt(x, d, format!("was caught in {cn}'s {sname}"), NONE, c); }
                }
                t += &self.traced(c, o, silent, !self.chars[o].alive);
                t
            }
            "doom" | "paralyse" | "sleep" | "fear" | "blind" | "silence" | "slow" | "confuse" | "petrify" | "madness" | "polymorph" | "imprison" => {
                let o = target;
                if o == c { return Err("they will not cast it on themself".into()); }
                let on = self.who(o);
                if let Some(why) = resists(self, o) { return Ok(format!("{cn} casts {sname} on {on}, but {why}.")); }
                let theirs = self.cr(&self.chars[o], true).max(1.0) * self.spell_mult(o);
                let force = mine * (0.25 + 0.1 * tier) * power;
                if self.rng.random() >= odds(force, theirs) { let tr = self.traced(c, o, silent, false); return Ok(format!("{cn} casts {sname} on {on}, who throws it off.{tr}")); }
                let span = match sp.effect { "doom" => (1 + 3 - (tier as i64 / 4).min(3)).max(1), "petrify" | "polymorph" | "imprison" => years * 2, "sleep" => years.min(5), _ => years.min(10) };
                self.mark(sp.effect, o, NONE, span, power, c);
                if sp.effect == "madness" { self.chars[o].stress = (self.chars[o].stress + 50.0).min(100.0); }
                if sp.effect == "fear" { self.remember(o, c, "filled me with terror", -30.0, 1.0); }
                if sp.effect == "imprison" { self.chars[o].jailed_until = self.chars[o].jailed_until.max(y + span); }
                let what = match sp.effect { "doom" => format!("a doom lies on them, to fall in year {}", y + span), "petrify" => "they are stone".into(), "polymorph" => "they are a beast".into(),
                    "imprison" => "they are shut away".into(), "sleep" => "they sleep".into(), _ => format!("it holds them until year {}", y + span) };
                self.life(o, "lives", format!("{} lays {sname} on them.", self.chars[c].name));
                let tr = self.traced(c, o, silent, false);
                format!("{cn} casts {sname} on {on}: {what}.{tr}")
            }
            "charm" | "dominate" => {
                let o = target;
                let on = self.who(o);
                if let Some(why) = resists(self, o) { return Ok(format!("{cn} casts {sname} on {on}, but {why}.")); }
                let force = mine * (0.25 + 0.1 * tier) * power;
                if self.rng.random() >= odds(force, self.cr(&self.chars[o], true).max(1.0)) {
                    self.remember(o, c, "tried to bewitch me", -30.0, 0.5);
                    return Ok(format!("{cn} casts {sname} on {on}, who feels it and throws it off."));
                }
                if sp.effect == "dominate" {
                    self.remember(o, c, "is my master", 100.0, 100.0 / (years as f64 * 2.0).max(1.0));
                    self.mark("dominate", o, NONE, years * 2, power, c);
                    format!("{cn} casts {sname} on {on}: their will is bound to {cn}'s until year {}.", y + years * 2)
                } else {
                    self.remember(o, c, "bewitched me", 30.0 + 5.0 * tier, 2.0);
                    format!("{cn} casts {sname} on {on}, who warms to them.")
                }
            }
            "alter_memory" => {
                let o = target;
                let on = self.who(o);
                if let Some(why) = resists(self, o) { return Ok(format!("{cn} casts {sname} on {on}, but {why}.")); }
                let n = self.chars[o].memories.iter().filter(|m| m.0 == c && m.2 < 0.0).count();
                self.chars[o].memories.retain(|m| !(m.0 == c && m.2 < 0.0));
                self.chars[o].relations.retain(|r| !(r.0 == c && !r.1));
                format!("{cn} casts {sname} on {on}, and {} of their grudges against {cn} are gone.", if n == 0 { "none".to_string() } else { n.to_string() })
            }
            "dream" | "sending" => {
                let o = target;
                let on = self.who(o);
                if sp.effect == "dream" {
                    self.remember(o, c, "haunted my dreams", -15.0, 1.0);
                    self.chars[o].stress = (self.chars[o].stress + 15.0 * power).min(100.0);
                    format!("{cn} walks in {on}'s dreams, and they wake afraid.")
                } else {
                    self.remember(o, c, "sent me word", 5.0, 1.0);
                    format!("{cn} sends words to {on}, far off.")
                }
            }
            "strengthen" | "haste" | "foresight" | "shapechange" | "resist" | "flight" | "invisibility" | "true_sight" | "mind_shield" | "nondetection" | "deathward" | "regenerate" | "disguise" => {
                let o = target;
                let span = match sp.effect { "deathward" => years * 3, "invisibility" | "disguise" | "haste" | "shapechange" => (years / 2).max(1), _ => years };
                self.mark(sp.effect, o, NONE, span, power, c);
                if widen { for f in self.chars[c].relations.iter().filter(|r| r.1).map(|r| r.0).take(4).collect::<Vec<_>>() { if self.chars[f].alive { self.mark(sp.effect, f, NONE, span, power, c); } } }
                let whom = if o == c { "themself".to_string() } else { self.who(o) };
                format!("{cn} casts {sname} on {whom}; it holds until year {}.", y + span)
            }
            "mend" | "restore" | "cure_poison" => {
                let o = target;
                let ch = &mut self.chars[o];
                ch.hp = (ch.hp + 20.0 + 10.0 * tier * power).min(100.0);
                if sp.effect == "restore" { ch.health = (ch.health + 0.5 + 0.2 * tier).min(10.0); ch.stress = (ch.stress - 20.0 - 5.0 * tier).max(0.0); }
                let marks_lifted = if sp.effect == "restore" { let n = self.spell_marks.len(); self.spell_marks.retain(|m| !(m.person == o && (BANES.contains(&m.kind.as_str()) || m.kind == "doom") && m.by != c)); n - self.spell_marks.len() } else { 0 };
                if o != c { self.remember(o, c, "healed me", 15.0 + 2.0 * tier, 0.5); }
                let whom = if o == c { "themself".to_string() } else { self.who(o) };
                format!("{cn} casts {sname} on {whom}{}.", if marks_lifted > 0 { ", and lifts the workings laid on them" } else { "" })
            }
            "revive" | "resurrect" => self.raise(c, target, sp)?,
            "summon_beast" | "summon_elemental" | "summon_angel" | "summon_fiend" | "summon_dead" | "raise_undead" | "summon_spirit" | "summon_construct" => {
                let (kind, what) = match sp.effect {
                    "summon_beast" => ("beast", "a summoned beast"), "summon_elemental" => ("elemental", "a bound elemental"), "summon_angel" => ("angel", "a servant of the heavens"),
                    "summon_fiend" => ("fiend", "a bound fiend"), "summon_dead" => ("dead", "a band of the risen dead"), "raise_undead" => ("undead", "an undead servant"),
                    "summon_spirit" => ("spirit", "an ancestral spirit"), _ => ("construct", "a rune-bound guardian"),
                };
                let strength = 30.0 * (tier + 1.0).powi(2) * power;
                let last = if sp.effect == "raise_undead" { 40 } else { years };
                let label = format!("{what} ({sname})");
                self.chars[c].beast = Some((kind, label.clone(), strength, y, last as f64));
                format!("{cn} casts {sname}: {what} serves them until year {}.", y + last)
            }
            "blink" => { self.mark("flight", c, NONE, 1, power, c); format!("{cn} casts {sname}, ready to step out of any danger this year.") }
            "teleport" | "mass_teleport" | "gate" => {
                let t = target;
                let to = self.towns[t].realm;
                let old = self.chars[c].realm;
                if to != old && self.realm_ruled_by(c).is_some() { return Err("a ruler cannot leave their realm to live in another".into()); }
                if sp.effect == "teleport" {
                    let here = self.place_of(c);
                    if let Some(p) = here { if self.map.landmass.at(p.0, p.1) != self.towns[t].landmass { return Err(format!("{sname} does not reach over the sea; a gate would")); } }
                }
                let mut movers = vec![c];
                if sp.effect != "teleport" || widen {
                    let home = self.chars[c].home;
                    movers.extend(self.chars[c].relations.iter().filter(|r| r.1).map(|r| r.0).filter(|&f| self.chars[f].alive && self.chars[f].home == home && self.realm_ruled_by(f).is_none()).take(6));
                }
                for &p in &movers {
                    if self.chars[p].realm != to { let from = self.chars[p].realm; self.leave_court(p, from); self.chars[p].realm = to; }
                    self.chars[p].home = t;
                }
                let tn = self.towns[t].name.clone();
                format!("{cn} casts {sname}, and stands in {tn}{}.", if movers.len() > 1 { format!(" with {} others", movers.len() - 1) } else { String::new() })
            }
            "detect" => {
                let v = self.surroundings(c);
                let b: Vec<String> = v["beasts"].as_array().into_iter().flatten().take(5).map(|b| b["name"].as_str().unwrap_or("").to_string()).collect();
                let r: Vec<String> = v["ruins"].as_array().into_iter().flatten().take(4).map(|b| b["name"].as_str().unwrap_or("").to_string()).collect();
                format!("{cn} casts {sname} and senses {}; and the ruins {}.", if b.is_empty() { "no beast near".into() } else { crate::prose::list(&b) }, if r.is_empty() { "none".into() } else { crate::prose::list(&r) })
            }
            "scry_person" | "read_mind" => {
                let o = target;
                let on = self.who(o);
                if self.spell_on(o, "nondetection").is_some() || self.spell_on(o, "mind_shield").is_some() || self.tier(&self.chars[o]) >= sp.tier as i64 + 2 {
                    if self.spell_on(o, "true_sight").is_some() || self.tier(&self.chars[o]) >= self.tier(&self.chars[c]) { self.remember(o, c, "spied on me with sorcery", -20.0, 1.0); }
                    return Ok(format!("{cn} casts {sname} on {on}, and sees only mist."));
                }
                let oc = &self.chars[o];
                let place = if oc.home != NONE && oc.home < self.towns.len() { self.towns[oc.home].name.clone() } else { "no settled place".into() };
                let items: Vec<String> = oc.items.iter().filter(|&&i| self.items.has(i)).map(|&i| self.items[i].label()).collect();
                let mut t = format!("{cn} casts {sname} on {on}: they are at {place}, of {}; they bear {}.", if oc.realm < self.realms.len() { self.realms[oc.realm].name.clone() } else { "no realm".into() },
                    if items.is_empty() { "nothing of note".to_string() } else { crate::prose::list(&items) });
                if sp.effect == "read_mind" {
                    let of_you = self.opinion(o, c);
                    let r = if oc.realm < self.realms.len() { self.realms[oc.realm].ruler } else { NONE };
                    let of_ruler = if r != NONE && r != o { self.opinion(o, r) } else { 0.0 };
                    let plots = self.hands.get(&o).map(|h| h.plot).unwrap_or(oc.has_trait("ambitious") && of_ruler < 0.0);
                    t += &format!(" Their heart is set on {}; they think {} of {cn}{}{}.", oc.ambition, if of_you > 25.0 { "well" } else if of_you > -10.0 { "little either way" } else { "ill" },
                        if r != NONE && r != o { format!(", {} of their ruler", if of_ruler > 25.0 { "well" } else if of_ruler > -10.0 { "little either way" } else { "ill" }) } else { String::new() },
                        if plots { ", and they mean their ruler harm" } else { "" });
                }
                t
            }
            "scry_place" => {
                let t = target;
                let s = &self.towns[t];
                if self.marked_town(t, "veil_town").is_some() { return Ok(format!("{cn} casts {sname} on {}, and sees only fog.", s.name)); }
                let lord = if s.lord != NONE { self.who(s.lord) } else { "no lord".into() };
                let wards: Vec<String> = self.spell_marks.iter().filter(|m| m.town == t && m.until >= y).map(|m| m.kind.replace('_', " ")).collect();
                format!("{cn} casts {sname} on {}: some {:.0} people, walls of {}, held by {lord}{}.", s.name, s.pop, s.walls, if wards.is_empty() { String::new() } else { format!("; workings lie on it: {}", wards.join(", ")) })
            }
            "scry_thing" => {
                let it = target;
                let p = self.where_is(it);
                let lb = self.items[it].label();
                format!("{cn} casts {sname}: {lb} is {}.", self.place_words(p))
            }
            "divine_future" => {
                let k = target;
                let r = self.realms[k].ruler;
                let mut t = format!("{cn} casts {sname} over {}.", self.realms[k].name);
                if r != NONE && self.chars[r].alive {
                    let left = self.chars[r].life - self.chars[r].age(y) as f64;
                    t += &format!(" {} has {} years left in them, by the course of nature.", self.who(r), if left < 5.0 { "few" } else if left < 20.0 { "some" } else { "many" });
                }
                let wars: Vec<String> = (0..self.realms.len()).filter(|&o| o != k && self.active(o) && self.relation[k][o] < -40.0 && !self.war[k][o] && self.contact(k, o)).map(|o| self.realms[o].name.clone()).take(3).collect();
                if !wars.is_empty() { t += &format!(" War gathers with {}.", crate::prose::list(&wars)); }
                if let Some(m) = self.alive_beasts().find(|m| m.kind == "calamity") { t += &format!(" {} stirs in the world.", m.name); }
                t
            }
            "pestilence" | "blight" | "earthquake" | "meteor" | "cataclysm" => {
                let t = target;
                let towns = if widen { self.towns_near(t, 12.0) } else { vec![t] };
                let mut names = vec![];
                for &x in &towns {
                    let s = &mut self.towns[x];
                    match sp.effect {
                        "pestilence" => { s.pop *= 1.0 - (0.03 + 0.01 * tier) * power; s.immune = (s.immune - 0.2).max(0.0); }
                        "blight" => { s.soil = (s.soil - 0.08 * tier * power).max(0.05); }
                        "earthquake" => { s.walls = s.walls.saturating_sub(3); s.pop *= 1.0 - 0.06 * power; s.wealth *= 0.8; }
                        _ => { s.walls = 0; s.pop *= 1.0 - (0.15 + 0.03 * tier) * power.min(2.0); s.wealth *= 0.5; }
                    }
                    names.push(s.name.clone());
                }
                let victim = self.towns[t].realm;
                self.harm_realm(c, victim, &sp.name, &names, silent);
                format!("{cn} casts {sname} on {}.", crate::prose::list(&names))
            }
            "cure_disease" | "rain" | "fertility" | "create_food" | "uncurse" | "wall" | "ward" | "sanctuary" | "veil_town" | "anti_magic" | "create_fortress" | "mass_charm" => {
                let t = target;
                let towns = if widen { self.towns_near(t, 12.0) } else { vec![t] };
                for &x in &towns {
                    match sp.effect {
                        "cure_disease" => { let s = &mut self.towns[x]; s.immune = 1.0; s.pox_immune = 1.0; s.sick_now = 0.0; }
                        "rain" => { let s = &mut self.towns[x]; s.food += s.pop * 0.3 * power; s.famine *= 0.5; }
                        "fertility" => { let s = &mut self.towns[x]; s.soil = (s.soil + 0.05 * tier * power).min(1.5); }
                        "create_food" => { let s = &mut self.towns[x]; s.food += s.pop * (0.2 + 0.1 * tier) * power; s.famine *= 0.3; }
                        "create_fortress" => { self.towns[x].walls += 2; }
                        "uncurse" => {
                            let pos = self.towns[x].pos;
                            let land = self.towns[x].landmass;
                            for ci in 0..self.curses.len() {
                                let cu = &self.curses[ci];
                                if cu.lifted.is_none() && cu.kind == "land" && cu.land == land && crate::monsters::mdist(cu.pos, pos) <= cu.radius + 5.0 { self.lift(ci, c); }
                            }
                        }
                        "mass_charm" => {
                            let folk: Vec<usize> = self.living.iter().copied().filter(|&p| p != c && self.chars[p].alive && self.chars[p].home == x && !self.chars[p].undead).collect();
                            for p in folk { self.remember(p, c, "enthralled me", 25.0 + 2.0 * tier, 1.0); }
                        }
                        "anti_magic" => { self.spell_marks.retain(|m| !(m.town == x && m.by != c)); self.mark("anti_magic", NONE, x, years, power, c); }
                        k => self.mark(k, NONE, x, years * if k == "ward" { 2 } else { 1 }, power, c),
                    }
                }
                let names: Vec<String> = towns.iter().map(|&x| self.towns[x].name.clone()).collect();
                if matches!(sp.effect, "cure_disease" | "rain" | "create_food" | "fertility") {
                    for &x in &towns {
                        let k = self.towns[x].realm;
                        let r = if k < self.realms.len() { self.realms[k].ruler } else { NONE };
                        if r != NONE && r != c && self.chars[r].alive { self.remember(r, c, "succoured my people", 10.0 + tier, 0.5); }
                    }
                    self.chars[c].renown += 2.0 * tier * towns.len() as f64;
                }
                format!("{cn} casts {sname} on {}.", crate::prose::list(&names))
            }
            "dispel" => {
                let o = target;
                let n = self.spell_marks.len();
                self.spell_marks.retain(|m| !(m.person == o && m.by != c && (m.power <= power * 1.5 || m.kind != "dominate")));
                let lifted = n - self.spell_marks.len();
                format!("{cn} casts {sname} on {}: {} working{} unmade.", self.who(o), lifted, if lifted == 1 { " is" } else { "s are" })
            }
            "time_stop" => { self.mark("time_stop", c, NONE, 1, power, c); format!("{cn} casts {sname}: the next blow they strike this year, time will stand still for.") }
            "accelerate" => {
                let p = self.hands.get_mut(&c).and_then(|h| h.pursuit.as_mut()).ok_or("they are engaged in no work to hasten")?;
                p.progress += 1.0 * power;
                format!("{cn} casts {sname}, and a year's work is done in a season.")
            }
            "phantom_host" | "storm_army" | "summon_host" => {
                let k = target;
                let foes: Vec<usize> = (0..self.realms.len()).filter(|&o| self.war[k][o]).collect();
                if foes.is_empty() { return Err(format!("{} is at war with no one", self.realms[k].name)); }
                let push = match sp.effect { "phantom_host" => 6.0, "storm_army" => 10.0, _ => 40.0 } * (tier / 6.0) * power;
                self.war_push(k, push);
                format!("{cn} casts {sname}, and {} is broken in the field by it.", crate::prose::list(&foes.iter().map(|&o| self.realms[o].name.clone()).collect::<Vec<_>>()))
            }
            "world_renewal" | "world_aegis" => {
                let k = target;
                for t in self.alive_towns_of(k) {
                    if sp.effect == "world_renewal" { let s = &mut self.towns[t]; s.soil = (s.soil + 0.3).min(1.5); s.food += s.pop * 0.5; s.famine = 0.0; s.immune = 1.0; s.pox_immune = 1.0; }
                    else { self.mark("world_aegis", NONE, t, 20, power, c); }
                }
                let w = self.who(c);
                self.say("magic", format!("**{w} works {sname} over {}.**", self.realms[k].name), false);
                self.chars[c].renown += 200.0;
                format!("{cn} works {sname} over {}.", self.realms[k].name)
            }
            "fall_of_stars" => {
                let k = target;
                let towns = self.alive_towns_of(k);
                let mut names = vec![];
                for &t in &towns { let s = &mut self.towns[t]; s.pop *= 0.55; s.walls = 0; s.wealth *= 0.3; names.push(s.name.clone()); }
                let w = self.who(c);
                self.say("magic", format!("**The stars fall on {}.** {w} works {sname}.", self.realms[k].name), false);
                self.harm_realm(c, k, &sname, &names, false);
                format!("{cn} works {sname} over {}.", self.realms[k].name)
            }
            "mass_resurrection" => {
                let k = target;
                let dead: Vec<usize> = self.chars.ids().filter(|&x| { let p = &self.chars[x]; !p.alive && p.realm == k && p.died.is_some_and(|d| y - d <= 3) && !p.cause.as_deref().is_some_and(|c| c.contains("old age")) }).take(500).collect();
                let n = dead.len();
                for d in dead { self.bring_back(d, c, "raised with the realm's fallen"); }
                let w = self.who(c);
                self.say("magic", format!("**The fallen of {} rise.** {w} works {sname}: {n} come back.", self.realms[k].name), false);
                self.chars[c].renown += 300.0;
                format!("{cn} works {sname}, and {n} of {}'s dead rise.", self.realms[k].name)
            }
            "create_item" => {
                let rar = ((tier / 2.0) as usize).clamp(1, 5);
                let it = self.make_item(rar, format!("the working of {cn}"));
                self.items[it].maker = c;
                let lb = self.items[it].label();
                self.give_item(c, it, false);
                format!("{cn} casts {sname} and makes {lb}.")
            }
            "seal_beast" => {
                let m = target;
                let mname = self.monsters[m].name.clone();
                let mine_m = mine * (0.3 + 0.1 * tier) * power;
                if self.rng.random() >= odds(mine_m, self.monsters[m].power) { return Ok(format!("{cn} casts {sname} on {mname}, and it breaks the seal.")); }
                self.monsters[m].sleep_until = y + 20 * sp.tier as i64;
                let w = self.who(c);
                self.say("magic", format!("{w} seals {mname} into a sleep that will last until year {}.", y + 20 * sp.tier as i64), false);
                format!("{cn} casts {sname} on {mname}: it sleeps until year {}.", y + 20 * sp.tier as i64)
            }
            e => return Err(format!("{e} cannot be worked yet")),
        };
        Ok(told)
    }

    /// Whether a working against person `o` is traced to its caster; the realm's justice if so.
    fn traced(&mut self, c: usize, o: usize, silent: bool, killed: bool) -> String {
        let chance = (if silent { 0.12 } else { 0.7 }) * self.seen_mult(c);
        if self.rng.random() >= chance { return String::new(); }
        if self.chars[o].alive { self.remember(o, c, "worked sorcery on me", -60.0, 0.5); } else { self.remember_kin(o, c, "slew my kin with sorcery", -80.0); }
        let kc = self.chars[c].realm;
        let mut t = String::from(" It is known whose working it was.");
        if (killed || self.chars[o].realm == kc) && kc < self.realms.len() && self.realms[kc].ruler != c && self.realms[kc].ruler != NONE {
            self.chars[c].bounty += 100.0;
            let rn = self.realms[kc].name.clone();
            match self.come_for(c, kc, false) {
                crate::fates::Fate::Dies => { t += &format!(" The men of {rn} take them, and they are put to death."); self.kill(c, "was put to death for sorcery against the realm's people".into()); }
                crate::fates::Fate::Fled(_) => t += " They flee into exile.",
                crate::fates::Fate::FoughtFree => t += &format!(" The men of {rn} who come for them are broken."),
            }
        }
        t
    }

    /// A working of ruin on realm `k`'s towns: its rulers and people remember who did it, and it is an act of war.
    fn harm_realm(&mut self, c: usize, k: usize, spell: &str, towns: &[String], silent: bool) {
        let mine = self.chars[c].realm;
        let r = if k < self.realms.len() { self.realms[k].ruler } else { NONE };
        let w = self.who(c);
        self.say("magic", format!("**{} is struck.** {}", crate::prose::list(towns), if silent { format!("A working of ruin ({spell}) falls on it, and no one can say whose.") } else { format!("{w} casts {spell} on it.") }), false);
        if silent { return; }
        if r != NONE && r != c && self.chars[r].alive { self.remember(r, c, "laid waste to my towns", -100.0, 0.2); }
        if k < self.realms.len() && mine < self.realms.len() && k != mine {
            self.relation[k][mine] = (self.relation[k][mine] - 60.0).max(-100.0);
            self.relation[mine][k] = (self.relation[mine][k] - 20.0).max(-100.0);
            if self.war[mine][k] { self.war_push(mine, 8.0); }
        }
        // the caster's own act, whoever rules for them (`governance::own_tyranny`)
        if self.realm_ruled_by(c) == Some(k) { self.own_tyranny(c, 15.0, "laying waste to their own towns"); }
    }

    /// Realm `k`'s wars swing its way by `amount` of war score, shared among them.
    fn war_push(&mut self, k: usize, amount: f64) {
        let ws: Vec<usize> = (0..self.wars.len()).filter(|&i| self.wars[i].attacker == k || self.wars[i].defender == k).collect();
        if ws.is_empty() { return; }
        let each = amount / ws.len() as f64;
        for i in ws { let w = &mut self.wars[i]; w.score += if w.attacker == k { each } else { -each }; w.score = w.score.clamp(-100.0, 100.0); }
    }

    fn towns_near(&self, t: usize, reach: f64) -> Vec<usize> {
        let pos = self.towns[t].pos;
        let mut v: Vec<usize> = self.towns.iter().filter(|x| x.alive && x.landmass == self.towns[t].landmass && crate::monsters::mdist(x.pos, pos) <= reach).map(|x| x.id).collect();
        v.sort_by_key(|&x| (x != t, x));
        v.truncate(6);
        v
    }

    fn take_stillness(&mut self, c: usize) -> bool {
        if self.spell_marks.is_empty() { return false; }
        let y = self.year;
        match self.spell_marks.iter().position(|m| m.person == c && m.kind == "time_stop" && m.until >= y) { Some(i) => { self.spell_marks.remove(i); true } None => false }
    }

    /// Raising the dead: `revive` reaches those dead three years at most and costs them a tenth of their levels (the
    /// weakest do not survive it); `resurrect` reaches the dead of a lifetime, whole.
    fn raise(&mut self, c: usize, d: usize, sp: &Spell) -> Result<String, String> {
        let y = self.year;
        let cn = self.chars[c].name.clone();
        let p = &self.chars[d];
        let since = y - p.died.unwrap_or(y);
        let reach = if sp.effect == "revive" { 3 } else { 60 + 20 * (sp.tier as i64 - 9) };
        if since > reach { return Err(format!("{} has lain dead {since} years: beyond the reach of {}", p.name, sp.name)); }
        if p.cause.as_deref().is_some_and(|x| x.contains("old age")) { return Err(format!("{} died of age: no working calls back a life that has run its course", p.name)); }
        if p.undead { return Err(format!("{} was undead; there is no life to return", p.name)); }
        let dn = p.name.clone();
        if sp.effect == "revive" {
            if p.level < 5 { return Ok(format!("{cn} casts {} on {dn}, but they are too weak to bear the return, and the body crumbles.", sp.name)); }
            let lose = (p.level / 10).max(1);
            self.bring_back(d, c, &format!("called back by {cn}"));
            let ch = &mut self.chars[d];
            ch.level = ch.level.saturating_sub(lose).max(1);
            if let Some(last) = ch.classes.last_mut() { last.1 = last.1.saturating_sub(lose).max(1); }
            Ok(format!("{cn} casts {} on {dn}, who returns to life, weakened.", sp.name))
        } else {
            self.bring_back(d, c, &format!("raised by {cn}"));
            Ok(format!("{cn} casts {} on {dn}, who returns to life whole.", sp.name))
        }
    }

    /// A dead person lives again: at home (or by their raiser), owning what they now own (their goods were inherited).
    pub(crate) fn bring_back(&mut self, d: usize, by: usize, how: &str) {
        let y = self.year;
        let home_ok = { let h = self.chars[d].home; h != NONE && h < self.towns.len() && self.towns[h].alive };
        let realm_ok = { let k = self.chars[d].realm; k < self.realms.len() && self.active(k) };
        let (bh, bk) = (self.chars[by].home, self.chars[by].realm);
        let ch = &mut self.chars[d];
        ch.alive = true;
        ch.died = None;
        ch.cause = None;
        ch.hp = 60.0;
        if !home_ok { ch.home = bh; }
        if !realm_ok { ch.realm = bk; }
        if let Some((k, s, None)) = ch.ruled { ch.ruled = Some((k, s, Some(y))); }
        // on the list of the living in id order, as `raise_dead` enters them: pushed on the end, one dead a year or more
        // came before the last of the living, and `rebuild_living`, which adds every living id past the last, listed
        // everyone born since twice
        if let Err(at) = self.living.binary_search(&d) { self.living.insert(at, d); }
        self.remember(d, by, "brought me back from death", 80.0, 0.2);
        self.life(d, "lives", format!("Returns from death: {how}."));
        let w = self.who(d);
        self.say("magic", format!("**{w} returns from death**: {how}."), false);
    }

    /// A caster's spellbook as they would see it: the strongest spell of each kind they know.
    pub fn spellbook_view(&self, c: usize) -> Value {
        let known = self.known_spells(c);
        if known.is_empty() { return Value::Null; }
        let cat = catalogue();
        let mut best: Vec<&Spell> = vec![];
        for &i in &known {
            let s = &cat[i];
            match best.iter_mut().find(|b| b.effect == s.effect) { Some(b) => if (s.tier, s.power) > (b.tier, b.power) { *b = s; }, None => best.push(s) }
        }
        best.sort_by(|a, b| b.tier.cmp(&a.tier).then(a.effect.cmp(b.effect)));
        let mut per_tier = [0usize; 12];
        for &i in &known { per_tier[cat[i].tier as usize] += 1; }
        let last = self.hands.get(&c).map(|h| h.super_year).unwrap_or(i64::MIN);
        json!({
            "known": known.len(), "cap": self.known_cap(c), "mana": (self.mana_left(c) * 10.0).round() / 10.0, "mana_max": (self.mana_max(c) * 10.0).round() / 10.0,
            "by_tier": per_tier.iter().enumerate().filter(|(_, &n)| n > 0).map(|(t, &n)| json!([tier_words(t as u8), n])).collect::<Vec<_>>(),
            "beyond_ready": known.iter().any(|&i| cat[i].tier == BEYOND) && (last == i64::MIN || self.year - last >= SUPER_YEARS),
            "best": best.iter().map(|s| json!({"spell": s.name, "tier": tier_words(s.tier), "effect": s.effect, "what": effect_of(s.effect).5, "on": format!("{:?}", effect_of(s.effect).3).to_lowercase(),
                                                 "cost": (cost(s.tier.min(10)) * 10.0).round() / 10.0})).collect::<Vec<_>>(),
            "boosts": BOOSTS.iter().map(|b| json!([b.0, b.1, b.2])).collect::<Vec<_>>(),
            "on_you": self.spell_marks.iter().filter(|m| m.person == c && m.until >= self.year).map(|m| json!([m.kind, m.until])).collect::<Vec<_>>(),
        })
    }
}

/// Beasts are told apart from people in a spell's target by this offset.
const BEAST_BASE: usize = 1 << 40;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_catalogue_holds_thousands_of_spells_each_named_once() {
        let cat = catalogue();
        assert!(cat.len() >= 2000, "only {} spells", cat.len());
        let names: std::collections::HashSet<&str> = cat.iter().map(|s| s.name.as_str()).collect();
        assert_eq!(names.len(), cat.len());
        for (e, lo, hi, _, schools, _) in EFFECTS {
            for t in lo..=hi {
                assert!(cat.iter().any(|s| s.effect == e && s.tier == t), "no spell of {e} at tier {t}");
            }
            assert!(schools != 0);
        }
        assert!(cat.iter().all(|s| s.tier <= BEYOND));
        assert_eq!(spell_named(&cat[100].name.to_uppercase()).map(|s| s.id), Some(100));
    }
}
