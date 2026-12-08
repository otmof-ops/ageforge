//! The voice of the world's people (`world::voice`): a program the game runs beside the seats, asked to read what a
//! played person says before a talk, and to say the other's reply in natural speech after it.
//!
//! **Where it is set.** Per world, in `voice.json` beside the record (`VoiceSpec`): the command that runs it, whether
//! it reads, whether it speaks, and how long it is waited for. Without one, or when it is slow, silent or wrong, the
//! world's own grammar speaks, as before.
//!
//! **What is recorded.** A reading goes into the talk order and is written into the record with it, so a replay reads
//! the same words the same way without the program. A voicing is checked against the plan of the reply
//! (`State::check_voiced`: the sums, the names, the question asked back, the length, the words of another age) and,
//! when it passes, written into the record as `["voice", {...}]` after the order, for whoever reads the record; a
//! replay passes over it, for the world is the same with it or without it.
//!
//! **The protocol** (`tools/agents/PROTOCOL.md`, "The voice"): `hello` is answered `ready`; `read` (the context and
//! the words) is answered `reading`; `voice` (the plan) is answered `voiced` (speech and gesture); `bye` ends it. One
//! request at a time, each with an id; an answer to another id is set aside.

use std::collections::VecDeque;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use serde_json::{json, Value};

use crate::agents::{spawn_command, Line, Proc};
use crate::session::lk;

pub const FILE: &str = "voice.json";
pub const PROTOCOL: u64 = 1;
/// How often its program may end before the voice is turned off.
const RESTARTS: u32 = 3;
/// How many lines of its talk are kept for the screen.
const LOG_KEPT: usize = 300;
/// How long it is given to say it is ready.
const READY_S: u64 = 30;

/// The voice of a world, as it is kept in `voice.json`.
#[derive(Clone, Debug, PartialEq)]
pub struct VoiceSpec {
    pub on: bool,
    pub command: String,
    pub timeout_s: u64,
    /// Whether it reads the players' words, and whether it speaks the replies.
    pub read: bool,
    pub speak: bool,
}

impl VoiceSpec {
    pub fn new(command: &str) -> VoiceSpec { VoiceSpec { on: true, command: command.into(), timeout_s: 120, read: true, speak: true } }

    pub fn to_json(&self) -> Value {
        json!({"protocol": PROTOCOL, "on": self.on, "command": self.command, "timeout_s": self.timeout_s, "read": self.read, "speak": self.speak})
    }

    pub fn from_json(v: &Value) -> Result<VoiceSpec, String> {
        let o = v.as_object().ok_or("the voice is a JSON object")?;
        let command = o.get("command").and_then(|x| x.as_str()).unwrap_or("").trim().to_string();
        if command.is_empty() { return Err("the voice needs a command".into()); }
        let flag = |k: &str| o.get(k).and_then(|x| x.as_bool()).unwrap_or(true);
        let timeout_s = match o.get("timeout_s") {
            None | Some(Value::Null) => 120,
            Some(x) => x.as_u64().filter(|n| (1..=600).contains(n)).ok_or(format!("timeout_s should be a whole number from 1 to 600, not {x}"))?,
        };
        Ok(VoiceSpec { on: flag("on"), command, timeout_s, read: flag("read"), speak: flag("speak") })
    }
}

/// The voice of one world: its setting, and its program while it runs.
pub struct Voice {
    dir: PathBuf,
    spec: Mutex<Option<VoiceSpec>>,
    /// Its program, when it is not in the middle of an answer: `ask` takes it out while it waits, so setting or
    /// stopping the voice never waits on it.
    proc: Mutex<Option<Proc>>,
    /// One request at a time.
    asking: Mutex<()>,
    /// Set to end a wait at once (the voice set again, stopped, or the world closed).
    cancel: AtomicBool,
    /// Answers it has failed to give in time, in a row: at the second its program is ended, and started again later.
    misses: AtomicU32,
    next: AtomicU64,
    restarts: AtomicU32,
    /// What it is doing, for the screen; what it said lately; the model it named when it was greeted.
    pub status: Mutex<String>,
    pub log: Mutex<VecDeque<String>>,
    pub model: Mutex<String>,
    /// Voicings used, and replies the grammar said instead (the voice off, slow, silent or refused by the check).
    pub used: AtomicU64,
    pub fell_back: AtomicU64,
    /// Readings used, and words read by the rules alone.
    pub read_used: AtomicU64,
    pub read_missed: AtomicU64,
}

