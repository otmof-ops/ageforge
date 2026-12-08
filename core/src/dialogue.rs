//! Character voice: how personality, class, race and station shape what a person says and how they say it.
//!
//! Every character carries a voice built from their traits, and the agent that plays them is told that voice so it
//! speaks in character. A character with `cruel` and `ambitious` speaks differently from one with `kind` and `content`;
//! a warrior-king differs from a scholar-priest. The voice is not a script: it is a set of registers, habits and
//! preferences that the agent weaves into its own words.
//!
//! **Decision trees.** A preset character may carry a `dialogue_tree`: a JSON object whose keys are situations
//! ("audience_with_ruler", "challenged_to_duel", "asked_about_faith") and whose values are arrays of possible
//! responses, each with a `when` condition, a `tone`, and a `line`. The agent is given the tree as part of its
//! context and chooses among the branches; the tree shapes the conversation without replacing the agent's own
//! judgment.

use crate::people::*;
use crate::tables::*;

const REGISTER: [(&str, &str); 36] = [
    ("brave", "speaks plainly and without hedging; states intentions as facts, not hopes"),
    ("craven", "hedges and qualifies; often defers to others' judgment; avoids bold claims"),
    ("ambitious", "frames everything in terms of advancement and legacy; talks about the future"),
    ("content", "speaks of the present and the near; does not dwell on what could be"),
    ("cruel", "sharp-tongued; finds the weak point in what others say; relishes discomfort"),
    ("kind", "looks for the good in what is said; offers comfort before correction"),
    ("zealous", "invokes faith and duty often; speaks with conviction bordering on certainty"),
    ("cynical", "questions motives; assumes self-interest; punctures idealism with dry observation"),
    ("greedy", "weighs everything in terms of cost, profit and advantage"),
    ("generous", "offers freely; talks about what can be shared or given"),
    ("paranoid", "watches for hidden meanings; reads threat into silence; asks 'who gains from this'"),
    ("trusting", "takes words at face value; assumes good faith; speaks openly"),
    ("wrathful", "quick to anger; raises voice; speaks in absolutes when provoked"),
    ("calm", "measured pace; long pauses; never raises voice even under pressure"),
    ("honest", "says what they think, plainly, even when it costs them"),
    ("deceitful", "says what serves them; wraps lies in truth; flatters before the knife"),
    ("diligent", "precise with detail; impatient with vagueness; respects thoroughness"),
    ("lazy", "wants the short version; avoids commitments; agrees to end the conversation"),
    ("gregarious", "talks freely; asks about others; fills silences; draws people out"),
    ("shy", "speaks only when spoken to; short answers; looks away; more eloquent in writing"),
    ("lustful", "notices beauty; speaks with warmth and physicality; flatters the attractive"),
    ("chaste", "uncomfortable with intimacy in speech; redirects to duty and propriety"),
    ("gluttonous", "uses food and drink metaphors; talks about feasts, hunts and pleasures"),
    ("temperate", "measured in all things; avoids excess even in speech"),
    ("arrogant", "speaks as if their view is obvious; dismisses objections; expects deference"),
    ("humble", "deflects praise; credits others; understates their own role"),
    ("forgiving", "lets slights pass; looks for reasons behind offence; offers second chances"),
    ("vengeful", "remembers every wrong; brings up old grievances; promises to settle scores"),
    ("patient", "willing to wait; explains things twice; never rushes a decision"),
    ("impatient", "cuts people off; wants answers now; fidgets through long explanations"),
    ("just", "weighs both sides; cites precedent and principle; uncomfortable with exceptions"),
    ("arbitrary", "decides on instinct; changes mind freely; bored by rules"),
    ("compassionate", "feels for the suffering; speaks softly of hardship; acts to relieve pain"),
    ("callous", "unmoved by suffering; speaks of casualties as numbers; practical to the bone"),
    ("stubborn", "will not yield a point once stated; repeats their position; ignores counter-arguments"),
    ("fickle", "changes position mid-sentence; agrees with the last speaker; hard to pin down"),
];

struct ClassVoice {
    name: &'static str,
    register: &'static str,
}

