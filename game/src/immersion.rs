//! Immersive seats: what a played person is told, as a person living in the world would know it.
//!
//! A seat set to immersive (`agents::Spec::immersive`) is sent no levels, scores, ratings, ids or game words. Its turn
//! carries a dispatch in plain prose (`dispatch`) and the same facts in words (`view`): "a master of your craft", "badly
//! wounded", "very rich", "their army is the stronger"; realms by name; the chronicle with its bookkeeping taken out
//! (class-and-level tags, legitimacy scores, the acts of the gods, the lines that say who plays whom). What came of
//! its decisions is told in the second person. Everything is still there for whoever watches from outside: the
//! game's screens and books are unchanged, and a seat that is not immersive is told everything as before.

use std::sync::OnceLock;

use regex::Regex;
use serde_json::{json, Value};
use world::state::State;

/// Ordinal words for the circles of magic.
const CIRCLES: [&str; 11] = ["no", "first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth", "ninth", "tenth"];

/// A deed as a decision of one's own.
pub fn deed_phrase(d: &str) -> &'static str {
    match d {
        "rest" => "rest and mend", "train" => "train", "hunt" => "hunt the nearest beast or monster", "delve" => "delve into the nearest ruin",
        "war" => "fight in your realm's wars", "guard" => "guard your town", "study" => "study", "serve" => "serve the crown at court",
        "bounty" => "hunt the bounties posted on the wicked", _ => "go where you please",
    }
}

/// The questions of rule, as a ruler would put them.
pub fn question_phrase(q: &str) -> &'static str {
    match q {
        "relief" => "relief of the poor (or a hard hand with them)",
        "tax relief" => "lifting taxes in hard years (or holding them firm)",
        "thrift" => "keeping coin in reserve (or spending openly)",
        "forced loans" => "seizing merchants' gold when the crown is in debt (or sparing them)",
        "war" => "readiness to make war",
        "peace" => "readiness to end wars early",
        _ => "a matter of rule",
    }
}

fn level_words(l: f64) -> &'static str {
    match l as i64 { ..=4 => "a novice", 5..=11 => "trained", 12..=19 => "seasoned", 20..=29 => "a master of your craft", 30..=49 => "among the greatest of your age", _ => "beyond any living rival" }
}
fn health_words(h: f64) -> &'static str {
    if h >= 8.0 { "in the full flower of health" } else if h >= 6.0 { "hale" } else if h >= 4.0 { "in middling health" } else if h >= 2.0 { "ailing" } else { "gravely ill" }
}
fn wound_words(hp: f64) -> &'static str {
    if hp >= 90.0 { "unhurt" } else if hp >= 60.0 { "lightly wounded" } else if hp >= 35.0 { "wounded" } else { "badly wounded" }
}
fn gold_words(g: f64) -> &'static str {
    if g <= 0.5 { "without a coin to your name" } else if g < 20.0 { "poor" } else if g < 100.0 { "comfortable" } else if g < 400.0 { "wealthy" } else { "very rich" }
}
fn renown_words(r: f64) -> &'static str {
    if r < 10.0 { "unknown beyond your own door" } else if r < 100.0 { "known in your town" } else if r < 400.0 { "known across the realm" } else if r < 1500.0 { "famous" } else { "a legend in your own lifetime" }
}
fn stress_words(s: f64) -> &'static str {
    if s < 20.0 { "at peace with yourself" } else if s < 50.0 { "under some strain" } else if s < 80.0 { "heavily burdened" } else { "near breaking" }
}
fn mood_words(h: f64) -> &'static str { if h > 20.0 { "content" } else if h > -10.0 { "neither glad nor sorrowful" } else { "unhappy" } }
fn treasury_words(g: f64) -> &'static str { if g < 0.0 { "in debt" } else if g < 50.0 { "lean" } else if g < 300.0 { "sound" } else { "overflowing" } }
fn legitimacy_words(l: f64) -> &'static str { if l >= 80.0 { "unquestioned" } else if l >= 55.0 { "accepted" } else if l >= 30.0 { "doubted" } else { "contested" } }
fn relation_words(r: f64) -> &'static str {
    if r > 30.0 { "warm" } else if r > 0.0 { "cordial" } else if r > -30.0 { "cool" } else if r > -60.0 { "hostile" } else { "bitter" }
}
fn score_words(s: f64) -> &'static str {
    if s > 40.0 { "going well for you" } else if s > 0.0 { "leaning your way" } else if s > -40.0 { "leaning against you" } else { "going badly for you" }
}
fn army_words(mine: f64, theirs: f64) -> &'static str {
    if theirs > mine * 1.5 { "far stronger than yours" } else if theirs > mine * 1.1 { "stronger than yours" } else if theirs * 1.1 >= mine { "about the match of yours" } else if theirs * 1.5 >= mine { "weaker than yours" } else { "far weaker than yours" }
}
fn opinion_words(o: f64) -> &'static str {
    if o >= 60.0 { "holds you dear" } else if o >= 25.0 { "thinks well of you" } else if o > -10.0 { "is indifferent to you" } else if o > -40.0 { "dislikes you" } else { "hates you" }
}
fn feeling_words(o: f64) -> &'static str {
    if o >= 60.0 { "you hold them dear" } else if o >= 25.0 { "you think well of them" } else if o > -10.0 { "you are indifferent to them" } else if o > -40.0 { "you dislike them" } else { "you hate them" }
}
fn strength_words(r: f64) -> &'static str {
    if r < 0.02 { "nothing against you" } else if r < 0.2 { "far weaker than you" } else if r < 0.7 { "weaker than you" } else if r < 1.5 { "a match for you" } else if r < 5.0 { "stronger than you" } else { "far beyond you" }
}
fn distance_words(d: f64) -> &'static str {
    if d < 1.0 { "here" } else if d < 12.0 { "close by" } else if d < 30.0 { "a few days off" } else if d < 70.0 { "far off" } else { "very far off" }
}
fn souls_words(p: f64) -> String { if p >= 1000.0 { format!("some {} souls", (p / 1000.0).round() as i64 * 1000) } else { format!("some {} souls", (p / 100.0).round().max(1.0) as i64 * 100) } }
fn name_words(n: &Value) -> String { n.as_str().map(|t| scrub(t).unwrap_or_else(|| t.to_string())).unwrap_or_default() }

