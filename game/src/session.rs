//! A world in play: its folder, its record, its chronicle, and the thread its years run on.
//!
//! A world is saved as a record and an image. The record is `meta.json`: the seed, every run of years and every act
//! of the gods, in order. The world is deterministic, so replaying the record arrives at exactly the same world. The
//! image is `world.snap` (`world::snapshot`): the world as it stood at some point of the record. Opening a world
//! reads the image and replays only the record since, so it takes no longer for an old world than a young one. The
//! record stays the authority: with no image, or one that is damaged or not of this record, the whole record is
//! replayed as before, and `verify` checks one against the other.
//!
//! The image is also what carries a world across a change of rules. A record can only be replayed under the rules
//! that grew it; an image is the same world under any. A world grown under older rules opens from its image, which
//! is then kept for good as `rules-N.snap` (the world as rules N left it), and its record starts again from there
//! under the new rules: the past as it was written, the future under the rules of the day (`meta.json`'s `epochs`).
//! While years run on the worker thread it holds the world one year at a time; the screens take it only between
//! years (`try_lock`), and show what they last drew in the meantime, so they never see a world mid-step.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, Once};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::{json, Value};
use world::grid::Grid;
use world::settings::{given, WorldSettings};
use world::state::State;

use crate::events::classify;
use crate::landfile::LAND_FILE;

/// The version of the world's rules. A world saved under other rules would replay into a different world from the
/// one its chronicle describes, so it is not opened: its books and maps stay readable in its folder.
pub const RULES_VERSION: i64 = world::RULES_VERSION;

/// How often a run in progress writes its record, so a crash or a kill loses at most this much.
const SAVE_EVERY: Duration = Duration::from_secs(2);

/// How often a run in progress writes its snapshot, so reopening after a crash or a kill replays at most this much.
const SNAPSHOT_EVERY: Duration = Duration::from_secs(60);

/// A run of at least this many years writes the snapshot when it ends. A shorter one leaves it to the next long
/// run, the next minute of running, or the closing of the world: a snapshot of an old world is tens of megabytes,
/// too much to write after every single year a player steps, and the years since are quick to replay.
const SNAPSHOT_YEARS: i64 = 10;

/// The world's image, beside its record.
pub const SNAPSHOT: &str = "world.snap";

/// True for the image an older set of rules left: `rules-N.snap`.
pub fn is_written_anchor(name: &str) -> bool {
    name.strip_prefix("rules-").and_then(|r| r.strip_suffix(".snap")).is_some_and(|d| !d.is_empty() && d.len() <= 9 && d.bytes().all(|b| b.is_ascii_digit()))
}

/// The name of the thread the years run on; a panic there is caught and reported instead of ending the program.
const WORKER: &str = "ageforge-years";

static LAST_PANIC: Mutex<Option<String>> = Mutex::new(None);
static HOOK: Once = Once::new();

/// A lock that outlives a panic elsewhere: the data behind it is still read, never left to wedge the screens.
pub fn lk<T>(m: &Mutex<T>) -> MutexGuard<'_, T> { m.lock().unwrap_or_else(|e| e.into_inner()) }

/// Panics on the years thread are kept for the message line; every other panic goes to the hook already in place
/// (the terminal's, which restores the screen).
fn install_hook() {
    HOOK.call_once(|| {
        let prev = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            if thread::current().name() == Some(WORKER) {
                let what = info.payload().downcast_ref::<&str>().map(|s| s.to_string())
                    .or_else(|| info.payload().downcast_ref::<String>().cloned()).unwrap_or_else(|| "unknown failure".into());
                let at = info.location().map(|l| format!(" at {}:{}", l.file(), l.line())).unwrap_or_default();
                *lk(&LAST_PANIC) = Some(format!("{what}{at}"));
            } else {
                prev(info);
            }
        }));
    });
}

/// Run `f` on a thread of the years' name, so a panic in it is kept for the caller (`install_hook`) and never reaches
/// the terminal's hook, which would restore the screen under whatever is drawn. The outer `Err` is a thread that could
/// not be started, with nothing run; the inner one is what `f` broke with. Those words are the panic's own, taken from
/// the thread that broke, with where it broke when the hook's line is of the same panic: `LAST_PANIC` is one slot for
/// every thread of that name, so another thread's words are left there for it.
fn on_worker<T: Send>(f: impl FnOnce() -> T + Send) -> Result<Result<T, String>, String> {
    install_hook();
    thread::scope(|scope| {
        let t = thread::Builder::new().name(WORKER.into()).stack_size(8 << 20).spawn_scoped(scope, f).map_err(|e| e.to_string())?;
        Ok(t.join().map_err(|p| {
            let words = p.downcast_ref::<&str>().map(|s| s.to_string()).or_else(|| p.downcast_ref::<String>().cloned());
            let mut kept = lk(&LAST_PANIC);
            match words {
                Some(w) if kept.as_ref().is_some_and(|k| k.starts_with(&w)) => kept.take().unwrap_or(w),
                Some(w) => w,
                None => kept.take().unwrap_or_else(|| "unknown failure".into()),
            }
        }))
    })
}

/// True when the folder holds a world: a meta.json this game wrote.
pub fn is_world_dir(dir: &Path) -> bool {
    fs::read_to_string(dir.join("meta.json")).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()).is_some_and(|m| is_world_meta(&m))
}

/// What the player is told when the record could not be written at the end of a run of years.
pub fn unsaved_text(year: i64, why: &str) -> String {
    format!("Year {year}. The world's record could not be written ({why}): the years since its last save are in memory only, and are lost if the game closes. Make room or mend the folder, then run a year to save it.")
}

/// True when `meta` is what this game writes of a world: it names a seed, a record and the engine that grew it.
fn is_world_meta(meta: &Value) -> bool { meta.get("seed").is_some() && meta.get("ops").is_some() && meta.get("engine").is_some() }

/// The files a world writes. Clearing a world for a fresh start removes these and nothing else, so anything a player
/// keeps beside them survives. The land a world stands on (`LAND_FILE`) is never one of them. It may be the only
/// copy of a land its player drew, taken into the world from where it lay, and no checksum can tell that file from
/// one the game wrote: so it stays, and a world founded here next either stands on the same land and uses the file as
/// it is, or sets it aside under another name (`Session::create_from`).
pub fn clear_world_dir(dir: &Path) -> std::io::Result<()> {
    if !is_world_dir(dir) { return Err(std::io::Error::other(format!("{} holds no world", dir.display()))); }
    // the maps first and meta.json last, so a failure part-way leaves a folder that is still known as a world
    let maps = dir.join("maps");
    // a maps folder that is a link is a folder elsewhere, and nothing in it is the world's to clear
    if maps.is_dir() && !crate::files::is_link(&maps) {
        for e in fs::read_dir(&maps)?.flatten() {
            let (p, name) = (e.path(), e.file_name().to_string_lossy().to_string());
            // a map, or what a map was being written as when the write was cut short (`files::beside`)
            if p.is_file() && crate::books::is_written_map(name.strip_suffix(".tmp").unwrap_or(&name)) { fs::remove_file(p)?; }
        }
        let _ = fs::remove_dir(&maps);
    }
    for name in crate::books::WRITTEN.iter().filter(|&&n| n != "meta.json") {
        for p in [dir.join(name), crate::files::beside(&dir.join(name))] { if p.is_file() { fs::remove_file(p)?; } }
    }
    for e in fs::read_dir(dir)?.flatten() {
        if e.path().is_file() && is_written_anchor(&e.file_name().to_string_lossy()) { fs::remove_file(e.path())?; }
    }
    let meta = dir.join("meta.json");
    for p in [crate::files::beside(&meta), meta] { if p.is_file() { fs::remove_file(p)?; } }
    Ok(())
}

pub const PRESETS: [i64; 9] = [1, 10, 100, 500, 1000, 5000, 10_000, 50_000, 100_000];
/// A preset as its button says it: +100y, +5ky, +100ky.
pub fn preset_label(n: i64) -> String { if n >= 1000 { format!("+{}ky", n / 1000) } else { format!("+{n}y") } }
/// The paces time can run at: the least a year may take, in milliseconds. The first is full speed, as fast as the
/// machine grows the world. A pace changes only how long the player waits, never what happens: the years are the same.
pub const PACES: [u64; 8] = [0, 50, 100, 250, 500, 1000, 2000, 5000];

/// The pace at index `i` of `PACES`, in words.
pub fn pace_words(i: usize) -> String {
    match PACES[i.min(PACES.len() - 1)] {
        0 => "full speed".into(),
        ms if ms < 1000 => format!("{} years a second", 1000 / ms),
        1000 => "a year a second".into(),
        ms => format!("a year every {} seconds", ms / 1000),
    }
}
pub const SIZES: [(&str, usize, usize); 3] = [("Small (240 x 135)", 240, 135), ("Standard (480 x 270)", 480, 270), ("Huge (640 x 360)", 640, 360)];

#[derive(Clone)]
pub struct Event {
    pub year: i64,
    pub cat: &'static str,
    pub major: bool,
    pub text: String,
}

pub struct Session {
    pub dir: PathBuf,
    pub meta: Mutex<Value>,
    pub world: Mutex<State>,
    pub events: Mutex<Vec<Event>>,
    /// How many chronicle entries the world has made that the books and the event list have taken up, and the
    /// entry the book files begin at: both count from the world's first entry, forgotten ones included.
    ev_index: Mutex<usize>,
    book_from: Mutex<usize>,
    pub running: AtomicBool,
    pub stop: AtomicBool,
    pub done: AtomicI64,
    pub total: AtomicI64,
    pub year_now: AtomicI64,
    pub message: Mutex<Option<String>>,
    /// Set when a year failed part-way: the world in memory is no longer trusted, so it takes no more years or acts.
    pub broken: AtomicBool,
    /// Raised by a screen that wants to read the world while years run. The years thread then waits a moment
    /// between years, because a plain mutex is not fair and it would otherwise take the world back at once.
    pub want_view: AtomicBool,
    /// An act of the gods has changed the world since its books were last written; they are written when it closes.
    pub books_stale: AtomicBool,
    /// The world has moved on since its snapshot was last written (an act of the gods, or a record replayed on
    /// opening); it is written when the world closes.
    pub snap_stale: AtomicBool,
    /// Why the record could not be written, when its last write failed: what has happened since the write before it
    /// is in memory only. Empty again once a write succeeds.
    pub unsaved: Mutex<Option<String>>,
    /// How the world was opened, and how long it took: from its snapshot, or by replaying its record.
    pub opened: Mutex<String>,
    /// The news desk: the vital signs, the headline, the letters, what stops time, the digest of the last run.
    pub desk: Mutex<crate::news::Desk>,
    /// The run in progress has no end set: it stops when something ticked on the desk happens.
    pub watching: AtomicBool,
    /// How fast time runs: an index into `PACES`. It may change while years run, and the next year keeps to it.
    pub pace: AtomicUsize,
    /// The seats playing people of this world: agent programs and the player at the keyboard (`agents`).
    pub table: crate::agents::Table,
}

/// A world being opened: how far the replay of its record has come, and the way to call it off. The replay itself is
/// the same whoever watches it: the years are run one at a time either way.
#[derive(Default)]
pub struct Opening {
    /// The year the replay has reached.
    pub year: AtomicI64,
    /// The year it will end at: every year the record holds.
    pub of: AtomicI64,
    /// Set to call the opening off. It is looked at between years, and nothing has been written by then.
    pub cancel: AtomicBool,
}

/// What `Session::load_with` answers when the opening was called off.
pub const CANCELLED: &str = "the opening was cancelled";

/// Where worlds are kept: $AGEFORGE_WORLDS, else the repository's worlds/ (next to target/), else ./worlds.
#[cfg(not(test))]
pub fn worlds_root() -> PathBuf {
    if let Ok(p) = std::env::var("AGEFORGE_WORLDS").or_else(|_| std::env::var("REALM_WORLDS")) { return PathBuf::from(p); }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(repo) = exe.ancestors().find(|a| a.join("Cargo.toml").exists() && a.join("core").exists()) { return repo.join("worlds"); }
    }
    PathBuf::from("worlds")
}

/// Under test the worlds folder is an empty one of the tests' own. The home screen lists every world it finds, so
/// with the player's folder a test would draw whatever the player has saved, and would make a `worlds` folder in the
/// source tree where there was none.
#[cfg(test)]
pub fn worlds_root() -> PathBuf { std::env::temp_dir().join("ageforge-test-worlds") }

/// Under test, the longest a test waits for a run of years to end. The runs the tests start take a few seconds at
/// most; the limit is for a years thread that never finishes, which would otherwise hold its test, and a CI runner,
/// until the job's own limit. It is wide because a test machine can be loaded several times over.
#[cfg(test)]
pub const TEST_RUN_LIMIT: Duration = Duration::from_secs(120);

/// Under test: wait for the years thread to finish. Past `TEST_RUN_LIMIT` the run is asked to stop and the test
/// fails, naming the year the world had reached.
#[cfg(test)]
pub fn wait_for_years(s: &Session) { wait_for_years_within(s, TEST_RUN_LIMIT) }

#[cfg(test)]
fn wait_for_years_within(s: &Session, limit: Duration) {
    let t0 = Instant::now();
    while s.running.load(Ordering::SeqCst) {
        if t0.elapsed() > limit {
            s.stop.store(true, Ordering::SeqCst);
            panic!("the years were still running after {} s, at year {}", limit.as_secs_f64(), s.year_now.load(Ordering::SeqCst));
        }
        thread::sleep(Duration::from_millis(20));
    }
}

pub fn slug(name: &str) -> String {
    let s: String = name.to_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect();
    let s = s.split('-').filter(|x| !x.is_empty()).collect::<Vec<_>>().join("-");
    if s.is_empty() { "world".into() } else { s }
}

/// Every world on disk: (folder, its meta.json).
pub fn list_worlds() -> Vec<(PathBuf, Value)> {
    let root = worlds_root();
    let _ = fs::create_dir_all(&root);
    let mut out = vec![];
    if let Ok(rd) = fs::read_dir(&root) {
        for e in rd.flatten() {
            let m = e.path().join("meta.json");
            if let Ok(t) = fs::read_to_string(&m) { if let Ok(v) = serde_json::from_str::<Value>(&t) { out.push((e.path(), v)); } }
        }
    }
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out
}

/// The most years a record may claim. A step is replayed in full before the world opens, so a damaged count (a
/// stray digit, 9223372036854775807) would otherwise replay for ever with no word to the player.
pub const MAX_RECORD_YEARS: i64 = 1_000_000;

/// The nudge a record was founded under (`apply_nudge`): 0, the plain world, when the record names none.
pub fn nudge_of(meta: &Value) -> Result<u64, String> {
    match &meta["nudge"] {
        Value::Null => Ok(0),
        v => v.as_u64().ok_or_else(|| format!("its meta.json has no readable nudge ({v}); nothing was changed")),
    }
}

/// The settings a record was founded under (`world::settings`): the plain world's when the record names none.
/// Refused, with the reason, when they cannot be read or are not settings this build can found a world under: a
/// world founded under a setting must never open as another world.
pub fn settings_of(meta: &Value) -> Result<WorldSettings, String> {
    WorldSettings::from_meta(&meta["settings"]).map_err(|e| {
        if e.starts_with("it ") || e.starts_with("its ") { format!("{e}; nothing was changed") }
        else { format!("its meta.json holds a setting no world can be founded under ({e}); nothing was changed") }
    })
}

/// What a world is founded from, besides its name: the seed and the size, the nudge (`apply_nudge`; 0 for none), the
/// settings (`world::settings`; the default is the plain world) and the land a player drew, if any, which is the size
/// of the world. `Founding::plain` is the world a seed and a size have always founded.
#[derive(Clone)]
pub struct Founding {
    pub seed: u64,
    pub width: usize,
    pub height: usize,
    pub nudge: u64,
    pub settings: WorldSettings,
    pub land: Option<Grid<i8>>,
}

impl Founding {
    /// The world a seed and a size found with nothing else given, as every world was before there were settings.
    pub fn plain(seed: u64, width: usize, height: usize) -> Founding {
        Founding { seed, width, height, nudge: 0, settings: WorldSettings::default(), land: None }
    }
}

/// A harmless nudge to a world just founded, for measuring how far a world's numbers wander by chance alone: town
/// `n - 1` is given one part in a billion more people when `n` is odd, one part in a billion fewer when it is even
/// (nudge 1 is the first town up, nudge 2 the second town down). It draws nothing; the world grows from there by its
/// own rules, and drifts as any world does from so small a difference. Nudge 0 is the plain world, untouched.
pub fn apply_nudge(st: &mut State, n: u64) -> Result<(), String> {
    if n == 0 { return Ok(()); }
    let towns = st.towns.len();
    let Some(t) = usize::try_from(n - 1).ok().and_then(|i| st.towns.get_mut(i)) else {
        return Err(format!("nudge {n} names town {}, and this world is founded with {towns} town{}", n - 1, if towns == 1 { "" } else { "s" }));
    };
    t.pop *= if n % 2 == 1 { 1.0 + 1e-9 } else { 1.0 - 1e-9 };
    Ok(())
}