const CLASS_VOICES: [ClassVoice; 20] = [
    ClassVoice { name: "Warrior", register: "speaks of honour, arms and the field; direct, blunt, values action over words" },
    ClassVoice { name: "Knight", register: "formal diction; speaks of duty, oaths and the code; addresses others by rank" },
    ClassVoice { name: "Ranger", register: "laconic; speaks of the land, weather and beasts; uncomfortable indoors" },
    ClassVoice { name: "Rogue", register: "street-smart; uses slang and double meanings; watches exits" },
    ClassVoice { name: "Wizard", register: "precise vocabulary; speaks of theory and principle; corrects imprecision" },
    ClassVoice { name: "Priest", register: "speaks of the divine, the congregation and moral duty; sermon cadence" },
    ClassVoice { name: "Druid", register: "speaks of cycles, seasons and the living world; uncomfortable in cities" },
    ClassVoice { name: "Runesmith", register: "speaks of craft, material and inscription; respects the work of hands" },
    ClassVoice { name: "Shaman", register: "speaks of spirits, ancestors and the unseen; uses metaphor and parable" },
    ClassVoice { name: "Necromancer", register: "clinical about death; speaks of the boundary, preservation and entropy" },
    ClassVoice { name: "Archmage", register: "speaks with authority on all magical matters; assumes others know less" },
    ClassVoice { name: "Spellblade", register: "blends martial and arcane vocabulary; speaks of the edge between disciplines" },
    ClassVoice { name: "Saint", register: "gentle authority; speaks of healing, sacrifice and the light within" },
    ClassVoice { name: "Lich", register: "detached and ancient; speaks of centuries as others speak of days; dry humour" },
    ClassVoice { name: "Dragonslayer", register: "boastful in the old way; speaks of hunts, trophies and legendary foes" },
    ClassVoice { name: "Warlord", register: "speaks of strategy, logistics and command; expects obedience" },
    ClassVoice { name: "Shadowblade", register: "quiet; speaks only what is needed; prefers actions to declarations" },
    ClassVoice { name: "Rune-Lord", register: "speaks of mastery and the deeper inscriptions; impatient with novices" },
    ClassVoice { name: "Archdruid", register: "speaks for the wild places; words carry the weight of ages of observation" },
    ClassVoice { name: "Spirit-King", register: "speaks as if hearing voices beneath the words; pauses to listen to what others cannot hear" },
];

const RACE_VOICES: [(&str, &str); 4] = [
    ("Human", "speaks as humans do, with all their variety; shaped more by station and personality than by blood"),
    ("Elf", "long pauses; speaks of centuries; patient with time, impatient with haste; formal with strangers"),
    ("Dwarf", "blunt; speaks of stone, craft and lineage; uncomfortable above ground; dry humour in adversity"),
    ("Orc", "direct to the point of bluntness; speaks of strength, honour and the tribe; respects deeds, not words"),
];