/// What a played person knows of the world around them (`State::surroundings`), in words: each line names what an
/// act may be about, as the act would name it.
pub fn around_words(a: &Value) -> Value {
    let s = |x: &Value| x.as_str().map(String::from).unwrap_or_default();
    let list = |k: &str| a[k].as_array().cloned().unwrap_or_default();
    let people: Vec<String> = list("people").iter().map(|p| {
        let mut bits: Vec<String> = vec![];
        let ties: Vec<String> = p["ties"].as_array().into_iter().flatten().map(|t| format!("your {}", s(t))).collect();
        bits.extend(ties);
        bits.extend(p["roles"].as_array().into_iter().flatten().map(name_words));
        let callings: Vec<String> = p["callings"].as_array().into_iter().flatten().map(s).collect();
        if !callings.is_empty() { bits.push(callings.join(" and ").to_lowercase()); }
        let kin = match s(&p["people"]).as_str() { "Elves" => "elf", "Dwarves" => "dwarf", "Orcs" => "orc", _ => "human" };
        bits.push(format!("{kin} {}, {}", s(&p["sex"]), p["age"]));
        if p["wed"].as_bool() == Some(true) { bits.push("wed".into()); }
        if !s(&p["home"]).is_empty() { bits.push(format!("of {}", s(&p["home"]))); }
        let items: Vec<String> = p["items"].as_array().into_iter().flatten().map(s).collect();
        if !items.is_empty() { bits.push(format!("bears {}", items.join(", "))); }
        format!("{} ({}): {}; {}; {}.", name_words(&p["name"]), bits.join("; "), opinion_words(p["their_opinion_of_you"].as_f64().unwrap_or(0.0)),
                feeling_words(p["your_opinion_of_them"].as_f64().unwrap_or(0.0)), strength_words(p["strength_against_yours"].as_f64().unwrap_or(0.0)))
    }).collect();
    let beasts: Vec<String> = list("beasts").iter().map(|b| format!("{} ({}), {}; {}{}.", s(&b["name"]), s(&b["kind"]), distance_words(b["distance"].as_f64().unwrap_or(0.0)),
        strength_words(b["strength_against_yours"].as_f64().unwrap_or(0.0)), if b["hoard"].as_f64().unwrap_or(0.0) > 50.0 { "; it sits on a hoard" } else { "" })).collect();
    let ruins: Vec<String> = list("ruins").iter().map(|r| format!("{} ({}, {} deep), {}; {}.", s(&r["name"]), s(&r["kind"]),
        world::prose::count_words(r["floors"].as_u64().unwrap_or(1) as i64, "floor"), distance_words(r["distance"].as_f64().unwrap_or(0.0)),
        if r["cleared"].as_bool() == Some(true) { "cleared, though not yet emptied".to_string() } else { format!("{} waits below", s(&r["guardian"])) })).collect();
    let relics: Vec<String> = list("relics").iter().map(|r| format!("{}: {}{}.", s(&r["name"]), name_words(&r["where"]), if s(&r["note"]).is_empty() { String::new() } else { format!(" ({})", s(&r["note"])) })).collect();
    let market: Vec<String> = list("market").iter().map(|m| format!("{}, for {} gold.", s(&m["name"]), m["price"].as_f64().unwrap_or(0.0).round() as i64)).collect();
    let carried: Vec<String> = list("carried").iter().map(|m| s(&m["name"])).collect();
    let towns: Vec<String> = list("towns").iter().map(|t| {
        let mut bits = vec![format!("of {}", s(&t["realm"])), souls_words(t["people"].as_f64().unwrap_or(0.0))];
        if t["seat"].as_bool() == Some(true) { bits.push("its realm's seat".into()); }
        if t["port"].as_bool() == Some(true) { bits.push("a harbour".into()); }
        if !s(&t["lord"]).is_empty() { bits.push(format!("held by {}", name_words(&t["lord"]))); }
        let b: Vec<String> = t["buildings"].as_array().into_iter().flatten().map(s).collect();
        if !b.is_empty() { bits.push(format!("has {}", b.join(", "))); }
        format!("{} ({}), {}.", s(&t["name"]), bits.join("; "), distance_words(t["distance"].as_f64().unwrap_or(0.0)))
    }).collect();
    let faiths: Vec<String> = list("faiths").iter().map(|f| format!("{}, of {}{}", s(&f["name"]), s(&f["god"]), if f["yours"].as_bool() == Some(true) { " (yours)" } else { "" })).collect();
    let council: Vec<String> = list("council").iter().map(|c| format!("{}: {}", s(&c["seat"]), if s(&c["held_by"]).is_empty() { "empty".to_string() } else { name_words(&c["held_by"]) })).collect();
    let works: Vec<String> = list("works").iter().map(|w| {
        let q = w["quality"].as_f64().unwrap_or(0.0);
        let grade = if q >= 85.0 { "a masterwork" } else if q >= 60.0 { "a fine work" } else { "a modest work" };
        let kept = if w["lost"].as_bool() == Some(true) { "lost".to_string() } else { match w["copies"].as_u64().unwrap_or(0) { 0 => "kept".into(), 1 => "kept in one town".into(), n => format!("copied in {n} towns") } };
        format!("{} ({}, {}; {grade}; {kept})", s(&w["title"]), s(&w["form"]), w["year"])
    }).collect();
    let pursuit = a["pursuit"].as_object().map(|p| {
        let left = (p["need"].as_f64().unwrap_or(0.0) - p["progress"].as_f64().unwrap_or(0.0)).max(0.0);
        let when = if left <= 1.0 { "it should be done within the year" } else if left <= 2.0 { "it wants another year or two" } else { "it wants some years yet" };
        if p["kind"] == "research" { format!("You are engaged in study of {}, since {}; {when}.", s(&p["title"]), p["since"]) }
        else { format!("You are at work on {}{}, since {}; {when}.", crate::immersion::a_form(&s(&p["form"])), if s(&p["title"]).is_empty() { String::new() } else { format!(", {}", s(&p["title"])) }, p["since"]) }
    });
    let quarry = a["quarry"].as_object().map(|q| q.values().next().map(|v| format!("You are set on {}.", s(v))).unwrap_or_default());
    json!({
        "people_you_know": people, "beasts_abroad": beasts, "ruins_near": ruins, "things_of_renown": relics, "for_sale_in_the_market": market,
        "you_carry": carried, "towns": towns, "faiths": faiths, "your_realms_council": council, "your_works": works,
        "your_undertaking": pursuit, "your_quarry": quarry, "gold": a["gold"], "in_irons_until": a["jailed_until"],
        "price_on_your_head": a["bounty"].as_f64().filter(|b| *b >= 1.0).map(|b| b.round()),
        "time_this_year": a["acts_left"],
        "deeds": a["acts"],
        "deeds_in_words": a["acts"].as_array().into_iter().flatten().map(|d| {
            let takes = s(&d["takes"]);
            format!("{}{}: {}.", s(&d["do"]), if takes.is_empty() { String::new() } else { format!(" ({takes})") }, s(&d["what"]))
        }).collect::<Vec<_>>(),
    })
}