/// The world a record founds: the seed, the size, the nudge and the settings it names, on `land` when it was founded
/// on a land of its own. Refused, with the reason and before a year is run, when any of them cannot be read, when the
/// record names a land and none is given, when the world they found has no land for any people to settle, or when
/// the founding breaks.
fn found(meta: &Value, land: Option<&Grid<i8>>) -> Result<State, String> {
    // The seed and the size are the world: with any of them unreadable there is no telling which world this was, and
    // guessing (seed 1, 480 x 270) would open a different one and write its chronicle and books over the real ones.
    let whole = |k: &str| meta[k].as_u64().ok_or_else(|| format!("its meta.json has no readable {k} ({}); nothing was changed", meta[k]));
    let (seed, w, h) = (whole("seed")?, whole("width")?, whole("height")?);
    let nudge = nudge_of(meta)?;
    // the settings are the world as much as the seed is: read whole, or nothing is founded
    let settings = settings_of(meta)?;
    if !(16..=4096).contains(&w) || !(16..=4096).contains(&h) { return Err(format!("its size, {w} x {h}, is outside 16 to 4096 a side")); }
    if land.is_none() && !meta["map"].is_null() {
        return Err(format!("it was founded on a land of its own ({}), and this world cannot be founded again without that land; nothing was changed",
                           given(meta["map"]["file"].as_str().unwrap_or("its map"))));
    }
    if let Some(g) = land.filter(|g| (g.w as u64, g.h as u64) != (w, h)) {
        return Err(format!("its land is {} x {}, and the world {w} x {h}: a land is the size of its world; nothing was changed", g.w, g.h));
    }
    // what the world is founded under besides its seed and its size, for a refusal: nothing for a plain world
    let under = {
        let told = settings.told();
        let mut under: Vec<String> = vec![];
        if !told.is_empty() { under.push(format!("founded with {}", told.join("; "))); }
        if land.is_some() { under.push("on the land it was given".into()); }
        under.join(" and ")
    };
    let (s, i) = world::engine::seed_state(seed);
    // Under the default settings and with no land this is `State::new_world` itself (which is this call under
    // `WorldSettings::default()` and no land), so a plain record founds the world it always founded, draw for draw.
    // A founding that breaks (settings no test has tried together, on the smallest maps) is refused with what it was
    // founded under, never a crash of the run or of the form. It runs on a thread of the years' name, so the hook keeps
    // its panic for the refusal and does not hand it to the terminal's, which would restore the screen under the form.
    let founded = on_worker(|| State::new_world_with(w as usize, h as usize, s, i, &settings, land))
        .map_err(|e| format!("seed {seed} at {w} x {h} could not be founded: no thread could be started for it ({e}); nothing was changed"))?;
    let mut st = match founded {
        Ok(st) => st,
        Err(what) => {
            let at = if under.is_empty() { String::new() } else { format!(", {under},") };
            return Err(format!("seed {seed} at {w} x {h}{at} broke while it was being founded ({what}); nothing was changed"));
        }
    };
    // On the smallest maps a seed can leave no land where any people could settle; such a world cannot run a year.
    if st.realms.is_empty() {
        // on a land of its own the size is the land's and no seed adds land to it, so what would help is said instead
        if land.is_some() {
            return Err(format!("seed {seed} at {w} x {h}, {under}, finds no room for any people to settle: each people is seated on one of the \
                                largest lands, six cells or more in from every edge of the map; draw a larger land, away from the edges"));
        }
        if under.is_empty() { return Err(format!("seed {seed} at {w} x {h} leaves no land for any people to settle; choose a larger world or another seed")); }
        return Err(format!("seed {seed} at {w} x {h}, {under}, leaves no land for any people to settle; choose a larger world, another seed or other settings"));
    }
    // the nudge, if the record has one, at the point it was first applied: before the first year
    apply_nudge(&mut st, nudge)?;
    Ok(st)
}

/// True when a snapshot's tag names the founding its record names: the same nudge (a tag with none is of a plain
/// world), the same settings and the same land (a tag with neither is of a world founded under the defaults on its
/// seed's own land). The settings are compared as the record holds them, so a record changed by hand no longer owns
/// its snapshot, and is replayed under what it now says.
fn same_founding(tag: &Value, meta: &Value) -> bool {
    tag["nudge"].as_u64().unwrap_or(0) == nudge_of(meta).unwrap_or(u64::MAX)
        && tag["settings"] == meta["settings"]
        && tag["map"] == meta["map"]["cells"]
}

/// The land a record's world was founded on: none for a world on its seed's own land, and otherwise the land file in
/// its folder, which must be there, readable, and cell for cell the land the record names. When it cannot be used
/// the reason is given, and the caller says what follows from it.
pub fn land_of(dir: &Path, meta: &Value) -> Result<Option<Grid<i8>>, String> {
    if meta["map"].is_null() { return Ok(None); }
    let cells = meta["map"]["cells"].as_str().ok_or_else(|| format!("its meta.json names a land of its own with no readable checksum ({}); nothing was changed", given(&meta["map"].to_string())))?;
    let name = meta["map"]["file"].as_str().filter(|&n| n == LAND_FILE)
        .ok_or_else(|| format!("its meta.json names a land file this build does not keep ({}); a world's land is its {LAND_FILE}; nothing was changed", given(&meta["map"]["file"].to_string())))?;
    let lost = |why: String| format!("it stands on a land of its own, and {name} {why}");
    let path = dir.join(name);
    if crate::files::is_link(&path) { return Err(lost("is a link to a file elsewhere, where the world will not read its land from".into())); }
    if !path.is_file() { return Err(lost("is not in its folder".into())); }
    let land = crate::landfile::read(&path).map_err(|e| lost(format!("cannot be read ({e})")))?;
    let grid = world::geography::rimmed(&land.grid);
    let now = crate::landfile::cells_hash(&grid);
    if now != cells { return Err(lost(format!("is no longer that land (its cells are {now}, and the record names {})", given(cells)))); }
    Ok(Some(grid))
}

/// A world's land as it now stands, with words for which land that is: read from its snapshot, where scars and
/// mended ground since the founding show, or, with no snapshot that can be used, the land it was founded on.
/// Changes nothing in the folder.
pub fn land_now(dir: &Path) -> Result<(Grid<i8>, String), String> {
    let text = fs::read_to_string(dir.join("meta.json")).map_err(|e| format!("it holds no world that can be read ({e})"))?;
    let meta: Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    // the name is the record's, and is printed: said as any text from a file is (`given`)
    let name = given(meta["name"].as_str().unwrap_or("the world"));
    if let Ok((st, head)) = fs::read(dir.join(SNAPSHOT)).map_err(|e| e.to_string()).and_then(|b| State::from_snapshot(&b)) {
        // only the snapshot of this very world: the same test `base` makes of an older rules' image
        let tag: Value = serde_json::from_str(&head.tag).unwrap_or(Value::Null);
        if ["seed", "width", "height"].iter().all(|k| !tag[k].is_null() && tag[k] == meta[k]) && same_founding(&tag, &meta) {
            return Ok((st.map.terrain.clone(), format!("the land of {name} as it stood in year {}", st.year)));
        }
    }
    let st = base(dir, &meta)?;
    Ok((st.map.terrain.clone(), format!("the land {name} was founded on")))
}

/// The world a record starts from: the founding, or, for a world that has changed rules, the image its last rules left.
fn base(dir: &Path, meta: &Value) -> Result<State, String> {
    // a record whose settings this build cannot found a world under is refused here too, before the image an older
    // rules left is trusted in its place
    settings_of(meta)?;
    let Some(last) = meta["epochs"].as_array().and_then(|e| e.last()) else {
        let land = land_of(dir, meta).map_err(|e| format!("{e}; its record cannot be grown again without that land: put {LAND_FILE} back as it was. Nothing was changed"))?;
        return found(meta, land.as_ref());
    };
    let name = last["left"].as_str().filter(|n| is_written_anchor(n)).ok_or("its meta.json does not name the snapshot its older rules left; nothing was changed")?;
    let lost = |why: String| format!("{name} holds this world as its older rules left it, and {why}; the world cannot be grown again without it. Its books and maps are still in its folder");
    let bytes = fs::read(dir.join(name)).map_err(|e| lost(format!("it cannot be read ({e})")))?;
    let (st, head) = State::from_snapshot(&bytes).map_err(lost)?;
    let tag: Value = serde_json::from_str(&head.tag).unwrap_or(Value::Null);
    if ["seed", "width", "height"].iter().any(|k| tag[k].is_null() || tag[k] != meta[k]) || !same_founding(&tag, meta) { return Err(lost("it is of another world".into())); }
    Ok(st)
}

/// A hash of the part of a record a snapshot stands at the end of: `whole` entries, and `step` years of the next.
fn record_hash(whole: &[Value], step: i64) -> String {
    let text = serde_json::to_string(whole).unwrap_or_default();
    format!("{:016x}", world::snapshot::checksum(format!("{text}+{step}").as_bytes()))
}

fn epochs_of(meta: &Value) -> usize { meta["epochs"].as_array().map(|e| e.len()).unwrap_or(0) }

/// What a snapshot of the world as the record now stands says of itself: which world it is, and where in the record
/// it stands. The last entry of a record may be a run of years that is still growing, so the place is the number of
/// entries that are whole and the years so far of the one after.
fn snap_tag(meta: &Value) -> String {
    let none = vec![];
    let ops = meta["ops"].as_array().unwrap_or(&none);
    let (n, k) = match ops.last() { Some(op) if op[0] == "step" => (ops.len() - 1, op[1].as_i64().unwrap_or(0)), _ => (ops.len(), 0) };
    let mut tag = json!({"seed": meta["seed"], "width": meta["width"], "height": meta["height"], "epochs": epochs_of(meta), "ops": n, "step": k,
                         "record": record_hash(&ops[..n], k)});
    // a nudged world says so; a plain world's tag stays as it always was
    if let Some(nudge) = nudge_of(meta).ok().filter(|&n| n > 0) { tag["nudge"] = json!(nudge); }
    // so does a world founded under settings or on a land of its own (the checksum of its cells)
    if !meta["settings"].is_null() { tag["settings"] = meta["settings"].clone(); }
    if !meta["map"]["cells"].is_null() { tag["map"] = meta["map"]["cells"].clone(); }
    tag.to_string()
}

/// The world in a snapshot file, and the entries of the record that come after it. Refused, with the reason, unless
/// it is this world's and stands somewhere in this record: then the whole record is replayed instead.
fn read_snapshot(path: &Path, meta: &Value, ops: &[Value]) -> Result<(State, Vec<Value>), String> {
    let bytes = fs::read(path).map_err(|e| e.to_string())?;
    let (st, head) = State::from_snapshot(&bytes)?;
    // A record this build cannot found a world under is not opened from a snapshot either, whatever its tag says: one
    // record is refused by every path, or it would run here and be refused at its next replay.
    settings_of(meta)?;
    let tag: Value = serde_json::from_str(&head.tag).map_err(|_| "it does not say which world it is".to_string())?;
    if ["seed", "width", "height"].iter().any(|k| tag[k].is_null() || tag[k] != meta[k]) || !same_founding(&tag, meta) { return Err("it is of another world".into()); }
    if tag["epochs"].as_u64() != Some(epochs_of(meta) as u64) { return Err("it is from before this world last changed rules".into()); }
    let (Some(n), Some(k)) = (tag["ops"].as_u64().map(|n| n as usize), tag["step"].as_i64()) else { return Err("it does not say where in the record it stands".into()) };
    if n > ops.len() || k < 0 { return Err("the record is shorter than it".into()); }
    let mut tail: Vec<Value> = vec![];
    if k > 0 {
        let more = match ops.get(n) { Some(op) if op[0] == "step" => op[1].as_i64().unwrap_or(-1).saturating_sub(k), _ => -1 };
        if more < 0 { return Err("the record is shorter than it".into()); }
        tail.push(json!(["step", more]));
        tail.extend(ops[n + 1..].iter().cloned());
    } else {
        tail.extend(ops[n..].iter().cloned());
    }
    if tag["record"].as_str() != Some(record_hash(&ops[..n], k).as_str()) { return Err("the record before it is not the one it was taken of".into()); }
    tail.retain(|op| !(op[0] == "step" && op[1] == 0));
    Ok((st, tail))
}

/// Replay entries of a record onto a world. Acts are recorded as they were attempted, so one that failed in play
/// fails the same way here and the world comes out the same: the count of those is returned. Only an entry that does
/// not parse, or a year that breaks, is an error.
fn replay(st: &mut State, ops: &[Value], opening: &Opening) -> Result<usize, String> {
    // what the opening card shows: from the year this replay starts at, to the year the record ends at
    let claimed = ops.iter().filter(|op| op[0] == "step").fold(0i64, |n, op| n.saturating_add(op[1].as_i64().unwrap_or(0).max(0)));
    opening.year.store(st.year, Ordering::SeqCst);
    opening.of.store(st.year + claimed, Ordering::SeqCst);
    let mut failed = 0;
    for op in ops {
        let done = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| -> Result<(), String> {
            match op[0].as_str() {
                Some("step") => match op[1].as_i64() {
                    // a year at a time, as the years were first run: the world comes out the same as from one call
                    // for all of them, and between two years there is a place to report and to stop
                    Some(n) if n >= 0 => for _ in 0..n {
                        if opening.cancel.load(Ordering::SeqCst) { return Err(CANCELLED.to_string()); }
                        st.run_years(1);
                        opening.year.store(st.year, Ordering::SeqCst);
                    },
                    _ => return Err(format!("its record holds a step it cannot read: {op}")),
                },
                Some("god") => match (op[1].as_str(), op[2].as_object()) {
                    (Some(act), Some(args)) => { if st.god_act(act, args).is_err() { failed += 1; } }
                    _ => return Err(format!("its record holds an act it cannot read: {op}")),
                },
                // a reply in the voice's words (`voice`): it changed nothing in the world
                Some("voice") => {}
                // an order from whoever plays a person (`world::agency`, `agents`)
                Some("order") => match (op[1].as_str(), op[2].as_object()) {
                    (Some(act), Some(args)) => { if st.order_act(act, args).is_err() { failed += 1; } }
                    _ => return Err(format!("its record holds an order it cannot read: {op}")),
                },
                _ => return Err(format!("its record holds an entry it cannot read: {op}")),
            }
            Ok(())
        }));
        match done {
            Ok(r) => r?,
            Err(_) => return Err(format!("the world broke while replaying its record at {op}; its books and maps are still in its folder")),
        }
    }
    Ok(failed)
}

/// The record a world's `meta.json` holds, read whole before a year of it is replayed: a record that is not a list,
/// or that claims more years than any world has run, is refused, with the folder untouched.
fn record_of(meta: &Value) -> Result<Vec<Value>, String> {
    let Some(ops) = meta["ops"].as_array().cloned() else { return Err(format!("its meta.json has no readable record (ops is {}); nothing was changed", meta["ops"])) };
    let claimed = ops.iter().filter(|op| op[0] == "step").fold(0i64, |n, op| n.saturating_add(op[1].as_i64().unwrap_or(0).max(0)));
    if claimed > MAX_RECORD_YEARS { return Err(format!("its record claims {claimed} years, more than the {MAX_RECORD_YEARS} a world can hold; nothing was changed")); }
    Ok(ops)
}

/// Check a world's snapshot against its record: both are opened, the one by reading and the other by replaying the
/// whole record from its start, and they must be the same world in every field. Changes nothing in the folder.
pub fn verify(dir: &Path) -> Result<String, String> {
    let text = fs::read_to_string(dir.join("meta.json")).map_err(|e| format!("its meta.json cannot be read ({e})"))?;
    let meta: Value = serde_json::from_str(&text).map_err(|e| format!("its meta.json cannot be read ({e})"))?;
    // what `run` and opening refuse is refused here for the same reason: a meta.json this game did not write (a list
    // was read as a world of rules 1, and one with no engine was checked), and a world of the old engine
    if !is_world_meta(&meta) { return Err("its meta.json is not a world this game wrote (it names no seed, record or engine); nothing was checked".into()); }
    if meta["engine"].as_str() != Some("rust") { return Err("it was grown by the old engine, which the game no longer runs".into()); }
    let rules = meta["rules"].as_i64().unwrap_or(1);
    if rules != RULES_VERSION { return Err(format!("it was grown under rules {rules}, and this build replays only rules {RULES_VERSION}: its record cannot be checked here")); }
    let ops = record_of(&meta)?;
    // a step the record cannot read is the record's fault, and is said before the snapshot is judged against it
    if let Some(op) = ops.iter().find(|op| op[0] == "step" && !op[1].as_i64().is_some_and(|n| n >= 0)) { return Err(format!("its record holds a step it cannot read: {op}")); }
    // a record under settings this build cannot found is refused as that, before its snapshot is read and blamed
    settings_of(&meta)?;
    if !dir.join(SNAPSHOT).is_file() { return Err(format!("it has no snapshot ({SNAPSHOT}) to check its record against")); }
    let t = Instant::now();
    let (mut read, tail) = read_snapshot(&dir.join(SNAPSHOT), &meta, &ops).map_err(|e| format!("its snapshot cannot be used: {e}"))?;
    replay(&mut read, &tail, &Opening::default())?;
    let read_s = t.elapsed().as_secs_f64();
    let t = Instant::now();
    let mut grown = base(dir, &meta)?;
    replay(&mut grown, &ops, &Opening::default())?;
    let grown_s = t.elapsed().as_secs_f64();
    let (a, b) = (read.to_snapshot(""), grown.to_snapshot(""));
    if a != b {
        let at = a.iter().zip(b.iter()).position(|(x, y)| x != y).unwrap_or(a.len().min(b.len()));
        return Err(format!("its snapshot and its record are not the same world: year {} against {}, {} people against {}, {} chronicle entries against {} (the two part at byte {at} of {}). The record is the authority: remove {SNAPSHOT} and the world opens from its record",
                           read.year, grown.year, read.chars.len(), grown.chars.len(), read.log.len(), grown.log.len(), a.len()));
    }
    Ok(format!("year {}: the snapshot and the record are the same world, in all {} bytes of it (read in {read_s:.2} s, replayed in {grown_s:.2} s)", grown.year, a.len()))
}

