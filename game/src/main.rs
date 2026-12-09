//! Ageforge: the Realm of Ages, played in the terminal.
//!
//!     ageforge                                   the game
//!     ageforge run --years 1000 --seed 7 --dir D  run without the interface (resumes the world in D if there is one;
//!                                                --fresh starts it again, and only a folder holding a world is cleared;
//!                                                --nudge N founds it under a harmless nudge, kept in its record)
//!     ageforge stats A B                         compare two folders of worlds seed by seed, from their metrics.json
//!     ageforge stats --spread BASE CAND          judge a change against the spread of the baseline's nudged worlds
//!     ageforge verify --dir D                    check a world's snapshot against its record (replays the record)
//!     ageforge run ... --agents SEATS.json       seat agent programs before the years run (`agents`, tools/agents/)
//!     ageforge run ... --preset NAME --settings FILE.json --set KEY=VALUE --land PCT --seats H,E,D,O ...
//!                                                found a new world under settings; a world keeps the settings it was
//!                                                founded under, and a run that names others does not resume it
//!     ageforge settings                          every setting a world may be founded under, and the presets

mod agents;
mod books;
mod events;
mod files;
mod kit;
mod god;
mod immersion;
mod landfile;
mod map;
mod news;
mod pages;
mod session;
mod sheet;
mod stats;
mod ui;
mod voice;

use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;

use world::settings::{given, preset, Kind, WorldSettings, FIELDS, GROUPS, PRESETS};

/// What `ageforge --help` prints.
const HELP: &str = "ageforge                  play
ageforge run --years N --seed S --dir D [--fresh] [--width W --height H] [--nudge N] [--agents SEATS.json]
             [--preset NAME] [--settings FILE.json] [--set KEY=VALUE ...]
             [--land PCT] [--landmasses N] [--seats H,E,D,O] [--seat-pop PCT] [--towns N] [--max-realms N]
             [--map FILE]
                          a new world is founded under the settings given, on the land in FILE when one is
                          given (a picture or a text grid; it sets the size); a world resumed keeps its own
ageforge settings         list every setting a world may be founded under, and the presets
ageforge map check FILE   read a land file and say what a world founded on it would stand on
ageforge map export --out FILE (--dir D | --seed S [--width W --height H] [settings])
                          write a world's land, or the land a seed grows, as a picture (.png) or a text
                          grid (.txt) to draw over
ageforge stats A B        compare two folders of worlds, seed by seed (B over A)
ageforge stats --spread BASE CAND
                          judge CAND against the spread of BASE's plain and nudged worlds
ageforge verify --dir D   check a world's snapshot against its record, by replaying the record";

fn arg(args: &[String], name: &str) -> Option<String> { args.iter().position(|a| a == name).and_then(|i| args.get(i + 1).cloned()) }

/// The value after a flag: none when the flag is absent, and a refusal, never a default, when it is there with nothing
/// after it. `what` is what it needs, in words ("a folder").
fn value(args: &[String], name: &str, what: &str) -> std::io::Result<Option<String>> {
    match args.iter().position(|a| a == name) {
        None => Ok(None),
        Some(i) => match args.get(i + 1) {
            Some(v) if !v.is_empty() => Ok(Some(v.clone())),
            Some(_) => Err(std::io::Error::other(format!("{name} needs {what} after it, and what follows it is empty"))),
            None => Err(std::io::Error::other(format!("{name} needs {what} after it"))),
        },
    }
}

/// The flags `ageforge run` takes besides the settings', and whether a value follows each.
const RUN_FLAGS: [(&str, bool); 9] = [("--years", true), ("--seed", true), ("--dir", true), ("--fresh", false), ("--width", true), ("--height", true),
                                      ("--nudge", true), ("--agents", true), ("--map", true)];

/// The flags that name settings, each followed by a value (`settings_from` reads them, with the short forms in `SHORT`).
const SETTINGS_FLAGS: [&str; 3] = ["--preset", "--settings", "--set"];

