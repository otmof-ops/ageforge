//! Beats: what one exchange of a talk is made of, in the order it is said.
//!
//! **Why beats.** A reply is several things at once: a gesture, a reaction to what was said, an answer, the matter in
//! hand, a question back, a farewell; and the game's own notes (a request's terms, where the talk could turn). Each is
//! a beat, kept apart until the exchange is told, so that the other's lines are said in one breath (one turn, not a
//! line for each thing heard), and so that whoever gives the other a voice (`voice`) is handed the plan of the reply
//! rather than its words.
//!
//! **Roles.** `Narr` is told in the third person (a greeting, a gesture, a sign of trouble), `Player` is the played
//! person's own words, `Says` (role "speaker") is a line of the other's with what it does (`kind`: "react.thanks", "topic.war",
//! "need.slay", "ask.whence", "farewell"...), and `Note` is the game's own word, in parentheses.

use serde_json::{json, Value};

/// One part of an exchange.
#[derive(Clone, Debug, PartialEq)]
pub enum Beat {
    /// A line told in the third person: a greeting, a gesture, a sign.
    Narr(String),
    /// The played person's own words.
    Player(String),
    /// A line the other speaks, with what it does.
    Says { kind: String, line: String },
    /// The game's own word: a request's terms, the leads of the talk.
    Note(String),
}

impl Beat {
    pub fn says(kind: impl Into<String>, line: impl Into<String>) -> Beat { Beat::Says { kind: kind.into(), line: line.into() } }

    /// The role of a beat, as a voice is told it.
    pub fn role(&self) -> &'static str {
        match self { Beat::Narr(_) => "narr", Beat::Player(_) => "player", Beat::Says { .. } => "speaker", Beat::Note(_) => "note" }
    }

    pub fn text(&self) -> &str {
        match self { Beat::Narr(t) | Beat::Player(t) | Beat::Note(t) => t, Beat::Says { line, .. } => line }
    }
}

/// The exchange as it is told: the other's lines are said in one breath, under one name, and the game's notes come
/// after what was said.
pub fn render(beats: &[Beat], speaker: &str, player: &str) -> String {
    let mut out: Vec<String> = vec![];
    let mut said: Vec<&str> = vec![];
    let mut notes: Vec<&str> = vec![];
    let flush = |said: &mut Vec<&str>, out: &mut Vec<String>| {
        if !said.is_empty() { out.push(format!("{speaker}: \"{}\"", said.join(" "))); said.clear(); }
    };
    for b in beats {
        match b {
            Beat::Says { line, .. } => { let l = line.trim(); if !l.is_empty() { said.push(l); } }
            // the game's notes wait for the end, and do not break what is being said
            Beat::Note(t) => { if !t.trim().is_empty() { notes.push(t.trim()); } }
            other => {
                flush(&mut said, &mut out);
                match other {
                    Beat::Player(w) => out.push(format!("{player}: \"{w}\"")),
                    Beat::Narr(t) => { if !t.trim().is_empty() { out.push(t.trim().to_string()); } }
                    Beat::Note(_) | Beat::Says { .. } => {}
                }
            }
        }
    }
    flush(&mut said, &mut out);
    out.extend(notes.into_iter().map(String::from));
    out.join(" ")
}

/// One sentence is not said twice in an exchange: a later line that repeats a sentence already said loses it (and a line
/// left with nothing is dropped).
pub fn dedupe_sentences(beats: &mut Vec<Beat>) {
    let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
    for b in beats.iter_mut() {
        let Beat::Says { line, .. } = b else { continue };
        let mut kept: Vec<String> = vec![];
        for s in sentences(line) {
            let key: String = s.to_lowercase().chars().filter(|c| c.is_alphanumeric() || *c == ' ').collect::<String>().split_whitespace().collect::<Vec<_>>().join(" ");
            if key.split(' ').count() >= 4 && !seen.insert(key) { continue; }
            kept.push(s);
        }
        *line = kept.join(" ");
    }
    beats.retain(|b| !matches!(b, Beat::Says { line, .. } if line.trim().is_empty()));
}

/// The sentences of a line worth remembering (four words or more), each as a hash of its words: what a listener would
/// know again if they heard it from another mouth.
pub fn sentence_keys(line: &str) -> Vec<u64> {
    sentences(line).iter().filter_map(|s| {
        let key: String = s.to_lowercase().chars().filter(|c| c.is_alphanumeric() || *c == ' ').collect::<String>().split_whitespace().collect::<Vec<_>>().join(" ");
        (key.split(' ').count() >= 4).then(|| key.bytes().fold(0xcbf29ce484222325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3)) ^ 0x5e17)
    }).collect()
}

/// A line's sentences, each with its closing mark.
fn sentences(line: &str) -> Vec<String> {
    let mut out = vec![];
    let mut cur = String::new();
    for ch in line.chars() {
        cur.push(ch);
        if matches!(ch, '.' | '!' | '?') { let s = cur.trim().to_string(); if !s.is_empty() { out.push(s); } cur.clear(); }
    }
    let s = cur.trim().to_string();
    if !s.is_empty() { out.push(s); }
    out
}

/// The other's lines alone, in order: what a voice must say again in its own words.
pub fn spoken(beats: &[Beat]) -> Vec<&str> {
    beats.iter().filter_map(|b| match b { Beat::Says { line, .. } => Some(line.as_str()), _ => None }).collect()
}

/// The beats as a voice is given them.
pub fn beats_json(beats: &[Beat]) -> Value {
    Value::Array(beats.iter().map(|b| match b {
        Beat::Says { kind, line } => json!({"role": "speaker", "kind": kind, "text": line}),
        other => json!({"role": other.role(), "kind": other.role(), "text": other.text()}),
    }).collect())
}

/// The last exchange a played person had, kept for whoever voices it (transient: never in a snapshot or the record).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LastTalk {
    /// Which exchange of the world's this was (`Scratch::talk_serial`): a voicing is used only for the exchange it was
    /// asked for.
    pub serial: u64,
    /// With whom, in what year, and which exchange of the sitting it was (1 for the first).
    pub with: usize,
    pub year: i64,
    pub exchange: u8,
    /// Whether the sitting ended with it.
    pub over: bool,
    pub beats: Vec<Beat>,
    /// What was heard in the player's words, and whether a model's reading was used for it.
    pub heard: crate::hear::Heard,
    pub read: bool,
    /// The question they asked back and wait to hear answered, as they put it.
    pub asked: Option<String>,
    /// How much patience is left (`sitting::patience_word`), and what the talk is of.
    pub patience: &'static str,
    pub thread: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_other_speaks_in_one_breath() {
        let b = vec![
            Beat::Narr("Rowin looks up.".into()),
            Beat::Player("Go on.".into()),
            Beat::says("react.thanks", "You are welcome to it."),
            Beat::says("topic.war", "The war goes badly."),
            Beat::Note("(A request: something.)".into()),
            Beat::says("ask.whence", "Where are you from?"),
        ];
        assert_eq!(render(&b, "Rowin", "Tamsin"),
            "Rowin looks up. Tamsin: \"Go on.\" Rowin: \"You are welcome to it. The war goes badly. Where are you from?\" (A request: something.)");
        assert_eq!(spoken(&b).len(), 3);
        assert_eq!(beats_json(&b)[2]["kind"], "react.thanks");
    }
}