fn a_form(f: &str) -> String { world::prose::a(f) }

fn size_words(towns: u64) -> &'static str { match towns { 0..=1 => "a single town", 2..=5 => "a few towns", 6..=20 => "a fair realm", 21..=80 => "a great realm", _ => "a vast realm" } }

/// A line of the chronicle or a journal as someone in the world would hear it: no class-and-level tags, no scores,
/// no markdown. None for a line that is only bookkeeping (the acts of the gods, who plays whom).
pub fn scrub(text: &str) -> Option<String> {
    static TAG: OnceLock<Regex> = OnceLock::new();
    static SCORE: OnceLock<Regex> = OnceLock::new();
    static LEVEL: OnceLock<Regex> = OnceLock::new();
    let t = text.trim();
    let low = t.to_lowercase();
    if t.starts_with("**God.**") || low.contains("makes their choices") || low.contains("the gods turn their eyes") || low.contains(" plays ") && low.contains(" from year ") { return None; }
    // the ten-year summary a followed life gets ("At 110: level 1 Ranger, renown 0, ... health 5, stress 5") is all numbers
    static TALLY: OnceLock<Regex> = OnceLock::new();
    if TALLY.get_or_init(|| Regex::new(r"^At \d+: level \d+").unwrap()).is_match(t) { return None; }
    let tag = TAG.get_or_init(|| Regex::new(r"\s*\((?:Human|Elf|Dwarf|Orc)\s[^()]*?\d+\)").unwrap());
    let score = SCORE.get_or_init(|| Regex::new(r"\s*\((?:legitimacy|level|lv|tier)\s*[-+]?\d+[^()]*\)").unwrap());
    let level = LEVEL.get_or_init(|| Regex::new(r"reaches level \d+").unwrap());
    let t = tag.replace_all(t, "");
    let t = score.replace_all(&t, "");
    let t = level.replace_all(&t, "grows in power");
    let t = t.replace("**", "");
    let t = t.trim().to_string();
    if t.is_empty() { None } else { Some(t) }
}