/// Every word after a command is a flag it takes or the value of one, and anything else is refused, never passed
/// over: a flag misspelt (`--max-realm 30`) or given as `--flag=value` would otherwise found the plain world without
/// a word. `own` are the command's own flags, each with whether a value follows it and each given once at most, and
/// `settings` says the flags that name settings are taken too. A value is never empty and never begins as a flag does:
/// `--dir "$world"` with the variable unset would otherwise make the world in the folder the game was started in, and
/// `--dir --nosuch` a folder of that name. A flag whose value is missing at the end is left to the reading of that
/// flag, which says what it needs.
fn only_flags(args: &[String], from: usize, command: &str, own: &[(&str, bool)], settings: bool) -> std::io::Result<()> {
    let bad = std::io::Error::other;
    let known = |name: &str| -> Option<bool> {
        own.iter().find(|f| f.0 == name).map(|f| f.1)
            .or_else(|| (settings && (SETTINGS_FLAGS.contains(&name) || SHORT.iter().any(|s| s.0 == name))).then_some(true))
    };
    let flag_of = |word: &str| -> String { word.split_once('=').map_or(word, |p| p.0).to_string() };
    let mut seen: Vec<String> = vec![];
    let mut i = from;
    while let Some(word) = args.get(i) {
        let name = flag_of(word);
        let Some(valued) = known(&name) else {
            return Err(bad(if word.starts_with('-') { format!("{}: `ageforge {command}` takes no such flag (see `ageforge --help`)", given(word)) }
                           else if word.is_empty() { format!("an empty word: `ageforge {command}` takes a value only after the flag it belongs to (see `ageforge --help`)") }
                           else { format!("{}: `ageforge {command}` takes a value only after the flag it belongs to, and this follows none (see `ageforge --help`)", given(word)) }));
        };
        if name.len() != word.len() {
            return Err(bad(format!("{}: a flag and its value are given apart, as `{name} {}`", given(word), given(&word[name.len() + 1..]))));
        }
        if valued {
            match args.get(i + 1) {
                Some(next) if next.is_empty() => return Err(bad(format!("{name} needs a value after it, and what follows it is empty"))),
                Some(next) if next.starts_with("--") && known(&flag_of(next)).is_some() => {
                    return Err(bad(format!("{name} needs a value after it, and what follows it is the flag {}", given(next))));
                }
                Some(next) if next.starts_with("--") => {
                    return Err(bad(format!("{name} needs a value after it, and what follows it, {}, begins as a flag does (a name that begins with -- is given as ./{})",
                                           given(next), given(next))));
                }
                _ => {}
            }
        }
        // one of the command's own flags given twice was read once, the first time, and the second passed over
        // (`--set` and the short forms are given as often as wanted, and each stands over the one before)
        if own.iter().any(|f| f.0 == name) {
            if seen.contains(&name) { return Err(bad(format!("{name} is given twice; give it once"))); }
            seen.push(name);
        }
        i += if valued { 2 } else { 1 };
    }
    Ok(())
}