impl Session {
    fn wrap(dir: PathBuf, meta: Value, st: State) -> Arc<Session> {
        let year = st.year;
        let table = crate::agents::Table::load(&dir);
        let keys: Option<Vec<String>> = meta["watch"].as_array().map(|a| a.iter().filter_map(|k| k.as_str().map(String::from)).collect());
        let desk = crate::news::Desk { watch: keys.map(|k| crate::news::Watch::from_keys(&k)).unwrap_or_default(), ..Default::default() };
        Arc::new(Session { desk: Mutex::new(desk), watching: AtomicBool::new(false), pace: AtomicUsize::new(0),
                           dir, meta: Mutex::new(meta), world: Mutex::new(st), events: Mutex::new(vec![]), ev_index: Mutex::new(0), book_from: Mutex::new(0),
                           running: AtomicBool::new(false), stop: AtomicBool::new(false), done: AtomicI64::new(0), total: AtomicI64::new(0),
                           year_now: AtomicI64::new(year), message: Mutex::new(None), broken: AtomicBool::new(false), want_view: AtomicBool::new(false), books_stale: AtomicBool::new(false),
                           snap_stale: AtomicBool::new(false), unsaved: Mutex::new(None), opened: Mutex::new(String::new()), table })
    }

    /// The same, founded as `f` says: its seed and size, its nudge, its settings and the land it stands on.
    pub fn new_with(name: &str, f: &Founding) -> std::io::Result<Arc<Session>> {
        let root = worlds_root();
        let mut dir = root.join(slug(name));
        let mut n = 2;
        while dir.exists() { dir = root.join(format!("{}-{n}", slug(name))); n += 1; }
        // a founding that is refused says why in full, and one the file system refused names the folder (`create_from`)
        Self::create_with(&dir, name, f)
    }

    /// A new world in a folder of your choosing.
    #[cfg(test)]
    pub fn create(dir: &Path, name: &str, seed: u64, width: usize, height: usize) -> std::io::Result<Arc<Session>> {
        Self::create_nudged(dir, name, seed, width, height, 0)
    }

    /// The same, founded under a nudge (`apply_nudge`; 0 is the plain world). The nudge is kept in the record, so
    /// every replay of it applies the nudge at the same point and grows the same world.
    #[cfg(test)]
    pub fn create_nudged(dir: &Path, name: &str, seed: u64, width: usize, height: usize, nudge: u64) -> std::io::Result<Arc<Session>> {
        Self::create_with(dir, name, &Founding { nudge, ..Founding::plain(seed, width, height) })
    }

    /// A new world in a folder of your choosing, founded as `f` says.
    pub fn create_with(dir: &Path, name: &str, f: &Founding) -> std::io::Result<Arc<Session>> {
        // founded before anything is written, so a world that cannot be founded leaves no half-made folder behind
        let (meta, st) = Self::founding(name, f).map_err(std::io::Error::other)?;
        Self::create_from(dir, meta, st, f.land.as_ref())
    }

    /// A new world's record and its founding, with nothing written: refused when the settings are not ones a world can
    /// be founded under, when the seed leaves no land at that size, or when the nudge names a town the world is not
    /// founded with. `--fresh` founds first and clears the old world after, so a world that cannot be founded leaves
    /// the old one where it was. The world is founded from the record just made, as every replay of it will be.
    pub fn founding(name: &str, f: &Founding) -> Result<(Value, State), String> {
        // on a land of its own a world takes none of the settings that shape a seed's land (`on_given_land`)
        let settings = if f.land.is_some() { f.settings.on_given_land().0 } else { f.settings.clone() };
        settings.check().map_err(|e| format!("these settings cannot found a world: {e}"))?;
        let mut meta = json!({"name": name, "seed": f.seed, "width": f.width, "height": f.height, "created": now_text(), "year": 0, "ended": false,
                              "advances": [], "ops": [], "engine": "rust", "rules": RULES_VERSION, "tracked": []});
        // a plain world's record carries no nudge and no settings at all, as before there were either
        if f.nudge > 0 { meta["nudge"] = json!(f.nudge); }
        if let Some(s) = settings.to_meta() { meta["settings"] = s; }
        // a land of its own is named by its file and by a checksum of its cells as the founding takes them (rimmed
        // with sea), so the record knows the land again whatever the file's bytes
        if let Some(g) = &f.land { meta["map"] = json!({"file": LAND_FILE, "cells": crate::landfile::cells_hash(&world::geography::rimmed(g))}); }
        let st = found(&meta, f.land.as_ref())?;
        Ok((meta, st))
    }

    /// Write a world just founded (`founding`) into `dir` and open it. `land` is the land it was founded on, when a
    /// player drew one. A world on a land of its own is written only with a record that names the land (`map`) and
    /// only beside the land it stands on, so no replay can found it on another; anything else is refused with nothing
    /// written.
    pub fn create_from(dir: &Path, meta: Value, st: State, land: Option<&Grid<i8>>) -> std::io::Result<Arc<Session>> {
        match land {
            Some(_) if meta["map"].is_null() => return Err(std::io::Error::other("the record does not name the land this world was founded on; nothing was written")),
            None if !meta["map"].is_null() => return Err(std::io::Error::other("the record names a land of its own, and none was given with it; nothing was written")),
            Some(g) if world::geography::rimmed(g).v != st.map.terrain.v => return Err(std::io::Error::other("the world does not stand on the land given with it; nothing was written")),
            _ => {}
        }
        // the land as a picture, made before anything is written
        let picture = match land {
            Some(g) => Some(crate::landfile::write_png(&world::geography::rimmed(g)).map_err(std::io::Error::other)?),
            None => None,
        };
        let (name, seed) = (crate::files::shown(meta["name"].as_str().unwrap_or("world")), meta["seed"].as_u64().unwrap_or(0));
        // The record is written last, and what was put in the folder before it is taken out again if the record cannot
        // be written: a folder left with a land and a chronicle and no record is no world, and the game, which clears
        // only what it knows as one, would never touch it again.
        let (maps, path) = (dir.join("maps"), dir.join(LAND_FILE));
        let absent = |p: &Path| fs::symlink_metadata(p).is_err();
        let folders: Vec<PathBuf> = [dir, maps.as_path()].into_iter().filter(|p| absent(p)).map(Path::to_path_buf).collect();
        let (mut made, mut kept): (Vec<PathBuf>, Option<PathBuf>) = (vec![], None);
        let written = (|| -> std::io::Result<Arc<Session>> {
            crate::files::folder(&maps)?;
            if let Some(bytes) = picture {
                // Whatever is at the land's name already is the player's, and is never written over. A file that is
                // this land, cell for cell (the file the world was founded from, say), stays as it is, byte for byte:
                // the record knows a land by its cells. Anything else is kept under another name, and the land is
                // written new.
                if !land_of(dir, &meta).is_ok_and(|l| l.is_some()) {
                    if !absent(&path) {
                        let mut aside = dir.join("terrain.kept.png");
                        let mut n = 2;
                        while !absent(&aside) { aside = dir.join(format!("terrain.kept-{n}.png")); n += 1; }
                        fs::rename(&path, &aside)?;
                        kept = Some(aside);
                    }
                    let mut file = OpenOptions::new().write(true).create_new(true).open(&path)?;
                    made.push(path.clone());
                    file.write_all(&bytes)?;
                }
            }
            for (file, text) in [("chronicle.md", format!("# The Chronicle of {name} (seed {seed})\n\n")), ("details.md", String::new())] {
                let p = dir.join(file);
                let new = absent(&p);
                crate::files::write(&p, text)?;
                if new { made.push(p); }
            }
            let s = Self::wrap(dir.to_path_buf(), meta, st);
            s.save_now()?;
            Ok(s)
        })();
        match written {
            Ok(s) => {
                { let st = lk(&s.world); s.flush(&st); }
                Ok(s)
            }
            Err(e) => {
                for p in made.iter().rev() { let _ = fs::remove_file(p); }
                if let Some(aside) = kept { let _ = fs::rename(aside, &path); }
                for d in folders.iter().rev() { let _ = fs::remove_dir(d); }
                // what the file system says of a folder it would not write names no folder, so the folder is named here
                Err(std::io::Error::new(e.kind(), format!("its folder {} could not be written: {e}; nothing of the world was left in it", dir.display())))
            }
        }
    }

    /// Open a saved world: read its snapshot and replay the record since, or, with no snapshot that can be used,
    /// found it from its seed and replay its whole record. A world grown under older rules opens from its snapshot
    /// alone, and its record starts again from there under this build's rules.
    pub fn load(dir: &Path) -> Result<Arc<Session>, String> { Self::load_with(dir, &Opening::default()) }

    /// The same, saying how far the replay has come and stopping between two years when asked to. A replay that is
    /// called off answers `CANCELLED` and has written nothing.
    pub fn load_with(dir: &Path, opening: &Opening) -> Result<Arc<Session>, String> {
        let t0 = Instant::now();
        let text = fs::read_to_string(dir.join("meta.json")).map_err(|e| e.to_string())?;
        let mut meta: Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
        if meta["engine"].as_str() != Some("rust") {
            return Err("it was grown by the old engine, which the game no longer runs; its books and maps are still in its folder".into());
        }
        let rules = meta["rules"].as_i64().unwrap_or(1);
        if rules > RULES_VERSION {
            return Err(format!("it was grown under rules {rules}, newer than the rules {RULES_VERSION} this build runs; open it with the build that grew it. \
                                Its books and maps are still in its folder"));
        }
        let ops = record_of(&meta)?;
        // a record under settings this build cannot found is refused as that, before its snapshot is read and blamed
        settings_of(&meta)?;
        let path = dir.join(SNAPSHOT);
        // None: there is no snapshot. Some(why): there is one and it cannot be used.
        let snap = if path.is_file() { read_snapshot(&path, &meta, &ops).map_err(Some) } else { Err(None) };
        let (st, mut how, failed, stale, crossed);
        let mut land_lost: Option<String> = None;
        if rules != RULES_VERSION {
            // The record cannot be replayed under these rules: the snapshot is the world, and it must be all of it.
            let other = format!("it was grown under rules {rules}, and this build runs rules {RULES_VERSION}: replayed, it would grow into a different \
                                 world from the one its chronicle tells");
            let once = format!("Open and close it once with a build of rules {rules} that writes snapshots, and it will open here. Its books and maps are still in its folder");
            match snap {
                Ok((s, tail)) if tail.is_empty() => {
                    // The snapshot becomes the world as the old rules left it, kept for good; then the record starts again.
                    let left = format!("rules-{rules}.snap");
                    fs::read(&path).and_then(|image| crate::files::write(&dir.join(&left), image)).map_err(|e| format!("{left} could not be written ({e}); nothing was changed"))?;
                    let past = json!({"rules": rules, "to": s.year, "ops": ops, "left": left});
                    match meta["epochs"].as_array_mut() { Some(e) => e.push(past), None => meta["epochs"] = json!([past]) }
                    meta["ops"] = json!([]);
                    meta["rules"] = json!(RULES_VERSION);
                    how = format!("Opened from its snapshot at year {}: it grew under rules {rules} and grows on under rules {RULES_VERSION}. Its past stays as it was written ({left} keeps it). Keep {left} with the world: it is now the only copy of its past, and the world cannot be grown again without it", s.year);
                    (st, failed, stale, crossed) = (s, 0, true, true);
                }
                Ok((_, tail)) => return Err(format!("{other}, and its record runs {} entr{} past its snapshot. {once}", tail.len(), if tail.len() == 1 { "y" } else { "ies" })),
                Err(Some(why)) => return Err(format!("{other}, and its snapshot cannot be used ({why}). {once}")),
                Err(None) => return Err(format!("{other}, and it has no snapshot to open instead. {once}")),
            }
        } else {
            match snap {
                Ok((mut s, tail)) => {
                    failed = replay(&mut s, &tail, opening)?;
                    how = if tail.is_empty() { "Opened from its snapshot".to_string() } else { format!("Opened from its snapshot, and replayed the {} entr{} of its record since", tail.len(), if tail.len() == 1 { "y" } else { "ies" }) };
                    // the snapshot is enough to open it; the land is what the record would need, so its loss is told now
                    land_lost = land_of(dir, &meta).err().map(|why| format!("{why}: its record can no longer be replayed, so put {LAND_FILE} back as it was before its snapshot is lost"));
                    if let Some(why) = &land_lost { how = format!("{how}, but {why}"); }
                    (st, stale, crossed) = (s, !tail.is_empty(), false);
                }
                Err(why) => {
                    let mut s = base(dir, &meta)?;
                    failed = replay(&mut s, &ops, opening)?;
                    how = match why { Some(why) => format!("Replayed its record (its snapshot was set aside: {why})"), None => "Replayed its record".to_string() };
                    (st, stale, crossed) = (s, true, false);
                }
            }
        }
        let s = Self::wrap(dir.to_path_buf(), meta, st);
        s.snap_stale.store(stale, Ordering::SeqCst);
        if crossed {
            // the record first, then the snapshot that stands at its new start: a failure between the two leaves a
            // world that opens from the kept snapshot
            s.save();
            let st = lk(&s.world);
            s.write_snapshot(&st);
            *lk(&s.message) = Some(format!("{how}."));
        }
        if land_lost.is_some() { *lk(&s.message) = Some(format!("{how}.")); }
        if failed > 0 { *lk(&s.message) = Some(format!("Replayed. {failed} act(s) of the gods in its record did nothing, as they did when first tried.")); }
        *lk(&s.opened) = format!("{how} ({:.2} s)", t0.elapsed().as_secs_f64());
        {
            // The chronicle on disk is rewritten from the replayed record: after a crash or a kill it may run past the
            // last save, and appending to it would tell those years twice.
            let st = lk(&s.world);
            s.rewrite_chronicle(&st).map_err(|e| e.to_string())?;
            let mut ev = lk(&s.events);
            for ((y, minor, t), kind) in st.log.iter().zip(st.log_kind.iter()) { ev.push(Event { year: *y, cat: cat_of(kind, t), major: !minor, text: t.clone() }); }
            *lk(&s.ev_index) = st.forgotten.entries as usize + st.log.len();
            // the desk opens on what happened last time, not on an empty table
            let last_run = lk(&s.meta)["advances"].as_array().and_then(|a| a.last().map(|r| (r["from"].as_i64().unwrap_or(0), r["to"].as_i64().unwrap_or(0))));
            lk(&s.desk).refill(&st, &ev, last_run);
        }
        Ok(s)
    }

    /// The world's name, as its record gives it and as it may be shown (`files::shown`).
    pub fn name(&self) -> String { crate::files::shown(lk(&self.meta)["name"].as_str().unwrap_or("")) }
    pub fn seed(&self) -> u64 { lk(&self.meta)["seed"].as_u64().unwrap_or(0) }
    /// The nudge the world was founded under: 0 for a plain world.
    pub fn nudge(&self) -> u64 { nudge_of(&lk(&self.meta)).unwrap_or(0) }
    /// What the world was founded with besides its seed, its size and its nudge, in words for its books: each setting
    /// that differs from a plain world's, then a land of its own. Empty for a plain world.
    pub fn founded_with(&self) -> Vec<String> {
        let meta = lk(&self.meta);
        let mut told = world::settings::WorldSettings::from_meta(&meta["settings"]).map(|s| s.told()).unwrap_or_default();
        // by the name every world keeps its land under: the record's own word for it is not written into the books
        if !meta["map"].is_null() { told.push(format!("a land of its own ({LAND_FILE})")); }
        told
    }
    /// The same as its record holds it, for the world's numbers (`stats::metrics_json`): its settings and the checksum
    /// of its land, each only when it has one. An empty object for a plain world.
    fn founding_tag(&self) -> Value {
        let meta = lk(&self.meta);
        let mut tag = json!({});
        if !meta["settings"].is_null() { tag["settings"] = meta["settings"].clone(); }
        if !meta["map"]["cells"].is_null() { tag["map"] = meta["map"]["cells"].clone(); }
        tag
    }
    pub fn ended(&self) -> bool { lk(&self.meta)["ended"].as_bool().unwrap_or(false) }

    /// Write the record. A write that fails is not passed over: `unsaved` keeps the reason until a write succeeds, the
    /// end of a run of years tells the player, and the command line ends in failure.
    pub fn save(&self) { *lk(&self.unsaved) = self.save_now().err().map(|e| e.to_string()); }

    /// Write the record, and say whether it was written.
    fn save_now(&self) -> std::io::Result<()> {
        let year = self.year_now.load(Ordering::SeqCst);
        let text = {
            let mut m = lk(&self.meta);
            m["year"] = json!(year);
            serde_json::to_string_pretty(&*m).unwrap_or_default()
        };
        crate::files::write(&self.dir.join("meta.json"), text)
    }

    /// Write the world's snapshot beside its record: the world as it stands, and where in the record that is. The
    /// caller holds the world, so the record cannot move on while it is written.
    fn write_snapshot(&self, st: &State) {
        let tag = snap_tag(&lk(&self.meta));
        if crate::files::write(&self.dir.join(SNAPSHOT), st.to_snapshot(&tag)).is_ok() { self.snap_stale.store(false, Ordering::SeqCst); }
    }

    /// Bring the snapshot up to the world, if it has fallen behind and no years are running. Closing a world does
    /// this by itself; a program about to exit calls it first, so the write is not cut off by the exit.
    pub fn settle(&self) {
        if self.broken.load(Ordering::SeqCst) || self.running.load(Ordering::SeqCst) || !self.snap_stale.load(Ordering::SeqCst) { return; }
        let st = lk(&self.world);
        self.write_snapshot(&st);
    }

    fn record(&self, op: Value) { push_op(&mut lk(&self.meta), op); }