/// What a played person knows (`State::hand_view`), told in words.
pub fn view(st: &State, c: usize, v: &Value) -> Value {
    let f = |k: &str| v[k].as_f64().unwrap_or(0.0);
    let name = crate::sheet::full_name(st, c);
    let classes: Vec<String> = {
        let mut seen: Vec<String> = vec![];
        for x in v["classes"].as_array().into_iter().flatten() {
            let n = x.as_str().unwrap_or("").rsplit_once(' ').map(|p| p.0.to_string()).unwrap_or_default();
            if !n.is_empty() && !seen.contains(&n) { seen.push(n); }
        }
        seen
    };
    let tier = v["magic_tier"].as_i64().unwrap_or(-1);
    let mut out = json!({
        "name": name, "age": v["age"], "people": v["people"], "sex": v["sex"], "callings": classes,
        "standing": level_words(f("level")), "health": health_words(f("health")), "wounds": wound_words(f("hp")),
        "purse": gold_words(f("gold")), "fame": renown_words(f("renown")), "mind": stress_words(f("stress")), "mood": mood_words(f("happiness")),
        "magic": if tier > 0 { format!("your sorcery reaches the {} circle", CIRCLES[tier.min(10) as usize]) } else { String::new() },
        "personality": v["personality"], "born_with": v["inborn"], "upbringing": v["origin"],
        "heart_set_on": v["ambition"]["now"], "heart_fulfilled": !v["ambition"]["met"].is_null(),
        "home": v["home"], "spouse": v["spouse"], "living_children": v["children"],
        "realm": v["realm"]["name"], "realm_people": v["realm"]["people"], "realm_ruler": v["realm"]["ruler"],
        "hero": v["hero"],
    });
    if let Some(h) = v.get("hero_view").filter(|h| !h.is_null()) {
        out["your_work"] = json!(h["deed_ordered"].as_str().map(deed_phrase).unwrap_or("go wherever the heroes' guild sends you"));
        out["the_guild_would_send_you_to"] = json!(h["guild_advice"].as_array().into_iter().flatten().take(4).filter_map(|a| a[0].as_str().map(deed_phrase)).collect::<Vec<_>>());
    }
    if let Some(r) = v.get("ruler_view").filter(|r| !r.is_null()) {
        let mine = r["army_power"].as_f64().unwrap_or(0.0);
        let policy: serde_json::Map<String, Value> = world::minds::POLICY.iter().map(|q| {
            let p = &r["policy"][q];
            let w = |x: &Value| x.as_f64().map(world::agency::lean_words).unwrap_or("not decided");
            (q.to_string(), json!({"matter": question_phrase(q), "your_house_tradition": w(&p["house"]), "your_own_will": w(&p["yours"])}))
        }).collect();
        out["you_rule"] = json!({
            "realm": r["name"], "rank": r["rank"], "government": r["government"], "towns": r["towns"],
            "treasury": treasury_words(r["treasury"].as_f64().unwrap_or(0.0)), "your_claim": legitimacy_words(r["legitimacy"].as_f64().unwrap_or(50.0)),
            "how_you_are_seen": if r["tyranny"].as_f64().unwrap_or(0.0) >= 40.0 { "called a tyrant" } else if r["tyranny"].as_f64().unwrap_or(0.0) >= 10.0 { "feared by some" } else { "not feared" },
            "overlord": r["overlord"], "allies": r["allies"], "matters_of_rule": policy,
            "wars": r["wars"].as_array().into_iter().flatten().map(|w| json!({
                "against": w["name"], "since": w["since"], "how_it_goes": score_words(w["score_for_you"].as_f64().unwrap_or(0.0)),
                "would_they_take_peace": w["would_take_peace"]})).collect::<Vec<_>>(),
            "neighbours": r["neighbours"].as_array().into_iter().flatten().take(30).map(|n| json!({
                "realm": n["name"], "people": n["people"], "size": size_words(n["towns"].as_u64().unwrap_or(0)),
                "their_army": army_words(mine, n["army_power"].as_f64().unwrap_or(0.0)), "feeling_between_you": relation_words(n["relation"].as_f64().unwrap_or(0.0)),
                "ally": n["ally"], "truce_until": n["truce_until"], "cause_for_war": n["cause_for_war"]})).collect::<Vec<_>>(),
        });
    }
    let stance = v["orders"]["stance"].as_str().map(|s| match s { "flee" => "slip away and flee into exile", "fight" => "fight your way free", _ => "submit to it" }).unwrap_or("answer as your nature bids");
    out["if_they_come_for_you"] = json!(stance);
    out["seats_you_hold"] = v["offices"]["now"].clone();
    out["your_titles_and_claims"] = v["titles_and_claims"].clone();
    out["offices_you_have_held"] = v["offices"]["held"].clone();
    out["plotting_against_your_ruler"] = json!(v["orders"]["plotting"].as_bool().unwrap_or(false));
    if v["around"].is_object() { out["around"] = around_words(&v["around"]); }
    if let Some(cl) = v.get("callings").filter(|b| b.is_object()) {
        out["callings_open_to_you"] = json!(cl["open"].as_array().into_iter().flatten().map(|o| format!("{} ({} {} calling): {}; its ways are {}", o["calling"].as_str().unwrap_or(""),
            world::prose::article(o["rank"].as_str().unwrap_or("")), o["rank"].as_str().unwrap_or(""), o["asks"].as_array().map(|a| if a.is_empty() { "it asks nothing more".to_string() } else { format!("it asks {}", a.iter().filter_map(|x| x.as_str()).collect::<Vec<_>>().join(", ")) }).unwrap_or_default(),
            o["branches"].as_array().map(|a| a.iter().filter_map(|x| x.as_str()).collect::<Vec<_>>().join(", ")).unwrap_or_default())).collect::<Vec<_>>());
        if let Some(r) = cl.get("race").filter(|r| r.is_object()) {
            out["your_kind"] = json!(format!("You are of {}: {}. Your kind is untouched by {}, and harmed more by {}.", r["line"].as_str().unwrap_or(""), r["what"].as_str().unwrap_or(""),
                r["immune"].as_array().map(|a| a.iter().filter_map(|x| x.as_str()).collect::<Vec<_>>().join(", ")).unwrap_or_default(),
                r["weak"].as_array().map(|a| a.iter().filter_map(|x| x.as_str()).collect::<Vec<_>>().join(", ")).unwrap_or_default()));
        }
    }
    if let Some(t) = v.get("talk").filter(|t| t.is_object()) {
        let s = |x: &Value| x.as_str().map(String::from).unwrap_or_default();
        out["people_about"] = json!(t["people"].as_array().into_iter().flatten().map(|p| format!("{} {}", name_words(&p["name"]), s(&p["on_their_mind"]))).collect::<Vec<_>>());
        out["leads"] = json!(t["leads"].as_array().into_iter().flatten().map(|p| format!("{} (since {})", s(&p["why"]), p["since"])).collect::<Vec<_>>());
        out["what_you_know"] = json!(t["known"].as_array().into_iter().flatten().map(|k| {
            let near = k["near"].as_str().map(|n| format!(", near {n}")).unwrap_or_default();
            format!("{}{near} (told you in {})", s(&k["what"]), k["learnt"])
        }).collect::<Vec<_>>());
        out["talks_left"] = t["talks_left"].clone();
    }
    if let Some(q) = v.get("requests").filter(|q| q.is_object()) {
        let s = |x: &Value| x.as_str().map(String::from).unwrap_or_default();
        let marker = |m: &Value| -> String {
            m.as_object().map(|o| o.iter().filter(|(_, v)| !v.is_null()).map(|(k, v)| format!("{} {}", k.replace('_', " "), name_words(v))).collect::<Vec<_>>().join(", ")).unwrap_or_default()
        };
        out["your_requests"] = json!(q["taken"].as_array().into_iter().flatten().map(|r| {
            let due = r["due"].as_i64().map(|d| format!(", by year {d}")).unwrap_or_default();
            let pay = if r["reward"].as_f64().unwrap_or(0.0) > 0.0 { format!(", for {} gold", r["reward"].as_f64().unwrap_or(0.0).round()) } else { String::new() };
            format!("For {}: {} ({}{due}{pay}). Marker: {}.", name_words(&r["asked_by"]), s(&r["what"]), s(&r["state"]), marker(&r["marker"]))
        }).collect::<Vec<_>>());
        out["offers"] = json!(q["offered"].as_array().into_iter().flatten().map(|r| format!("{} asks you to {} (answer them: accept, decline or haggle)", name_words(&r["asked_by"]), s(&r["what"]))).collect::<Vec<_>>());
    }
    if let Some(b) = v.get("spellbook").filter(|b| b.is_object()) {
        let (left, max) = (b["mana"].as_f64().unwrap_or(0.0), b["mana_max"].as_f64().unwrap_or(1.0));
        let well = if left >= max * 0.95 { "full" } else if left >= max * 0.5 { "more than half full" } else if left > 0.0 { "running low" } else { "spent" };
        out["your_magic"] = json!({
            "power_this_year": format!("your power for this year's workings is {well}"),
            "spells_you_know": b["known"],
            "beyond_the_circles": b["beyond_ready"],
            "strongest_of_each_kind": b["best"].as_array().into_iter().flatten().map(|s| format!("{} ({} circle): {}", s["spell"].as_str().unwrap_or(""), s["tier"].as_str().unwrap_or(""), s["what"].as_str().unwrap_or(""))).collect::<Vec<_>>(),
            "workings_on_you": b["on_you"].as_array().into_iter().flatten().map(|m| format!("{} (until {})", m[0].as_str().unwrap_or("").replace('_', " "), m[1])).collect::<Vec<_>>(),
            "enhancements": b["boosts"].as_array().into_iter().flatten().map(|x| format!("{}: {}", x[0].as_str().unwrap_or(""), x[2].as_str().unwrap_or(""))).collect::<Vec<_>>(),
        });
    }
    let my_strongholds: Vec<Value> = st.strongholds.iter().filter(|s| s.alive && s.realm == st.chars[c].realm)
        .map(|s| json!({"name": &s.name, "floors": s.floors.len(), "defense": s.total_defense(), "garrison": s.npc_count,
            "you_command_it": s.master == c})).collect();
    if !my_strongholds.is_empty() { out["strongholds_of_your_realm"] = json!(my_strongholds); }
    let voice = world::dialogue::voice_for(&st.chars[c], st.year);
    if !voice.is_empty() { out["your_voice"] = json!(voice); }
    // procedural dialogue topics + event reactions (what this character brings up and how they react to news)
    let event_cats: Vec<(&str, &str)> = v["news"].as_array().into_iter().flatten().filter_map(|n| {
        let cat = n.get("cat").and_then(|c| c.as_str()).unwrap_or("lives");
        let txt = n.get("text").or(n.get(2)).and_then(|t| t.as_str()).unwrap_or("");
        if txt.is_empty() { None } else { Some((cat, txt)) }
    }).take(8).collect();
    let gossip = world::dialogue::gossip_context(&st.chars[c], c, st.year, &event_cats);
    if !gossip.is_empty() { out["your_gossip_and_reactions"] = json!(gossip); }
    // speech checks against nearby people
    let nearby: Vec<Value> = v["around"]["people"].as_array().into_iter().flatten().take(6).filter_map(|p| {
        let pid = p["id"].as_u64()? as usize;
        if pid == c || pid >= st.chars.len() || !st.chars[pid].alive { return None; }
        let checks = world::dialogue::speech_checks_for(&st.chars[c], &st.chars[pid], st.year);
        let check_lines: Vec<Value> = checks.iter().map(|ch| json!({
            "check": ch.name, "your_score": (ch.your_score * 10.0).round() / 10.0,
            "difficulty": (ch.difficulty * 10.0).round() / 10.0,
            "would_pass": ch.your_score >= ch.difficulty, "assessment": ch.description,
        })).collect();
        Some(json!({"name": &st.chars[pid].name, "checks": check_lines}))
    }).collect();
    if !nearby.is_empty() { out["speech_checks"] = json!(nearby); }
    let unwritten: Vec<Value> = st.works.ids().filter(|&w| {
        let work = &st.works[w];
        work.maker == c && work.content.is_empty() && matches!(work.kind, "epic" | "chronicle" | "treatise" | "theology" | "philosophy")
    }).map(|w| json!({"title": &st.works[w].title, "kind": st.works[w].kind, "about": &st.works[w].subject, "quality": st.works[w].quality})).collect();
    if !unwritten.is_empty() { out["works_awaiting_your_text"] = json!(unwritten); }
    out["what_you_may_do"] = json!({
        "work": if v["options"]["deed"].is_null() { Value::Null } else { json!(world::heroes::DEEDS.iter().map(|d| json!([d, deed_phrase(d)])).collect::<Vec<_>>()) },
        "take_up_the_road": v["options"]["road"],
        "set_your_heart": v["options"]["ambition"],
        "if_they_come_for_you": world::fates::ANSWERS,
        "plot_against_your_ruler": true,
        // the ways of life their upbringing opened, and how far along each they are (a way mastered is left out)
        "follow_a_way": v["options"]["path"].as_array().map(|ps| json!(ps.iter().filter(|p| p[1].as_u64().unwrap_or(0) < 3).map(|p| {
            format!("{}{}", p[0].as_str().unwrap_or(""), match p[1].as_u64().unwrap_or(0) { 0 => "", 1 => " (begun)", _ => " (well along)" })
        }).collect::<Vec<_>>())).unwrap_or(Value::Null),
        "deeds": v["around"]["acts"],
    });
    out
}