impl Voice {
    /// The voice of the world in `dir` (none set if it has no `voice.json`, or one that cannot be read).
    pub fn load(dir: &Path) -> Voice {
        let spec = fs::read_to_string(dir.join(FILE)).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()).and_then(|v| VoiceSpec::from_json(&v).ok());
        let status = match &spec { Some(s) if s.on => "set; starts at the first talk".to_string(), Some(_) => "set, and turned off".into(), None => "none".into() };
        Voice { dir: dir.to_path_buf(), spec: Mutex::new(spec), proc: Mutex::new(None), asking: Mutex::new(()), cancel: AtomicBool::new(false),
                misses: AtomicU32::new(0), next: AtomicU64::new(1), restarts: AtomicU32::new(0),
                status: Mutex::new(status), log: Mutex::new(VecDeque::new()), model: Mutex::new(String::new()), used: AtomicU64::new(0),
                fell_back: AtomicU64::new(0), read_used: AtomicU64::new(0), read_missed: AtomicU64::new(0) }
    }

    pub fn spec(&self) -> Option<VoiceSpec> { lk(&self.spec).clone() }

    /// Set the voice (None: no voice), write it beside the record, and stop the program it had.
    pub fn set(&self, spec: Option<VoiceSpec>) {
        self.stop();
        self.restarts.store(0, Ordering::SeqCst);
        let path = self.dir.join(FILE);
        match &spec {
            Some(s) => { let tmp = self.dir.join(format!("{FILE}.tmp")); if fs::write(&tmp, serde_json::to_string_pretty(&s.to_json()).unwrap_or_default()).is_ok() { let _ = fs::rename(&tmp, &path); } }
            None => { let _ = fs::remove_file(&path); }
        }
        *lk(&self.status) = match &spec { Some(s) if s.on => "set; starts at the first talk".into(), Some(_) => "set, and turned off".into(), None => "none".into() };
        *lk(&self.spec) = spec;
    }

    /// Whether it is set and on, and reads the players' words.
    pub fn reads(&self) -> bool { lk(&self.spec).as_ref().is_some_and(|s| s.on && s.read) }
    /// Whether it is set and on, and speaks the replies.
    pub fn speaks(&self) -> bool { lk(&self.spec).as_ref().is_some_and(|s| s.on && s.speak) }

    fn note(&self, line: String) {
        let mut l = lk(&self.log);
        l.push_back(line.chars().take(2000).collect());
        while l.len() > LOG_KEPT { l.pop_front(); }
    }

    /// Ask it to read words said to someone: the reading, or None (it is off, slow, silent or said nothing usable).
    pub fn read(&self, context: Value, words: &str) -> Option<Value> {
        if !self.reads() { return None; }
        let v = self.ask(json!({"type": "read", "context": context, "words": words}), "reading");
        let r = v.and_then(|v| v.get("reading").filter(|r| r.is_object()).cloned());
        if r.is_some() { self.read_used.fetch_add(1, Ordering::SeqCst); } else { self.read_missed.fetch_add(1, Ordering::SeqCst); }
        r
    }

    /// Ask it to say a reply from its plan: the speech and the gesture, or None.
    pub fn speak(&self, plan: Value) -> Option<(String, String)> {
        if !self.speaks() { return None; }
        let v = self.ask(json!({"type": "voice", "plan": plan}), "voiced")?;
        let speech = v.get("speech").and_then(|x| x.as_str()).map(str::trim).filter(|x| !x.is_empty())?.to_string();
        let gesture = v.get("gesture").and_then(|x| x.as_str()).unwrap_or("").trim().to_string();
        Some((speech, gesture))
    }

    /// A voicing used, or the grammar's line said instead (and why), counted and noted.
    pub fn tally(&self, used: bool, why: &str) {
        if used { self.used.fetch_add(1, Ordering::SeqCst); } else { self.fell_back.fetch_add(1, Ordering::SeqCst); }
        if !why.is_empty() { self.note(format!("· the world's own words were said: {why}")); }
    }

    /// One request, and its answer of type `want`, waited for up to the voice's time (which it is told, so it can keep
    /// to it). The program is started (and greeted) when it is not running, and is out of `proc` while it is waited on.
    fn ask(&self, mut msg: Value, want: &str) -> Option<Value> {
        let _one = lk(&self.asking);
        self.cancel.store(false, Ordering::SeqCst);
        let timeout = lk(&self.spec).as_ref().map(|s| s.timeout_s).unwrap_or(120);
        let taken = lk(&self.proc).take();
        let mut p = match taken { Some(p) => p, None => self.start()? };
        let id = self.next.fetch_add(1, Ordering::SeqCst);
        msg["id"] = json!(id);
        msg["timeout_s"] = json!(timeout);
        // whatever it said since its last answer is not this answer
        while let Ok(line) = p.rx.try_recv() { if matches!(line, Line::Closed) { *lk(&self.status) = "its program ended".into(); return None; } }
        if !p.tx.as_ref().is_some_and(|tx| tx.send(msg.to_string()).is_ok()) { end(&mut p); return None; }
        self.note(format!("→ {}", short(&msg)));
        let until = Instant::now() + Duration::from_secs(timeout.max(1));
        loop {
            if self.cancel.load(Ordering::SeqCst) { end(&mut p); *lk(&self.status) = "stopped".into(); return None; }
            let left = until.saturating_duration_since(Instant::now());
            if left.is_zero() {
                self.note(format!("· no answer in {timeout} s"));
                *lk(&self.status) = format!("slow: no answer in {timeout} s");
                // twice running: its program is ended, and started again at the next talk
                if self.misses.fetch_add(1, Ordering::SeqCst) >= 1 { end(&mut p); self.misses.store(0, Ordering::SeqCst); } else { *lk(&self.proc) = Some(p); }
                return None;
            }
            match p.rx.recv_timeout(left.min(Duration::from_millis(250))) {
                Ok(Line::Json(v)) => {
                    self.note(format!("← {}", short(&v)));
                    let kind = v.get("type").and_then(|t| t.as_str()).unwrap_or("");
                    let same = v.get("id").and_then(|x| x.as_u64()) == Some(id);
                    if same && (kind == want || kind == "error") {
                        self.misses.store(0, Ordering::SeqCst);
                        *lk(&self.status) = if kind == want { "answering".into() } else { format!("refused: {}", v.get("error").and_then(|e| e.as_str()).unwrap_or("")) };
                        *lk(&self.proc) = Some(p);
                        return (kind == want).then_some(v);
                    }
                }
                Ok(Line::Text(t)) => self.note(format!("← {t}")),
                Ok(Line::Closed) | Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
                    *lk(&self.status) = "its program ended".into();
                    end(&mut p);
                    return None;
                }
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
            }
        }
    }

    /// Start its program and greet it; None (with the status saying why) when it cannot be started or does not answer.
    fn start(&self) -> Option<Proc> {
        let spec = lk(&self.spec).clone()?;
        if !spec.on { return None; }
        if self.restarts.load(Ordering::SeqCst) >= RESTARTS {
            *lk(&self.status) = format!("off: its program ended {RESTARTS} times; see agents/voice.log");
            return None;
        }
        self.restarts.fetch_add(1, Ordering::SeqCst);
        let mut p = match spawn_command(&self.dir, "voice", &spec.command, &[]) {
            Ok(p) => p,
            Err(e) => { *lk(&self.status) = format!("cannot start it: {e}"); return None; }
        };
        let hello = json!({"type": "hello", "protocol": PROTOCOL, "role": "voice"});
        if !p.tx.as_ref().is_some_and(|tx| tx.send(hello.to_string()).is_ok()) { *lk(&self.status) = "it would not hear".into(); return None; }
        let until = Instant::now() + Duration::from_secs(READY_S);
        while Instant::now() < until {
            match p.rx.recv_timeout(Duration::from_millis(250)) {
                Ok(Line::Json(v)) if v.get("type").and_then(|t| t.as_str()) == Some("ready") => {
                    let model = format!("{} {}", v.get("backend").and_then(|x| x.as_str()).unwrap_or(""), v.get("model").and_then(|x| x.as_str()).unwrap_or("")).trim().to_string();
                    *lk(&self.model) = model.clone();
                    *lk(&self.status) = format!("ready ({model})");
                    self.note(format!("← ready ({model})"));
                    return Some(p);
                }
                Ok(Line::Json(v)) => self.note(format!("← {}", short(&v))),
                Ok(Line::Text(t)) => self.note(format!("← {t}")),
                Ok(Line::Closed) | Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => { *lk(&self.status) = "its program ended at once; see agents/voice.log".into(); return None; }
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
            }
        }
        *lk(&self.status) = format!("it did not say it was ready in {READY_S} s");
        let _ = p.child.kill();
        None
    }

    /// End its program, if it runs, and any wait on it.
    pub fn stop(&self) {
        self.cancel.store(true, Ordering::SeqCst);
        if let Some(mut p) = lk(&self.proc).take() { end(&mut p); }
    }
}

/// Say goodbye to a program, and end it if it does not go.
fn end(p: &mut Proc) {
    if let Some(tx) = p.tx.take() { let _ = tx.send(json!({"type": "bye"}).to_string()); }
    let t = Instant::now();
    while t.elapsed() < Duration::from_millis(800) {
        if matches!(p.child.try_wait(), Ok(Some(_))) { return; }
        std::thread::sleep(Duration::from_millis(20));
    }
    let _ = p.child.kill();
    let _ = p.child.wait();
}

impl Drop for Voice {
    fn drop(&mut self) { self.stop(); }
}

/// A message for the voice's log: its type first, then the message cut short.
fn short(v: &Value) -> String {
    let t = v.to_string();
    let t = if t.chars().count() > 400 { format!("{}…", t.chars().take(400).collect::<String>()) } else { t };
    match v.get("type").and_then(|x| x.as_str()) { Some(k) => format!("{k}: {t}"), None => t }
}