pub fn voice_for(ch: &Character, year: i64) -> String {
    let mut lines: Vec<String> = vec![];

    let personality: Vec<&str> = ch.personality.iter().filter_map(|&p| PERSONALITY.get(p).copied()).collect();
    if !personality.is_empty() {
        let registers: Vec<&str> = personality.iter()
            .filter_map(|p| REGISTER.iter().find(|r| r.0 == *p).map(|r| r.1))
            .collect();
        if !registers.is_empty() {
            lines.push(format!("Your character ({}):", personality.join(", ")));
            for r in registers { lines.push(format!("  - {r}")); }
        }
    }

    let top_class = ch.classes.iter().max_by_key(|c| c.1).map(|c| CLASSES[c.0].name);
    if let Some(cls) = top_class {
        if let Some(cv) = CLASS_VOICES.iter().find(|v| v.name == cls) {
            lines.push(format!("As a {}: {}", cls, cv.register));
        }
    }

    let people_name = PEOPLES[ch.people.min(PEOPLES.len() - 1)];
    if let Some(rv) = RACE_VOICES.iter().find(|r| r.0 == people_name) {
        lines.push(format!("As {}: {}", rv.0, rv.1));
    }

    let level = ch.level;
    let renown = ch.renown;
    let age = ch.age(year);
    if level >= 30 {
        lines.push("You are among the greatest of your age; your words carry the weight of that standing.".into());
    }
    if renown > 1500.0 {
        lines.push("You are a legend; people hang on your words, and your speech carries the gravity of that fame.".into());
    }
    if age > 60 {
        lines.push("Age has given you a long view; you speak of decades with the ease of seasons.".into());
    }

    if ch.has_trait("honest") && ch.has_trait("brave") {
        lines.push("You speak truth to power without flinching.".into());
    }
    if ch.has_trait("deceitful") && ch.has_trait("ambitious") {
        lines.push("Every word you speak has a purpose beyond its surface meaning.".into());
    }
    if ch.has_trait("cruel") && ch.has_trait("calm") {
        lines.push("Your cruelty is cold and precise, never raised in anger.".into());
    }
    if ch.has_trait("kind") && ch.has_trait("brave") {
        lines.push("You champion the weak and say so openly.".into());
    }
    if ch.has_trait("calm") && ch.has_trait("paranoid") {
        lines.push("You show nothing of your suspicion outwardly; your composure is a mask over constant vigilance.".into());
    }
    if ch.has_trait("zealous") && ch.has_trait("lustful") {
        lines.push("Your devotion and desire are tangled; you speak of love and duty as one thing.".into());
    }
    if ch.has_trait("callous") && ch.has_trait("diligent") {
        lines.push("You are thorough and unmoved; you plan suffering with the care of a craftsman.".into());
    }
    if ch.has_trait("callous") && ch.has_trait("deceitful") {
        lines.push("You smile while others suffer and they never see the hand that arranged it.".into());
    }
    if ch.has_trait("cruel") && ch.has_trait("gregarious") {
        lines.push("Your warmth has teeth; you draw people close so you can cut deeper.".into());
    }
    if ch.has_trait("shy") && ch.has_trait("callous") {
        lines.push("Your silence is not kindness; you watch and calculate, rarely offering comfort.".into());
    }
    if ch.has_trait("arrogant") && ch.has_trait("zealous") {
        lines.push("You are certain of your superiority and believe the divine agrees; you tolerate no disrespect.".into());
    }
    if ch.has_trait("arrogant") && ch.has_trait("lustful") {
        lines.push("You take what you want and believe yourself entitled to it; refusal offends you.".into());
    }
    if ch.has_trait("just") && ch.has_trait("compassionate") {
        lines.push("You cannot walk past injustice; mercy and principle pull you in the same direction.".into());
    }
    if ch.has_trait("cruel") && ch.has_trait("patient") {
        lines.push("You wait for the perfect moment to strike; your malice is deliberate, never impulsive.".into());
    }
    if ch.has_trait("gregarious") && ch.has_trait("vengeful") {
        lines.push("You charm everyone and forget nothing; behind the laughter you keep a list.".into());
    }
    if ch.has_trait("gluttonous") && ch.has_trait("gregarious") {
        lines.push("You love company and appetite in equal measure; every meeting is a feast.".into());
    }
    if ch.has_trait("brave") && ch.has_trait("stubborn") {
        lines.push("You charge forward and refuse to retreat; arguing with you is like arguing with a wall.".into());
    }
    if ch.has_trait("ambitious") && ch.has_trait("patient") {
        lines.push("You think in decades; every move serves a plan no one else can see yet.".into());
    }

    if ch.stress > 60.0 {
        lines.push("You are under great strain; it shows in clipped sentences and restless energy.".into());
    }

    lines.join("\n")
}

pub fn conversation_context(ch_a: &Character, ch_b: &Character, _year: i64, relation: f64) -> String {
    let warmth = if relation > 30.0 { "warm" } else if relation > 0.0 { "cordial" } else if relation > -30.0 { "cool" } else { "hostile" };
    let power = if ch_a.level as f64 > ch_b.level as f64 * 1.5 { "you are far their superior in power"
    } else if ch_a.level > ch_b.level { "you outrank them in power"
    } else if ch_b.level as f64 > ch_a.level as f64 * 1.5 { "they far outrank you in power"
    } else if ch_b.level > ch_a.level { "they outrank you in power"
    } else { "you are roughly equals in power" };

    format!("You are speaking with {}. The feeling between you is {warmth}; {power}.", ch_b.name)
}

pub fn special_dialogue_context(tree: &serde_json::Value) -> String {
    let mut lines = vec!["You have specific ways of handling these situations:".to_string()];
    if let Some(obj) = tree.as_object() {
        for (situation, responses) in obj {
            let label = situation.replace('_', " ");
            lines.push(format!("\nWhen {}:", label));
            if let Some(arr) = responses.as_array() {
                for resp in arr {
                    let when = resp.get("when").and_then(|w| w.as_str()).unwrap_or("always");
                    let tone = resp.get("tone").and_then(|t| t.as_str()).unwrap_or("neutral");
                    let line = resp.get("line").and_then(|l| l.as_str()).unwrap_or("");
                    if !line.is_empty() {
                        lines.push(format!("  - ({tone}, {when}) \"{line}\""));
                    }
                }
            }
        }
    }
    lines.join("\n")
}