/// The latest lines of their own life, as they would remember them, newest first. The first line of a life is where
/// they come from: it is told without a year (`null`), since it may tell of many.
pub fn memories(v: &Value) -> Vec<Value> {
    let j = v["journal"].as_array().cloned().unwrap_or_default();
    let n = j.len();
    j.iter().enumerate().filter_map(|(i, e)| {
        let full = v["journal_from_birth"].as_bool() == Some(true) && i + 1 == n;
        scrub(e[2].as_str().unwrap_or("")).map(|t| json!([if full { Value::Null } else { e[0].clone() }, t]))
    }).collect()
}

/// The news, as it is told in the realm.
pub fn news(items: &[Value]) -> Vec<Value> {
    items.iter().filter_map(|n| scrub(n[2].as_str().unwrap_or("")).map(|t| json!([n[0], t]))).collect()
}

/// The dispatch: the whole of a turn in prose.
pub fn dispatch(year: i64, view: &Value, memories: &[Value], news: &[Value], outcomes: &[String], private: &[(i64, String)]) -> String {
    let s = |x: &Value| x.as_str().map(String::from).unwrap_or_default();
    let mut l: Vec<String> = vec![format!("The year is {year}.")];
    let callings = view["callings"].as_array().map(|a| a.iter().map(s).collect::<Vec<_>>().join(", ")).unwrap_or_default();
    l.push(format!("You are {}, {} years old, of the {}{}. In your craft you are {}.", s(&view["name"]), view["age"], s(&view["people"]),
                   if callings.is_empty() { String::new() } else { format!("; {callings}") }, s(&view["standing"])));
    if !s(&view["magic"]).is_empty() { l.push(format!("{}.", cap(&s(&view["magic"])))); }
    l.push(format!("You are {}, {}; {}, {}, {}, {}.", s(&view["health"]), s(&view["wounds"]), s(&view["purse"]), s(&view["fame"]), s(&view["mind"]), s(&view["mood"])));
    let home = s(&view["home"]);
    l.push(if home.is_empty() { format!("You have no settled home; you belong to {} of the {}, ruled by {}.", s(&view["realm"]), s(&view["realm_people"]), s(&view["realm_ruler"])) }
           else { format!("You live in {home}, in {} of the {}, ruled by {}.", s(&view["realm"]), s(&view["realm_people"]), s(&view["realm_ruler"])) });
    if !s(&view["spouse"]).is_empty() { l.push(format!("You are wed to {}.", s(&view["spouse"]))); }
    if view["living_children"].as_u64().unwrap_or(0) > 0 { l.push(format!("You have {} living children.", view["living_children"])); }
    let heart = s(&view["heart_set_on"]);
    l.push(if heart.is_empty() { "Your heart is set on nothing yet.".into() } else { format!("Your heart is set on {heart}{}.", if view["heart_fulfilled"].as_bool() == Some(true) { ", and you have it" } else { "" }) });
    if view["hero"].as_bool() == Some(true) {
        l.push(format!("You walk the hero's road; each year you {}.", s(&view["your_work"])));
        let g: Vec<String> = view["the_guild_would_send_you_to"].as_array().into_iter().flatten().map(s).collect();
        if !g.is_empty() { l.push(format!("The heroes' guild would have you {}.", g.join(", or "))); }
    }
    let seats: Vec<String> = view["seats_you_hold"].as_array().into_iter().flatten().map(s).collect();
    if !seats.is_empty() { l.push(format!("You sit on the council as {}.", seats.join(", and as "))); }
    let held: Vec<String> = view["offices_you_have_held"].as_array().into_iter().flatten().map(s).collect();
    if !held.is_empty() { l.push(format!("Offices you have held: {}.", held.join("; "))); }
    // what they hold and what they could claim, each in a sentence of its own
    for t in view["your_titles_and_claims"].as_array().into_iter().flatten().map(s).filter(|t| !t.is_empty()) { l.push(t); }
    l.push(format!("Should the powerful ever come to kill you, you will {}.", s(&view["if_they_come_for_you"])));
    if view["plotting_against_your_ruler"].as_bool() == Some(true) { l.push(format!("You are plotting against {}.", s(&view["realm_ruler"]))); }
    if let Some(r) = view.get("you_rule") {
        l.push(String::new());
        l.push(format!("You rule {} ({}, {} government, {} towns). Its treasury is {}; your claim to the throne is {}; you are {}.", s(&r["realm"]), s(&r["rank"]), s(&r["government"]), r["towns"], s(&r["treasury"]), s(&r["your_claim"]), s(&r["how_you_are_seen"])));
        for (q, p) in r["matters_of_rule"].as_object().into_iter().flatten() {
            l.push(format!("On {} ({q}): your house's tradition leans {}; your own will: {}.", s(&p["matter"]), s(&p["your_house_tradition"]), s(&p["your_own_will"])));
        }
        for w in r["wars"].as_array().into_iter().flatten() {
            l.push(format!("You are at war with {} since {}; it is {}; they {} take peace now.", s(&w["against"]), w["since"], s(&w["how_it_goes"]), if w["would_they_take_peace"].as_bool() == Some(true) { "would" } else { "would not" }));
        }
        for n in r["neighbours"].as_array().into_iter().flatten() {
            let cause = n["cause_for_war"].as_str().map(|c| format!("; you have cause for war: {c}")).unwrap_or_default();
            l.push(format!("{} ({} of the {}): their army is {}; feeling between you is {}{}{}.", s(&n["realm"]), s(&n["size"]), s(&n["people"]), s(&n["their_army"]), s(&n["feeling_between_you"]),
                           if n["ally"].as_bool() == Some(true) { "; your ally" } else { "" }, cause));
        }
    }
    if let Some(a) = view.get("around").filter(|a| a.is_object()) {
        let mut section = |title: &str, key: &str| {
            let items: Vec<String> = a[key].as_array().into_iter().flatten().map(s).filter(|x| !x.is_empty()).collect();
            if items.is_empty() { return; }
            l.push(String::new());
            l.push(format!("{title}:"));
            for i in items { l.push(format!("  {i}")); }
        };
        section("Those around you", "people_you_know");
        section("Beasts abroad near you", "beasts_abroad");
        section("Ruins near you", "ruins_near");
        section("Things of renown in the world, and where they are", "things_of_renown");
        section("For sale in the market of your realm", "for_sale_in_the_market");
        section("What you carry", "you_carry");
        section("Towns you might go to", "towns");
        section("Faiths of the world", "faiths");
        section("The council of your realm", "your_realms_council");
        section("Your works", "your_works");
        section("What you may undertake with your own hands (name whom or what as you know them)", "deeds_in_words");
        if let Some(k) = view.get("your_kind").and_then(|k| k.as_str()) { l.push(String::new()); l.push(k.to_string()); }
        for (title, key) in [("Your requests (what others have asked of you)", "your_requests"), ("Requests waiting for your answer", "offers"),
                             ("People about you, and what is on their minds (talk with them)", "people_about"), ("Leads you have been given", "leads"),
                             ("What you have learnt in talk", "what_you_know"), ("Overheard in the streets", "overheard")] {
            let items: Vec<String> = view[key].as_array().into_iter().flatten().map(s).filter(|x| !x.is_empty()).collect();
            if items.is_empty() { continue; }
            l.push(String::new());
            l.push(format!("{title}:"));
            for i in items { l.push(format!("  {i}")); }
        }
        if let Some(n) = view["talks_left"].as_u64() { l.push(format!("You have breath for {n} more conversations this year.")); }
        let open: Vec<String> = view["callings_open_to_you"].as_array().into_iter().flatten().map(s).collect();
        if !open.is_empty() {
            l.push(String::new());
            l.push("Callings you could take up now (train):".into());
            for o in open { l.push(format!("  {o}")); }
        }
        if let Some(m) = view.get("your_magic").filter(|m| m.is_object()) {
            l.push(String::new());
            l.push(format!("Your magic: you know {} spells; {}.{}", m["spells_you_know"], s(&m["power_this_year"]),
                if m["beyond_the_circles"].as_bool() == Some(true) { " A working beyond the circles is within your reach this year, at a cost in years of your life." } else { "" }));
            for (title, key) in [("The strongest spell of each kind you know", "strongest_of_each_kind"), ("Workings upon you", "workings_on_you"), ("Ways to shape a spell", "enhancements")] {
                let items: Vec<String> = m[key].as_array().into_iter().flatten().map(s).collect();
                if items.is_empty() { continue; }
                l.push(format!("{title}:"));
                for i in items { l.push(format!("  {i}")); }
            }
        }
        l.push(String::new());
        if let Some(g) = a["gold"].as_f64() { l.push(format!("You have {} gold to your name.", g.floor())); }
        if let Some(b) = a["price_on_your_head"].as_f64() { l.push(format!("There is a price of {b} gold on your head.")); }
        if let Some(y) = a["in_irons_until"].as_i64() { l.push(format!("You are in irons until {y}: you can do nothing but write and think.")); }
        if !s(&a["your_undertaking"]).is_empty() { l.push(s(&a["your_undertaking"])); }
        if !s(&a["your_quarry"]).is_empty() { l.push(s(&a["your_quarry"])); }
        let left = a["time_this_year"].as_u64().unwrap_or(0);
        l.push(match left { 0 => "You have no time left this year for anything more.".to_string(), 1 => "You have time this year for one more undertaking.".into(),
                            n => format!("You have time this year for {} more undertakings.", ["", "one", "two", "three", "four", "five"].get(n as usize).copied().unwrap_or("several")) });
    }
    if !memories.is_empty() {
        l.push(String::new());
        l.push("What has befallen you of late:".into());
        for m in memories.iter().take(12).rev() { l.push(if m[0].is_null() { format!("  Of old: {}", s(&m[1])) } else { format!("  {}: {}", m[0], s(&m[1])) }); }
    }
    if !news.is_empty() {
        l.push(String::new());
        l.push("What is said in the realm:".into());
        for n in news { l.push(format!("  {}: {}", n[0], s(&n[1]))); }
    }
    if let Some(g) = view.get("your_gossip_and_reactions").and_then(|v| v.as_str()) {
        if !g.is_empty() {
            l.push(String::new());
            l.push(g.to_string());
        }
    }
    if let Some(checks) = view.get("speech_checks").and_then(|v| v.as_array()) {
        if !checks.is_empty() {
            l.push(String::new());
            l.push("Speech checks you could attempt in conversation (use persuade, intimidate, deceive, or inspire):".into());
            for person in checks {
                l.push(format!("  Against {}:", s(&person["name"])));
                for ch in person["checks"].as_array().into_iter().flatten() {
                    let pass = ch["would_pass"].as_bool().unwrap_or(false);
                    l.push(format!("    [{} {:.0} vs {:.0}] {} {}",
                        s(&ch["check"]),
                        ch["your_score"].as_f64().unwrap_or(0.0),
                        ch["difficulty"].as_f64().unwrap_or(0.0),
                        if pass { "✓" } else { "✗" },
                        s(&ch["assessment"]),
                    ));
                }
            }
        }
    }
    if !outcomes.is_empty() {
        l.push(String::new());
        l.push("What came of your last decisions:".into());
        for o in outcomes { l.push(format!("  {o}")); }
    }
    if !private.is_empty() {
        l.push(String::new());
        l.push("Your private journal (yours alone; no one else reads it):".into());
        for (y, t) in private.iter().rev().take(8).rev() { l.push(format!("  {y}: {t}")); }
    }
    if let Some(unwritten) = view.get("works_awaiting_your_text").and_then(|v| v.as_array()) {
        l.push(String::new());
        l.push("You have finished these written works, but their text has not been composed. Use the compose order to write the full text of each:".into());
        for w in unwritten {
            l.push(format!("  {} ({}): about {}", s(&w["title"]), s(&w["kind"]), s(&w["about"])));
        }
    }
    l.join("\n") + "\n"
}

