//! The game without its interface, as a script, a player's shell or CI meets it: `ageforge run`, in a process of its
//! own, judged by what it writes and how it exits.
//!
//! Every world here is small (40 years or fewer, 120 x 68 or less) and each run takes a fraction of a second.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use serde_json::json;
use world::settings::{preset, WorldSettings, FIELDS, GROUPS, PRESETS};

const BIN: &str = env!("CARGO_BIN_EXE_ageforge");

/// Every text a run writes beside its record, in the order `ls` gives them.
const TEXTS: [&str; 20] = ["bestiary.md", "calibration.md", "chronicle.md", "details.md", "dungeons.md", "dynasties.md", "legends.md", "magic.md",
    "minds.md", "myths.md", "pirates.md", "realms.md", "seas.md", "society.md", "summary.md", "titles.md", "tracked.md", "trade.md", "works.md", "world.md"];

/// An empty place for one test's folders, removed when the test is done with it.
struct Scratch(PathBuf);
impl Scratch {
    fn new(tag: &str) -> Scratch {
        let dir = std::env::temp_dir().join(format!("ageforge-cli-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        Scratch(dir)
    }
    /// A world's folder is always named `world`, because the chronicle's first line carries the folder's name.
    fn world(&self, sub: &str) -> PathBuf { self.0.join(sub).join("world") }
}
impl Drop for Scratch {
    fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
}

fn ageforge(args: &[&str]) -> Output {
    Command::new(BIN).args(args).stdin(Stdio::null()).output().expect("the game could not be started")
}

/// The game started in `dir`: for a run that names no folder of its own, or one it should refuse, so that if it is
/// ever taken after all the world is made there and not among the game's own files.
fn ageforge_in(dir: &Path, args: &[&str]) -> Output {
    Command::new(BIN).args(args).current_dir(dir).stdin(Stdio::null()).output().expect("the game could not be started")
}

fn run(dir: &Path, seed: u64, years: i64, size: (usize, usize), more: &[&str]) -> Output {
    let (y, s, w, h) = (years.to_string(), seed.to_string(), size.0.to_string(), size.1.to_string());
    let mut args = vec!["run", "--years", &y, "--seed", &s, "--width", &w, "--height", &h, "--dir", dir.to_str().unwrap()];
    args.extend_from_slice(more);
    ageforge(&args)
}

fn out(o: &Output) -> String { String::from_utf8_lossy(&o.stdout).to_string() }
fn err(o: &Output) -> String { String::from_utf8_lossy(&o.stderr).to_string() }

#[track_caller]
fn done(o: &Output) {
    assert_eq!(o.status.code(), Some(0), "the run did not exit 0\nstdout: {}\nstderr: {}", out(o), err(o));
}

/// A refusal: exit 1, one line on stderr that starts with the game's name and says why, and nothing on stdout.
#[track_caller]
fn refused(o: &Output, why: &str) {
    let (e, so) = (err(o), out(o));
    assert_eq!(o.status.code(), Some(1), "expected a refusal (exit 1) about {why:?}\nstdout: {so}\nstderr: {e}");
    assert!(e.starts_with("ageforge: ") && e.contains(why), "the refusal does not say {why:?}: {e}");
    assert!(!e.contains("  "), "the refusal has a gap in it: {e:?}");
    assert!(so.is_empty(), "a refused run printed to stdout: {so}");
}

fn fnv(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in bytes { h ^= *b as u64; h = h.wrapping_mul(0x100_0000_01b3); }
    h
}

fn texts(dir: &Path) -> Vec<(&'static str, Vec<u8>)> {
    TEXTS.iter().map(|&n| (n, fs::read(dir.join(n)).unwrap_or_else(|e| panic!("{n} was not written in {}: {e}", dir.display())))).collect()
}

fn meta(dir: &Path) -> serde_json::Value { serde_json::from_str(&fs::read_to_string(dir.join("meta.json")).unwrap()).unwrap() }

/// Everything in a folder, by name and content, so "nothing was changed" can be checked to the byte.
fn snapshot(dir: &Path) -> Vec<(String, Vec<u8>)> {
    let mut v: Vec<(String, Vec<u8>)> = fs::read_dir(dir).unwrap().flatten()
        .map(|e| (e.file_name().to_string_lossy().to_string(), if e.path().is_file() { fs::read(e.path()).unwrap() } else { vec![] })).collect();
    v.sort();
    v
}

/// The books of seed 3 after 40 years at 120 x 68, under the rules whose version stands first: one hash a text.
///
/// The fingerprint in `core/tests/world.rs` pins how the world grows; this pins how it is told. A change to a book's
/// wording, order or arithmetic that was not meant shows here by the name of the book. When a book changes on
/// purpose, or the rules do, read the new text, then store the table this test prints when it fails.
const ON_RECORD: (i64, [(&str, u64); 20]) = (46, [("bestiary.md", 4261842797242853898), ("calibration.md", 8205966360182924325), ("chronicle.md", 7739781237679571230), ("details.md", 5006599942477152874), ("dungeons.md", 2852849896146161025), ("dynasties.md", 2254134675635432362), ("legends.md", 6752336471341970954), ("magic.md", 15248876951299743857), ("minds.md", 15410323599160520605), ("myths.md", 7492859703686479119), ("pirates.md", 6145525514231267857), ("realms.md", 13478027753842786049), ("seas.md", 10835922757391488326), ("society.md", 2910682870018042981), ("summary.md", 8490462080099952727), ("titles.md", 13166232702078033710), ("tracked.md", 10628326208753783396), ("trade.md", 11664211664681428552), ("works.md", 16334662212366752980), ("world.md", 5103377935782412809)]);

#[test]
fn the_books_of_a_short_world_are_the_books_on_record() {
    let s = Scratch::new("books");
    let dir = s.world("a");
    done(&run(&dir, 3, 40, (120, 68), &[]));
    let rules = meta(&dir)["rules"].as_i64().unwrap();
    let got: Vec<(&str, u64)> = texts(&dir).iter().map(|(n, b)| (*n, fnv(b))).collect();
    let table = format!("({rules}, [{}])", got.iter().map(|(n, h)| format!("({n:?}, {h})")).collect::<Vec<_>>().join(", "));
    assert_eq!(rules, ON_RECORD.0, "the books on record are those of rules {}, and this build runs rules {rules}: read the new books, then store\n{table}", ON_RECORD.0);
    let changed: Vec<&str> = got.iter().zip(ON_RECORD.1.iter()).filter(|(g, r)| g != r).map(|(g, _)| g.0).collect();
    assert!(changed.is_empty(), "seed 3 is told differently in {changed:?} under the same rules. If that was meant, read them, then store\n{table}");
}

/// A world run for 15 years, closed, and run for 25 more by a second process tells the same 40 years as one run:
/// every book, the chronicle and the details, to the byte. The two processes share nothing but the folder, so this
/// also fails if anything in a book depends on the order a hash map happens to give within one process.
#[test]
fn a_resumed_run_writes_the_books_of_a_single_run() {
    let s = Scratch::new("resume");
    let (single, resumed) = (s.world("single"), s.world("resumed"));
    done(&run(&single, 3, 40, (120, 68), &[]));
    done(&run(&resumed, 3, 15, (120, 68), &[]));
    let second = run(&resumed, 3, 25, (120, 68), &[]);
    done(&second);
    assert!(out(&second).contains("resumed at year 15"), "the second run did not say it resumed: {}", out(&second));
    assert_eq!(meta(&resumed)["year"], 40);
    let differ: Vec<&str> = texts(&single).into_iter().zip(texts(&resumed)).filter(|(a, b)| a.1 != b.1).map(|(a, _)| a.0).collect();
    assert!(differ.is_empty(), "resumed at year 15 and run to 40, the world is told differently from a single run in {differ:?}");
    assert_eq!(fs::read(single.join("maps/latest.png")).unwrap(), fs::read(resumed.join("maps/latest.png")).unwrap(), "the map differs");
}

/// What a run will not do, it refuses with exit 1 and a reason, and it leaves the folder exactly as it found it.
#[test]
fn every_refusal_exits_1_says_why_and_changes_nothing() {
    let s = Scratch::new("refuse");
    // a world too small to be one, and a seed that leaves no land: refused before a folder is made
    let small = s.world("small");
    refused(&run(&small, 3, 1, (8, 8), &[]), "between 16 and 4096");
    assert!(!small.exists(), "a refused size left a folder behind");
    let barren = s.world("barren");
    refused(&run(&barren, 24, 1, (16, 16), &[]), "no land");
    assert!(!barren.exists(), "a world that could not be founded left a folder behind");
    // numbers that are not numbers, or below their floor, and a flag with nothing after it: refused, not guessed
    let numbers = s.world("numbers");
    let d = numbers.to_str().unwrap();
    refused(&ageforge(&["run", "--years", "abc", "--dir", d]), "--years abc: that is not a whole number");
    refused(&ageforge(&["run", "--years", "-5", "--dir", d]), "--years -5: it must be 0 or more");
    refused(&ageforge(&["run", "--seed", "x", "--dir", d]), "--seed x");
    refused(&ageforge(&["run", "--dir", d, "--years"]), "--years needs a number");
    assert!(!numbers.exists(), "a refused number left a folder behind");
    // A flag the command does not take, a flag and its value run together, a word that follows no flag, a flag given
    // twice, and a flag where a value should be: each is refused. Passed over, each founded the plain world, or the
    // world of the first of two seeds, without a word.
    let strict = s.world("strict");
    let d = strict.to_str().unwrap();
    let picture = s.0.join("strict.png");
    refused(&ageforge(&["run", "--max-realm", "30", "--dir", d]), "--max-realm: `ageforge run` takes no such flag");
    refused(&ageforge(&["run", "--preset=crowded", "--dir", d]), "--preset=crowded: a flag and its value are given apart, as `--preset crowded`");
    refused(&ageforge(&["run", "--land=45", "--dir", d]), "as `--land 45`");
    refused(&ageforge(&["run", "--dir", d, "crowded"]), "crowded: `ageforge run` takes a value only after the flag it belongs to");
    refused(&ageforge_in(&s.0, &["run", "--dir", "--fresh"]), "--dir needs a value after it, and what follows it is the flag --fresh");
    refused(&ageforge_in(&s.0, &["run", "--years", "1", "--dir"]), "--dir needs a folder for the world after it");
    // A value is never empty and never begins as a flag does. `--dir "$world"` with the variable unset made the world
    // in the folder the game was started in, over whatever was there, and `--dir --nosuch` a folder of that name.
    let notes = s.0.join("chronicle.md");
    fs::write(&notes, "my notes").unwrap();
    refused(&ageforge_in(&s.0, &["run", "--years", "0", "--width", "64", "--height", "36", "--dir", ""]), "--dir needs a value after it, and what follows it is empty");
    refused(&ageforge_in(&s.0, &["run", "--years", "0", "--dir", "", "--fresh"]), "what follows it is empty");
    refused(&ageforge_in(&s.0, &["verify", "--dir", ""]), "--dir needs a value after it, and what follows it is empty");
    refused(&ageforge_in(&s.0, &["run", "--years", "0", "--dir", "--nosuch"]), "what follows it, --nosuch, begins as a flag does (a name that begins with -- is given as ./--nosuch)");
    refused(&ageforge_in(&s.0, &["run", "--dir", d, ""]), "an empty word: `ageforge run` takes a value only after the flag it belongs to");
    assert_eq!(fs::read_to_string(&notes).unwrap(), "my notes", "a run given an empty folder name wrote over a file where the game was started");
    for made in ["meta.json", "maps", "--nosuch", "--fresh", "realm_run"] {
        assert!(!s.0.join(made).exists(), "a refused run made {made} where the game was started");
    }
    fs::remove_file(&notes).unwrap();
    refused(&ageforge(&["run", "--seed", "3", "--seed", "4", "--dir", d]), "--seed is given twice");
    refused(&ageforge(&["run", "--dir", d, "--fresh", "--fresh"]), "--fresh is given twice");
    refused(&ageforge(&["verify", "--dir", d, "--fresh"]), "--fresh: `ageforge verify` takes no such flag");
    refused(&ageforge(&["map", "export", "--seed", "3", "--years", "5", "--out", picture.to_str().unwrap()]), "--years: `ageforge map export` takes no such flag");
    // the share of the map that is land is not a land file, and the refusal says where a land file goes
    refused(&ageforge(&["run", "--land", "my.png", "--dir", d]), "is given with --map FILE");
    // what was typed is said back safely: a sequence a terminal would obey is shown, never sent
    let escape = ageforge(&["run", "--wipe\u{1b}[2J", "--dir", d]);
    refused(&escape, "takes no such flag");
    assert!(!err(&escape).contains('\u{1b}') && err(&escape).contains("\\u{1b}"), "an escape sequence was sent to the terminal as it was typed: {:?}", err(&escape));
    assert!(!strict.exists() && !picture.exists(), "a refused flag left something behind");
    // a command there is no such thing as, and the game with no terminal to draw in
    refused(&ageforge(&["fly"]), "fly: there is no such command");
    refused(&ageforge(&[]), "needs a terminal");
    // a file where the folder should be
    let file = s.0.join("a-file");
    fs::write(&file, "mine").unwrap();
    refused(&run(&file, 3, 1, (64, 36), &[]), "is a file");
    assert_eq!(fs::read(&file).unwrap(), b"mine");
    // a folder with something in it that is not a world, with and without --fresh
    let notes = s.0.join("notes");
    fs::create_dir_all(&notes).unwrap();
    fs::write(notes.join("notes.md"), "mine").unwrap();
    let before = snapshot(&notes);
    refused(&run(&notes, 3, 1, (64, 36), &[]), "holds no world");
    refused(&run(&notes, 3, 1, (64, 36), &["--fresh"]), "holds no world");
    assert_eq!(snapshot(&notes), before, "a folder that holds no world was written to");
    // a meta.json that is not a world's
    let damaged = s.0.join("damaged");
    fs::create_dir_all(&damaged).unwrap();
    fs::write(damaged.join("meta.json"), "{not json").unwrap();
    let before = snapshot(&damaged);
    refused(&run(&damaged, 3, 1, (64, 36), &[]), "cannot read as a world");
    refused(&run(&damaged, 3, 1, (64, 36), &["--fresh"]), "cannot read as a world");
    assert_eq!(snapshot(&damaged), before, "a folder with a damaged meta.json was written to");
    // a world grown under other rules, or by the old engine, with no snapshot to open from: not replayed, and its
    // books stay as they were (with its snapshot, a world of older rules opens from it and grows on: session tests)
    for (key, value, why) in [("rules", serde_json::json!(0), "rules 0"), ("engine", serde_json::json!("python"), "old engine")] {
        let old = s.world(key);
        done(&run(&old, 3, 3, (64, 36), &[]));
        let _ = fs::remove_file(old.join("world.snap"));
        let mut m = meta(&old);
        m[key] = value;
        fs::write(old.join("meta.json"), serde_json::to_string_pretty(&m).unwrap()).unwrap();
        let before = snapshot(&old);
        refused(&run(&old, 3, 1, (64, 36), &[]), why);
        assert_eq!(snapshot(&old), before, "a world of another {key} was written to");
    }
}

/// What a run does, it does with exit 0: help, a new world, more years on it, and a fresh start that clears the
/// world's own files and nothing a player put beside them. A world keeps the seed and the size it was founded with:
/// a run that names others on the way is refused, and changes nothing.
#[test]
fn a_run_that_is_done_exits_0() {
    let help = ageforge(&["--help"]);
    done(&help);
    assert!(out(&help).contains("ageforge run --years"), "the help does not show how to run: {}", out(&help));
    let s = Scratch::new("done");
    let dir = s.world("a");
    let first = run(&dir, 5, 3, (64, 36), &[]);
    done(&first);
    assert!(out(&first).contains("stopped at year 3"), "{}", out(&first));
    assert!(err(&first).is_empty(), "a good run wrote to stderr: {}", err(&first));
    let m = meta(&dir);
    assert_eq!((m["seed"].as_u64(), m["year"].as_i64(), m["width"].as_u64(), m["height"].as_u64()), (Some(5), Some(3), Some(64), Some(36)));
    assert_eq!(m["ops"], serde_json::json!([["step", 3]]), "the record is not three years in one step");
    // more years on the same world. The seed and size it was founded with are its own for good: a run that names
    // others is refused and changes nothing, and one that names neither goes on with the world as it is
    let before = snapshot(&dir);
    refused(&run(&dir, 9, 2, (96, 54), &[]), "--seed 9 (this world's: 5); --width 96 (this world's: 64); --height 54 (this world's: 36)");
    assert_eq!(snapshot(&dir), before, "a run that was refused changed the world's folder");
    let more = ageforge(&["run", "--years", "2", "--dir", dir.to_str().unwrap()]);
    done(&more);
    assert!(out(&more).contains("resumed at year 3") && out(&more).contains("stopped at year 5"), "{}", out(&more));
    assert_eq!((meta(&dir)["seed"].as_u64(), meta(&dir)["width"].as_u64()), (Some(5), Some(64)), "a resumed world took a new seed or size");
    // a fresh start: the world begins again from the seed given, and the player's own file is still there
    fs::write(dir.join("notes.md"), "mine").unwrap();
    let fresh = run(&dir, 9, 2, (64, 36), &["--fresh"]);
    done(&fresh);
    assert!(!out(&fresh).contains("resumed") && out(&fresh).contains("stopped at year 2"), "{}", out(&fresh));
    assert_eq!((meta(&dir)["seed"].as_u64(), meta(&dir)["year"].as_i64()), (Some(9), Some(2)));
    assert_eq!(fs::read(dir.join("notes.md")).unwrap(), b"mine", "a fresh start removed a file the player put there");
}

/// A world founded under a nudge (`--nudge N`) keeps the nudge in its record and applies it again on every replay:
/// `ageforge verify` replays the record from the seed and must arrive at the very world the run grew and saved. The
/// nudge changed that world (it is not the plain one), a run resumed without `--nudge` keeps it, a world resumed in
/// two runs tells the same years as one run, and the snapshot is bound to the nudge its record names.
#[test]
fn a_nudged_world_is_kept_in_its_record_and_verifies() {
    let s = Scratch::new("nudge");
    let (plain, nudged, twice) = (s.world("plain"), s.world("nudged"), s.world("twice"));
    done(&run(&plain, 3, 30, (96, 54), &[]));
    done(&run(&nudged, 3, 30, (96, 54), &["--nudge", "1"]));
    assert_eq!(meta(&nudged)["nudge"], 1);
    assert!(meta(&plain).get("nudge").is_none(), "a plain world's record names a nudge");
    let metrics = |d: &Path| -> serde_json::Value { serde_json::from_str(&fs::read_to_string(d.join("metrics.json")).unwrap()).unwrap() };
    assert_eq!((metrics(&plain)["nudge"].as_u64(), metrics(&nudged)["nudge"].as_u64()), (Some(0), Some(1)));
    assert_ne!(fs::read(plain.join("world.snap")).unwrap(), fs::read(nudged.join("world.snap")).unwrap(), "nudge 1 left the world as it was");
    let v = ageforge(&["verify", "--dir", nudged.to_str().unwrap()]);
    done(&v);
    assert!(out(&v).contains("year 30: the snapshot and the record are the same world"), "{}", out(&v));
    // resumed: the second run names no nudge and keeps the world's own; the books are those of the single run
    done(&run(&twice, 3, 12, (96, 54), &["--nudge", "1"]));
    done(&run(&twice, 3, 18, (96, 54), &[]));
    assert_eq!(meta(&twice)["nudge"], 1);
    let differ: Vec<&str> = texts(&nudged).into_iter().zip(texts(&twice)).filter(|(a, b)| a.1 != b.1).map(|(a, _)| a.0).collect();
    assert!(differ.is_empty(), "a nudged world resumed at year 12 is told differently from a single run in {differ:?}");
    done(&ageforge(&["verify", "--dir", twice.to_str().unwrap()]));
    // nudge 2 is another world again
    let other = s.world("other");
    done(&run(&other, 3, 30, (96, 54), &["--nudge", "2"]));
    assert_ne!(fs::read(other.join("world.snap")).unwrap(), fs::read(nudged.join("world.snap")).unwrap(), "nudges 1 and 2 grew the same world");
    // a record stripped of its nudge no longer owns the snapshot: verify says so rather than passing
    let mut m = meta(&nudged);
    m.as_object_mut().unwrap().remove("nudge");
    fs::write(nudged.join("meta.json"), serde_json::to_string_pretty(&m).unwrap()).unwrap();
    let bad = ageforge(&["verify", "--dir", nudged.to_str().unwrap()]);
    assert_eq!(bad.status.code(), Some(1), "verify passed a snapshot whose record lost its nudge: {}", out(&bad));
    assert!(err(&bad).contains("it is of another world"), "{}", err(&bad));
}

/// A nudge is given when a world is founded and at no other time; one that names a town the world does not have is
/// refused before a folder is made.
#[test]
fn a_nudge_is_refused_where_it_cannot_apply() {
    let s = Scratch::new("nudge-refuse");
    let none = s.world("none");
    refused(&run(&none, 3, 1, (64, 36), &["--nudge", "100000"]), "nudge 100000 names town 99999");
    assert!(!none.exists(), "a refused nudge left a folder behind");
    refused(&run(&none, 3, 1, (64, 36), &["--nudge", "x"]), "--nudge x: that is not a whole number");
    let dir = s.world("a");
    done(&run(&dir, 3, 2, (64, 36), &[]));
    let before = snapshot(&dir);
    refused(&run(&dir, 3, 2, (64, 36), &["--nudge", "1"]), "founded under nudge 0");
    assert_eq!(snapshot(&dir), before, "a refused nudge changed the folder");
    // the same nudge as the world's own is no change, and --fresh starts it again under a new one
    done(&run(&dir, 3, 1, (64, 36), &["--nudge", "0"]));
    done(&run(&dir, 3, 2, (64, 36), &["--fresh", "--nudge", "2"]));
    assert_eq!((meta(&dir)["nudge"].as_u64(), meta(&dir)["year"].as_i64()), (Some(2), Some(2)));
    // --fresh founds the new world before it clears the old: one that cannot be founded leaves the old where it was
    let before = snapshot(&dir);
    refused(&run(&dir, 3, 2, (64, 36), &["--fresh", "--nudge", "100000"]), "left as it was");
    assert_eq!(snapshot(&dir), before, "--fresh with a nudge that cannot apply cleared the world");
}

/// A world's record keeps only the settings that differ from the plain world's, as values, never by a preset's name;
/// a plain world's record has none at all and its run says nothing new. A preset gives way to a file, and both to
/// `--set` and the short forms, which stand over each other in the order they are given; a preset named in a file
/// stands over one named by `--preset`.
#[test]
fn a_record_keeps_only_the_settings_that_differ() {
    let s = Scratch::new("settings-record");
    let plain = s.world("plain");
    let first = run(&plain, 3, 0, (120, 68), &[]);
    done(&first);
    let m = meta(&plain);
    assert!(m.get("settings").is_none() && m.get("map").is_none(), "a plain world's record names settings or a map: {m}");
    assert!(!out(&first).contains("founded with"), "{}", out(&first));
    let standard = s.world("standard");
    let o = run(&standard, 3, 0, (120, 68), &["--preset", "standard"]);
    done(&o);
    assert!(meta(&standard).get("settings").is_none() && !out(&o).contains("founded with"), "the standard preset is not the plain world");
    // three settings, and the record holds those three
    let set = s.world("set");
    let o = run(&set, 3, 0, (120, 68), &["--land", "45", "--seats", "4,4,0,4", "--max-realms", "30"]);
    done(&o);
    assert_eq!(meta(&set)["settings"], json!({"land_pct": 45, "seats": [4, 4, 0, 4], "max_realms": 30}));
    assert!(out(&o).contains("founded with: Land (share of the map): 45%; Starting realms, at most (humans, elves, dwarves, orcs): 4, 4, 0, 4; Most realms at once: 30\n"),
            "{}", out(&o));
    // every short form, each into the setting it stands for
    let short = s.world("short");
    done(&run(&short, 3, 0, (120, 68), &["--land", "40", "--landmasses", "4", "--seats", "2,2,2,2", "--seat-pop", "150", "--towns", "3", "--max-realms", "20"]));
    assert_eq!(meta(&short)["settings"], json!({"land_pct": 40, "landmasses": 4, "seats": [2, 2, 2, 2], "seat_pop_pct": 150, "towns": 3, "max_realms": 20}));
    // a cap below the realms the world is founded with: the world keeps them, and the run says so
    let capped = s.world("capped");
    let o = run(&capped, 3, 0, (120, 68), &["--max-realms", "2"]);
    done(&o);
    assert!(out(&o).contains("founded with: Most realms at once: 2; it begins with ") && out(&o).contains(" realms, more than the 2 at once these settings allow"),
            "{}", out(&o));
    // a preset is kept as its values
    let crowded = s.world("crowded");
    done(&run(&crowded, 3, 0, (120, 68), &["--preset", "crowded"]));
    assert_eq!(Some(meta(&crowded)["settings"].clone()), preset("crowded").unwrap().to_meta());
    assert!(!fs::read_to_string(crowded.join("meta.json")).unwrap().to_lowercase().contains("crowded"), "the record names the preset");
    // precedence: crowded's population, the file's seats over crowded's, --set's towns over both, the short form's land over the file's
    let file = s.0.join("mine.json");
    fs::write(&file, r#"{"land_pct": 30, "seats": [2, 2, 2, 2], "towns": 3}"#).unwrap();
    let order = s.world("order");
    done(&run(&order, 3, 0, (120, 68), &["--preset", "crowded", "--settings", file.to_str().unwrap(), "--set", "towns=5", "--land", "40"]));
    assert_eq!(meta(&order)["settings"], json!({"land_pct": 40, "seats": [2, 2, 2, 2], "seat_pop_pct": 150, "towns": 5}));
    // among --set and the short forms the later stands; a word for nought is read
    let later = s.world("later");
    done(&run(&later, 3, 0, (120, 68), &["--preset", "crowded", "--set", "land_pct=50", "--land", "40", "--set", "towns=as the land allows"]));
    assert_eq!(meta(&later)["settings"], json!({"land_pct": 40, "seats": [12, 12, 12, 12], "seat_pop_pct": 150}));
    // a preset named in the file stands over --preset
    let named = s.0.join("named.json");
    fs::write(&named, r#"{"preset": "sparse", "towns": 4}"#).unwrap();
    let sparse = s.world("sparse");
    done(&run(&sparse, 3, 0, (120, 68), &["--preset", "crowded", "--settings", named.to_str().unwrap()]));
    assert_eq!(Some(meta(&sparse)["settings"].clone()), WorldSettings { towns: 4, ..preset("sparse").unwrap() }.to_meta());
}

/// A world founded under settings, run for 15 years and then for 25 more in two runs (the first naming its settings
/// again, the second naming none), tells the same 40 years as one run: the record carries the settings, and every
/// replay and every snapshot is of the world they found. `ageforge verify` passes on both.
#[test]
fn a_world_with_settings_resumed_writes_the_books_of_a_single_run() {
    let s = Scratch::new("settings-resume");
    let (single, resumed) = (s.world("single"), s.world("resumed"));
    let set = ["--land", "45", "--seats", "4,4,0,4", "--max-realms", "30"];
    done(&run(&single, 3, 40, (120, 68), &set));
    done(&run(&resumed, 3, 15, (120, 68), &set));
    let again = run(&resumed, 3, 10, (120, 68), &set);
    done(&again);
    assert!(out(&again).contains("resumed at year 15") && !out(&again).contains("founded with"), "{}", out(&again));
    let bare = run(&resumed, 3, 15, (120, 68), &[]);
    done(&bare);
    assert!(out(&bare).contains("resumed at year 25"), "{}", out(&bare));
    let m = meta(&resumed);
    assert_eq!((m["year"].as_i64(), m["settings"].clone()), (Some(40), json!({"land_pct": 45, "seats": [4, 4, 0, 4], "max_realms": 30})));
    let differ: Vec<&str> = texts(&single).into_iter().zip(texts(&resumed)).filter(|(a, b)| a.1 != b.1).map(|(a, _)| a.0).collect();
    assert!(differ.is_empty(), "a world with settings resumed at years 15 and 25 is told differently from a single run in {differ:?}");
    assert_eq!(fs::read(single.join("maps/latest.png")).unwrap(), fs::read(resumed.join("maps/latest.png")).unwrap(), "the map differs");
    // and it is not the plain world: its chronicle is not the one on record for seed 3
    let plain_chronicle = ON_RECORD.1.iter().find(|r| r.0 == "chronicle.md").unwrap().1;
    assert_ne!(fnv(&fs::read(single.join("chronicle.md")).unwrap()), plain_chronicle, "the settings founded the plain world");
    for d in [&single, &resumed] {
        let v = ageforge(&["verify", "--dir", d.to_str().unwrap()]);
        done(&v);
        assert!(out(&v).contains("year 40: the snapshot and the record are the same world"), "{}", out(&v));
        // its summary says what it was founded with, and its numbers carry the settings as its record holds them
        let summary = fs::read_to_string(d.join("summary.md")).unwrap();
        assert!(summary.contains("Founded with: Land (share of the map): 45%; Starting realms, at most (humans, elves, dwarves, orcs): 4, 4, 0, 4; Most realms at once: 30.\n"),
                "the summary does not say what the world was founded with: {summary}");
        let metrics: serde_json::Value = serde_json::from_str(&fs::read_to_string(d.join("metrics.json")).unwrap()).unwrap();
        assert_eq!(metrics["settings"], json!({"land_pct": 45, "seats": [4, 4, 0, 4], "max_realms": 30}), "the world's numbers do not carry its settings");
        assert!(metrics.get("map").is_none(), "the numbers of a world on its seed's own land name a land");
    }
    // and a plain world's books and numbers say nothing of a founding
    let plain = s.world("plain");
    done(&run(&plain, 3, 2, (120, 68), &[]));
    let metrics: serde_json::Value = serde_json::from_str(&fs::read_to_string(plain.join("metrics.json")).unwrap()).unwrap();
    assert!(metrics.get("settings").is_none() && metrics.get("map").is_none(), "a plain world's numbers name settings or a land");
    assert!(!fs::read_to_string(plain.join("summary.md")).unwrap().contains("Founded with"), "a plain world's summary says it was founded with something");
}

/// Settings are given when a world is founded and at no other time: a run that names other settings than the world's
/// own is refused with the folder left as it was, the world's own again (or none) resume it, and `--fresh` founds it
/// again under new ones. A run is held to the whole of the world's settings, not only to those it names. Settings
/// that cannot be read, and a preset or a file given twice, are refused before a folder is made or a world is cleared.
#[test]
fn a_world_is_not_founded_again_under_other_settings_by_resuming_it() {
    let s = Scratch::new("settings-refuse");
    let dir = s.world("a");
    done(&run(&dir, 3, 2, (96, 54), &["--land", "45"]));
    let before = snapshot(&dir);
    for other in [&["--land", "50"][..], &["--preset", "crowded"], &["--set", "land_pct=33"], &["--land", "45", "--seats", "8,8,8,4"]] {
        refused(&run(&dir, 3, 1, (96, 54), other), "founded under other settings");
        assert_eq!(snapshot(&dir), before, "resuming under {other:?} changed the folder");
    }
    // the world's own settings again are no change, and nor is naming none
    done(&run(&dir, 3, 1, (96, 54), &["--set", "land_pct=45%"]));
    done(&run(&dir, 3, 1, (96, 54), &[]));
    assert_eq!((meta(&dir)["settings"].clone(), meta(&dir)["year"].as_i64()), (json!({"land_pct": 45}), Some(4)));
    // nor is it resumed as another seed or another size: both are the world's own from its founding, and a run that
    // names another of either is refused with both values
    let before = snapshot(&dir);
    refused(&run(&dir, 4, 1, (96, 54), &["--land", "45"]), "--seed 4 (this world's: 3)");
    refused(&run(&dir, 3, 1, (120, 68), &[]), "--width 120 (this world's: 96); --height 68 (this world's: 54)");
    assert_eq!(snapshot(&dir), before, "resuming under another seed or size changed the folder");
    // a run naming only some of a world's settings is refused, with both sides' values, and naming none resumes it
    let two = s.world("two");
    done(&run(&two, 3, 1, (96, 54), &["--land", "45", "--seats", "4,4,0,4"]));
    let before_two = snapshot(&two);
    refused(&run(&two, 3, 1, (96, 54), &["--land", "45"]), "they differ in seats (this world's: 4, 4, 0, 4; these: 8, 8, 8, 8)");
    assert_eq!(snapshot(&two), before_two, "resuming under some of its settings changed the folder");
    done(&run(&two, 3, 1, (96, 54), &[]));
    // a plain world is held to the plain settings: the standard preset is its own, a limit is not
    let plain = s.world("plain");
    done(&run(&plain, 3, 1, (96, 54), &[]));
    done(&run(&plain, 3, 1, (96, 54), &["--preset", "standard"]));
    let before = snapshot(&plain);
    refused(&run(&plain, 3, 1, (96, 54), &["--max-realms", "30"]), "they differ in max_realms");
    assert_eq!(snapshot(&plain), before, "a plain world was changed by resuming it under a limit");
    assert!(meta(&plain).get("settings").is_none());
    // --fresh founds it again under the new settings
    done(&run(&dir, 3, 2, (96, 54), &["--fresh", "--land", "50"]));
    assert_eq!((meta(&dir)["settings"].clone(), meta(&dir)["year"].as_i64()), (json!({"land_pct": 50}), Some(2)));
    // settings that cannot be read: refused before the old world is cleared, and before a new folder is made
    let (bad_file, unknown_file, missing_file) = (s.0.join("bad.json"), s.0.join("unknown.json"), s.0.join("missing.json"));
    fs::write(&bad_file, "[45]").unwrap();
    fs::write(&unknown_file, r#"{"sea_monsters": 3}"#).unwrap();
    let (bad, unknown, missing) = (bad_file.to_str().unwrap(), unknown_file.to_str().unwrap(), missing_file.to_str().unwrap());
    let before = snapshot(&dir);
    let none = s.world("none");
    let cases: Vec<(Vec<&str>, &str)> = vec![
        (vec!["--land", "99"], "--land 99: land_pct is from 15% to 60%, not 99"),
        (vec!["--seats", "0,0,0,0"], "leaves no people a seat"),
        (vec!["--seats", "4,4,4"], "four whole numbers"),
        (vec!["--preset", "nope"], "--preset nope: there is no such preset"),
        (vec!["--preset", "crowded", "--preset", "sparse"], "--preset is given more than once"),
        (vec!["--set", "nonsense=3"], "there is no setting called nonsense"),
        (vec!["--set", "land_pct"], "KEY=VALUE"),
        (vec!["--settings", missing], "missing.json"),
        (vec!["--settings", bad], "no object of settings"),
        (vec!["--settings", unknown], "there is no setting called sea_monsters"),
        (vec!["--settings", bad, "--settings", unknown], "--settings is given more than once"),
        (vec!["--land"], "--land needs a value"),
    ];
    for (more, why) in cases {
        let mut fresh = vec!["--fresh"];
        fresh.extend(more.iter().copied());
        refused(&run(&dir, 3, 2, (96, 54), &fresh), why);
        assert_eq!(snapshot(&dir), before, "--fresh with {more:?} changed the folder");
        refused(&run(&none, 3, 2, (96, 54), &more), why);
        assert!(!none.exists(), "{more:?} left a folder behind");
    }
}

/// `ageforge settings` lists every setting under its heading (its key, what the player reads, its default, whether it
/// holds for the founding or the world's whole life, and what it may be) and every preset with what it sets; the help
/// names the flags that found a world under settings.
#[test]
fn the_settings_command_lists_every_setting_and_every_preset() {
    let o = ageforge(&["settings"]);
    done(&o);
    let text = out(&o);
    let plain = WorldSettings::default();
    for f in &FIELDS {
        let line = text.lines().find(|l| l.split_whitespace().next() == Some(f.key)).unwrap_or_else(|| panic!("{} is not listed:\n{text}", f.key));
        assert!(line.contains(f.label) && line.contains(&plain.text(f.key)), "{}: {line}", f.key);
        assert!(line.contains(if f.whole_life { "whole life" } else { "founding" }), "{}: {line}", f.key);
    }
    for g in GROUPS { assert!(text.lines().any(|l| l == g), "the heading {g} is missing:\n{text}"); }
    for (name, label) in PRESETS { assert!(text.lines().any(|l| l.trim_start().starts_with(name) && l.contains(label)), "the preset {name} is missing:\n{text}"); }
    assert!(text.contains("Ruins: 200%"), "the presets do not say what they set:\n{text}");
    assert!(text.contains("--seats for seats"), "the short forms are not listed:\n{text}");
    let help = out(&ageforge(&["--help"]));
    for flag in ["--preset NAME", "--settings FILE.json", "--set KEY=VALUE", "--land PCT", "--seats H,E,D,O", "--max-realms N", "ageforge settings"] {
        assert!(help.contains(flag), "the help does not name {flag}: {help}");
    }
}

/// A seed's own land written out and given back founds the world the seed founds: the same chronicle and the same
/// books, all but the summary, which says the world stands on a land of its own. The land is kept in the world's
/// folder, the record names it, and the world resumes and verifies as any other.
#[test]
fn a_seeds_own_land_given_back_founds_the_seeds_world() {
    let s = Scratch::new("ownland");
    let (plain, drawn) = (s.world("plain"), s.world("drawn"));
    let land = s.0.join("land.png");
    done(&ageforge(&["map", "export", "--seed", "3", "--width", "120", "--height", "68", "--out", land.to_str().unwrap()]));
    refused(&ageforge(&["map", "export", "--seed", "3", "--width", "120", "--height", "68", "--out", land.to_str().unwrap()]), "is there already");
    let told = ageforge(&["map", "check", land.to_str().unwrap()]);
    done(&told);
    assert!(out(&told).contains("The land is 120 x 68 cells.") && out(&told).contains("% of it is land"), "the land was not told: {}", out(&told));
    // A land grown under a setting that also moved the seed's dice founds another world when it is given back, and
    // the export says so; a land of another share of the map founds the world it was grown in, and nothing is said.
    let (three, wide) = (s.0.join("three.png"), s.0.join("wide.png"));
    let o = ageforge(&["map", "export", "--seed", "3", "--width", "120", "--height", "68", "--landmasses", "3", "--out", three.to_str().unwrap()]);
    done(&o);
    assert!(out(&o).contains("it was grown under landmasses, which also turns the seed's dice") && out(&o).contains("founds another world than the one it was grown in"),
            "a land grown under landmasses was not said to found another world: {}", out(&o));
    let o = ageforge(&["map", "export", "--seed", "3", "--width", "120", "--height", "68", "--land", "45", "--out", wide.to_str().unwrap()]);
    done(&o);
    assert!(out(&o).contains("founded with Land (share of the map): 45%") && !out(&o).contains("grown under"), "{}", out(&o));

    done(&run(&plain, 3, 40, (120, 68), &[]));
    // the land sets the size: none is given beside it
    let first = ageforge(&["run", "--years", "15", "--seed", "3", "--dir", drawn.to_str().unwrap(), "--map", land.to_str().unwrap()]);
    done(&first);
    assert!(out(&first).contains("founded with: a land of its own"), "the run did not say what it was founded with: {}", out(&first));
    let m = meta(&drawn);
    assert_eq!((m["width"].as_u64(), m["height"].as_u64(), m["map"]["file"].as_str()), (Some(120), Some(68), Some("terrain.png")), "{m}");
    assert_eq!(m["map"]["cells"].as_str().map(str::len), Some(16), "the record names no checksum of its land: {m}");
    assert!(drawn.join("terrain.png").is_file(), "the land was not kept in the world's folder");
    let second = ageforge(&["run", "--years", "25", "--dir", drawn.to_str().unwrap(), "--map", land.to_str().unwrap()]);
    done(&second);
    assert!(out(&second).contains("resumed at year 15"), "the second run did not say it resumed: {}", out(&second));
    let differ: Vec<&str> = texts(&plain).into_iter().zip(texts(&drawn)).filter(|(a, b)| a.1 != b.1).map(|(a, _)| a.0).collect();
    assert_eq!(differ, ["summary.md"], "on its seed's own land the world is told differently from the plain one in {differ:?}");
    let summary = fs::read_to_string(drawn.join("summary.md")).unwrap();
    assert!(summary.contains("Founded with: a land of its own (terrain.png)."), "the summary does not name the land: {summary}");
    let metrics: serde_json::Value = serde_json::from_str(&fs::read_to_string(drawn.join("metrics.json")).unwrap()).unwrap();
    assert_eq!((metrics["map"].clone(), metrics.get("settings")), (m["map"]["cells"].clone(), None), "the world's numbers do not carry the checksum of its land");
    let checked = ageforge(&["verify", "--dir", drawn.to_str().unwrap()]);
    done(&checked);
    assert!(out(&checked).contains("the same world"), "{}", out(&checked));
    // the world's land as it now stands can be written out again
    let now = s.0.join("now.txt");
    done(&ageforge(&["map", "export", "--dir", drawn.to_str().unwrap(), "--out", now.to_str().unwrap()]));
    assert_eq!(fs::read_to_string(&now).unwrap().lines().count(), 68);
}

/// A land drawn by hand founds a world of its own, and the land is part of that world from then on: the world is not
/// resumed on another land and is not checked against its record without its land. A fresh start never removes a land
/// file, which may be the only copy of a land its player drew: it is used again as it is, set aside under another
/// name, or left where it was, and the run says which.
#[test]
fn a_drawn_land_is_its_worlds_from_the_founding_on() {
    let s = Scratch::new("drawnland");
    let dir = s.world("a");
    let (grown, drawn) = (s.0.join("grown.txt"), s.0.join("drawn.txt"));
    done(&ageforge(&["map", "export", "--seed", "3", "--width", "120", "--height", "68", "--out", grown.to_str().unwrap()]));
    // every forest felled to plains: another land of the same size
    let text = fs::read_to_string(&grown).unwrap();
    assert!(text.contains('f'), "seed 3 grows no forest to fell");
    fs::write(&drawn, text.replace('f', ".")).unwrap();

    // a land is the size of its world
    refused(&ageforge(&["run", "--years", "5", "--seed", "3", "--width", "240", "--height", "135", "--dir", dir.to_str().unwrap(), "--map", drawn.to_str().unwrap()]),
            "a land is the size of its world");
    refused(&ageforge(&["run", "--years", "5", "--seed", "3", "--dir", dir.to_str().unwrap(), "--map", s.0.join("none.png").to_str().unwrap()]), "none.png");
    assert!(!dir.exists(), "a refused run made the world's folder");

    // the settings that shape a seed's land are left out on a land of its own, and the run says so
    let shaped = s.world("shaped");
    let o = ageforge(&["run", "--years", "2", "--seed", "3", "--dir", shaped.to_str().unwrap(), "--map", drawn.to_str().unwrap(), "--preset", "crowded"]);
    done(&o);
    assert!(out(&o).contains("left out: land_pct"), "the run did not say what it left out: {}", out(&o));
    let kept = meta(&shaped)["settings"].clone();
    assert!(kept.get("land_pct").is_none() && kept["towns"] == 12, "a world on a land of its own kept a setting that shapes land, or lost one that does not: {kept}");
    // a plain world is not resumed on a land
    let plain = s.world("plain");
    done(&run(&plain, 3, 5, (120, 68), &[]));
    let before = snapshot(&plain);
    refused(&ageforge(&["run", "--years", "5", "--dir", plain.to_str().unwrap(), "--map", drawn.to_str().unwrap()]), "founded on its seed's own land");
    assert!(before == snapshot(&plain), "a refused run changed the folder");
    refused(&ageforge(&["map", "export", "--dir", plain.to_str().unwrap(), "--seed", "3", "--out", s.0.join("x.png").to_str().unwrap()]), "not both");
    refused(&ageforge(&["map", "export", "--dir", plain.to_str().unwrap(), "--width", "64", "--out", s.0.join("x.png").to_str().unwrap()]), "not with --dir");
    refused(&ageforge(&["map", "export", "--seed", "3", "--out", s.0.join("x.bmp").to_str().unwrap()]), "(.png)");
    // a grid with one row far too long is refused for its size, whatever follows it
    let hostile = s.0.join("hostile.txt");
    fs::write(&hostile, format!("{}\n{}", "~".repeat(5000), "~\n".repeat(5000))).unwrap();
    refused(&ageforge(&["map", "check", hostile.to_str().unwrap()]), "cells a side");

    done(&ageforge(&["run", "--years", "10", "--seed", "3", "--dir", dir.to_str().unwrap(), "--map", drawn.to_str().unwrap()]));
    let cells = meta(&dir)["map"]["cells"].as_str().unwrap().to_string();
    let before = snapshot(&dir);
    // not resumed on another land, nor on its seed's own
    refused(&ageforge(&["run", "--years", "5", "--dir", dir.to_str().unwrap(), "--map", grown.to_str().unwrap()]), "founded on another land");
    assert!(before == snapshot(&dir), "a refused run changed the folder");
    done(&ageforge(&["verify", "--dir", dir.to_str().unwrap()]));

    // the land drawn over since: the record no longer knows it, and says so; the world still opens from its snapshot
    let kept = fs::read(dir.join("terrain.png")).unwrap();
    let other = s.0.join("other.png");
    done(&ageforge(&["map", "export", "--seed", "4", "--width", "120", "--height", "68", "--out", other.to_str().unwrap()]));
    fs::copy(&other, dir.join("terrain.png")).unwrap();
    refused(&ageforge(&["verify", "--dir", dir.to_str().unwrap()]), "is no longer that land");
    let lost = ageforge(&["run", "--years", "2", "--dir", dir.to_str().unwrap()]);
    done(&lost);
    assert!(out(&lost).contains("is no longer that land") && out(&lost).contains("put terrain.png back"), "the run did not say its land was lost: {}", out(&lost));
    // a fresh start leaves a land that is not the world's own
    done(&ageforge(&["run", "--years", "2", "--seed", "3", "--width", "120", "--height", "68", "--dir", dir.to_str().unwrap(), "--fresh"]));
    assert_eq!(fs::read(dir.join("terrain.png")).unwrap(), fs::read(&other).unwrap(), "a fresh start removed a land that was not the world's own");
    assert!(meta(&dir).get("map").is_none(), "the fresh world is a plain one, and its record names a land");

    // founded again on the drawn land: the stray file is set aside, never written over
    done(&ageforge(&["run", "--years", "2", "--seed", "3", "--dir", dir.to_str().unwrap(), "--fresh", "--map", drawn.to_str().unwrap()]));
    assert_eq!(meta(&dir)["map"]["cells"].as_str(), Some(cells.as_str()), "the same land founded a world with another checksum");
    assert_eq!(fs::read(dir.join("terrain.png")).unwrap(), kept, "the land was not written as it was the first time");
    assert_eq!(fs::read(dir.join("terrain.kept.png")).unwrap(), fs::read(&other).unwrap(), "the stray land was not set aside");
    // the world's own land drawn over inside the rim, where every cell is sea whatever is drawn: it is the same
    // land, so a fresh start on it leaves the player's file as it is, byte for byte, and the world verifies
    let own = dir.join("terrain.png");
    let text_of = s.0.join("own.txt");
    done(&ageforge(&["map", "export", "--dir", dir.to_str().unwrap(), "--out", text_of.to_str().unwrap()]));
    let rows: Vec<String> = fs::read_to_string(&text_of).unwrap().lines().map(String::from).collect();
    let rim = s.0.join("rim.txt");
    fs::write(&rim, format!("{}\n{}\n", ".".repeat(120), rows[1..].join("\n"))).unwrap();
    let told = ageforge(&["map", "check", rim.to_str().unwrap()]);
    done(&told);
    assert!(out(&told).contains("made sea"), "land drawn in the rim was not told: {}", out(&told));
    done(&ageforge(&["run", "--years", "2", "--seed", "3", "--dir", dir.to_str().unwrap(), "--fresh", "--map", rim.to_str().unwrap()]));
    assert_eq!(meta(&dir)["map"]["cells"].as_str(), Some(cells.as_str()), "land drawn in the rim changed the checksum of the land");
    done(&ageforge(&["run", "--years", "2", "--dir", dir.to_str().unwrap(), "--map", rim.to_str().unwrap()]));
    done(&ageforge(&["verify", "--dir", dir.to_str().unwrap()]));
    // a second stray land takes the next name, and the first stays
    fs::copy(&other, &own).unwrap();
    let again = ageforge(&["run", "--years", "2", "--seed", "3", "--dir", dir.to_str().unwrap(), "--fresh", "--map", drawn.to_str().unwrap()]);
    done(&again);
    assert!(out(&again).contains("set aside as terrain.kept-2.png"), "the run did not say where the stray land went: {}", out(&again));
    assert_eq!(fs::read(dir.join("terrain.kept-2.png")).unwrap(), fs::read(&other).unwrap());
    assert_eq!(fs::read(&own).unwrap(), kept);
    // with the land gone the record cannot be checked, and says what is missing
    fs::remove_file(dir.join("terrain.png")).unwrap();
    refused(&ageforge(&["verify", "--dir", dir.to_str().unwrap()]), "is not in its folder");
    // a world resumed without its land says what is missing, and goes on from its snapshot
    let lost = ageforge(&["run", "--years", "1", "--dir", dir.to_str().unwrap()]);
    done(&lost);
    assert!(out(&lost).contains("is not in its folder") && out(&lost).contains("stopped at year 3"), "the run did not say its land was gone, or did not go on: {}", out(&lost));
    // A fresh start as a plain world never removes a land file, the old world's own included: the file stays, byte
    // for byte, the new world does not use it, and the run says so.
    fs::write(dir.join("terrain.png"), &kept).unwrap();
    let left = ageforge(&["run", "--years", "2", "--seed", "3", "--width", "120", "--height", "68", "--dir", dir.to_str().unwrap(), "--fresh"]);
    done(&left);
    assert_eq!(fs::read(dir.join("terrain.png")).unwrap(), kept, "a fresh start removed or changed the land the old world stood on");
    assert!(out(&left).contains("left where it was: a land file is never removed") && out(&left).contains("does not use it"),
            "the run did not say the land file was left and is not used: {}", out(&left));
    assert!(meta(&dir).get("map").is_none(), "the fresh world is a plain one, and its record names a land");
    assert!(dir.join("terrain.kept.png").is_file() && dir.join("terrain.kept-2.png").is_file(), "a fresh start removed a file the world never wrote");
    done(&ageforge(&["verify", "--dir", dir.to_str().unwrap()]));
    // and so is a land file the old world never wrote
    fs::copy(&other, &own).unwrap();
    let left = ageforge(&["run", "--years", "2", "--seed", "3", "--width", "120", "--height", "68", "--dir", dir.to_str().unwrap(), "--fresh"]);
    done(&left);
    assert!(out(&left).contains("left where it was"), "the run did not say the land file was left: {}", out(&left));
    assert_eq!(fs::read(&own).unwrap(), fs::read(&other).unwrap());
    // a run that resumes the plain world says nothing of the file beside it
    let on = ageforge(&["run", "--years", "1", "--dir", dir.to_str().unwrap()]);
    done(&on);
    assert!(!out(&on).contains("terrain.png"), "a plain world resumed spoke of a land file it does not use: {}", out(&on));
}

/// A picture with a pixel that is no kind's own colour founds a world, and the run says of the picture what
/// `ageforge map check` says of it: its size, its land, and the pixel that took the nearest colour. A size given
/// beside the land that is the land's own is taken.
#[test]
fn a_run_on_a_picture_says_what_it_read_in_it() {
    let s = Scratch::new("picture");
    let land = s.0.join("land.png");
    done(&ageforge(&["map", "export", "--seed", "3", "--width", "120", "--height", "68", "--out", land.to_str().unwrap()]));
    // the same picture with one pixel in the middle a shade off its colour
    let mut decoder = png::Decoder::new(fs::File::open(&land).unwrap());
    decoder.set_transformations(png::Transformations::EXPAND);
    let mut reader = decoder.read_info().unwrap();
    let mut pixels = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut pixels).unwrap();
    assert_eq!((info.width, info.height, info.color_type, info.bit_depth), (120, 68, png::ColorType::Rgb, png::BitDepth::Eight), "the land was not read as plain colour");
    let mid = (34 * 120 + 60) * 3;
    pixels[mid] ^= 1;
    let stray = s.0.join("stray.png");
    let mut bytes = Vec::new();
    {
        let mut enc = png::Encoder::new(&mut bytes, 120, 68);
        enc.set_color(png::ColorType::Rgb);
        enc.set_depth(png::BitDepth::Eight);
        let mut wr = enc.write_header().unwrap();
        wr.write_image_data(&pixels[..120 * 68 * 3]).unwrap();
        wr.finish().unwrap();
    }
    fs::write(&stray, &bytes).unwrap();
    let checked = ageforge(&["map", "check", stray.to_str().unwrap()]);
    done(&checked);
    let line = out(&checked).lines().find(|l| l.starts_with("1 pixel was not exactly a land's colour and took the nearest: #")).map(String::from)
        .unwrap_or_else(|| panic!("the check did not tell of the stray pixel: {}", out(&checked)));
    let dir = s.world("a");
    let first = ageforge(&["run", "--years", "2", "--seed", "3", "--width", "120", "--height", "68", "--dir", dir.to_str().unwrap(), "--map", stray.to_str().unwrap()]);
    done(&first);
    assert!(out(&first).contains("The land is 120 x 68 cells.") && out(&first).contains(&line), "the run did not say what it read in the picture: {}", out(&first));
    // the stray pixel took the colour it was a shade from, so the world stands on the land of the first picture
    let whole = s.world("b");
    done(&ageforge(&["run", "--years", "2", "--seed", "3", "--dir", whole.to_str().unwrap(), "--map", land.to_str().unwrap()]));
    assert_eq!(meta(&dir)["map"]["cells"], meta(&whole)["map"]["cells"], "a pixel a shade off its colour changed the land");
    // a run that resumes the world reads no picture and tells of none
    let again = ageforge(&["run", "--years", "1", "--dir", dir.to_str().unwrap()]);
    done(&again);
    assert!(!out(&again).contains("pixel"), "a resumed run told of a picture it did not read: {}", out(&again));
}

/// `ageforge map export --seed S` with no size writes the land of the Standard world, 480 x 270, as the README says.
#[test]
fn a_land_exported_with_no_size_is_the_standard_worlds() {
    let s = Scratch::new("export-size");
    let land = s.0.join("land.txt");
    let o = ageforge(&["map", "export", "--seed", "7", "--out", land.to_str().unwrap()]);
    done(&o);
    assert!(out(&o).contains("the land of seed 7 at 480 x 270") && out(&o).contains("(480 x 270 cells)"), "{}", out(&o));
    let text = fs::read_to_string(&land).unwrap();
    assert_eq!((text.lines().count(), text.lines().map(|l| l.chars().count()).min(), text.lines().map(|l| l.chars().count()).max()), (270, Some(480), Some(480)));
}