/// A number given on the command line: its default when the flag is absent, and a refusal, never a guess, when the
/// flag is there with no value, a value that is not a number, or one below `min`.
fn num<T: std::str::FromStr + PartialOrd + std::fmt::Display + Copy>(args: &[String], name: &str, default: T, min: T) -> std::io::Result<T> {
    let Some(i) = args.iter().position(|a| a == name) else { return Ok(default) };
    let Some(v) = args.get(i + 1) else { return Err(std::io::Error::other(format!("{name} needs a number after it"))) };
    match v.parse::<T>() {
        Ok(n) if n >= min => Ok(n),
        Ok(_) => Err(std::io::Error::other(format!("{name} {v}: it must be {min} or more"))),
        Err(_) => Err(std::io::Error::other(format!("{name} {v}: that is not a whole number"))),
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let r = match args.get(1).map(|s| s.as_str()) {
        Some("run") => batch(&args),
        Some("stats") => stats(&args),
        Some("verify") => verify(&args),
        Some("settings") => list_settings(),
        Some("map") => map_command(&args),
        Some("--help") | Some("-h") => { println!("{HELP}"); Ok(()) }
        None => {
            use std::io::IsTerminal;
            if std::io::stdout().is_terminal() && std::io::stdin().is_terminal() { ui::run() } else {
                Err(std::io::Error::other("the game needs a terminal to draw in; without one, use `ageforge run` (see `ageforge --help`)"))
            }
        }
        Some(other) => Err(std::io::Error::other(format!("{other}: there is no such command (see `ageforge --help`)"))),
    };
    if let Err(e) = r {
        eprintln!("ageforge: {e}");
        std::process::exit(1);
    }
}

/// Print a progress line; a closed pipe (the output piped into `head`) is not a reason to stop the world.
macro_rules! say { ($($t:tt)*) => { let _ = writeln!(std::io::stdout(), $($t)*); } }

/// A world's snapshot checked against its record (`session::verify`).
fn verify(args: &[String]) -> std::io::Result<()> {
    only_flags(args, 2, "verify", &[("--dir", true)], false)?;
    let Some(dir) = value(args, "--dir", "the folder of a world")? else { return Err(std::io::Error::other("ageforge verify --dir D: the folder of a world")) };
    let text = session::verify(&PathBuf::from(dir)).map_err(std::io::Error::other)?;
    say!("{text}");
    Ok(())
}

/// A land file read for a founding, and what it holds, to be told once the land is used: `--map FILE` and
/// `ageforge map check FILE`.
fn land_from(file: &str) -> std::io::Result<(landfile::Land, Vec<String>)> {
    let land = landfile::read(Path::new(file)).map_err(std::io::Error::other)?;
    let told = landfile::report(&land);
    Ok((land, told))
}

/// `ageforge map check FILE` and `ageforge map export`: a land read and told, and a land written out to draw over.
fn map_command(args: &[String]) -> std::io::Result<()> {
    let usage = "ageforge map check FILE, or ageforge map export --out FILE (--dir D | --seed S [--width W --height H] [settings])";
    match args.get(2).map(|s| s.as_str()) {
        Some("check") => {
            let (Some(file), None) = (args.get(3), args.get(4)) else { return Err(std::io::Error::other(format!("ageforge map check FILE: one land file ({usage})"))) };
            for line in land_from(file)?.1 { say!("{line}"); }
            Ok(())
        }
        Some("export") => {
            only_flags(args, 3, "map export", &[("--out", true), ("--dir", true), ("--seed", true), ("--width", true), ("--height", true)], true)?;
            let Some(out) = arg(args, "--out").map(PathBuf::from) else { return Err(std::io::Error::other("ageforge map export needs --out FILE: a name ending in .png or .txt")) };
            let text = match out.extension().and_then(|e| e.to_str()).map(|e| e.to_ascii_lowercase()).as_deref() {
                Some("png") => false,
                Some("txt") => true,
                _ => return Err(std::io::Error::other(format!("--out {}: a land is written as a picture (.png) or a text grid (.txt)", out.display()))),
            };
            // nothing a player drew is ever written over
            let there = || std::io::Error::other(format!("{} is there already; choose another name, or move it aside", out.display()));
            if std::fs::symlink_metadata(&out).is_ok() { return Err(there()); }
            let (land, of, dice) = match value(args, "--dir", "the folder of a world")? {
                Some(dir) => {
                    if args.iter().any(|a| a == "--seed") { return Err(std::io::Error::other("give --dir (a world's land as it now stands) or --seed (the land a seed grows), not both")); }
                    if args.iter().any(|a| a == "--width" || a == "--height") || settings_from(args)?.is_some() {
                        return Err(std::io::Error::other("a world's land is of its own size and founding: give a size or settings with --seed, not with --dir"));
                    }
                    let (land, of) = session::land_now(Path::new(&dir)).map_err(|e| std::io::Error::other(format!("{dir}: {e}")))?;
                    (land, of, vec![])
                }
                None => {
                    let seed: u64 = num(args, "--seed", 1, 0)?;
                    let (width, height): (usize, usize) = (num(args, "--width", 480, 0)?, num(args, "--height", 270, 0)?);
                    if !landfile::SIDE.contains(&width) || !landfile::SIDE.contains(&height) {
                        return Err(std::io::Error::other(format!("a world is between 16 and 4096 cells a side, not {width} x {height}")));
                    }
                    let settings = settings_from(args)?.unwrap_or_default();
                    let told = settings.told();
                    // the settings this land was grown under that also moved the seed's draws (`SHAPING_DRAWS`)
                    let dice: Vec<&str> = settings.differing().into_iter().filter(|k| world::settings::SHAPING_DRAWS.contains(k)).collect();
                    let f = session::Founding { settings, ..session::Founding::plain(seed, width, height) };
                    let (_, st) = session::Session::founding("land", &f).map_err(std::io::Error::other)?;
                    let with = if told.is_empty() { String::new() } else { format!(", founded with {}", told.join("; ")) };
                    (st.map.terrain.clone(), format!("the land of seed {seed} at {width} x {height}{with}"), dice)
                }
            };
            let bytes = if text { landfile::write_text(&land).into_bytes() } else { landfile::write_png(&land).map_err(std::io::Error::other)? };
            // made new or not at all, so nothing is written over and nothing is written through a link
            let mut file = std::fs::OpenOptions::new().write(true).create_new(true).open(&out)
                .map_err(|e| if e.kind() == std::io::ErrorKind::AlreadyExists { there() } else { e })?;
            file.write_all(&bytes)?;
            say!("wrote {of} to {} ({} x {} cells)", out.display(), land.w, land.h);
            say!("draw over it, then found a world on it with: ageforge run --map {} --dir D", out.display());
            // A land of the plain settings given back as it is founds the world it was grown in. One grown under a
            // setting that moved the seed's draws does not, and its maker is told before finding out.
            if !dice.is_empty() {
                say!("it was grown under {}, which also {} the seed's dice, and a world on a land of its own is founded without {}: given back as it is, \
                      this land founds another world than the one it was grown in",
                     dice.join(" and "), if dice.len() == 1 { "turns" } else { "turn" }, if dice.len() == 1 { "it" } else { "them" });
            }
            Ok(())
        }
        Some(other) => Err(std::io::Error::other(format!("map {other}: there is no such command ({usage})"))),
        None => Err(std::io::Error::other(usage)),
    }
}

/// The short forms `ageforge run` takes for the settings most often set, and the setting each stands for.
const SHORT: [(&str, &str); 6] = [("--land", "land_pct"), ("--landmasses", "landmasses"), ("--seats", "seats"), ("--seat-pop", "seat_pop_pct"),
                                  ("--towns", "towns"), ("--max-realms", "max_realms")];

/// The presets' names on the command line, for a message.
fn preset_names() -> String { PRESETS.iter().map(|p| p.0).collect::<Vec<_>>().join(", ") }

/// Every setting a world may be founded under, by its heading, the short forms, and the presets with what each sets:
/// what `ageforge settings` prints. All of it is drawn from `FIELDS` and `PRESETS`, so it cannot fall out of step.
fn settings_table() -> String {
    let plain = WorldSettings::default();
    let mut out = String::from("The settings a world is founded under. Give them to `ageforge run` as --set KEY=VALUE, in a file with \
                                --settings FILE.json, or as a preset with --preset NAME. A world's record keeps only those that differ \
                                from the default, and a world resumed keeps its own.\n\n");
    let (k, s, d, h) = ("key", "setting", "default", "holds for");
    out += &format!("  {k:<14} {s:<56} {d:<19} {h:<11} may be\n");
    for g in GROUPS {
        out += &format!("\n{g}\n");
        for f in FIELDS.iter().filter(|f| f.group == g) {
            let may = match f.kind {
                Kind::Whole { min, max, zero, unit } => format!("{min}{unit} to {max}{unit}{}", zero.map(|z| format!(", or 0 for {z}")).unwrap_or_default()),
                Kind::Words(w) => w.join(", "),
                Kind::Peoples { max } => format!("0 to {max} for each people, not all 0"),
            };
            let lasts = if f.whole_life { "whole life" } else { "founding" };
            out += &format!("  {:<14} {:<56} {:<19} {lasts:<11} {may}\n", f.key, f.label, plain.text(f.key));
        }
    }
    out += &format!("\nShort forms: {}\n", SHORT.iter().map(|(flag, key)| format!("{flag} for {key}")).collect::<Vec<_>>().join(", "));
    out += "\nPresets (a world's record keeps a preset's values, never its name):\n";
    for (name, label) in PRESETS {
        let told = preset(name).map(|p| p.told()).unwrap_or_default();
        let what = if told.is_empty() { "every setting at its default".to_string() } else { told.join("; ") };
        out += &format!("  {name:<19} {label}: {what}\n");
    }
    out
}

/// `ageforge settings`.
fn list_settings() -> std::io::Result<()> {
    say!("{}", settings_table().trim_end());
    Ok(())
}

/// The settings a run founds its world under: a preset (`--preset NAME`), then a file (`--settings FILE.json`), then
/// `--set KEY=VALUE` and the short forms in the order they are given, each standing over what came before. A preset
/// and a file are each given once at most: a second is refused, never passed over. None when the run names no
/// settings at all, so a world it resumes is held to its own and a new world is the plain one. Anything that cannot
/// be read is refused, with the flag that gave it, before anything is made or cleared.
fn settings_from(args: &[String]) -> std::io::Result<Option<WorldSettings>> {
    let bad = std::io::Error::other;
    for (flag, what) in [("--preset", "one preset"), ("--settings", "one file")] {
        if args.iter().filter(|a| a.as_str() == flag).count() > 1 {
            return Err(bad(format!("{flag} is given more than once; give {what}, and change single settings with --set")));
        }
    }
    let mut set = WorldSettings::default();
    let mut named = false;
    if let Some(i) = args.iter().position(|a| a == "--preset") {
        let Some(name) = args.get(i + 1) else { return Err(bad("--preset needs the name of a preset after it (see `ageforge settings`)".to_string())) };
        set = preset(name).ok_or_else(|| bad(format!("--preset {}: there is no such preset; the presets are {}", given(name), preset_names())))?;
        named = true;
    }
    if let Some(i) = args.iter().position(|a| a == "--settings") {
        let Some(file) = args.get(i + 1) else { return Err(bad("--settings needs a file after it: a JSON object of settings".to_string())) };
        set = settings_file(Path::new(file), set).map_err(|e| bad(format!("--settings {file}: {e}")))?;
        named = true;
    }
    for (i, flag) in args.iter().enumerate() {
        let short = SHORT.iter().find(|s| s.0 == flag.as_str()).map(|s| s.1);
        if flag != "--set" && short.is_none() { continue; }
        let Some(value) = args.get(i + 1) else { return Err(bad(format!("{flag} needs a value after it (see `ageforge settings`)"))) };
        let (key, text) = match short {
            Some(k) => (k, value.as_str()),
            None => value.split_once('=').ok_or_else(|| bad(format!("--set {}: a setting is given as KEY=VALUE, as land_pct=45", given(value))))?,
        };
        set.set_text(key.trim(), text).map_err(|e| {
            // `--land` is the share of the map that is land; a land drawn in a file goes with `--map`
            let is_file = [".png", ".txt"].iter().any(|x| value.to_ascii_lowercase().ends_with(x));
            let hint = if flag == "--land" && is_file { " (a land of your own, drawn in a file, is given with --map FILE)" } else { "" };
            bad(format!("{flag} {}: {e}{hint}", given(value)))
        })?;
        named = true;
    }
    Ok(named.then_some(set))
}

/// The settings a file holds, over `base`: a JSON object of settings as a world's record holds them
/// (`{"land_pct": 45, "seats": [12, 12, 0, 12]}`), and optionally `"preset"`, whose values are taken first in place
/// of `base`, so a preset named in the file stands over one named by `--preset`.
fn settings_file(path: &Path, base: WorldSettings) -> Result<WorldSettings, String> {
    let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let v: serde_json::Value = serde_json::from_str(&text).map_err(|e| format!("it is not JSON ({e})"))?;
    let Some(m) = v.as_object() else { return Err("it holds no object of settings: write them as {\"land_pct\": 45, \"seats\": [12, 12, 0, 12]}".to_string()) };
    let mut set = base;
    if let Some(p) = m.get("preset") {
        let name = p.as_str().ok_or_else(|| format!("its preset is a name, not {}", given(&p.to_string())))?;
        set = preset(name).ok_or_else(|| format!("there is no preset called {}; the presets are {}", given(name), preset_names()))?;
    }
    for (k, x) in m.iter().filter(|(k, _)| k.as_str() != "preset") { set.set(k, x)?; }
    Ok(set)
}

/// Two sets of worlds compared seed by seed (`stats::compare`): A is the set before a change, B the set after. With
/// `--spread`, the candidate's medians against the spread of the baseline's plain and nudged worlds (`stats::spread`).
fn stats(args: &[String]) -> std::io::Result<()> {
    let spread = args.get(2).is_some_and(|a| a == "--spread");
    let at = if spread { 3 } else { 2 };
    let (Some(a), Some(b), None) = (args.get(at), args.get(at + 1), args.get(at + 2)) else {
        return Err(std::io::Error::other(if spread { "ageforge stats --spread BASE CAND: two folders of worlds, each holding its plain worlds and its nudged ones (ageforge run --nudge 1, --nudge 2)" }
                                          else { "ageforge stats A B: two folders of worlds, each world grown by `ageforge run`" }));
    };
    let (a, b) = (PathBuf::from(a), PathBuf::from(b));
    let text = if spread { stats::spread(&a, &b) } else { stats::compare(&a, &b) }.map_err(std::io::Error::other)?;
    say!("{}", text.trim_end());
    Ok(())
}

/// Seat the seats a file names (`agents::Spec`, with `character` saying who each plays), unless a seat of that name is
/// at the table already: running the same world again with the same file seats nobody twice. Random picks fall the
/// same way for the same world and file.
fn seat_from_file(s: &std::sync::Arc<session::Session>, file: &std::path::Path) -> std::io::Result<()> {
    let text = std::fs::read_to_string(file).map_err(|e| std::io::Error::other(format!("{}: {e}", file.display())))?;
    let v: serde_json::Value = serde_json::from_str(&text).map_err(|e| std::io::Error::other(format!("{}: {e}", file.display())))?;
    let list = v.get("seats").and_then(|x| x.as_array()).or(v.as_array()).cloned()
        .ok_or_else(|| std::io::Error::other(format!("{}: a seat file is a list of seats, or an object with one under \"seats\"", file.display())))?;
    let mut dice = god::Dice::seeded(s.seed() ^ (s.year_now.load(Ordering::SeqCst) as u64).rotate_left(17));
    let year = s.year_now.load(Ordering::SeqCst);
    for (i, e) in list.iter().enumerate() {
        let mut spec = agents::Spec::from_json(e).map_err(|x| std::io::Error::other(format!("{} seat {}: {x}", file.display(), i + 1)))?;
        if session::lk(&s.table.seats).iter().any(|seat| seat.spec.name == spec.name) { say!("{} is seated already", spec.name); continue; }
        if let Some(ay) = spec.arrive_year {
            if ay > year {
                let design = e.get("character").and_then(|x| x.as_object()).cloned();
                spec.paused = true;
                spec.design = design;
                spec.person = None;
                let name = spec.name.clone();
                s.table.add(spec);
                say!("staged {name}: arrives in year {ay}");
                continue;
            }
        }
        let pick = agents::Pick::from_json(e.get("character").unwrap_or(&serde_json::Value::Null)).map_err(|x| std::io::Error::other(format!("{} seat {}: {x}", file.display(), i + 1)))?;
        let name = spec.name.clone();
        let c = agents::seat(s, spec, pick, &mut dice).map_err(|x| std::io::Error::other(format!("{name}: {x}")))?;
        let who = { let st = session::lk(&s.world); sheet::full_name(&st, c) };
        say!("seated {name}: plays {who} (#{c})");
    }
    if let Some(sh) = v.get("stronghold").and_then(|x| x.as_object()) {
        let mut a = sh.clone();
        let realm_key = a.get("realm").and_then(|r| r.as_u64()).unwrap_or(0) as usize;
        a.insert("realm".into(), serde_json::json!(realm_key));
        match s.god("create_stronghold", a) { Ok(t) => { say!("{t}"); }, Err(e) => { say!("stronghold: {e}"); } }
    }
    Ok(())
}

/// Years without the interface: the chronicle, the books, a map each century and a decade log.
fn batch(args: &[String]) -> std::io::Result<()> {
    only_flags(args, 2, "run", &RUN_FLAGS, true)?;
    let years: i64 = num(args, "--years", 1000, 0)?;
    let seed: u64 = num(args, "--seed", 1, 0)?;
    let mut width: usize = num(args, "--width", 480, 0)?;
    let mut height: usize = num(args, "--height", 270, 0)?;
    let dir = PathBuf::from(value(args, "--dir", "a folder for the world")?.unwrap_or_else(|| "realm_run".into()));
    // read before anything is founded, so a flag with its file missing is refused with nothing made
    let seats_file = value(args, "--agents", "a file of seats")?;
    // A land of the player's own, read before anything is founded or cleared. It is the size of its world: it sets
    // the size, and a size given beside it must be its own.
    let map_file = match args.iter().position(|a| a == "--map") {
        Some(i) => Some(args.get(i + 1).cloned().ok_or_else(|| std::io::Error::other("--map needs a land file after it: a picture (.png) or a text grid"))?),
        None => None,
    };
    let mut land_told: Vec<String> = vec![];
    let land = match &map_file {
        Some(file) => {
            let (l, told) = land_from(file)?;
            land_told = told;
            // only a size that was given is held against the land's
            let asked: Vec<String> = [("--width", width, l.grid.w), ("--height", height, l.grid.h)].into_iter()
                .filter(|&(flag, want, has)| args.iter().any(|a| a == flag) && want != has).map(|(flag, want, _)| format!("{flag} {want}")).collect();
            if !asked.is_empty() {
                return Err(std::io::Error::other(format!(
                    "{file} is {} x {} cells, and {} was asked for: a land is the size of its world, so leave the size out or give the land's own",
                    l.grid.w, l.grid.h, asked.join(" and "))));
            }
            (width, height) = (l.grid.w, l.grid.h);
            Some(world::geography::rimmed(&l.grid))
        }
        None => None,
    };
    let fresh = args.iter().any(|a| a == "--fresh");
    let nudge: Option<u64> = if args.iter().any(|a| a == "--nudge") { Some(num(args, "--nudge", 0, 0)?) } else { None };
    let given = settings_from(args)?;
    // on a land of its own a world takes none of the settings that shape a seed's land: they are left out, and said
    let (given, shaping) = match (given, land.is_some()) {
        (Some(g), true) => { let (kept, dropped) = g.on_given_land(); (Some(kept), dropped) }
        (g, _) => (g, vec![]),
    };
    if !(16..=4096).contains(&width) || !(16..=4096).contains(&height) {
        return Err(std::io::Error::other(format!("a world is between 16 and 4096 cells a side, not {width} x {height}")));
    }
    if dir.exists() && !dir.is_dir() {
        return Err(std::io::Error::other(format!("{} is a file, not a folder; choose a folder for the world", dir.display())));
    }
    let is_world = session::is_world_dir(&dir);
    if !is_world && dir.join("meta.json").exists() {
        return Err(std::io::Error::other(format!(
            "{} has a meta.json this game cannot read as a world (damaged, or another program's); nothing was changed. \
             Move it aside, or choose a new folder", dir.display())));
    }
    if is_world && !fresh {
        let m = std::fs::read_to_string(dir.join("meta.json")).ok().and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok());
        // the nudge is part of the world's founding: a world is not re-founded under another one by resuming it
        let had = m.as_ref().map(session::nudge_of).transpose().map_err(std::io::Error::other)?.unwrap_or(0);
        if let Some(n) = nudge.filter(|&n| n != had) {
            return Err(std::io::Error::other(format!(
                "{} holds a world founded under nudge {had}, and a nudge is given only when a world is founded: --nudge {n} with --fresh \
                 starts it again under that nudge; nothing was changed", dir.display())));
        }
        // and so is the land it stands on: a run that names a land resumes only the world founded on that land
        if let (Some(g), Some(file)) = (&land, &map_file) {
            let had = m.as_ref().map(|m| m["map"]["cells"].as_str().unwrap_or("").to_string()).unwrap_or_default();
            if landfile::cells_hash(g) != had {
                let on = if had.is_empty() { "its seed's own land" } else { "another land" };
                return Err(std::io::Error::other(format!(
                    "{} holds a world founded on {on}, not the land in {file}, and a land is given only when a world is founded: leave --map out \
                     to resume it as it is, or give it with --fresh to start it again on that land; nothing was changed", dir.display())));
            }
        }
        // and so are its seed and its size: a run that names another of either resumes nothing. One left out is not
        // asked about, and a land that was given has set the size to its own by now
        let other: Vec<String> = [("--seed", seed, "seed"), ("--width", width as u64, "width"), ("--height", height as u64, "height")].into_iter()
            .filter_map(|(flag, want, key)| {
                let had = m.as_ref().and_then(|m| m[key].as_u64())?;
                (args.iter().any(|a| a == flag) && had != want).then(|| format!("{flag} {want} (this world's: {had})"))
            }).collect();
        if !other.is_empty() {
            return Err(std::io::Error::other(format!(
                "{} holds a world of another seed or size than these ({}), and both are given only when a world is founded: leave them out \
                 to resume it as it is, or give them with --fresh to start it again; nothing was changed", dir.display(), other.join("; "))));
        }
        // and so are its settings: a run that names settings resumes only a world founded under the same ones, all of
        // them, so each that differs is named with the world's value and the run's
        if let Some(want) = &given {
            let had = m.as_ref().map(session::settings_of).transpose().map_err(std::io::Error::other)?.unwrap_or_default();
            let differ: Vec<String> = FIELDS.iter().map(|f| f.key).filter(|&k| want.get(k) != had.get(k))
                .map(|k| format!("{k} (this world's: {}; these: {})", had.text(k), want.text(k))).collect();
            if !differ.is_empty() {
                return Err(std::io::Error::other(format!(
                    "{} holds a world founded under other settings than these (they differ in {}), and settings are given only when a world \
                     is founded: name none to resume it as it is, or give these with --fresh to start it again under them; nothing was changed",
                    dir.display(), differ.join("; "))));
            }
        }
    }
    let s = if is_world && !fresh {
        let s = session::Session::load(&dir).map_err(std::io::Error::other)?;
        say!("resumed at year {}: {}", s.year_now.load(Ordering::SeqCst), session::lk(&s.opened));
        s
    } else {
        // Only a folder that holds a world is ever cleared, and only when --fresh asks for it. Anything else that
        // is already there and not empty is left alone.
        if !is_world && std::fs::read_dir(&dir).map(|mut d| d.next().is_some()).unwrap_or(false) {
            return Err(std::io::Error::other(format!(
                "{} is not empty and holds no world (no meta.json); choose a new folder", dir.display())));
        }
        let name = dir.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| "world".into());
        // founded before the old world is cleared: a seed, a nudge or settings that cannot be founded leave it as it was
        let founding = session::Founding { nudge: nudge.unwrap_or(0), settings: given.unwrap_or_default(), land, ..session::Founding::plain(seed, width, height) };
        let (meta, st) = session::Session::founding(&name, &founding)
            .map_err(|e| std::io::Error::other(if is_world { format!("{e}; the world in {} was left as it was", dir.display()) } else { e }))?;
        if is_world { session::clear_world_dir(&dir)?; }
        // A land file in the folder is never removed (`clear_world_dir`): it is left where it is, or set aside under
        // another name when this world stands on another land and needs the name. Which, is said once the world is made.
        let land_path = dir.join(landfile::LAND_FILE);
        let left = std::fs::symlink_metadata(&land_path).is_ok();
        let kept_names = |d: &Path| -> Vec<String> {
            let mut names: Vec<String> = std::fs::read_dir(d).map(|r| r.flatten().map(|e| e.file_name().to_string_lossy().to_string()).collect()).unwrap_or_default();
            names.retain(|n| n.starts_with("terrain.kept") && n.ends_with(".png"));
            names
        };
        let kept_before = kept_names(&dir);
        // the realms it begins with, counted before the world is handed to the session
        let realms = st.realms.iter().filter(|k| !k.extinct).count();
        let s = session::Session::create_from(&dir, meta, st, founding.land.as_ref())?;
        // a world founded under settings says which, and says when it begins with more realms than its cap allows at
        // once (it keeps them); a plain world's run prints what it always has
        for line in &land_told { say!("{line}"); }
        if !shaping.is_empty() {
            say!("left out: {} (these shape the land a seed grows, and this world stands on a land of its own)", shaping.join(", "));
        }
        if left {
            match kept_names(&dir).into_iter().find(|n| !kept_before.contains(n)) {
                Some(aside) => { say!("the {} already in {} was not this land, and was set aside as {aside}", landfile::LAND_FILE, dir.display()); }
                None if founding.land.is_none() => {
                    say!("the {} in {} was left where it was: a land file is never removed. This world stands on its seed's own land and does not use it",
                         landfile::LAND_FILE, dir.display());
                }
                None => {}
            }
        }
        let mut told = founding.settings.told();
        if let Some(file) = &map_file { told.push(format!("a land of its own ({file}, kept in the world's folder as {})", landfile::LAND_FILE)); }
        let cap = founding.settings.max_realms as usize;
        if cap > 0 && realms > cap {
            told.push(format!("it begins with {realms} realms, more than the {cap} at once these settings allow: it keeps them, and no realm rises \
                               on its own until fewer than {cap} remain"));
        }
        if !told.is_empty() { say!("founded with: {}", told.join("; ")); }
        s
    };
    if let Some(file) = seats_file { seat_from_file(&s, &PathBuf::from(file))?; }
    let t0 = std::time::Instant::now();
    let target = s.year_now.load(Ordering::SeqCst).saturating_add(years);
    let mut last = -1;
    let mut waited_on = String::new();
    // The game stops a run when someone followed dies or takes a throne, so the player can look; here nobody is
    // looking, so the run goes on to the years asked for (a played person is always followed).
    let mut idle = 0;
    loop {
    let from = s.year_now.load(Ordering::SeqCst);
    if from >= target || s.ended() || s.broken.load(Ordering::SeqCst) || idle >= 2 { break; }
    s.advance(target - from, false);
    while s.running.load(Ordering::SeqCst) {
        std::thread::sleep(std::time::Duration::from_millis(200));
        // a turn the seats are thinking over is said once, when it has taken more than two seconds
        let waiting = session::lk(&s.table.waiting).as_ref().filter(|w| w.1.elapsed().as_secs() >= 2).map(|w| w.0.clone()).unwrap_or_default();
        if !waiting.is_empty() && waiting != waited_on { say!("year {:5}  waiting for {waiting}", s.year_now.load(Ordering::SeqCst)); }
        waited_on = waiting;
        let y = s.year_now.load(Ordering::SeqCst);
        if y / 100 != last / 100 && y % 100 < 5 && y != last {
            if let Ok(st) = s.world.try_lock() {
                let towns = st.towns.iter().filter(|t| t.alive).count();
                // a sum over no towns is nought with a minus sign, and was printed as `pop=-0` (`stats::plain`)
                let pop = stats::plain(st.towns.iter().filter(|t| t.alive).map(|t| t.pop).sum());
                let realms = st.realms.iter().filter(|k| !k.extinct).count();
                say!("year {:5}  pop={pop:.0} in {towns} towns  realms={realms}  wars={}  ({:.0} yr/s)", st.year, st.wars.len(), st.year as f64 / t0.elapsed().as_secs_f64().max(1e-9));
                last = y;
            }
        }
    }
    if let Some(why) = session::lk(&s.desk).stopped_for.take() { say!("{why}"); }
    if s.year_now.load(Ordering::SeqCst) == from { idle += 1; } else { idle = 0; }
    }
    say!("stopped at year {}; outputs in {}", s.year_now.load(Ordering::SeqCst), dir.display());
    s.settle();
    // A record that could not be written is a failure too: the years just run are nowhere but in this process.
    if let Some(why) = session::lk(&s.unsaved).clone() {
        return Err(std::io::Error::other(format!("the world's record could not be written ({why}): the years since its last save were not kept")));
    }
    // A world that broke mid-run is a failure, not a finished run: scripts and CI must see it.
    if s.broken.load(Ordering::SeqCst) {
        let why = s.message.lock().map(|m| m.clone()).unwrap_or(None).unwrap_or_else(|| "the world broke".into());
        return Err(std::io::Error::other(why));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each short form stands for a setting there is, and no two share a flag or a setting: a wrong pairing would
    /// pass every run that does not use that flag.
    #[test]
    fn every_short_form_names_a_setting_once() {
        for (flag, key) in SHORT {
            assert!(world::settings::field(key).is_some(), "{flag} stands for {key}, and there is no such setting");
            assert!(flag.starts_with("--"), "{flag} is not a flag");
        }
        for (i, a) in SHORT.iter().enumerate() {
            for b in &SHORT[i + 1..] { assert!(a.0 != b.0 && a.1 != b.1, "{a:?} and {b:?} share a flag or a setting"); }
        }
    }
}