/// What came of an order, told to the one who gave it.
pub fn outcome(st: &State, c: usize, act: &str, a: &serde_json::Map<String, Value>, r: &Result<String, String>) -> String {
    let name = if st.chars.has(c) { st.chars[c].name.clone() } else { String::new() };
    match r {
        Ok(_) => match act {
            "deed" => match a.get("deed").and_then(|d| d.as_str()) { Some(d) => format!("From now on, each year you {}.", deed_phrase(d)), None => "You go where the heroes' guild sends you.".into() },
            "road" => "You take up the hero's road.".into(),
            "ambition" => format!("Your heart turns to {}.", a.get("ambition").and_then(|x| x.as_str()).unwrap_or("something new")),
            "policy" => format!("Your will on {} is made known.", a.get("question").and_then(|x| x.as_str()).map(question_phrase).unwrap_or("that matter")),
            "war" => "War is declared.".into(),
            "peace" => "Peace is made.".into(),
            "stance" => match a.get("stance").and_then(|x| x.as_str()) {
                Some("flee") => "If they come for you, you will slip away.".into(), Some("fight") => "If they come for you, you will fight.".into(),
                Some(_) => "If they come for you, you will submit.".into(), None => "If they come for you, you will answer as your nature bids.".into() },
            "plot" => if a.get("on").and_then(|x| x.as_bool()) == Some(true) { "You begin to plot.".into() } else { "You plot against no one.".into() },
            "compose" => format!("You write the full text of {}.", a.get("work").and_then(|x| x.as_str()).unwrap_or("your work")),
            "path" => match a.get("path").and_then(|x| x.as_str()) { Some(p) => format!("You give your days to the way of {p}.", p = p.trim()), None => "You follow the way your nature leads you.".into() },
            "talk" => match r { Ok(t) => talk_told(t, &name), _ => "You talk.".into() },
            _ => match r { Ok(t) if !t.is_empty() => second_person(t, &name), _ => "It is done.".into() },
        },
        Err(e) => {
            let e = if e.contains("not again before") { "your heart is not ready to turn again so soon".to_string() } else { e.replace(&name, "you").replace(" their ", " your ").replace(" they ", " you ").replace(" is not ", " are not ") };
            format!("That could not be done: {e}.")
        }
    }
}