    /// A reply said in the voice's words, written into the record after its order (`voice`): for whoever reads the
    /// record; a replay passes over it, for the world is the same with it or without it.
    pub(crate) fn record_voice(&self, v: Value) {
        self.record(json!(["voice", v]));
        self.save();
    }

    /// The houses followed, as `meta.json` holds them.
    pub fn follows(&self) -> Vec<crate::news::Follow> { crate::news::follows_of(&lk(&self.meta)) }

    /// Acts the session itself did to the world, and the houses followed as they now stand: written into the record
    /// together, under one lock, so no save can catch the one without the other.
    fn record_follows(&self, ops: Vec<Value>, follows: &[crate::news::Follow]) {
        let mut m = lk(&self.meta);
        for op in ops { push_op(&mut m, op); }
        crate::news::set_follows(&mut m, follows);
    }

    /// Track or untrack someone on the session's own account (a house's head): done to the world and returned as the
    /// entry of the record that says so.
    fn track(st: &mut State, c: usize, on: bool, house: usize) -> Value {
        let args = serde_json::Map::from_iter([("c".to_string(), json!(c)), ("on".to_string(), json!(on)), ("house".to_string(), json!(house))]);
        let _ = st.god_act("track", &args);
        json!(["god", "track", Value::Object(args)])
    }

    /// Follow a house, or stop following it. Following tracks its head (unless they are tracked already) and, from
    /// then on, each head after them; stopping ends the tracking of a head the house brought in, and leaves alone
    /// someone followed by hand. Both are written into the record as `track` acts, so the world replays the same.
    pub fn follow_house(&self, h: usize, on: bool) -> Result<String, String> {
        if self.running.load(Ordering::SeqCst) { return Err("wait for the years to finish".into()); }
        if self.broken.load(Ordering::SeqCst) { return Err("this world broke during a year; reopen it first".into()); }
        let mut st = lk(&self.world);
        let mut follows = self.follows();
        let name = crate::news::house_name(&st, h);
        let at = follows.iter().position(|f| f.house == h);
        let mut ops = vec![];
        let said = match (on, at) {
            (true, Some(_)) => return Err(format!("You already follow {name}.")),
            (false, None) => return Err(format!("You do not follow {name}.")),
            (true, None) => {
                if st.houses.get(h).is_none() { return Err("That house has passed out of the world's memory.".into()); }
                let head = crate::news::head_of(&st, h, world::people::NONE);
                if head == world::people::NONE { return Err(format!("No one of {name} is left living to follow.")); }
                let brought = !st.chars[head].tracked;
                if brought { ops.push(Self::track(&mut st, head, true, h)); }
                let letter = crate::news::followed_letter(&st, h, head);
                follows.push(crate::news::Follow { house: h, since: st.year, head, brought, heads: vec![(head, st.year, letter.clone())] });
                letter
            }
            (false, Some(i)) => {
                let f = follows.remove(i);
                let ends = f.brought && st.chars.get(f.head).is_some_and(|c| c.alive && c.tracked);
                if ends { ops.push(Self::track(&mut st, f.head, false, h)); }
                if ends { format!("You no longer follow {name}, nor {}.", crate::sheet::full_name(&st, f.head)) } else { format!("You no longer follow {name}.") }
            }
        };
        self.record_follows(ops, &follows);
        drop(st);
        self.save();
        self.snap_stale.store(true, Ordering::SeqCst);
        self.books_stale.store(true, Ordering::SeqCst);
        Ok(said)
    }

    /// Each followed house whose head has died, left it, or been passed over for a kinsman on a throne: the tracking
    /// goes on to the next head, the act is written into the record in its place, and the letters are returned with
    /// the new heads (NONE where a line has ended). Called after every year run and every act of the gods, never in a
    /// replay, which reads the acts instead. Changes nothing when no head has changed.
    fn hand_over(&self, st: &mut State) -> Vec<(String, usize)> {
        let mut follows = self.follows();
        let mut ops = vec![];
        let mut out = vec![];
        for f in follows.iter_mut() {
            let now = crate::news::head_of(st, f.house, f.head);
            if now == f.head { continue; }
            let text = crate::news::succession(st, f.house, f.head, now);
            f.brought = now != world::people::NONE && !st.chars[now].tracked;
            if f.brought { ops.push(Self::track(st, now, true, f.house)); }
            f.head = now;
            f.heads.push((now, st.year, text.clone()));
            out.push((text, now));
        }
        if !out.is_empty() { self.record_follows(ops, &follows); }
        out
    }

    /// The chronicle and the details written whole from the world's record. A world keeps the last
    /// `memory_years` of its record (`core/src/memory.rs`); the books say how much came before.
    fn rewrite_chronicle(&self, st: &State) -> std::io::Result<()> {
        let (name, seed) = (self.name(), self.seed());
        let mut c = format!("# The Chronicle of {name} (seed {seed})\n\n");
        let mut d = String::new();
        let gone = &st.forgotten;
        if gone.entries > 0 {
            let from = st.log.first().map_or(st.year, |e| e.0);
            c += &format!("*{} earlier entries have passed out of the world's memory; this chronicle begins in year {from}.*\n\n", gone.entries - gone.minor);
            d += &format!("*{} earlier entries have passed out of the world's memory; these details begin in year {from}.*\n\n", gone.minor);
        }
        for (y, minor, t) in &st.log {
            let line = format!("- **Year {y}.** {t}\n");
            if *minor { d += &line } else { c += &line }
        }
        *lk(&self.book_from) = gone.entries as usize;
        crate::files::write(&self.dir.join("chronicle.md"), c)?;
        crate::files::write(&self.dir.join("details.md"), d)
    }

    /// New chronicle entries into the files and the event log. The books do not grow with the world's age: once
    /// as much of them has passed out of the world's memory as is still in it, they are written afresh from what
    /// it remembers, and the event list with them.
    fn flush(&self, st: &State) {
        let mut idx = lk(&self.ev_index);
        let base = st.forgotten.entries as usize;
        let stale = base.saturating_sub(*lk(&self.book_from));
        // a chronicle whose name has become a link is not added to through it (`files::append`): it is written afresh
        // in the link's place, as it is when it has gone stale
        let linked = ["chronicle.md", "details.md"].iter().any(|n| crate::files::is_link(&self.dir.join(n)));
        if linked || (stale > 0 && stale >= st.log.len()) {
            let _ = self.rewrite_chronicle(st);
            let mut ev = lk(&self.events);
            ev.clear();
            for ((y, minor, t), kind) in st.log.iter().zip(st.log_kind.iter()) { ev.push(Event { year: *y, cat: cat_of(kind, t), major: !minor, text: t.clone() }); }
            *idx = base + st.log.len();
            return;
        }
        let from = idx.saturating_sub(base);
        if from >= st.log.len() { return; }
        let open = |n: &str| crate::files::append(&self.dir.join(n));
        let (mut cf, mut df) = (open("chronicle.md").ok(), open("details.md").ok());
        let mut ev = lk(&self.events);
        for ((y, minor, t), kind) in st.log[from..].iter().zip(st.log_kind[from..].iter()) {
            let line = format!("- **Year {y}.** {t}\n");
            if *minor { if let Some(f) = df.as_mut() { let _ = f.write_all(line.as_bytes()); } }
            else if let Some(f) = cf.as_mut() { let _ = f.write_all(line.as_bytes()); }
            ev.push(Event { year: *y, cat: cat_of(kind, t), major: !minor, text: t.clone() });
        }
        *idx = base + st.log.len();
    }

    /// What stops a watched run, kept with the world (beside its record, not in it: it does not change the world).
    pub fn set_watch(&self, watch: crate::news::Watch) {
        lk(&self.meta)["watch"] = json!(watch.on);
        lk(&self.desk).watch = watch;
        self.save();
    }

    /// Run the world forward on a worker thread; `stop` ends it at the end of the current year. A watched run has
    /// no end of its own: it goes on until the desk says something worth stopping for has happened. Either way the
    /// record gains one year at a time, so a watched run replays as the same years a counted one would.
    pub fn advance(self: &Arc<Self>, years: i64, watch: bool) {
        if self.broken.load(Ordering::SeqCst) {
            *lk(&self.message) = Some("This world broke during a year and takes no more; reopen it to replay its record.".into());
            return;
        }
        if self.running.swap(true, Ordering::SeqCst) { return; }
        if self.ended() { self.running.store(false, Ordering::SeqCst); return; }
        install_hook();
        self.stop.store(false, Ordering::SeqCst);
        self.done.store(0, Ordering::SeqCst);
        self.total.store(if watch { 0 } else { years }, Ordering::SeqCst);
        self.watching.store(watch, Ordering::SeqCst);
        let s = Arc::clone(self);
        let spawned = thread::Builder::new().name(WORKER.into()).spawn(move || {
            let t0 = Instant::now();
            let start = s.year_now.load(Ordering::SeqCst);
            let mut saved = Instant::now();
            let mut snapped = Instant::now();
            let mut broke = None;
            let (before, mut followed) = {
                let st = lk(&s.world);
                (crate::news::vitals(&st), st.chars.iter().filter(|c| c.tracked && c.alive).map(|c| c.id).collect::<Vec<usize>>())
            };
            let first = lk(&s.events).len();
            lk(&s.desk).stopped_for = None;
            for n in 0..years {
                if s.stop.load(Ordering::SeqCst) { break; }
                let began = Instant::now();
                // the seats that are due give their orders before the year runs; a seat at the keyboard stops the run
                if let Err(why) = s.table.consult(&s) {
                    lk(&s.desk).stopped_for = Some(why);
                    s.stop.store(true, Ordering::SeqCst);
                    break;
                }
                if s.stop.load(Ordering::SeqCst) { break; }
                let mut st = lk(&s.world);
                // The guard lives outside the closure, so a panic inside it neither poisons the lock nor kills the thread.
                let year = st.year + 1;
                if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| st.run_years(1))).is_err() {
                    broke = Some(year);
                    s.flush(&st);
                    break;
                }
                s.record(json!(["step", 1]));
                // a seat whose person died this year goes on with their heir, or is emptied
                s.table.after_year(&s, &mut st);
                let seen = lk(&s.events).len();
                s.flush(&st);
                // the desk reads the year's entries; it is told the world, and changes nothing in it
                let mut why = { let ev = lk(&s.events); lk(&s.desk).post(&st, &ev[seen.min(ev.len())..], &mut followed, watch) };
                // a followed house whose head died this year goes on to the next, with a letter
                let handed = s.hand_over(&mut st);
                if !handed.is_empty() {
                    followed.extend(handed.iter().map(|h| h.1).filter(|&c| c != world::people::NONE));
                    let texts: Vec<String> = handed.into_iter().map(|h| h.0).collect();
                    let also = lk(&s.desk).handed(st.year, &texts);
                    why = why.or(also);
                }
                if let Some(why) = why { lk(&s.desk).stopped_for = Some(why); s.stop.store(true, Ordering::SeqCst); }
                let y = st.year;
                s.year_now.store(y, Ordering::SeqCst);
                if y % 100 == 0 {
                    let maps = s.dir.join("maps");
                    // a maps folder that is a link to one elsewhere takes no map and gives none up (`files::folder`)
                    if crate::files::folder(&maps).is_ok() {
                        let _ = crate::map::write_png(&st, &maps.join(format!("year-{y:05}.png")), s.seed());
                        // a map a century for the last thousand years, one a thousand years before that
                        let old = y - 1000;
                        if old > 0 && old % 1000 != 0 { let _ = fs::remove_file(maps.join(format!("year-{old:05}.png"))); }
                    }
                }
                drop(st);
                s.done.store(n + 1, Ordering::SeqCst);
                let asked = Instant::now();
                while s.want_view.load(Ordering::SeqCst) && asked.elapsed() < std::time::Duration::from_millis(250) { thread::sleep(std::time::Duration::from_millis(2)); }
                // a slower pace: the year is held until its time is up, and a stop or a change of pace is seen at once
                while !s.stop.load(Ordering::SeqCst) && began.elapsed() < Duration::from_millis(PACES[s.pace.load(Ordering::SeqCst).min(PACES.len() - 1)]) {
                    thread::sleep(Duration::from_millis(10));
                }
                if saved.elapsed() >= SAVE_EVERY { s.save(); saved = Instant::now(); }
                if snapped.elapsed() >= SNAPSHOT_EVERY {
                    // the record first: a snapshot ahead of the record on disk would be set aside on opening
                    let st = lk(&s.world);
                    s.save();
                    s.write_snapshot(&st);
                    drop(st);
                    (saved, snapped) = (Instant::now(), Instant::now());
                }
            }
            let end = s.year_now.load(Ordering::SeqCst);
            {
                let mut m = lk(&s.meta);
                if let Some(a) = m["advances"].as_array_mut() { a.push(json!({"from": start, "to": end, "seconds": (t0.elapsed().as_secs_f64() * 10.0).round() / 10.0})); }
            }
            s.save();
            if let Some(year) = broke {
                s.broken.store(true, Ordering::SeqCst);
                let why = lk(&LAST_PANIC).take().unwrap_or_else(|| "unknown failure".into());
                let text = format!("The world broke in year {year} ({why}). Its record is saved to year {end}; reopening it replays to there.");
                eprintln!("{text}");
                *lk(&s.message) = Some(text);
            } else {
                s.write_books();
                if end - start >= SNAPSHOT_YEARS { let st = lk(&s.world); s.write_snapshot(&st); } else if end > start { s.snap_stale.store(true, Ordering::SeqCst); }
                {
                    let st = lk(&s.world);
                    let ev = lk(&s.events);
                    let mut desk = lk(&s.desk);
                    let why = desk.stopped_for.clone();
                    desk.digest = Some(crate::news::Digest::of(&ev[first.min(ev.len())..], start, end, Some(before), &st, t0.elapsed().as_secs_f64(), why, false));
                    desk.fresh = true;
                }
                if !s.books_stale.load(Ordering::SeqCst) {
                    *lk(&s.message) = Some(format!("Year {end}. The books and the map are written ({:.1} s).", t0.elapsed().as_secs_f64()));
                }
                // a record that could not be written is said before anything else: these years are in memory only
                if let Some(why) = lk(&s.unsaved).clone() { *lk(&s.message) = Some(unsaved_text(end, &why)); }
            }
            s.watching.store(false, Ordering::SeqCst);
            s.running.store(false, Ordering::SeqCst);
        });
        if spawned.is_err() {
            self.watching.store(false, Ordering::SeqCst);
            *lk(&self.message) = Some("Could not start the years: no thread was available.".into());
            self.running.store(false, Ordering::SeqCst);
        }
    }

    /// The books, the latest map and the tracked lives. A panic while writing them is caught: the years that ran stay
    /// run and recorded, `running` is still cleared, and the message says the books were not written.
    pub fn write_books(&self) {
        if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| self.write_books_now())).is_err() {
            let why = lk(&LAST_PANIC).take().unwrap_or_else(|| "unknown failure".into());
            let text = format!("The books could not be written ({why}). The world and its record are safe; the books are written again after the next years.");
            eprintln!("{text}");
            *lk(&self.message) = Some(text);
            self.books_stale.store(true, Ordering::SeqCst);
        }
    }

    fn write_books_now(&self) {
        let st = lk(&self.world);
        let maps = self.dir.join("maps");
        if crate::files::folder(&maps).is_ok() { let _ = crate::map::write_png(&st, &maps.join("latest.png"), self.seed()); }
        let _ = crate::books::write_all(&st, &self.dir, self.seed(), &self.founded_with());
        let _ = crate::stats::write_metrics(&st, &self.dir, self.seed(), self.nudge(), &self.founding_tag());
        let _ = self.write_tracked(&st);
        self.books_stale.store(false, Ordering::SeqCst);
    }

    fn write_tracked(&self, st: &State) -> std::io::Result<()> {
        let mut out = String::from("# Tracked characters\n\n");
        for c in st.chars.iter().filter(|c| c.tracked) {
            out += &format!("## {}{}\n\n", crate::sheet::full_name(st, c.id), c.died.map(|d| format!(" (died {d})")).unwrap_or_default());
            for (y, cat, t) in &c.journal { out += &format!("- **{y}** [{cat}] {t}\n"); }
            out += "\n";
        }
        // the houses followed: the letters of each succession, in order (a world that follows none writes nothing here)
        for f in self.follows() {
            out += &format!("## {} (followed since year {})\n\n", crate::news::house_name(st, f.house), f.since);
            for (_, y, t) in &f.heads { out += &format!("- **{y}** {t}\n"); }
            out += "\n";
        }
        crate::files::write(&self.dir.join("tracked.md"), out)
    }

    /// An act of the gods, done to the world and written into its record.
    pub fn god(&self, act: &str, args: serde_json::Map<String, Value>) -> Result<String, String> {
        if self.running.load(Ordering::SeqCst) { return Err("wait for the years to finish".into()); }
        if self.broken.load(Ordering::SeqCst) { return Err("this world broke during a year; reopen it first".into()); }
        let mut st = lk(&self.world);
        // A panic inside an act would end the interface: the world is left as the act broke it, so it is marked broken
        // and the act is not recorded, and reopening replays the world to just before it.
        let Ok(out) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| st.god_act(act, &args))) else {
            drop(st);
            self.broken.store(true, Ordering::SeqCst);
            let why = lk(&LAST_PANIC).take().unwrap_or_else(|| "unknown failure".into());
            let text = format!("The act ({act}) broke the world ({why}). It is not in the record; reopening the world replays it to just before the act.");
            eprintln!("{text}");
            *lk(&self.message) = Some(text.clone());
            return Err(text);
        };
        // Recorded whether or not it worked: an act can change the world before it fails, and the replay must match.
        self.record(json!(["god", act, Value::Object(args)]));
        // a head struck down by the gods hands the house on now, not when the next year turns
        let handed = self.hand_over(&mut st);
        if !handed.is_empty() { let texts: Vec<String> = handed.into_iter().map(|h| h.0).collect(); lk(&self.desk).handed(st.year, &texts); }
        self.flush(&st);
        drop(st);
        self.save();
        self.snap_stale.store(true, Ordering::SeqCst);
        if out.is_ok() { self.books_stale.store(true, Ordering::SeqCst); }
        out
    }

    /// An order from whoever plays a person (`world::agency`), done to the world and written into its record. For
    /// the screen, between runs.
    pub fn order(&self, act: &str, args: serde_json::Map<String, Value>) -> Result<String, String> {
        if self.running.load(Ordering::SeqCst) { return Err("wait for the years to finish".into()); }
        if self.broken.load(Ordering::SeqCst) { return Err("this world broke during a year; reopen it first".into()); }
        let mut st = lk(&self.world);
        let out = self.order_on(&mut st, act, args);
        self.flush(&st);
        drop(st);
        self.save();
        self.snap_stale.store(true, Ordering::SeqCst);
        if out.is_ok() { self.books_stale.store(true, Ordering::SeqCst); }
        out
    }

    /// The same, with the world already held: the table gives its seats' orders this way between the years of a run.
    /// An order that panics marks the world broken and is not recorded, as an act of the gods that panics is not.
    pub(crate) fn order_on(&self, st: &mut State, act: &str, args: serde_json::Map<String, Value>) -> Result<String, String> {
        if self.broken.load(Ordering::SeqCst) { return Err("this world broke during a year; reopen it first".into()); }
        let Ok(out) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| st.order_act(act, &args))) else {
            self.broken.store(true, Ordering::SeqCst);
            let why = lk(&LAST_PANIC).take().unwrap_or_else(|| "unknown failure".into());
            let text = format!("The order ({act}) broke the world ({why}). It is not in the record; reopening the world replays it to just before the order.");
            eprintln!("{text}");
            *lk(&self.message) = Some(text.clone());
            return Err(text);
        };
        // recorded whether or not it was taken, as acts are: a refusal changes nothing, and replays as one
        self.record(json!(["order", act, Value::Object(args)]));
        out
    }

    pub fn end(&self) {
        let year = self.year_now.load(Ordering::SeqCst);
        let mut a = serde_json::Map::new();
        a.insert("text".into(), json!(format!("**The end of the world.** The chronicle closes in year {year}.")));
        let _ = self.god("god_note", a);
        { let mut m = lk(&self.meta); m["ended"] = json!(true); m["ended_at"] = json!(year); }
        self.save();
        self.write_books();
    }
}

