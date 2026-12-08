//! The lives of realms in one world, for judging how realms hold together and break apart (#75 part 9): how often
//! each people's realms fray, whether the same realm frays again and again, how long the realms that broke away
//! lasted, how realms ended, the warbands' swallowing of their own breakaways, and the orcs' power year by year.
//!
//! It grows the world from its seed and nudge exactly as `ageforge run --seed S --nudge N` does (the nudge is
//! `session::apply_nudge`: town N-1 one part in a billion up for odd N, down for even), looks at it after every year,
//! and prints one line of JSON. The sums over a judging folder's worlds: `research/2026-12-09-fraying-realms/sum.py`.
//!
//!     cargo run --release -p ageforge_core --example realm_lives -- --seed 1 --nudge 0 --years 300
//!
//! A breakaway's cause is read from the chronicle entry that set it off, in the same year: "**The realm frays.**"
//! (overstretch), an independence war or a yielded demand for freedom, a divided inheritance, a free commune, a town
//! seized, the gods. Every rule that makes a breakaway says "**A new realm.**", "**A free commune.**" or "**A town
//! is seized.**" and records it in `State::breakaways` in the same order, so the two are read side by side.

use _core::engine::seed_state;
use _core::people::NONE;
use _core::state::State;

fn arg(args: &[String], key: &str) -> Option<String> { args.iter().position(|a| a == key).and_then(|i| args.get(i + 1).cloned()) }