/// A conversation told to the one who held it: the narration in the second person, what was said left as it was said.
pub fn talk_told(text: &str, name: &str) -> String {
    let mut out = String::new();
    for (i, seg) in text.split('"').enumerate() {
        if i % 2 == 1 { out.push('"'); out.push_str(seg); out.push('"'); continue; }
        let s = seg.replace(&format!("{name}: "), "You: ");
        let lead = s.trim_start();
        let s = if lead.starts_with(name) && !lead.starts_with(&format!("{name}:")) {
            let pad = &s[..s.len() - lead.len()];
            let trail = &lead[lead.trim_end().len()..];
            format!("{pad}{}{trail}", second_person(lead.trim_end(), name))
        } else { s };
        let s = s.replace(&format!("({name} could"), "(You could").replace(&format!("{name}'s"), "your").replace(&format!(" {name} "), " you ")
            .replace(&format!(" {name}."), " you.").replace(&format!(" {name},"), " you,").replace(&format!(" {name})"), " you)").replace(&format!(" {name}:"), " you:");
        out.push_str(&s);
    }
    out
}

/// What townsfolk were heard saying about the year's news (`State::overheard`), for the dispatch.
pub fn overheard(st: &State, c: usize, news: &[Value]) -> Vec<String> {
    let cats: Vec<(String, String)> = news.iter().map(|n| (n[1].as_str().unwrap_or("").to_string(), n[2].as_str().unwrap_or("").to_string())).collect();
    let refs: Vec<(&str, &str)> = cats.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
    st.overheard(c, &refs).into_iter().filter_map(|l| scrub(&l)).collect()
}