/// A world closed after an act of the gods leaves books that tell what it now is: the summary named a deposed queen
/// and tracked.md stayed empty for a life tracked since the last run, until the next run of years rewrote them.
impl Drop for Session {
    fn drop(&mut self) {
        if self.broken.load(Ordering::SeqCst) { return; }
        if self.books_stale.load(Ordering::SeqCst) { self.write_books(); }
        self.settle();
    }
}

/// Add an entry to a record: a run of years joins a run just before it, anything else is an entry of its own.
fn push_op(m: &mut Value, op: Value) {
    if !m["ops"].is_array() { m["ops"] = json!([]); }
    let Some(ops) = m["ops"].as_array_mut() else { return };
    if op[0] == "step" {
        if let Some(last) = ops.last_mut() {
            if last[0] == "step" { let n = last[1].as_i64().unwrap_or(0) + op[1].as_i64().unwrap_or(0); last[1] = json!(n); return; }
        }
    }
    ops.push(op);
}

/// An entry's kind is the one its teller gave it (`State::say`). Only an entry told as "misc" is read for its words.
fn cat_of(kind: &'static str, text: &str) -> &'static str { if kind == "misc" { classify(text) } else { kind } }

fn now_text() -> String {
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let days = secs / 86400;
    // civil date from days since 1970-01-01 (Howard Hinnant's algorithm)
    let z = days as i64 + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    format!("{y:04}-{m:02}-{d:02} {:02}:{:02}", (secs / 3600) % 24, (secs / 60) % 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What runs on a worker thread comes back as it was, and what breaks there comes back as its own words and where
    /// it broke, not as a panic of the caller and not through the terminal's hook.
    #[test]
    fn a_founding_that_breaks_comes_back_as_its_words() {
        assert_eq!(on_worker(|| 7u8), Ok(Ok(7)));
        let e = on_worker(|| -> u8 { panic!("the land split") }).unwrap().unwrap_err();
        assert!(e.contains("the land split") && e.contains("session.rs"), "{e}");
        let e = on_worker(|| -> u8 { panic!("{} lands split", 3) }).unwrap().unwrap_err();
        assert!(e.starts_with("3 lands split at "), "{e}");
    }

    /// A slower pace holds each year to its time, and the world grown is the same at any pace.
    #[test]
    fn a_slower_pace_holds_each_year_and_changes_nothing() {
        let dir = std::env::temp_dir().join(format!("ageforge-pace-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let (a, b) = (dir.join("a"), dir.join("b"));
        let fast = Session::create(&a, "fast", 8, 96, 54).unwrap();
        fast.advance(4, false);
        wait(&fast);
        let slow = Session::create(&b, "slow", 8, 96, 54).unwrap();
        slow.pace.store(2, Ordering::SeqCst); // 100 ms a year
        let t = Instant::now();
        slow.advance(4, false);
        wait(&slow);
        assert!(t.elapsed() >= Duration::from_millis(400), "four years at 100 ms each took {:?}", t.elapsed());
        let pop = |s: &Arc<Session>| { let st = lk(&s.world); (st.year, st.towns.iter().map(|t| t.pop).sum::<f64>().to_bits()) };
        assert_eq!(pop(&fast), pop(&slow), "the pace changed the world");
        assert_eq!(pace_words(0), "full speed");
        assert_eq!(pace_words(3), "4 years a second");
        assert_eq!(pace_words(5), "a year a second");
        assert_eq!(pace_words(7), "a year every 5 seconds");
        drop(fast);
        drop(slow);
        let _ = fs::remove_dir_all(&dir);
    }

    fn wait(s: &Arc<Session>) { wait_for_years(s) }

    fn print(st: &State) -> (Vec<(i64, bool, String)>, Vec<u64>, usize) {
        (st.log.clone(), st.towns.iter().map(|t| t.pop.to_bits()).collect(), st.chars.len())
    }

    /// A run that never ends fails the test waiting on it at the limit, and is asked to stop, instead of holding the
    /// test (and CI) until the job's own limit.
    #[test]
    fn a_run_that_never_ends_fails_its_wait() {
        let dir = scratch("never-ends");
        let s = Session::create(&dir, "never", 3, 64, 36).unwrap();
        s.running.store(true, Ordering::SeqCst); // as a years thread that never finishes leaves it
        let waited = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| wait_for_years_within(&s, Duration::from_millis(50))));
        let stop_asked = s.stop.load(Ordering::SeqCst);
        s.running.store(false, Ordering::SeqCst);
        s.stop.store(false, Ordering::SeqCst);
        drop(s);
        let _ = fs::remove_dir_all(&dir);
        assert!(waited.is_err(), "a run that never ends was waited on without limit");
        assert!(stop_asked, "the wait gave up without asking the run to stop");
    }

    /// Seed 24 on a 16 x 16 map leaves no land for any people: founding it divided by zero and left a half-made
    /// folder that the next run refused. It is now refused with a reason, before anything is written.
    #[test]
    fn a_world_with_no_land_to_settle_is_refused() {
        let dir = std::env::temp_dir().join(format!("ageforge-nosettle-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let err = Session::create(&dir, "tiny", 24, 16, 16).err().expect("a world with no realm was founded");
        assert!(err.to_string().contains("no land"), "{err}");
        assert!(!dir.exists(), "a refused world left a folder behind");
    }

    /// A world closed after an act of the gods writes its books again, so they tell the world as it now is.
    #[test]
    fn closing_a_world_after_an_act_of_the_gods_writes_its_books() {
        let dir = std::env::temp_dir().join(format!("ageforge-stale-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let s = Session::create(&dir, "stale", 8, 96, 54).unwrap();
        s.advance(3, false);
        wait(&s);
        fs::remove_file(dir.join("summary.md")).unwrap();
        let mut a = serde_json::Map::new();
        a.insert("text".into(), json!("A sign in the sky."));
        s.god("god_note", a).unwrap();
        assert!(s.books_stale.load(Ordering::SeqCst));
        drop(s);
        assert!(dir.join("summary.md").exists(), "the books were not written when the world closed");
        let _ = fs::remove_dir_all(&dir);
    }

    /// A world with acts of the gods in its record, some of which fail, reopens as the same world.
    #[test]
    fn a_world_with_acts_of_the_gods_reopens_the_same() {
        let dir = std::env::temp_dir().join(format!("ageforge-replay-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let s = Session::create(&dir, "replay", 8, 96, 54).unwrap();
        s.advance(12, false);
        wait(&s);
        let a = |pairs: &[(&str, Value)]| pairs.iter().map(|(k, v)| (k.to_string(), v.clone())).collect::<serde_json::Map<_, _>>();
        // acts on people and realms that are there in year 12 (the ids a seed gives its early dead change with the rules)
        let (first, second, k0, k1) = {
            let w = lk(&s.world);
            let alive: Vec<usize> = w.living.iter().copied().filter(|&i| w.chars[i].alive && !w.chars[i].hero).collect();
            let ks: Vec<usize> = (0..w.realms.len()).filter(|&k| w.active(k)).collect();
            (alive[0], alive[1], ks[0], ks[1.min(ks.len() - 1)])
        };
        let _ = s.god("grant_gold", a(&[("kid", json!(k0)), ("amount", json!(400))]));
        let _ = s.god("strike_down", a(&[("c", json!(first))]));
        let _ = s.god("set_stat", a(&[("c", json!(-1)), ("key", json!("nonsense"))]));
        let _ = s.god("send_plague", a(&[("kid", json!(k1))]));
        let _ = s.god("make_hero", a(&[("c", json!(second))]));
        s.advance(9, false);
        wait(&s);
        let before = print(&lk(&s.world));
        drop(s);
        let r = Session::load(&dir).unwrap();
        let after = print(&lk(&r.world));
        assert_eq!(lk(&r.world).year, 21, "the replay stopped short");
        assert!(after.0.iter().filter(|e| e.2.starts_with("**God.**")).count() >= 3, "the acts left no mark to compare");
        let _ = fs::remove_dir_all(&dir);
        assert_eq!(before.2, after.2, "a different number of people");
        assert_eq!(before.1, after.1, "towns differ");
        assert_eq!(before.0, after.0, "the record differs");
    }

    /// --fresh removes only what the game wrote: a player's notes, their own pictures in maps/ and a folder that
    /// happens to be named like a map all survive.
    #[test]
    fn a_fresh_start_keeps_what_the_player_put_there() {
        let dir = std::env::temp_dir().join(format!("ageforge-fresh-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let s = Session::create(&dir, "fresh", 3, 64, 36).unwrap();
        s.advance(3, false);
        wait(&s);
        s.write_books();
        drop(s);
        fs::write(dir.join("notes.md"), "mine").unwrap();
        fs::write(dir.join("maps").join("my-annotated-map.png"), "mine").unwrap();
        fs::create_dir_all(dir.join("maps").join("year-00001.png")).unwrap();
        clear_world_dir(&dir).unwrap();
        let left: Vec<String> = fs::read_dir(&dir).unwrap().flatten().map(|e| e.file_name().to_string_lossy().to_string()).collect();
        let mut maps: Vec<String> = fs::read_dir(dir.join("maps")).unwrap().flatten().map(|e| e.file_name().to_string_lossy().to_string()).collect();
        maps.sort();
        let _ = fs::remove_dir_all(&dir);
        let mut left = left;
        left.sort();
        assert_eq!(left, vec!["maps".to_string(), "notes.md".to_string()], "only the player's files stay");
        assert_eq!(maps, vec!["my-annotated-map.png".to_string(), "year-00001.png".to_string()]);
    }

    /// Nothing of a world is written or cleared through a link (`files`). A book or the record's numbers under a name
    /// that is a link is written in the link's place; the chronicle, which only grows, is written afresh in its
    /// place; a maps folder that is a link takes no map and gives none up to a fresh start. What the links led to is
    /// as it was in every case.
    #[cfg(unix)]
    #[test]
    fn a_world_writes_and_clears_nothing_through_a_link() {
        use std::os::unix::fs::symlink;
        let (dir, elsewhere) = (scratch("links-world"), scratch("links-elsewhere"));
        fs::create_dir_all(elsewhere.join("maps")).unwrap();
        let s = Session::create(&dir, "links", 3, 64, 36).unwrap();
        s.advance(2, false);
        wait(&s);
        s.write_books();
        let names = ["summary.md", "chronicle.md", "details.md", "metrics.json", "meta.json.tmp", "world.snap.tmp"];
        for name in names {
            fs::write(elsewhere.join(name), "mine").unwrap();
            let _ = fs::remove_file(dir.join(name));
            symlink(elsewhere.join(name), dir.join(name)).unwrap();
        }
        for map in ["year-00100.png", "latest.png"] { fs::write(elsewhere.join("maps").join(map), "mine").unwrap(); }
        fs::remove_dir_all(dir.join("maps")).unwrap();
        symlink(elsewhere.join("maps"), dir.join("maps")).unwrap();
        s.advance(2, false);
        wait(&s);
        s.write_books();
        s.settle();
        drop(s);
        let mine = |p: PathBuf| assert_eq!(fs::read_to_string(&p).unwrap(), "mine", "{} was written through a link", p.display());
        for name in names { mine(elsewhere.join(name)); }
        for name in ["summary.md", "chronicle.md", "details.md", "metrics.json", "meta.json", SNAPSHOT] {
            assert!(dir.join(name).is_file() && !crate::files::is_link(&dir.join(name)), "{name} is not the world's own file");
        }
        assert!(fs::read_to_string(dir.join("chronicle.md")).unwrap().starts_with("# The Chronicle of links (seed 3)"));
        // the world it wrote is whole: it opens, at the year it reached
        let r = Session::load(&dir).unwrap();
        assert_eq!(lk(&r.world).year, 4);
        drop(r);
        clear_world_dir(&dir).unwrap();
        for map in ["year-00100.png", "latest.png"] { mine(elsewhere.join("maps").join(map)); }
        for d in [&dir, &elsewhere] { let _ = fs::remove_dir_all(d); }
    }

    /// A founding whose record cannot be written leaves the folder as it was found: what had been written of the
    /// world is taken out again, the player's own files are as they were, a land of theirs that was set aside is back
    /// under its name, and the refusal names the folder.
    #[test]
    fn a_founding_that_cannot_be_written_leaves_the_folder_as_it_was() {
        let dir = scratch("unfounded");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("notes.md"), "mine").unwrap();
        fs::write(dir.join(LAND_FILE), "a picture of my own").unwrap();
        // the record cannot be written: where it is written first lies a folder with something in it
        fs::create_dir_all(dir.join("meta.json.tmp").join("in the way")).unwrap();
        let listing = |d: &Path| {
            let mut names: Vec<String> = fs::read_dir(d).unwrap().flatten().map(|e| e.file_name().to_string_lossy().to_string()).collect();
            names.sort();
            names
        };
        let before = listing(&dir);
        let (_, st) = Session::founding("land", &Founding::plain(3, 64, 36)).unwrap();
        let Err(e) = Session::create_with(&dir, "own", &Founding { land: Some(st.map.terrain.clone()), ..Founding::plain(3, 64, 36) }) else { panic!("a world was founded with no record") };
        let said = e.to_string();
        assert!(said.starts_with("its folder ") && said.contains(&dir.display().to_string()) && said.ends_with("nothing of the world was left in it"), "{said}");
        assert_eq!(listing(&dir), before, "the folder is not as it was found");
        assert_eq!(fs::read_to_string(dir.join(LAND_FILE)).unwrap(), "a picture of my own");
        assert_eq!(fs::read_to_string(dir.join("notes.md")).unwrap(), "mine");
        assert!(!is_world_dir(&dir));
        let _ = fs::remove_dir_all(&dir);
    }

    /// A record that cannot be written is not passed over: the player is told at the end of the run of years, the
    /// session knows it is unsaved, and the next write that succeeds clears it.
    #[test]
    fn a_record_that_cannot_be_written_is_told() {
        let dir = scratch("unsaved");
        let s = Session::create(&dir, "unsaved", 3, 64, 36).unwrap();
        assert!(lk(&s.unsaved).is_none());
        // where the record is written first lies a folder with something in it
        fs::create_dir_all(dir.join("meta.json.tmp").join("in the way")).unwrap();
        s.advance(1, false);
        wait(&s);
        let why = lk(&s.unsaved).clone().expect("a record that was not written was passed over");
        assert_eq!(lk(&s.message).clone(), Some(unsaved_text(1, &why)));
        assert_eq!(serde_json::from_str::<Value>(&fs::read_to_string(dir.join("meta.json")).unwrap()).unwrap()["year"], json!(0), "the record on disk moved");
        fs::remove_dir_all(dir.join("meta.json.tmp")).unwrap();
        s.advance(1, false);
        wait(&s);
        assert!(lk(&s.unsaved).is_none(), "a record written again is still called unsaved");
        assert_eq!(serde_json::from_str::<Value>(&fs::read_to_string(dir.join("meta.json")).unwrap()).unwrap()["year"], json!(2));
        drop(s);
        let _ = fs::remove_dir_all(&dir);
    }

    /// A world's name is its record's, and a record is a file anyone may have written: a name with control characters
    /// in it is shown and written with them as their escapes, so it cannot move the terminal's cursor or begin a line
    /// of its own in the chronicle.
    #[test]
    fn a_name_with_control_characters_is_shown_and_written_plain() {
        let dir = scratch("named");
        let s = Session::create(&dir, "harm\u{1b}[2Jless\n- **Year 1.** a line of its own", 3, 64, 36).unwrap();
        assert_eq!(s.name(), "harm\\u{1b}[2Jless\\n- **Year 1.** a line of its own");
        s.advance(1, false);
        wait(&s);
        drop(s);
        let chronicle = fs::read_to_string(dir.join("chronicle.md")).unwrap();
        let title = chronicle.lines().next().unwrap();
        assert_eq!(title, "# The Chronicle of harm\\u{1b}[2Jless\\n- **Year 1.** a line of its own (seed 3)");
        assert!(!chronicle.chars().any(|c| c.is_control() && c != '\n'), "a control character reached the chronicle");
        let _ = fs::remove_dir_all(&dir);
    }

    /// A fresh start never removes the land a world stands on. The file may be the only copy of a land its player
    /// drew, taken into the world's folder from where it lay, so it stays when everything else the world wrote goes.
    #[test]
    fn a_fresh_start_never_removes_a_land_file() {
        let dir = std::env::temp_dir().join(format!("ageforge-fresh-land-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let (_, st) = Session::founding("land", &Founding::plain(3, 64, 36)).unwrap();
        let s = Session::create_with(&dir, "own", &Founding { land: Some(st.map.terrain.clone()), ..Founding::plain(3, 64, 36) }).unwrap();
        s.advance(2, false);
        wait(&s);
        s.write_books();
        drop(s);
        let land = fs::read(dir.join(LAND_FILE)).expect("the world kept no land file");
        fs::write(dir.join("terrain.kept.png"), "an older land").unwrap();
        clear_world_dir(&dir).unwrap();
        let mut left: Vec<String> = fs::read_dir(&dir).unwrap().flatten().map(|e| e.file_name().to_string_lossy().to_string()).collect();
        left.sort();
        let kept = fs::read(dir.join(LAND_FILE)).ok();
        let _ = fs::remove_dir_all(&dir);
        assert_eq!(left, vec!["terrain.kept.png".to_string(), LAND_FILE.to_string()], "a fresh start leaves the land files and nothing else of the world");
        assert_eq!(kept, Some(land), "a fresh start changed the land file");
    }

    /// A record that cannot be replayed is refused with an error, never a panic: an id out of range, a step that is
    /// not a count of years.
    #[test]
    fn a_bad_record_is_refused_not_a_crash() {
        for (n, op) in [json!(["god", "create_character", {"name": "X", "people": 0, "female": false, "age": 20, "realm": 18446744073709551615u64}]),
                        json!(["step", "six"]), json!(["step", -4]), json!(["step", 2.5])].into_iter().enumerate() {
            let dir = std::env::temp_dir().join(format!("ageforge-bad-{}-{n}", std::process::id()));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(&dir).unwrap();
            drop(Session::create(&dir, "bad", 3, 64, 36).unwrap());
            let mut m: Value = serde_json::from_str(&fs::read_to_string(dir.join("meta.json")).unwrap()).unwrap();
            m["ops"] = json!([["step", 2], op]);
            fs::write(dir.join("meta.json"), m.to_string()).unwrap();
            let r = std::panic::catch_unwind(|| Session::load(&dir).map(|_| ()));
            let _ = fs::remove_dir_all(&dir);
            match r {
                Ok(Ok(())) if n == 0 => {} // the act is refused like any failed act, and the world opens
                Ok(Err(_)) => {}
                Ok(Ok(())) => panic!("record {n} loaded although its step cannot be read"),
                Err(_) => panic!("record {n} panicked"),
            }
        }
    }

    // -----------------------------------------------------------------------------------------------------------
    // Regressions from the crash, number and determinism hunt (QA-002, against main f2a018b).

    fn scratch(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("ageforge-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    /// A save whose seed, size or record cannot be read is refused and nothing in its folder is rewritten. Each of
    /// these used to open as another world (seed 1, 480 x 270, or year 0) and write that world's chronicle over the real one.
    #[test]
    fn a_save_with_no_readable_seed_size_or_record_is_refused_and_untouched() {
        let dir = scratch("unreadable");
        fs::create_dir_all(&dir).unwrap();
        let s = Session::create(&dir, "unreadable", 8, 64, 36).unwrap();
        s.advance(6, false);
        wait(&s);
        drop(s);
        let good = fs::read_to_string(dir.join("meta.json")).unwrap();
        let chronicle = fs::read(dir.join("chronicle.md")).unwrap();
        let details = fs::read(dir.join("details.md")).unwrap();
        assert!(chronicle.len() > 100, "six years left no chronicle to protect");
        let damage: Vec<(&str, Value)> = vec![("seed", json!("eight")), ("seed", Value::Null), ("seed", json!(-8)), ("seed", json!(8.5)), ("seed", json!(1e19)),
            ("width", Value::Null), ("width", json!("64")), ("height", json!(-36)), ("height", json!([36])),
            ("ops", Value::Null), ("ops", json!("step")), ("ops", json!({"step": 6})), ("ops", json!(6)),
            // settings this build cannot found the world under: a key it does not know, a value out of range or of the
            // wrong kind, settings that are not an object of settings, and a preset by its name
            ("settings", json!({"sea_monsters": 3})), ("settings", json!({"land_pct": 99})), ("settings", json!({"land_pct": "45"})),
            ("settings", json!({"seats": [0, 0, 0, 0]})), ("settings", json!([45])), ("settings", json!("crowded")), ("settings", json!(45)),
            // a record that names a land of its own, with no land beside it
            ("map", json!({"file": "terrain.png", "cells": "0123456789abcdef"}))];
        let mut cases: Vec<(String, Value)> = damage.into_iter().map(|(k, v)| { let mut m: Value = serde_json::from_str(&good).unwrap(); m[k] = v.clone(); (format!("{k} = {v}"), m) }).collect();
        for k in ["width", "height"] { let mut m: Value = serde_json::from_str(&good).unwrap(); m.as_object_mut().unwrap().remove(k); cases.push((format!("{k} missing"), m)); }
        for (what, m) in cases {
            fs::write(dir.join("meta.json"), m.to_string()).unwrap();
            let r = std::panic::catch_unwind(|| Session::load(&dir).map(|_| ()));
            assert!(matches!(r, Ok(Err(_))), "a save with {what} was not refused: {:?}", r.map(|x| x.is_ok()));
            assert_eq!(fs::read(dir.join("chronicle.md")).unwrap(), chronicle, "the chronicle was rewritten for a save with {what}");
            assert_eq!(fs::read(dir.join("details.md")).unwrap(), details, "the details were rewritten for a save with {what}");
        }
        // and the save as it was still opens, at the year it stopped
        fs::write(dir.join("meta.json"), &good).unwrap();
        let r = Session::load(&dir).unwrap();
        assert_eq!(lk(&r.world).year, 6);
        drop(r);
        let _ = fs::remove_dir_all(&dir);
    }

    /// A record that claims more years than a world can hold is refused at once. `["step", 9223372036854775807]` used
    /// to be replayed: the game sat silent for ever. The load runs on a thread so a regression fails here, not hangs CI.
    #[test]
    fn a_record_claiming_endless_years_is_refused_not_replayed() {
        for (n, ops) in [json!([["step", i64::MAX]]), json!([["step", 1_000_000_000]]), json!([["step", 3], ["step", MAX_RECORD_YEARS]]), json!([["step", i64::MAX], ["step", i64::MAX]])].into_iter().enumerate() {
            let dir = scratch(&format!("endless-{n}"));
            fs::create_dir_all(&dir).unwrap();
            drop(Session::create(&dir, "endless", 3, 64, 36).unwrap());
            let mut m: Value = serde_json::from_str(&fs::read_to_string(dir.join("meta.json")).unwrap()).unwrap();
            m["ops"] = ops;
            fs::write(dir.join("meta.json"), m.to_string()).unwrap();
            let (tx, rx) = std::sync::mpsc::channel();
            let d = dir.clone();
            std::thread::spawn(move || { let _ = tx.send(Session::load(&d).map(|_| ())); });
            let r = rx.recv_timeout(Duration::from_secs(30));
            let _ = fs::remove_dir_all(&dir);
            match r {
                Ok(Err(e)) => assert!(e.contains("years"), "record {n} was refused for another reason: {e}"),
                Ok(Ok(())) => panic!("record {n} loaded"),
                Err(_) => panic!("record {n} was still replaying after 30 seconds"),
            }
        }
    }

    /// A small world (three realms at 60 x 30) saved, reopened and run on is the world a single run grows: seed 6 broke
    /// in year 19 before the clans and tribes were given a realm that exists.
    #[test]
    fn a_small_world_resumes_as_a_single_run() {
        let (a, b) = (scratch("small-straight"), scratch("small-resumed"));
        for d in [&a, &b] { fs::create_dir_all(d).unwrap(); }
        let s = Session::create(&a, "small", 6, 60, 30).unwrap();
        s.advance(40, false);
        wait(&s);
        assert!(!s.broken.load(Ordering::SeqCst), "the world broke: {:?}", lk(&s.message));
        let straight = print(&lk(&s.world));
        drop(s);
        let s = Session::create(&b, "small", 6, 60, 30).unwrap();
        s.advance(17, false);
        wait(&s);
        drop(s);
        let s = Session::load(&b).unwrap();
        s.advance(23, false);
        wait(&s);
        let resumed = print(&lk(&s.world));
        assert_eq!(lk(&s.world).year, 40);
        drop(s);
        for d in [&a, &b] { let _ = fs::remove_dir_all(d); }
        assert_eq!(straight, resumed, "the resumed world differs from the single run");
    }

    // -----------------------------------------------------------------------------------------------------------
    // A world's founding: its settings and its land are named by its record, and its snapshot is bound to them.

    /// A plain founding writes no settings into its record and goes through the door every plain world does
    /// (`State::new_world`); that the door still founds the world it always did is what the fingerprints on record
    /// prove (`core/tests/world.rs`, `tests/cli.rs`), not this. A founding under settings writes the ones that differ
    /// and founds the world they found, which is the world its record founds again.
    #[test]
    fn a_founding_keeps_its_settings_in_its_record_and_founds_by_them() {
        let (s, i) = world::engine::seed_state(3);
        let (meta, st) = Session::founding("plain", &Founding::plain(3, 96, 54)).unwrap();
        for k in ["settings", "map", "nudge"] { assert!(meta.get(k).is_none(), "a plain world's record names {k}: {meta}"); }
        assert!(st.to_snapshot("") == State::new_world(96, 54, s, i).to_snapshot(""), "a plain founding is not the plain world");
        assert_eq!(settings_of(&meta), Ok(WorldSettings::default()));
        let set = WorldSettings { land_pct: 45, seats: [4, 4, 0, 4], max_realms: 30, ..WorldSettings::default() };
        let (meta, st) = Session::founding("set", &Founding { settings: set.clone(), nudge: 1, ..Founding::plain(3, 96, 54) }).unwrap();
        assert_eq!(meta["settings"], json!({"land_pct": 45, "seats": [4, 4, 0, 4], "max_realms": 30}));
        assert_eq!(meta["nudge"], 1);
        assert_eq!(settings_of(&meta), Ok(set.clone()));
        let mut want = State::new_world_with(96, 54, s, i, &set, None);
        apply_nudge(&mut want, 1).unwrap();
        assert!(st.to_snapshot("") == want.to_snapshot(""), "the founding is not the world its settings found");
        assert_eq!(st.limits.max_realms, 30);
        assert!(found(&meta, None).unwrap().to_snapshot("") == want.to_snapshot(""), "the record founds another world than the founding did");
        // settings made in code that are out of range are refused before anything is founded
        let bad = Founding { settings: WorldSettings { land_pct: 90, ..WorldSettings::default() }, ..Founding::plain(3, 96, 54) };
        let e = Session::founding("bad", &bad).err().expect("a world of 90% land was founded");
        assert!(e.contains("land_pct"), "{e}");
    }

    /// A record whose settings this build cannot found a world under is refused with the reason, and says that
    /// nothing was changed.
    #[test]
    fn a_record_with_settings_that_cannot_be_founded_says_why() {
        let (meta, _) = Session::founding("why", &Founding::plain(3, 64, 36)).unwrap();
        for (settings, why) in [(json!({"sea_monsters": 3}), "does not know (sea_monsters)"), (json!({"land_pct": 99}), "land_pct is from 15% to 60%, not 99"),
                                (json!({"land_pct": "45"}), "land_pct is a whole number"), (json!([45]), "not a list of settings"),
                                (json!("crowded"), "not a list of settings")] {
            let mut m = meta.clone();
            m["settings"] = settings.clone();
            let e = found(&m, None).err().unwrap_or_else(|| panic!("a record with settings {settings} was founded"));
            assert!(e.contains(why) && e.ends_with("nothing was changed"), "{settings}: {e}");
            assert_eq!(settings_of(&m).err(), Some(e));
        }
    }

    /// A world its settings leave with no land to settle is refused, and the refusal names the settings, so the player
    /// knows what to change; a plain world's refusal reads as it always has.
    #[test]
    fn a_world_its_settings_leave_unsettled_is_refused_naming_them() {
        let set = WorldSettings { land_pct: 15, ..WorldSettings::default() };
        let seed = (1..=400u64).find(|&seed| { let (s, i) = world::engine::seed_state(seed); State::new_world_with(16, 16, s, i, &set, None).realms.is_empty() })
            .expect("no seed of the first 400 leaves a 16 x 16 world of 15% land unsettled");
        let e = Session::founding("bare", &Founding { settings: set, ..Founding::plain(seed, 16, 16) }).err().expect("an unsettled world was founded");
        assert!(e.contains("leaves no land for any people to settle") && e.contains("Land (share of the map): 15%"), "{e}");
        let e = Session::founding("bare", &Founding::plain(24, 16, 16)).err().expect("seed 24 at 16 x 16 was founded");
        assert_eq!(e, "seed 24 at 16 x 16 leaves no land for any people to settle; choose a larger world or another seed");
    }

    /// A snapshot names the settings and the land its world was founded under, and is of another world to a record
    /// that names others; a plain world's snapshot names neither, as before there were settings.
    #[test]
    fn a_snapshot_is_bound_to_the_settings_and_the_land_its_record_names() {
        let (plain, _) = Session::founding("plain", &Founding::plain(3, 64, 36)).unwrap();
        let tag: Value = serde_json::from_str(&snap_tag(&plain)).unwrap();
        let mut keys: Vec<&str> = tag.as_object().unwrap().keys().map(|k| k.as_str()).collect();
        keys.sort_unstable();
        assert_eq!(keys, ["epochs", "height", "ops", "record", "seed", "step", "width"], "a plain world's tag changed");
        let mut set = plain.clone();
        set["settings"] = json!({"land_pct": 45});
        let mut drawn = set.clone();
        drawn["map"] = json!({"file": "terrain.png", "cells": "0123456789abcdef"});
        let metas = [&plain, &set, &drawn];
        let tags: Vec<Value> = metas.iter().map(|m| serde_json::from_str(&snap_tag(m)).unwrap()).collect();
        assert_eq!((tags[1]["settings"].clone(), tags[1].get("map")), (json!({"land_pct": 45}), None));
        assert_eq!((tags[2]["settings"].clone(), tags[2]["map"].clone()), (json!({"land_pct": 45}), json!("0123456789abcdef")));
        // each tag is its own record's and no other's
        for (a, tag) in tags.iter().enumerate() {
            for (b, meta) in metas.iter().enumerate() {
                assert_eq!(same_founding(tag, meta), a == b, "the tag of record {a} against record {b}");
            }
        }
        // another value of a setting, or another land, is another world
        let mut moved = set.clone();
        moved["settings"]["land_pct"] = json!(46);
        assert!(!same_founding(&tags[1], &moved), "a snapshot of 45% land was taken as a world of 46%");
        let mut redrawn = drawn.clone();
        redrawn["map"]["cells"] = json!("fedcba9876543210");
        assert!(!same_founding(&tags[2], &redrawn), "a snapshot was taken as a world on another land");
        // and a nudge still binds as it did
        let mut nudged = plain.clone();
        nudged["nudge"] = json!(1);
        assert!(!same_founding(&tags[0], &nudged));
        let ntag: Value = serde_json::from_str(&snap_tag(&nudged)).unwrap();
        assert!(same_founding(&ntag, &nudged) && !same_founding(&ntag, &plain));
    }

    /// A world founded under settings opens from its snapshot as the world its record replays to, and `verify` says so;
    /// a record whose settings were changed since no longer owns the snapshot, and is replayed under what it now says.
    #[test]
    fn a_world_with_settings_opens_from_its_snapshot_and_a_changed_record_is_replayed() {
        let dir = scratch("settings-snap");
        let f = Founding { settings: WorldSettings { land_pct: 45, seat_pop_pct: 150, ..WorldSettings::default() }, ..Founding::plain(5, 96, 54) };
        let s = Session::create_with(&dir, "settings", &f).unwrap();
        s.advance(8, false);
        wait(&s);
        drop(s);
        assert_eq!(meta_of(&dir)["settings"], json!({"land_pct": 45, "seat_pop_pct": 150}));
        let read = Session::load(&dir).unwrap();
        assert!(opened(&read).starts_with("Opened from its snapshot ("), "{}", opened(&read));
        assert_eq!(lk(&read.world).year, 8);
        let kept = whole(&read);
        drop(read);
        assert!(verify(&dir).unwrap().contains("the same world"));
        let mut m = meta_of(&dir);
        m["settings"]["land_pct"] = json!(50);
        fs::write(dir.join("meta.json"), m.to_string()).unwrap();
        let other = Session::load(&dir).unwrap();
        assert!(opened(&other).starts_with("Replayed its record (its snapshot was set aside: it is of another world)"), "{}", opened(&other));
        assert_eq!(lk(&other.world).year, 8);
        assert!(whole(&other) != kept, "a record of 50% land replayed into the world of 45%");
        drop(other);
        let _ = fs::remove_dir_all(&dir);
    }

    /// A world founded on a land stands on that land, rimmed with sea, and the seed's own land given back founds the
    /// seed's own world. A land of another size is refused before founding. A world on a land of its own is written
    /// only with a record that names the land and beside the land it stands on; a record that names a land is never
    /// founded without one.
    #[test]
    fn a_founding_on_a_land_stands_on_it_and_is_written_only_with_it() {
        let (plain_meta, plain) = Session::founding("plain", &Founding::plain(3, 96, 54)).unwrap();
        let given = Founding { land: Some(plain.map.terrain.clone()), ..Founding::plain(3, 96, 54) };
        let (_, same) = Session::founding("given", &given).unwrap();
        assert!(same.to_snapshot("") == plain.to_snapshot(""), "the seed's own land founds another world");
        let mut land = plain.map.terrain.clone();
        for r in 10..30 { for c in 10..40 { land.set(r, c, world::tables::PLAINS); } }
        assert!(land.v != plain.map.terrain.v, "the edit changed nothing");
        let edited = Founding { land: Some(land.clone()), ..Founding::plain(3, 96, 54) };
        let (_, st) = Session::founding("edited", &edited).unwrap();
        assert!(st.map.terrain.v == world::geography::rimmed(&land).v, "the world does not stand on the land it was given");
        assert!(st.to_snapshot("") != plain.to_snapshot(""), "an edited land founds the seed's own world");
        let small = Founding { land: Some(Grid::new(36, 64, world::tables::PLAINS)), ..Founding::plain(3, 96, 54) };
        let e = Session::founding("small", &small).err().expect("a land of another size was founded");
        assert!(e.contains("64 x 36") && e.contains("96 x 54"), "{e}");
        // a record naming a land is not founded on the seed's own
        let mut named = plain_meta.clone();
        named["map"] = json!({"file": "terrain.png", "cells": "0000000000000000"});
        let e = found(&named, None).err().expect("a record naming a land was founded without it");
        assert!(e.contains("terrain.png") && e.ends_with("nothing was changed"), "{e}");
        // written: never with a record that does not name the land, nor beside a land the world is not on, nor a
        // record naming a land with none given
        let dir = scratch("land-written");
        let (mut meta, st) = Session::founding("edited", &edited).unwrap();
        meta.as_object_mut().unwrap().remove("map");
        assert!(Session::create_from(&dir, meta, st, Some(&land)).is_err(), "a world on a land its record does not name was written");
        assert!(!dir.exists(), "a refused world left a folder behind");
        let (mut meta, st) = Session::founding("edited", &edited).unwrap();
        meta["map"] = json!({"file": "terrain.png", "cells": "0000000000000000"});
        assert!(Session::create_from(&dir, meta, st, Some(&plain.map.terrain)).is_err(), "a world was written beside a land it does not stand on");
        assert!(!dir.exists(), "a refused world left a folder behind");
        let (mut meta, st) = Session::founding("plain", &Founding::plain(3, 96, 54)).unwrap();
        meta["map"] = json!({"file": "terrain.png", "cells": "0000000000000000"});
        assert!(Session::create_from(&dir, meta, st, None).is_err(), "a record naming a land was written with none");
        assert!(!dir.exists(), "a refused world left a folder behind");
    }

    /// A record whose settings this build cannot found a world under is refused on every path, even beside a snapshot
    /// whose tag names the same settings (a later build's setting, written into both). Opened from that snapshot, it
    /// would run here and be refused at its next replay. Nothing in its folder is changed.
    #[test]
    fn a_world_with_settings_this_build_cannot_found_is_refused_on_every_path() {
        let dir = scratch("settings-unknown");
        let f = Founding { settings: WorldSettings { land_pct: 45, ..WorldSettings::default() }, ..Founding::plain(5, 64, 36) };
        let s = Session::create_with(&dir, "unknown", &f).unwrap();
        s.advance(4, false);
        wait(&s);
        drop(s);
        // a later build's setting, in the record and in its snapshot's tag alike
        let mut m = meta_of(&dir);
        m["settings"]["sea_monsters"] = json!(3);
        fs::write(dir.join("meta.json"), m.to_string()).unwrap();
        let (st, head) = State::from_snapshot(&fs::read(dir.join(SNAPSHOT)).unwrap()).unwrap();
        let mut tag: Value = serde_json::from_str(&head.tag).unwrap();
        tag["settings"] = m["settings"].clone();
        assert!(same_founding(&tag, &m), "the tag does not name the record's founding, so nothing here is proved");
        fs::write(dir.join(SNAPSHOT), st.to_snapshot(&tag.to_string())).unwrap();
        let names = ["meta.json", SNAPSHOT, "chronicle.md", "details.md"];
        let kept: Vec<Vec<u8>> = names.iter().map(|n| fs::read(dir.join(n)).unwrap()).collect();
        let e = Session::load(&dir).err().expect("a world under a setting this build does not know was opened");
        assert!(e.contains("does not know (sea_monsters)") && e.ends_with("nothing was changed"), "{e}");
        let e = verify(&dir).expect_err("a world under a setting this build does not know was verified");
        assert!(e.contains("does not know (sea_monsters)"), "{e}");
        let now: Vec<Vec<u8>> = names.iter().map(|n| fs::read(dir.join(n)).unwrap()).collect();
        assert!(now == kept, "a refused world's folder was changed");
        let _ = fs::remove_dir_all(&dir);
    }

    /// Every setting at each edge of what it may be, and a few edges together, on the smallest lands a world may have,
    /// either founds a world or is refused because it leaves no land to settle: a founding never breaks.
    #[test]
    fn every_setting_at_its_edges_on_the_smallest_lands_founds_or_is_refused() {
        use world::settings::{Dial, Homelands, Kind, FIELDS};
        let mut cases: Vec<WorldSettings> = vec![];
        for f in &FIELDS {
            let edges: Vec<Value> = match f.kind {
                Kind::Whole { min, max, zero, .. } => {
                    let mut e = vec![json!(min), json!(max)];
                    if zero.is_some() { e.push(json!(0)); }
                    e
                }
                Kind::Words(w) => w.iter().map(|x| json!(x)).collect(),
                Kind::Peoples { max } => vec![json!(vec![max; 4]), json!([1, 0, 0, 0]), json!([0, 0, 0, max])],
            };
            for v in edges {
                let mut s = WorldSettings::default();
                s.set(f.key, &v).unwrap_or_else(|e| panic!("{} = {v}: {e}", f.key));
                cases.push(s);
            }
        }
        let d = WorldSettings::default();
        cases.push(WorldSettings { seats: [16; 4], landmasses: 16, land_pct: 15, ..d.clone() });
        cases.push(WorldSettings { seats: [16; 4], landmasses: 16, land_pct: 60, towns: 32, seat_pop_pct: 400, ..d.clone() });
        cases.push(WorldSettings { seats: [16; 4], landmasses: 1, land_pct: 15, island_chains: Dial::High, homelands: Homelands::Apart, ..d.clone() });
        cases.push(WorldSettings { seats: [1, 0, 0, 0], landmasses: 16, land_pct: 15, homelands: Homelands::Together, max_realms: 2, ..d });
        for (w, h) in [(16, 16), (16, 64)] {
            for set in &cases {
                let f = Founding { settings: set.clone(), ..Founding::plain(3, w, h) };
                if let Err(e) = Session::founding("edge", &f) {
                    assert!(e.contains("leaves no land for any people to settle"), "{w} x {h} under {:?}: {e}", set.told());
                }
            }
        }
    }

    // -----------------------------------------------------------------------------------------------------------
    // The snapshot: a world opens from its image, the record stays the authority, and a change of rules is crossed.

    fn meta_of(dir: &Path) -> Value { serde_json::from_str(&fs::read_to_string(dir.join("meta.json")).unwrap()).unwrap() }
    fn opened(s: &Arc<Session>) -> String { lk(&s.opened).clone() }
    /// The whole world, every field of it, as bytes.
    fn whole(s: &Arc<Session>) -> Vec<u8> { lk(&s.world).to_snapshot("") }

    /// A world saved with its snapshot opens from it without replaying, and is the world its record replays to: run
    /// on, the two stay one world in every field, and the same world as a single run that was never closed.
    #[test]
    fn a_world_opens_from_its_snapshot_as_the_world_its_record_replays_to() {
        let (a, b, c) = (scratch("snap-read"), scratch("snap-replayed"), scratch("snap-straight"));
        for d in [&a, &b] {
            let s = Session::create(d, "snap", 11, 96, 54).unwrap();
            s.advance(14, false);
            wait(&s);
            let k = { let st = lk(&s.world); (0..st.realms.len()).find(|&k| !st.realms[k].extinct).unwrap() };
            let mut args = serde_json::Map::new();
            args.insert("kid".into(), json!(k));
            args.insert("amount".into(), json!(750.0));
            s.god("grant_gold", args).unwrap();
            s.advance(6, false);
            wait(&s);
            drop(s);
            assert!(d.join(SNAPSHOT).is_file(), "a closed world left no snapshot");
        }
        fs::remove_file(b.join(SNAPSHOT)).unwrap();
        let (read, replayed) = (Session::load(&a).unwrap(), Session::load(&b).unwrap());
        assert!(opened(&read).starts_with("Opened from its snapshot ("), "{}", opened(&read));
        assert!(opened(&replayed).starts_with("Replayed its record ("), "{}", opened(&replayed));
        assert_eq!(lk(&read.world).year, 20);
        assert!(whole(&read) == whole(&replayed), "the snapshot is not the world the record replays to");
        assert!(lk(&read.message).is_none(), "opening from a snapshot has nothing to tell the player");
        assert!(verify(&a).unwrap().contains("the same world"));
        for s in [&read, &replayed] { s.advance(9, false); wait(s); }
        assert!(whole(&read) == whole(&replayed), "run on, the world read from its snapshot parted from the replayed one");
        // the chronicle on disk is the same either way
        assert_eq!(fs::read(a.join("chronicle.md")).unwrap(), fs::read(b.join("chronicle.md")).unwrap());
        assert_eq!(fs::read(a.join("details.md")).unwrap(), fs::read(b.join("details.md")).unwrap());
        // and a single run, never closed, is that world too
        let s = Session::create(&c, "snap", 11, 96, 54).unwrap();
        s.advance(14, false);
        wait(&s);
        let k = { let st = lk(&s.world); (0..st.realms.len()).find(|&k| !st.realms[k].extinct).unwrap() };
        let mut args = serde_json::Map::new();
        args.insert("kid".into(), json!(k));
        args.insert("amount".into(), json!(750.0));
        s.god("grant_gold", args).unwrap();
        s.advance(15, false);
        wait(&s);
        assert!(whole(&s) == whole(&read), "closed, reopened from its snapshot and run on, it is not the world of a single run");
        drop((s, read, replayed));
        // a world opened by replaying has its snapshot again once it is closed
        assert!(b.join(SNAPSHOT).is_file(), "a world opened from its record was closed without a snapshot");
        for d in [&a, &b, &c] { let _ = fs::remove_dir_all(d); }
    }

    /// A record that runs on past its snapshot (a kill mid-run, or acts of the gods since): the snapshot is read and
    /// only the rest of the record is replayed.
    #[test]
    fn a_record_ahead_of_its_snapshot_replays_only_the_rest() {
        let dir = scratch("snap-tail");
        let s = Session::create(&dir, "tail", 5, 96, 54).unwrap();
        s.advance(10, false);
        wait(&s);
        let early = fs::read(dir.join(SNAPSHOT)).unwrap();
        s.advance(4, false);
        wait(&s);
        let mut args = serde_json::Map::new();
        args.insert("text".into(), json!("A note from the gods."));
        s.god("god_note", args).unwrap();
        s.advance(3, false);
        wait(&s);
        let end = whole(&s);
        drop(s);
        // the snapshot of year 10 under a record of 17 years and an act
        fs::write(dir.join(SNAPSHOT), &early).unwrap();
        let r = Session::load(&dir).unwrap();
        assert!(opened(&r).starts_with("Opened from its snapshot, and replayed the 3 entries"), "{}", opened(&r));
        assert_eq!(lk(&r.world).year, 17);
        assert!(whole(&r) == end, "the snapshot and the rest of the record did not make the world that was saved");
        drop(r);
        let _ = fs::remove_dir_all(&dir);
    }

    /// `verify` refuses a folder for the reason `run` would give: a meta.json that is not a world this game wrote, a
    /// step it cannot read, no snapshot to check. It used to call a meta.json of `[]` a world of rules 1, pass one with
    /// no engine that `run` refuses, and blame the snapshot for a step of -5.
    #[test]
    fn verify_says_what_is_wrong_with_a_damaged_world() {
        let dir = scratch("verify-says");
        let s = Session::create(&dir, "says", 5, 96, 54).unwrap();
        s.advance(3, false);
        wait(&s);
        drop(s);
        let good = fs::read_to_string(dir.join("meta.json")).unwrap();
        let said = |meta: &str| { fs::write(dir.join("meta.json"), meta).unwrap(); verify(&dir).unwrap_err() };
        assert!(said("[]").contains("not a world this game wrote"), "{}", said("[]"));
        let mut m: Value = serde_json::from_str(&good).unwrap();
        m.as_object_mut().unwrap().remove("engine");
        assert!(said(&m.to_string()).contains("not a world this game wrote"));
        let mut m: Value = serde_json::from_str(&good).unwrap();
        m["ops"] = json!([["step", -5]]);
        assert!(said(&m.to_string()).contains("a step it cannot read"));
        assert!(said(&good[..good.len() / 2]).starts_with("its meta.json cannot be read"));
        fs::write(dir.join("meta.json"), &good).unwrap();
        fs::remove_file(dir.join(SNAPSHOT)).unwrap();
        assert!(verify(&dir).unwrap_err().contains("no snapshot"));
        let _ = fs::remove_dir_all(&dir);
    }

    /// A snapshot that is damaged, or of another world, or of another record, is set aside and the record replayed:
    /// the record is the authority, and the world still opens.
    #[test]
    fn a_snapshot_that_cannot_be_trusted_is_set_aside_for_the_record() {
        let (dir, other) = (scratch("snap-distrust"), scratch("snap-other"));
        let s = Session::create(&dir, "distrust", 5, 96, 54).unwrap();
        s.advance(8, false);
        wait(&s);
        let end = whole(&s);
        drop(s);
        let good = fs::read(dir.join(SNAPSHOT)).unwrap();
        let s = Session::create(&other, "other", 6, 96, 54).unwrap();
        s.advance(8, false);
        wait(&s);
        drop(s);
        let mut flipped = good.clone();
        let mid = flipped.len() / 2;
        flipped[mid] ^= 1;
        for (what, bytes) in [("damaged", flipped), ("cut short", good[..good.len() / 3].to_vec()), ("another world's", fs::read(other.join(SNAPSHOT)).unwrap()), ("no snapshot", b"words".to_vec())] {
            fs::write(dir.join(SNAPSHOT), bytes).unwrap();
            let r = Session::load(&dir).unwrap_or_else(|e| panic!("a world with a snapshot that is {what} did not open: {e}"));
            assert!(opened(&r).starts_with("Replayed its record (its snapshot was set aside"), "{what}: {}", opened(&r));
            assert!(whole(&r) == end, "{what}: the replayed world is not the world that was saved");
            assert!(verify(&dir).is_err(), "{what}: verify passed a snapshot that cannot be used");
            drop(r);
            assert!(fs::read(dir.join(SNAPSHOT)).unwrap() == good, "{what}: closing did not write the snapshot afresh");
        }
        // a record changed under a good snapshot: the snapshot is of another history
        let mut m = meta_of(&dir);
        m["ops"] = json!([["step", 3], ["god", "god_note", {"text": "An afterthought."}], ["step", 5]]);
        fs::write(dir.join("meta.json"), m.to_string()).unwrap();
        let r = Session::load(&dir).unwrap();
        assert!(opened(&r).contains("not the one it was taken of") || opened(&r).contains("shorter"), "{}", opened(&r));
        assert!(whole(&r) != end);
        drop(r);
        for d in [&dir, &other] { let _ = fs::remove_dir_all(d); }
    }

    /// A world grown under older rules opens from its snapshot, as it was written, and grows on under this build's
    /// rules. The snapshot is kept for good as the world the old rules left, and the record starts again from it, so
    /// the world still opens with its rolling snapshot gone. Without a whole snapshot it is refused, as it always was.
    #[test]
    fn a_world_grown_under_older_rules_opens_from_its_snapshot_and_grows_on() {
        let (dir, straight) = (scratch("snap-rules"), scratch("snap-rules-straight"));
        let old = RULES_VERSION - 1;
        let s = Session::create(&dir, "elder", 12, 96, 54).unwrap();
        s.advance(12, false);
        wait(&s);
        let at_twelve = whole(&s);
        drop(s);
        // as a build of the older rules would have left it
        let mut m = meta_of(&dir);
        m["rules"] = json!(old);
        fs::write(dir.join("meta.json"), m.to_string()).unwrap();
        let chronicle = fs::read(dir.join("chronicle.md")).unwrap();

        // no snapshot: refused, and nothing touched
        let image = fs::read(dir.join(SNAPSHOT)).unwrap();
        fs::remove_file(dir.join(SNAPSHOT)).unwrap();
        let e = Session::load(&dir).err().expect("a world of older rules opened with no snapshot");
        assert!(e.contains(&format!("rules {old}")) && e.contains("no snapshot"), "{e}");
        // a record that runs past the snapshot: refused, for those years cannot be replayed under these rules
        fs::write(dir.join(SNAPSHOT), &image).unwrap();
        let mut longer = m.clone();
        longer["ops"] = json!([["step", 15]]);
        fs::write(dir.join("meta.json"), longer.to_string()).unwrap();
        let e = Session::load(&dir).err().expect("a world of older rules opened with years its snapshot does not hold");
        assert!(e.contains("past its snapshot"), "{e}");
        assert_eq!(fs::read(dir.join("chronicle.md")).unwrap(), chronicle, "a refused world's chronicle was rewritten");
        assert!(!dir.join(format!("rules-{old}.snap")).exists(), "a refused world was given an epoch");
        // rules newer than the build's: refused whatever the snapshot
        let mut newer = m.clone();
        newer["rules"] = json!(RULES_VERSION + 1);
        fs::write(dir.join("meta.json"), newer.to_string()).unwrap();
        assert!(Session::load(&dir).err().is_some_and(|e| e.contains("newer")));

        // the world as the older build left it: opens from its snapshot, as written
        fs::write(dir.join("meta.json"), m.to_string()).unwrap();
        let s = Session::load(&dir).unwrap();
        assert!(opened(&s).contains(&format!("it grew under rules {old} and grows on under rules {RULES_VERSION}")), "{}", opened(&s));
        assert!(lk(&s.message).as_ref().is_some_and(|t| t.contains("Its past stays as it was written")), "the player was not told");
        assert!(whole(&s) == at_twelve, "the world was not read as it was written");
        let m2 = meta_of(&dir);
        assert_eq!(m2["rules"], json!(RULES_VERSION));
        assert_eq!(m2["ops"], json!([]));
        assert_eq!(m2["epochs"], json!([{"rules": old, "to": 12, "ops": [["step", 12]], "left": format!("rules-{old}.snap")}]));
        assert!(fs::read(dir.join(format!("rules-{old}.snap"))).unwrap() == image, "the kept snapshot is not the one the old rules left");
        s.advance(7, false);
        wait(&s);
        let at_nineteen = whole(&s);
        drop(s);
        assert_eq!(meta_of(&dir)["ops"], json!([["step", 7]]));
        // reopened from its rolling snapshot
        let s = Session::load(&dir).unwrap();
        assert!(opened(&s).starts_with("Opened from its snapshot ("), "{}", opened(&s));
        assert!(whole(&s) == at_nineteen);
        drop(s);
        // and with the rolling snapshot gone, from the kept one and the record since
        fs::remove_file(dir.join(SNAPSHOT)).unwrap();
        let s = Session::load(&dir).unwrap();
        assert!(opened(&s).starts_with("Replayed its record ("), "{}", opened(&s));
        assert_eq!(lk(&s.world).year, 19);
        assert!(whole(&s) == at_nineteen, "the kept snapshot and the record since did not make the world that was saved");
        assert!(verify(&dir).is_err(), "verify passed with no snapshot to check");
        drop(s);
        assert!(verify(&dir).unwrap().contains("the same world"));
        // the rules did not in fact change in this test, so the world must also be the single run of nineteen years
        let s = Session::create(&straight, "elder", 12, 96, 54).unwrap();
        s.advance(19, false);
        wait(&s);
        assert!(whole(&s) == at_nineteen, "crossing the change of rules changed the world");
        drop(s);
        // with the kept snapshot gone the world cannot be grown again, and says so
        fs::remove_file(dir.join(SNAPSHOT)).unwrap();
        fs::remove_file(dir.join(format!("rules-{old}.snap"))).unwrap();
        let e = Session::load(&dir).err().expect("a world opened without the snapshot its older rules left");
        assert!(e.contains(&format!("rules-{old}.snap")), "{e}");
        // a fresh start clears every snapshot a world wrote
        fs::write(dir.join(format!("rules-{old}.snap")), &image).unwrap();
        fs::write(dir.join("keep.txt"), "mine").unwrap();
        clear_world_dir(&dir).unwrap();
        assert!(!dir.join(format!("rules-{old}.snap")).exists() && !dir.join(SNAPSHOT).exists() && dir.join("keep.txt").exists());
        for d in [&dir, &straight] { let _ = fs::remove_dir_all(d); }
    }
    /// A watched run is the same years as a counted one: however often it stops for the news, the world is the one
    /// a single counted run grows, and its record replays to that world too.
    #[test]
    fn a_watched_run_grows_the_same_world_as_a_counted_one() {
        let (a, b) = (scratch("watch-counted"), scratch("watch-watched"));
        for d in [&a, &b] { fs::create_dir_all(d).unwrap(); }
        let s = Session::create(&b, "watched", 6, 60, 30).unwrap();
        // everything ticked, so it stops as often as it can
        s.set_watch(crate::news::Watch { on: crate::news::STOPS.iter().map(|x| x.0).collect() });
        while s.year_now.load(Ordering::SeqCst) < 45 {
            s.advance(i64::MAX / 4, true);
            let t0 = Instant::now();
            while s.running.load(Ordering::SeqCst) {
                if s.year_now.load(Ordering::SeqCst) >= 45 { s.stop.store(true, Ordering::SeqCst); }
                if t0.elapsed() > TEST_RUN_LIMIT {
                    s.stop.store(true, Ordering::SeqCst);
                    panic!("a watched run was still going after {} s, at year {}", TEST_RUN_LIMIT.as_secs(), s.year_now.load(Ordering::SeqCst));
                }
                std::thread::sleep(std::time::Duration::from_millis(1));
            }
            assert!(!s.broken.load(Ordering::SeqCst), "the world broke: {:?}", lk(&s.message));
            let d = lk(&s.desk).digest.clone().expect("a run ended with no digest");
            assert_eq!(d.to, s.year_now.load(Ordering::SeqCst));
            if let Some(why) = &d.why { assert!(why.starts_with(&format!("Stopped in year {}: ", d.to)), "{why}"); }
        }
        let end = s.year_now.load(Ordering::SeqCst);
        let watched = print(&lk(&s.world));
        drop(s);
        let r = Session::load(&b).unwrap();
        let replayed = print(&lk(&r.world));
        assert_eq!(lk(&r.desk).watch.on.len(), crate::news::STOPS.len(), "what stops time was not kept with the world");
        drop(r);
        let s = Session::create(&a, "counted", 6, 60, 30).unwrap();
        s.advance(end, false);
        wait(&s);
        let counted = print(&lk(&s.world));
        drop(s);
        for d in [&a, &b] { let _ = fs::remove_dir_all(d); }
        assert_eq!(counted, watched, "the watched world differs from the counted one");
        assert_eq!(counted, replayed, "the watched world's record replays to another world");
    }

    /// Opening a world tells how far its replay has come, can be called off with nothing written, and left alone
    /// arrives at the same world as before.
    #[test]
    fn opening_a_world_tells_its_years_and_can_be_called_off() {
        let dir = scratch("opening");
        fs::create_dir_all(&dir).unwrap();
        let s = Session::create(&dir, "opening", 6, 60, 30).unwrap();
        s.advance(25, false);
        wait(&s);
        let straight = print(&lk(&s.world));
        drop(s);
        // a world with a snapshot opens from it at once; the replay this test watches is the one a world without
        // a usable snapshot gets (one saved before snapshots, or one whose snapshot was set aside)
        fs::remove_file(dir.join(SNAPSHOT)).unwrap();
        let files = || (fs::read(dir.join("meta.json")).unwrap(), fs::read(dir.join("chronicle.md")).unwrap(), fs::read(dir.join("details.md")).unwrap());
        let before = files();
        // called off before its first year: refused with the word for it, and the folder is as it was
        let o = Opening::default();
        o.cancel.store(true, Ordering::SeqCst);
        assert_eq!(Session::load_with(&dir, &o).err().as_deref(), Some(CANCELLED));
        assert_eq!((o.year.load(Ordering::SeqCst), o.of.load(Ordering::SeqCst)), (0, 25));
        assert!(before == files(), "a cancelled opening wrote to the world's folder");
        // called off part-way, from another thread, as the screen does it
        let o = Arc::new(Opening::default());
        let (o2, d2) = (Arc::clone(&o), dir.clone());
        let job = thread::spawn(move || Session::load_with(&d2, &o2).map(|s| s.year_now.load(Ordering::SeqCst)));
        while o.year.load(Ordering::SeqCst) < 3 && !job.is_finished() { thread::sleep(Duration::from_micros(200)); }
        o.cancel.store(true, Ordering::SeqCst);
        match job.join().unwrap() {
            Err(e) => { assert_eq!(e, CANCELLED); assert!(o.year.load(Ordering::SeqCst) < 25); assert!(before == files(), "a cancelled opening wrote to the world's folder"); }
            Ok(year) => assert_eq!(year, 25), // the replay won the race: it opened whole
        }
        // left alone it counts every year and arrives at the same world, with the last run on its desk
        let o = Opening::default();
        let r = Session::load_with(&dir, &o).unwrap();
        assert_eq!((o.year.load(Ordering::SeqCst), o.of.load(Ordering::SeqCst)), (25, 25));
        assert_eq!(print(&lk(&r.world)), straight, "the world opened year by year differs");
        assert!(lk(&r.desk).digest.as_ref().is_some_and(|d| d.again && (d.from, d.to) == (0, 25)), "no digest of the last run");
        drop(r);
        let _ = fs::remove_dir_all(&dir);
    }

    /// A followed house hands its tracking on: following it is a `track` act in the record, a head struck down by
    /// the gods hands on at once and one who dies in the years hands on at the end of that year, each with a letter
    /// and an act in the record. The world opened again by replaying the whole record is the same world, byte for
    /// byte, tracking the same head; and unfollowing ends the tracking the house began, also in the record.
    #[test]
    fn a_followed_house_hands_on_to_its_heir_and_replays_the_same() {
        use crate::news::Follow;
        use world::people::NONE;
        let dir = scratch("house");
        let s = Session::create(&dir, "house", 8, 96, 54).unwrap();
        s.advance(30, false);
        wait(&s);
        // the house with the most living members, so a death leaves someone to hand on to
        let h = { let st = lk(&s.world);
                  st.houses.ids().max_by_key(|&h| (st.living.iter().filter(|&&c| st.chars[c].alive && st.chars[c].house == h).count(), std::cmp::Reverse(h))).unwrap() };
        let last_op = |s: &Session| lk(&s.meta)["ops"].as_array().and_then(|o| o.last().cloned()).unwrap();
        let said = s.follow_house(h, true).unwrap();
        assert!(said.starts_with("You follow ") && said.contains("heads it"), "{said}");
        let head = s.follows()[0].head;
        assert!(head != NONE && lk(&s.world).chars[head].tracked, "following a house did not track its head");
        assert_eq!(last_op(&s), json!(["god", "track", {"c": head, "on": true, "house": h}]), "following the house is not in the record");
        assert_eq!(meta_of(&dir)["houses"][0]["house"], json!(h), "the house followed is not kept with the world");
        assert!(s.follow_house(h, true).is_err(), "a house was followed twice");
        // struck down: the heir is tracked at once, with a letter on the desk
        let a = serde_json::Map::from_iter([("c".to_string(), json!(head))]);
        s.god("strike_down", a).unwrap();
        let f: Follow = s.follows()[0].clone();
        assert_eq!(f.heads.len(), 2, "no hand-over after the head was struck down: {f:?}");
        let heir = f.head;
        assert!(heir != NONE && heir != head && lk(&s.world).chars[heir].tracked, "the heir is not tracked");
        assert!(f.heads[1].2.contains("was struck down by the gods") && f.heads[1].2.contains("heads the house now"), "{}", f.heads[1].2);
        assert!(lk(&s.desk).letters.iter().any(|l| l.text == f.heads[1].2), "the succession letter is not on the desk");
        assert_eq!(last_op(&s), json!(["god", "track", {"c": heir, "on": true, "house": h}]), "the hand-over is not in the record");
        // years run until the house has changed heads by itself, or a century (a run stops at each followed death)
        while s.follows()[0].heads.len() < 3 && s.year_now.load(Ordering::SeqCst) < 130 { s.advance(100, false); wait(&s); }
        let f = s.follows()[0].clone();
        let ops = lk(&s.meta)["ops"].as_array().cloned().unwrap();
        let acts = ops.iter().filter(|o| o[1] == "track" && o[2]["house"] == json!(h)).count();
        assert_eq!(acts, f.heads.iter().filter(|x| x.0 != NONE && x.0 != head).count() + 1, "a hand-over without its act, or an act without its hand-over: {ops:?}");
        if f.head != NONE { assert!(lk(&s.world).chars[f.head].tracked, "the house's head now is not tracked"); }
        eprintln!("{}", f.heads.iter().map(|x| format!("{}  {}", x.1, x.2)).collect::<Vec<_>>().join("\n"));
        let played = whole(&s);
        drop(s);
        // the snapshot is the record's world, and so is the whole record replayed from the seed
        assert!(verify(&dir).is_ok(), "{:?}", verify(&dir));
        fs::remove_file(dir.join(SNAPSHOT)).unwrap();
        let r = Session::load(&dir).unwrap();
        assert!(opened(&r).starts_with("Replayed its record"), "{}", opened(&r));
        assert!(whole(&r) == played, "the replayed world differs from the one played");
        assert_eq!(r.follows(), vec![f.clone()], "the house followed did not come back with the world");
        if f.head != NONE { assert!(lk(&r.world).chars[f.head].tracked, "the replayed world does not track the head"); }
        // unfollowed: the tracking the house began ends, in the record; a second unfollow is refused
        let n = lk(&r.meta)["ops"].as_array().map(|o| o.len()).unwrap();
        let said = r.follow_house(h, false).unwrap();
        assert!(said.starts_with("You no longer follow "), "{said}");
        assert!(r.follows().is_empty() && r.follow_house(h, false).is_err());
        if f.head != NONE && f.brought {
            assert_eq!(last_op(&r), json!(["god", "track", {"c": f.head, "on": false, "house": h}]), "unfollowing is not in the record");
            assert!(!lk(&r.world).chars[f.head].tracked);
        } else { assert_eq!(lk(&r.meta)["ops"].as_array().map(|o| o.len()).unwrap(), n); }
        drop(r);
        let _ = fs::remove_dir_all(&dir);
    }

    /// Who heads a house: a crowned member first, the head while they live, then their heir, then the eldest; no one
    /// when none is left living. Following a house with no one living is refused, not recorded.
    #[test]
    fn the_head_of_a_house_is_its_crowned_or_its_heir_or_its_eldest() {
        use crate::news::head_of;
        use world::people::NONE;
        let (seed, init) = world::engine::seed_state(3);
        let mut st = State::new_world(96, 54, seed, init);
        st.run_years(40);
        let k = (0..st.realms.len()).find(|&k| !st.realms[k].extinct && st.realms[k].ruler != NONE && st.chars[st.realms[k].ruler].house != NONE).unwrap();
        let (ruler, h) = (st.realms[k].ruler, st.chars[st.realms[k].ruler].house);
        // of its blood on thrones, the one who has reigned longest heads it, and a crowned head keeps it
        let crowned: Vec<usize> = st.realms.iter().filter(|r| !r.extinct && st.chars.get(r.ruler).is_some_and(|c| c.alive && c.house == h)).map(|r| r.ruler).collect();
        let first = *crowned.iter().min_by_key(|&&c| (st.chars[c].ruled.map(|r| r.1).unwrap_or(i64::MAX), c)).unwrap();
        assert_eq!(head_of(&st, h, NONE), first, "a house on a throne is not headed by the one who has sat on one longest");
        assert_eq!(head_of(&st, h, ruler), ruler, "a crowned head was passed over for another crowned kinsman");
        let uncrowned = st.living.iter().copied().filter(|&c| st.chars[c].alive && st.chars[c].house == h && !crowned.contains(&c)).min_by_key(|&c| (st.chars[c].born, c));
        if let Some(e) = uncrowned { assert_eq!(head_of(&st, h, e), first, "a crowned kinsman did not take the house from its head"); }
        // a house none of whose blood rules: the head stays while alive, and the eldest heads it first
        if let Some(q) = st.houses.ids().find(|&q| !st.realms.iter().any(|r| !r.extinct && st.chars.get(r.ruler).is_some_and(|c| c.house == q))
                                                && st.living.iter().filter(|&&c| st.chars[c].alive && st.chars[c].house == q).count() >= 2) {
            let members: Vec<usize> = st.living.iter().copied().filter(|&c| st.chars[c].alive && st.chars[c].house == q).collect();
            let eldest = *members.iter().min_by_key(|&&c| (st.chars[c].born, c)).unwrap();
            assert_eq!(head_of(&st, q, NONE), eldest);
            let other = *members.iter().find(|&&c| c != eldest).unwrap();
            assert_eq!(head_of(&st, q, other), other, "a living head was passed over with no throne in it");
        }
        // with every member dead, no one heads it
        for c in st.living.clone() { if st.chars[c].house == h { st.kill(c, "died in a test".into()); } }
        assert_eq!(head_of(&st, h, ruler), NONE);
        let dir = scratch("nohead");
        let s = Session::create(&dir, "nohead", 3, 96, 54).unwrap();
        *lk(&s.world) = st;
        let n = lk(&s.meta)["ops"].as_array().map(|o| o.len()).unwrap();
        assert!(s.follow_house(h, true).unwrap_err().contains("left living"));
        assert!(s.follows().is_empty() && lk(&s.meta)["ops"].as_array().map(|o| o.len()).unwrap() == n, "a refused follow was recorded");
        drop(s);
        let _ = fs::remove_dir_all(&dir);
    }
}