/// What set off a breakaway, read from the chronicle entry before it.
fn trigger(text: &str) -> Option<&'static str> {
    if text.starts_with("**The realm frays.**") { return Some("fray"); }
    if text.starts_with("**The horde breaks.**") { return Some("fray"); }
    if text.starts_with("**Let go in peace.**") { return Some("let go"); }
    if text.starts_with("**An independence war.**") { return Some("independence"); }
    if text.starts_with("**An ultimatum.**") && (text.contains("the freedom of") || text.contains(" independence of") || text.contains("demand independence") || text.contains("demands independence")) { return Some("independence"); }
    if text.starts_with("**The crowns are divided.**") || text.starts_with("**The inheritance is divided.**") { return Some("partition"); }
    if text.starts_with("The gods tear") { return Some("god"); }
    None
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let seed: u64 = arg(&args, "--seed").and_then(|v| v.parse().ok()).unwrap_or(1);
    let nudge: u64 = arg(&args, "--nudge").and_then(|v| v.parse().ok()).unwrap_or(0);
    let years: i64 = arg(&args, "--years").and_then(|v| v.parse().ok()).unwrap_or(300);
    let w: usize = arg(&args, "--width").and_then(|v| v.parse().ok()).unwrap_or(480);
    let h: usize = arg(&args, "--height").and_then(|v| v.parse().ok()).unwrap_or(270);
    let (s, i) = seed_state(seed);
    let mut st = State::new_world(w, h, s, i);
    if nudge > 0 {
        let t = (nudge - 1) as usize;
        st.towns[t].pop *= if nudge % 2 == 1 { 1.0 + 1e-9 } else { 1.0 - 1e-9 };
    }
    // each town's realm at the end of the last year looked at (NONE while it does not stand), and every town a realm
    // lost since: (year, realm, to whom; NONE when the town fell)
    let mut owner: Vec<usize> = st.towns.iter().map(|t| if t.alive { t.realm } else { NONE }).collect();
    let mut losses: Vec<(i64, usize, usize)> = vec![];
    // the orcs' power: each year, the share of the world's standing towns under orc rule, and the largest orc realm
    let (mut share_sum, mut share_max, mut over) = (0.0f64, 0.0f64, [0u32; 4]);
    let mut horde_years = [0u32; 3];
    let mut peak: Vec<(usize, i64)> = vec![];
    let mut largest: (usize, usize, i64, f64) = (0, NONE, 0, 0.0);
    let mut sizes: Vec<Vec<(i64, usize)>> = vec![];
    for _ in 0..years {
        st.run_years(1);
        let y = st.year;
        if owner.len() < st.towns.len() { owner.resize(st.towns.len(), NONE); }
        for (t, town) in st.towns.iter().enumerate() {
            let now = if town.alive { town.realm } else { NONE };
            if owner[t] != now && owner[t] != NONE { losses.push((y, owner[t], now)); }
            owner[t] = now;
        }
        let n = st.realms.len();
        if peak.len() < n { peak.resize(n, (0, 0)); sizes.resize(n, vec![]); }
        let mut count = vec![0usize; n];
        let mut all = 0usize;
        for t in st.towns.iter().filter(|t| t.alive) { all += 1; if t.realm < n { count[t.realm] += 1; } }
        let orc: usize = (0..n).filter(|&k| st.realms[k].people == 3).map(|k| count[k]).sum();
        let share = if all > 0 { orc as f64 / all as f64 } else { 0.0 };
        share_sum += share;
        share_max = share_max.max(share);
        for (j, line) in [0.2, 0.3, 0.4, 0.5].iter().enumerate() { if share > *line { over[j] += 1; } }
        for k in 0..n {
            if count[k] > peak[k].0 { peak[k] = (count[k], y); }
            if count[k] > 0 { sizes[k].push((y, count[k])); }
            if st.realms[k].people == 3 && count[k] > largest.0 { largest = (count[k], k, y, count[k] as f64 / all.max(1) as f64); }
        }
        let big = (0..n).filter(|&k| st.realms[k].people == 3).map(|k| count[k] as f64 / all.max(1) as f64).fold(0.0, f64::max);
        for (j, line) in [0.1, 0.15, 0.2].iter().enumerate() { if big > *line { horde_years[j] += 1; } }
    }
    let end = st.year;
    // breakaways and their causes, the chronicle read beside `breakaways`
    let mut causes: Vec<&'static str> = vec![];
    let mut last: (i64, &'static str) = (-1, "other");
    for (y, _, text) in &st.log {
        if let Some(c) = trigger(text) { last = (*y, c); continue; }
        if text.starts_with("**A new realm.**") { causes.push(if last.0 == *y { last.1 } else { "other" }); }
        else if text.starts_with("**A free commune.**") { causes.push("commune"); }
        else if text.starts_with("**A town is seized.**") { causes.push("seized"); }
    }
    let paired = causes.len() == st.breakaways.len();
    let n = st.realms.len();
    let mut realm_years = [0i64; 4];
    for k in &st.realms { realm_years[k.people.min(3)] += k.ended.unwrap_or(end) - k.founded_year; }
    // (cause, people of the realm it broke from, the realm it broke from, year, years it lasted, still standing)
    let mut brk: Vec<(&str, usize, usize, i64, i64, bool)> = vec![];
    for (j, &(y, nid, k, _)) in st.breakaways.iter().enumerate() {
        let cause = if paired { causes[j] } else { "unpaired" };
        let r = &st.realms[nid];
        let same = r.founded_year == y;
        let life = if same { r.ended.unwrap_or(end) - y } else { -1 };
        brk.push((cause, st.realms[k].people.min(3), k, y, life, same && r.ended.is_none()));
    }
    // how each realm that ended went: the towns it lost in its last 25 years, by taker
    let mut ends: Vec<(usize, &str, i64, bool, usize)> = vec![];
    for (k, r) in st.realms.iter().enumerate() {
        let Some(e) = r.ended else { continue };
        let window: Vec<usize> = losses.iter().filter(|l| l.1 == k && l.0 > e - 25 && l.0 <= e).map(|l| l.2).collect();
        let emptied = window.iter().filter(|&&x| x == NONE).count();
        let mut takers: Vec<(usize, usize)> = vec![];
        for &x in window.iter().filter(|&&x| x != NONE) { match takers.iter_mut().find(|t| t.0 == x) { Some(t) => t.1 += 1, None => takers.push((x, 1)) } }
        takers.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        let taken: usize = takers.iter().map(|t| t.1).sum();
        let name = &r.name;
        let told = st.log.iter().filter(|l| l.0 == e && l.2.contains(name.as_str())).map(|l| l.2.as_str()).collect::<Vec<_>>();
        let union = told.iter().any(|t| t.contains("**Two crowns, one head.**") || (t.starts_with("The chief of ") && t.contains(" swears to ")) || t.contains("swears fealty"));
        let warband = told.iter().any(|t| t.contains("into the warband"));
        let how = if window.is_empty() { if r.ended_by.is_empty() { "unknown" } else { r.ended_by } }
            else if 2 * emptied >= window.len() { "dying out" }
            else if takers[0].0 == r.parent { "reunion" }
            else if takers.len() > 1 && 3 * takers[0].1 < 2 * taken && 4 * takers[1].1 >= taken { "partition" }
            else if union && !warband { "union" }
            else { "conquest" };
        ends.push((r.people.min(3), how, e - r.founded_year, r.parent != NONE, if takers.is_empty() { NONE } else { takers[0].0 }));
    }
    // the warbands swallowing their own: each realm beaten into a warband, whether it had broken from the one that took it
    let mut swallowed = (0u32, 0u32, vec![]);
    for (k, r) in st.realms.iter().enumerate() {
        let Some(e) = r.ended else { continue };
        let name = &r.name;
        if !st.log.iter().any(|l| l.0 == e && l.2.contains("into the warband") && l.2.contains(&format!("beats {name} into"))) { continue; }
        swallowed.0 += 1;
        let taker = losses.iter().filter(|l| l.1 == k && l.0 == e && l.2 != NONE).map(|l| l.2).next().unwrap_or(NONE);
        if taker != NONE && taker == r.parent { swallowed.1 += 1; swallowed.2.push(e - r.founded_year); }
    }
    // the largest orc realm there ever was: its peak, its life, and how long it held half its peak
    let (lp, lk, ly, lshare) = largest;
    let (life, half) = if lk != NONE {
        let r = &st.realms[lk];
        (r.ended.unwrap_or(end) - r.founded_year, sizes[lk].iter().filter(|s| 2 * s.1 >= lp).count())
    } else { (0, 0) };
    let fmt_brk: Vec<String> = brk.iter().map(|b| format!("[\"{}\",{},{},{},{},{}]", b.0, b.1, b.2, b.3, b.4, b.5)).collect();
    let fmt_end: Vec<String> = ends.iter().map(|e| format!("[{},\"{}\",{},{}]", e.0, e.1, e.2, e.3)).collect();
    let fmt_sw: Vec<String> = swallowed.2.iter().map(|x| x.to_string()).collect();
    let _ = (n, ly);
    println!("{{\"seed\":{seed},\"nudge\":{nudge},\"year\":{end},\"paired\":{paired},\"realms\":{},\"realm_years\":[{},{},{},{}],\"breakaways\":[{}],\"ends\":[{}],\
\"warband\":{},\"warband_own\":{},\"warband_own_years\":[{}],\"orc_share_mean\":{:.4},\"orc_share_max\":{:.4},\"orc_over\":[{},{},{},{}],\
\"horde_years\":[{},{},{}],\"largest_orc\":{lp},\"largest_orc_share\":{lshare:.4},\"largest_orc_life\":{life},\"largest_orc_half_years\":{half},\"population\":{:.0}}}",
             st.realms.len(), realm_years[0], realm_years[1], realm_years[2], realm_years[3], fmt_brk.join(","), fmt_end.join(","),
             swallowed.0, swallowed.1, fmt_sw.join(","), share_sum / years.max(1) as f64, share_max, over[0], over[1], over[2], over[3],
             horde_years[0], horde_years[1], horde_years[2], st.towns.iter().filter(|t| t.alive).map(|t| t.pop).sum::<f64>());
}