/// A line of what a person did, told to them: "Vaelith courts Eilriel, who does not return their feeling." is "You
/// court Eilriel, who does not return your feeling."
pub fn second_person(text: &str, name: &str) -> String {
    let t = scrub(text).unwrap_or_else(|| text.to_string());
    let verb = |w: &str| -> String {
        match w {
            "is" => "are".into(), "has" => "have".into(), "does" => "do".into(), "goes" => "go".into(),
            _ if w.ends_with("ies") && w.len() > 4 => format!("{}y", &w[..w.len() - 3]),
            _ if w.ends_with("ches") || w.ends_with("shes") || w.ends_with("sses") || w.ends_with("xes") || w.ends_with("zes") => w[..w.len() - 2].to_string(),
            _ if w.ends_with('s') && !w.ends_with("ss") => w[..w.len() - 1].to_string(),
            _ => w.to_string(),
        }
    };
    let mut out = vec![];
    for sentence in t.split_inclusive(". ") {
        let st = sentence;
        let st = if let Some(rest) = st.strip_prefix(&format!("{name} ")).or_else(|| st.strip_prefix(&format!("{name}'s "))) {
            if st.starts_with(&format!("{name}'s ")) { format!("Your {rest}") } else {
                let (w, more) = rest.split_once(' ').unwrap_or((rest, ""));
                and_verbs(format!("You {}{}{more}", verb(w), if more.is_empty() { "" } else { " " }), &verb)
            }
        } else if let Some(rest) = st.strip_prefix("They ") {
            let (w, more) = rest.split_once(' ').unwrap_or((rest, ""));
            and_verbs(format!("You {}{}{more}", verb(w), if more.is_empty() { "" } else { " " }), &verb)
        } else { st.to_string() };
        out.push(st);
    }
    let t = out.concat();
    let t = t.replace(&format!(" {name}'s "), " your ").replace(&format!("for {name}"), "for you").replace(&format!("take {name}"), "take you")
        .replace(&format!("come for {name}"), "come for you").replace(&format!(" {name},"), " you,").replace(&format!(" {name}."), " you.");
    t.replace(" their ", " your ").replace(" them.", " you.").replace(" them,", " you,").replace(" them ", " you ").replace(" themself", " yourself")
}

/// The later verbs of a sentence whose subject became "you": "and fails" is "and fail", ", loses the war" is ", lose
/// the war". Only the verbs the acts tell with are turned, so a name or a noun after a comma is left as it is.
fn and_verbs(t: String, verb: &dyn Fn(&str) -> String) -> String {
    const VERBS: [&str; 22] = ["is", "fails", "wins", "loses", "takes", "flees", "becomes", "burns", "grows", "finds", "masters", "gives", "tries", "asks",
                               "sets", "makes", "buys", "offers", "keeps", "rules", "breaks", "learns"];
    let mut t = t;
    for v in VERBS {
        let to = verb(v);
        for (a, b) in [(format!(", and {v} "), format!(", and {to} ")), (format!(", and {v}."), format!(", and {to}.")), (format!(", {v} "), format!(", {to} "))] {
            t = t.replace(&a, &b);
        }
    }
    t
}

fn cap(s: &str) -> String { let mut c = s.chars(); c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default() }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bookkeeping_is_taken_out_of_what_is_heard() {
        assert_eq!(scrub("**Ithriel (Elf Knight 100) casts Dawn Unending**, the first tenth-tier spell.").unwrap(), "Ithriel casts Dawn Unending, the first tenth-tier spell.");
        assert_eq!(scrub("Lorion I of the Line of Ilidell is crowned, chosen by the great (legitimacy 62).").unwrap(), "Lorion I of the Line of Ilidell is crowned, chosen by the great.");
        assert_eq!(scrub("Ithriel (Elf Archmage 30) reaches level 30 and becomes an Archmage.").unwrap(), "Ithriel grows in power and becomes an Archmage.");
        for meta in ["**God.** Ithriel gains the trait starblood.", "From now on, The Archmage makes their choices.", "The gods turn their eyes on them, aged 150.",
                     "The Archmage plays Ithriel from year 200.", "At 110: level 1 Ranger, renown 0, married to Eiliel, 1 child living, 0 gold; health 5, stress 5."] {
            assert!(scrub(meta).is_none(), "{meta} was kept");
        }
    }

    #[test]
    fn what_was_done_is_told_to_the_one_who_did_it() {
        assert_eq!(second_person("Vaelith courts Eilriel (Elf Druid 9), who does not return their feeling.", "Vaelith"), "You court Eilriel, who does not return your feeling.");
        assert_eq!(second_person("Vaelith teaches Thinriel in enchanting.", "Vaelith"), "You teach Thinriel in enchanting.");
        assert_eq!(second_person("Vaelith tries to steal the Black Grail, but cannot get at it.", "Vaelith"), "You try to steal the Black Grail, but cannot get at it.");
        assert_eq!(second_person("Vaelith's study of the ninth circle comes to nothing this time.", "Vaelith"), "Your study of the ninth circle comes to nothing this time.");
        assert_eq!(second_person("Vaelith tries to take Aelhil by force, and fails. They flee into exile.", "Vaelith"), "You try to take Aelhil by force, and fail. You flee into exile.");
        assert_eq!(second_person("Vaelith rises against Calethor I, wins the war for the throne, and is crowned in the Sylvan Court.", "Vaelith"),
                   "You rise against Calethor I, win the war for the throne, and are crowned in the Sylvan Court.");
        assert_eq!(second_person("Vaelith asks Thinriel (Elf Wizard 9) to marry them, and is refused.", "Vaelith"), "You ask Thinriel to marry you, and are refused.");
    }

    #[test]
    fn a_conversation_is_told_to_the_one_who_held_it_with_what_was_said_untouched() {
        let heard = talk_told("Cedias pushes the plate nearer Tamsin as if feeding were the first duty. Cedias: \"Magic is a loan, Tamsin, and Tamsin's debts are her own.\" \
            Tamsin lays the praise on with the trowel Cedias prefers. Cedias: \"I have heard flattery in better rooms.\" Tamsin: \"Then hear it once more.\" \
            (Tamsin could ask Cedias about the ruin, the relic and what troubles them.)", "Tamsin");
        assert_eq!(heard, "Cedias pushes the plate nearer you as if feeding were the first duty. Cedias: \"Magic is a loan, Tamsin, and Tamsin's debts are her own.\" \
            You lay the praise on with the trowel Cedias prefers. Cedias: \"I have heard flattery in better rooms.\" You: \"Then hear it once more.\" \
            (You could ask Cedias about the ruin, the relic and what troubles them.)");
    }


    /// A played person's dispatch tells them their titles and claims in sentences of their own (rules 42).
    #[test]
    fn a_dispatch_tells_titles_and_claims() {
        let lines = ["You hold the Duchy of Marash, under the law of primogeniture.", "Through your mother you have a weak claim on the Kingdom of Grimdum."];
        let view = json!({"name": "Tamsin", "age": 30, "people": "Humans", "your_titles_and_claims": lines});
        let d = dispatch(300, &view, &[], &[], &[], &[]);
        for l in lines { assert!(d.lines().any(|x| x == l), "{l} is not told in\n{d}"); }
    }
}

