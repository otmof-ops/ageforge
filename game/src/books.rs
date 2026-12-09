//! The books of the world: the Markdown the realm's chronicle is read from, written straight from the world's state.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::path::Path;

use world::people::{Character, NONE};
use world::power::level_of;
use world::prose::{cap, count};
use world::state::State;
use world::titles::realm_ruler_title;
use world::tables::*;
use world::works::sector_name;

const SOVEREIGN: &str = "Wyrm-Sovereign";
const SHIP_NAMES: [&str; 5] = ["Cog", "Caravel", "Carrack", "Galleon", "Ship of the Line"];
const AXIS_NAMES: [(&str, &str); 5] = [("absolutist", "councilist"), ("hereditary", "elective"), ("theocratic", "secular"),
                                       ("mercantile", "agrarian"), ("traditionalist", "reformist")];
const ROLES: [&str; 6] = ["marshal", "steward", "spymaster", "mage", "loremaster", "admiral"];

// ---------------------------------------------------------------- small helpers

/// An integer with thousands separators.
fn int(x: i64) -> String {
    let s = x.unsigned_abs().to_string();
    let mut out = String::new();
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) { out.push(','); }
        out.push(ch);
    }
    if x < 0 { format!("-{out}") } else { out }
}

/// A float rounded to a whole number, with thousands separators.
fn nf(x: f64) -> String { int(x.round() as i64) }

/// A number that prints as zero at `places` decimals is zero: a small negative printed "-0", "-0%" or "-0.00".
pub fn nz(x: f64, places: i32) -> f64 { let m = 10f64.powi(places); if (x * m).round() == 0.0 { 0.0 } else { x } }
fn pct(x: f64) -> String { format!("{:.0}%", nz(100.0 * x, 0)) }

fn clip<T: Copy>(v: &[T], i: usize) -> T { v[i.min(v.len() - 1)] }

fn tier_word(t: i64) -> &'static str { TIER_WORDS[t.clamp(0, 10) as usize] }

fn full_name(c: &Character) -> String {
    let mut n = c.name.clone();
    if let Some(r) = &c.regnal { n.push(' '); n.push_str(r); }
    if let Some(e) = &c.epithet { n.push(' '); n.push_str(e); }
    n
}

/// A character's full name, or a plain word when the id points at no one.
fn nm(st: &State, id: usize) -> String {
    if id != NONE && id < st.chars.len() { full_name(&st.chars[id]) } else { "no one".to_string() }
}

fn nm_or(st: &State, id: usize, other: &str) -> String {
    if id != NONE && id < st.chars.len() { full_name(&st.chars[id]) } else { other.to_string() }
}

/// How the chronicle names a person.
fn who(st: &State, id: usize) -> String {
    if id == NONE || id >= st.chars.len() { return "no one".to_string(); }
    let c = &st.chars[id];
    if let Some((_, _, None)) = c.ruled { return format!("{} {}", st.title_of(id), full_name(c)); }
    let sing = SINGULAR[c.people.min(3)];
    if c.concord { return format!("{} ({sing}, the Concord)", full_name(c)); }
    if c.clan != NONE { return format!("{} ({sing} shinobi, {})", full_name(c), clip(&SHINOBI_RANKS, c.srank)); }
    if let Some(e) = c.element { return format!("{} ({sing} {e}-speaker)", full_name(c)); }
    if let Some(p) = c.profession { return format!("{} ({sing} {p})", full_name(c)); }
    match c.classes.last() {
        Some(&(k, lv)) => {
            let k = if lv > 0 || c.classes.len() == 1 { k } else { c.classes[c.classes.len() - 2].0 };
            format!("{} ({sing} {} {})", full_name(c), CLASSES[k].name, c.level)
        }
        None => format!("{} ({sing})", full_name(c)),
    }
}

fn realm_name(st: &State, k: usize) -> &str { st.realms.get(k).map(|r| r.name.as_str()).unwrap_or("an unknown realm") }
fn realm_short(st: &State, k: usize) -> &str { st.realms.get(k).map(|r| r.short.as_str()).unwrap_or("an unknown realm") }
fn town_name(st: &State, t: usize) -> &str { st.towns.get(t).map(|x| x.name.as_str()).unwrap_or("an unknown town") }
fn land_name(st: &State, l: i64) -> &str {
    if l >= 0 { st.map.lands.get(l as usize).map(|d| d.name.as_str()).unwrap_or("?") } else { "?" }
}
fn land_kind(st: &State, l: i64) -> &str {
    if l >= 0 { st.map.lands.get(l as usize).map(|d| d.kind).unwrap_or("?") } else { "?" }
}

fn alive_towns(st: &State, k: usize) -> Vec<usize> { st.alive_towns_of(k) }

fn pop_of(st: &State, k: usize) -> f64 { alive_towns(st, k).iter().map(|&t| st.towns[t].pop).sum() }

fn classes_of(c: &Character) -> String {
    c.classes.iter().filter(|x| x.1 > 0).map(|x| CLASSES[x.0].name).collect::<Vec<_>>().join(", ")
}

fn is_notable(c: &Character) -> bool { c.hero || c.renown > 0.0 || c.ruled.is_some() }

fn fate(c: &Character) -> String {
    if c.alive { "living".to_string() } else { c.cause.clone().unwrap_or_else(|| "unknown".to_string()) }
}

/// What a trend on the five axes reads as.
fn ideology_label(v: &[f64]) -> String {
    let mut out = vec![];
    for (a, names) in AXIS_NAMES.iter().enumerate() {
        if v[a].abs() >= 0.35 { out.push(if v[a] > 0.0 { names.0 } else { names.1 }); }
    }
    if out.is_empty() { "moderate".to_string() } else { out.join(", ") }
}

fn court_expected(rank: &str) -> i64 {
    match rank { "empire" => 50, "hegemony" => 70, _ => 30 }
}

/// Realms that broke from another: (year, new realm, old realm, the one who led the break).
fn breakaways(st: &State) -> Vec<(i64, usize, usize, usize)> {
    let mut v: Vec<(i64, usize, usize, usize)> = st.breakaways.clone();
    for (k, rm) in st.realms.iter().enumerate() {
        if rm.parent != NONE && !v.iter().any(|b| b.1 == k) { v.push((rm.founded_year, k, rm.parent, rm.reigns.first().map(|r| r.id).unwrap_or(NONE))); }
    }
    v.sort();
    v
}

fn write(dir: &Path, name: &str, lines: &[String]) -> std::io::Result<()> {
    let mut text = lines.join("\n");
    text.push('\n');
    crate::files::write(&dir.join(name), text)
}

fn tier_of_char(st: &State, c: &Character) -> i64 { st.tier(c) }

fn living_everyone(st: &State) -> Vec<&Character> { st.chars.iter().filter(|c| is_notable(c)).collect() }

// ---------------------------------------------------------------- entry point

/// Every file a world writes at its top level. Clearing a world for a fresh start removes these, what any of them was
/// being written as when a write was cut short (`files::beside`), and nothing else.
pub const WRITTEN: [&str; 25] = ["chronicle.md", "details.md", "tracked.md", "metrics.json", "world.snap", "summary.md", "dynasties.md", "realms.md",
    "legends.md", "myths.md", "world.md", "magic.md", "seas.md", "pirates.md", "trade.md", "dungeons.md", "bestiary.md", "society.md", "works.md",
    "calibration.md", "minds.md", "library.md", "library.json", "meta.json", "titles.md"];

/// True for a map the game draws: `latest.png` or `year-NNNNN.png`.
pub fn is_written_map(name: &str) -> bool {
    name == "latest.png" || name.strip_prefix("year-").and_then(|r| r.strip_suffix(".png")).is_some_and(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit()))
}

/// Write every book into `dir` (summary.md, realms.md, titles.md, dynasties.md, legends.md, myths.md, world.md, magic.md,
/// seas.md, pirates.md, trade.md, society.md, works.md, dungeons.md, bestiary.md, calibration.md, minds.md).
/// `founded` is what the world was founded with besides its seed and its size (its settings that differ from a plain
/// world's, and a land of its own), told in the summary; it is empty for a plain world, whose books are as they
/// always were.
pub fn write_all(st: &State, dir: &Path, seed: u64, founded: &[String]) -> std::io::Result<()> {
    fs::create_dir_all(dir)?;
    write(dir, "summary.md", &summary(st, seed, founded))?;
    write(dir, "dynasties.md", &dynasties(st))?;
    write(dir, "legends.md", &legends(st, 16))?;
    write(dir, "magic.md", &magic(st))?;
    write(dir, "bestiary.md", &bestiary(st))?;
    write(dir, "world.md", &world_book(st))?;
    write(dir, "myths.md", &myths_book(st))?;
    write(dir, "dungeons.md", &dungeons_book(st))?;
    write(dir, "seas.md", &seas_book(st))?;
    write(dir, "pirates.md", &pirates_book(st))?;
    write(dir, "trade.md", &trade_book(st))?;
    write(dir, "society.md", &society_book(st))?;
    write(dir, "works.md", &works_book(st))?;
    write(dir, "realms.md", &realms_book(st))?;
    write(dir, "titles.md", &titles_book(st))?;
    write(dir, "calibration.md", &calibration(st))?;
    write(dir, "minds.md", &minds_book(st))?;
    write(dir, "library.md", &library_book(st))?;
    write_library_json(st, dir)?;
    Ok(())
}

// ---------------------------------------------------------------- summary

fn summary(st: &State, seed: u64, founded: &[String]) -> Vec<String> {
    let mut l: Vec<String> = vec![
        format!("# Realm of Ages, year {}", st.year), String::new(),
        format!("Seed {seed}, a {} by {} world. Highest tier of magic ever cast: **{}**.", st.map.w, st.map.h, tier_word(st.world_tier)),
        String::new()];
    // a world founded under settings, or on a land of its own, says so under its seed and its size: they are as much
    // the world as the seed is. A plain world says nothing more than it ever did.
    if !founded.is_empty() { l.extend([format!("Founded with: {}.", founded.join("; ")), String::new()]); }
    l.extend(["## The realms".into(), String::new(),
        "| People | Realm | Ruler | House | Law | Legitimacy | Tyranny | Corruption | Towns | Population | Allies |".into(),
        "|---|---|---|---|---|---|---|---|---|---|---|".into()]);
    let mut order: Vec<usize> = (0..st.realms.len()).collect();
    order.sort_by_key(|&k| (st.realms[k].extinct, std::cmp::Reverse(alive_towns(st, k).len())));
    for k in order {
        let rm = &st.realms[k];
        if rm.extinct || rm.ruler == NONE || rm.ruler >= st.chars.len() { continue; }
        let towns = alive_towns(st, k);
        let r = &st.chars[rm.ruler];
        let ruler = format!("{} {}, age {}, level {}", realm_ruler_title(rm, r.female), full_name(r), r.age(st.year), r.level);
        let broke = if rm.parent != NONE { format!(", broke from {} in {}", realm_name(st, rm.parent), rm.founded_year) } else { String::new() };
        let house = if rm.house != NONE && rm.house < st.houses.len() { st.houses[rm.house].name.clone() } else { "-".into() };
        let corrupt = if rm.corrupt_seats.is_empty() { String::new() } else {
            format!(" ({} corrupt)", rm.corrupt_seats.iter().map(|&i| ROLES[i.min(5)]).collect::<Vec<_>>().join(", "))
        };
        let mut allies = rm.allies.clone();
        allies.sort();
        allies.dedup();
        let allies = allies.iter().map(|&a| realm_short(st, a).to_string()).collect::<Vec<_>>().join(", ");
        l.push(format!("| {} | {} ({}{broke}) | {ruler} | {house} | {} | {:.0} | {:.0} | {:.0}%{corrupt} | {} | {} | {} |",
                       PEOPLES[rm.people.min(3)], rm.name, rm.rank, rm.law, r.legitimacy.unwrap_or(0.0), r.tyranny, 100.0 * rm.corruption,
                       towns.len(), nf(pop_of(st, k)), if allies.is_empty() { "-".to_string() } else { allies }));
    }
    let mut wars = vec![];
    for i in 0..st.realms.len() {
        for j in i + 1..st.realms.len() {
            if st.war.get(i).and_then(|r| r.get(j)).copied().unwrap_or(false) {
                let since = st.war_since.get(i).and_then(|r| r.get(j)).copied().unwrap_or(0);
                wars.push(format!("{} against {} (since {since})", st.realms[i].name, st.realms[j].name));
            }
        }
    }
    l.extend(["".into(), "## Realms born of breakaway".into(), "".into()]);
    let brk = breakaways(st);
    if brk.is_empty() { l.push("- none yet".into()); }
    for &(y, n, o, c) in &brk {
        l.push(format!("- Year {y}: {} broke from {} under {}", realm_name(st, n), realm_name(st, o), nm(st, c)));
    }
    l.extend(["".into(), "## Factions now".into(), "".into()]);
    for k in &st.realms {
        for fa in &k.factions {
            l.push(format!("- In {}: {} faction of {}, led by {}, at {:.0}% of the crown's strength",
                           k.name, world::prose::a(fa.0), world::prose::count(fa.2.len() as i64, "duke"), nm(st, fa.3), 100.0 * fa.4));
        }
    }
    l.extend(["".into(), format!("**Wars now:** {}.", if wars.is_empty() { "none".to_string() } else { wars.join(", ") }), "".into(),
              "## Monsters abroad".into(), "".into()]);
    let mut any = false;
    for m in st.monsters.iter().filter(|m| m.alive) {
        any = true;
        let hoard = if m.hoard > 1.0 { format!(", hoard {}", nf(m.hoard)) } else { String::new() };
        l.push(format!("- {} ({}, strength {}, since year {}{hoard})", m.name, m.kind, nf(m.power), m.born));
    }
    if !any { l.push("- none".into()); }
    l.extend(["".into(), "## Calamities".into(), "".into()]);
    if st.calamity_log.is_empty() { l.push("- none have ended".into()); }
    for (n, a, b, how) in &st.calamity_log { l.push(format!("- {n}: woke in year {a}, ended in year {b}, {how}")); }
    l.extend(["".into(), "## Worldforged relics".into(), "".into()]);
    for (name, _, note) in WORLDFORGED.iter() {
        let mut holder = "never found".to_string();
        if let Some(ix) = st.items.ids().find(|&i| st.items[i].name == *name) {
            holder = "lost".to_string();
            for c in st.chars.iter().filter(|c| c.alive && c.items.contains(&ix)) { holder = format!("borne by {}", who(st, c.id)); }
            for k in &st.realms { if k.treasury.contains(&ix) { holder = format!("in the treasury of {}", k.name); } }
            for r in &st.ruins { if r.loot.contains(&ix) { holder = format!("lost in {}", r.name); } }
        }
        l.push(format!("- **{name}** ({note}): {holder}"));
    }
    let mut top = living_everyone(st);
    top.sort_by(|a, b| b.renown.total_cmp(&a.renown));
    l.extend(["".into(), "## Hall of legends (top 12 by renown)".into(), "".into(),
              "| Name | People | Level | Classes | Tier | Renown | Fate |".into(), "|---|---|---|---|---|---|---|".into()]);
    for h in top.iter().take(12) {
        let t = tier_of_char(st, h);
        l.push(format!("| {} | {} | {} | {} | {} | {} | {} |", full_name(h), PEOPLES[h.people.min(3)], h.level, classes_of(h),
                       if t >= 0 { t.to_string() } else { "-".into() }, nf(h.renown), fate(h)));
    }
    l.extend(["".into(), "## What the guilds learned".into(), "".into(),
              "Each guild's hunts and deeds over the whole history of the world. What each guild's mind favours, and why, is told in minds.md.".into(), "".into(),
              format!("| Guild | Hunt win rate | Heroes | Deaths | Deeds ({}) |", world::heroes::DEEDS.join("/")), "|---|---|---|---|---|".into()]);
    for (f, g) in st.hero_guilds.iter().enumerate().take(4) {
        let total: u32 = g.acts.iter().sum();
        let mix = g.acts.iter().map(|&a| format!("{:.0}", 100.0 * a as f64 / total.max(1) as f64)).collect::<Vec<_>>().join("/");
        l.push(format!("| {} | {}/{} ({:.0}%) | {} | {} | {mix} |", PEOPLES[f], g.hunt_wins, g.hunts,
                       100.0 * g.hunt_wins as f64 / g.hunts.max(1) as f64, g.heroes_total, g.deaths_total));
    }
    l.extend(["".into(), "**The guilds' favoured skills** (the skill branches each guild has learnt to favour, by mean reward per hero-year):".into(), "".into()]);
    for (f, g) in st.hero_guilds.iter().enumerate().take(4) {
        let mut ranked: Vec<((usize, usize), f64)> = g.branch_val.iter().filter(|(_, v)| v.1 >= 20).map(|(k, v)| (*k, v.0)).collect();
        ranked.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        let doc = ranked.iter().take(3).map(|((c, b), v)| format!("{} / {} ({v:.2})", CLASSES[*c].name, CLASSES[*c].branches[*b].0)).collect::<Vec<_>>();
        l.push(format!("- {}: {}", PEOPLES[f], if doc.is_empty() { "not settled yet".to_string() } else { doc.join(", ") }));
    }
    l
}

// ---------------------------------------------------------------- dynasties

fn dynasties(st: &State) -> Vec<String> {
    let mut l: Vec<String> = vec!["# The royal houses".into(), "".into(), "## Dynasties and their branches".into(), "".into()];
    let mut hs: Vec<&world::people::House> = st.houses.iter().collect();
    hs.sort_by_key(|h| std::cmp::Reverse(h.reign_years));
    for h in hs.iter().take(12) {
        if h.rulers == 0 { continue; }
        l.push(format!("- **The dynasty of {}** ({}, {} on thrones, prestige {})", h.name, count(h.rulers as i64, "ruler"), count(h.reign_years as i64, "year"), nf(h.prestige)));
    }
    l.push(String::new());
    for k in &st.realms {
        let f = k.people.min(3);
        let broke = if k.parent != NONE { format!(" Broke from {} in year {}.", realm_name(st, k.parent), k.founded_year) } else { String::new() };
        l.extend([format!("## {}{}", cap(&k.name), if k.extinct { " (no more)" } else { "" }), "".into(),
                  format!("People: {}. Rank: {}.{broke} Succession law: **{}**. Succession wars: {}.", PEOPLES[f], k.rank, k.law, k.civil_wars),
                  "".into(), "| # | Ruler | House | Reign | Years | Legitimacy | Tyranny | How it ended |".into(),
                  "|---|---|---|---|---|---|---|---|".into()]);
        let mut ruled: BTreeSet<usize> = BTreeSet::new();
        for (i, r) in k.reigns.iter().enumerate() {
            if r.id >= st.chars.len() { continue; }
            let c = &st.chars[r.id];
            // a realm that is no more has no one reigning: its last reign ended when it fell, or when its ruler died
            let fell = if k.extinct { match (k.ended, c.died) { (Some(a), Some(b)) => Some(a.min(b)), (a, b) => a.or(b) } } else { None };
            let last = r.end.or(fell);
            let end = last.map(|e| e.to_string()).unwrap_or_else(|| if k.extinct { "?".into() } else { "...".into() });
            let yrs = last.unwrap_or(st.year) - r.start;
            let house = if c.house != NONE && c.house < st.houses.len() { ruled.insert(c.house); st.houses[c.house].name.clone() } else { "-".into() };
            // the world keeps no rank per reign: every reign is styled by the realm's rank now, or at its fall
            l.push(format!("| {} | {} {} | {house} | {}-{end} | {yrs} | {:.0} | {:.0} | {} |", i + 1, realm_ruler_title(k, c.female), full_name(c), r.start,
                           r.legit.or(c.legitimacy).unwrap_or(0.0), r.tyranny, r.how.clone().unwrap_or_else(|| if k.extinct { "the realm fell".into() } else { "reigning".into() })));
        }
        let mut hs: Vec<&world::people::House> = ruled.iter().map(|&h| &st.houses[h]).collect();
        hs.sort_by_key(|h| std::cmp::Reverse(h.reign_years));
        l.extend(["".into(), "| House | Origin | Legacy | Rulers | Years on the throne | Prestige |".into(), "|---|---|---|---|---|---|".into()]);
        for h in &hs {
            let lv = level_of(h.legacy, &HOUSE_LEGACY_LEVELS) as usize;
            let kind = LEGACY_KINDS.iter().position(|x| *x == h.track).map(|i| LEGACY_NAMES[i]).unwrap_or("-");
            // a house that came to hold land after its founding says since when (rules 32)
            let landed = match h.landed { Some(y) if y != h.founded => format!("; landed from year {y}"), _ => String::new() };
            l.push(format!("| {} | {}{landed} | {} {} | {} | {} | {} |", h.name, h.origin, kind,
                           if lv > 0 { ROMAN[lv.min(10)] } else { "(unranked)" }, h.rulers, h.reign_years, nf(h.prestige)));
        }
        if let Some(h0) = hs.first() {
            if h0.founder != NONE && h0.founder < st.chars.len() {
                l.extend(["".into(), format!("### Family tree of {} (rulers in bold, crowned years in brackets)", h0.name), "".into()]);
                l.extend(tree(st, h0.founder, k, 8));
            }
        }
        l.push(String::new());
    }
    l
}

fn has_ruler(st: &State, c: usize, depth: usize, max_depth: usize, rulers: &BTreeSet<usize>, memo: &mut HashMap<(usize, usize), bool>) -> bool {
    if let Some(&v) = memo.get(&(c, depth)) { return v; }
    let mut v = rulers.contains(&c);
    if !v && depth < max_depth {
        for &x in &st.chars[c].children {
            if x < st.chars.len() && has_ruler(st, x, depth + 1, max_depth, rulers, memo) { v = true; break; }
        }
    }
    memo.insert((c, depth), v);
    v
}

fn tree(st: &State, root: usize, k: &world::people::Realm, max_depth: usize) -> Vec<String> {
    let rulers: BTreeSet<usize> = k.reigns.iter().map(|r| r.id).collect();
    let reign: HashMap<usize, (i64, Option<i64>)> = k.reigns.iter().map(|r| (r.id, (r.start, r.end))).collect();
    let mut memo = HashMap::new();
    let mut out = vec![];
    walk(st, root, 0, max_depth, &rulers, &reign, &mut memo, &mut out);
    out
}

#[allow(clippy::too_many_arguments)]
fn walk(st: &State, id: usize, depth: usize, max_depth: usize, rulers: &BTreeSet<usize>, reign: &HashMap<usize, (i64, Option<i64>)>,
        memo: &mut HashMap<(usize, usize), bool>, out: &mut Vec<String>) {
    if depth > max_depth { return; }
    let c = &st.chars[id];
    let mut tag = full_name(c);
    if let Some(&(s, e)) = reign.get(&id) {
        tag = format!("**{tag}** [{s}-{}]", e.map(|e| e.to_string()).unwrap_or_default());
    }
    // "born 123", "123 to 177", "-83 to 56": a hyphen between years reads as a sum once a year is before the founding
    let life = match (c.alive, c.died) { (false, Some(d)) => format!("{} to {d}", c.born), _ => format!("born {}", c.born) };
    // every spouse, in the order wed: "m. A, then B"
    let wed: Vec<String> = c.former.iter().chain(std::iter::once(&c.spouse)).filter(|&&s| s != NONE && s < st.chars.len()).map(|&s| full_name(&st.chars[s])).collect();
    let sp = if wed.is_empty() { None } else { Some(wed.join(", then ")) };
    let mut extra = vec![];
    if c.hero || c.renown >= 100.0 { extra.push(format!("renown {}", nf(c.renown))); }
    let mut rare: Vec<&str> = c.genetic.iter().map(|&g| GENETIC[g]).filter(|t| ["dragonblood", "starblood", "genius", "spellborn"].contains(t) || t.starts_with("half-")).collect();
    rare.sort();
    if !rare.is_empty() { extra.push(rare.join(", ")); }
    out.push(format!("{}- {tag} ({life}){}{}", "  ".repeat(depth), sp.map(|s| format!(" m. {s}")).unwrap_or_default(),
                     if extra.is_empty() { String::new() } else { format!("; {}", extra.join("; ")) }));
    let mut kids: Vec<usize> = c.children.iter().copied().filter(|&x| x < st.chars.len()).collect();
    kids.sort_by_key(|&x| st.chars[x].born);
    for kid in kids {
        if depth < 1 || has_ruler(st, kid, depth + 1, max_depth, rulers, memo) {
            walk(st, kid, depth + 1, max_depth, rulers, reign, memo, out);
        }
    }
}

// ---------------------------------------------------------------- legends, magic, bestiary

fn legends(st: &State, n: usize) -> Vec<String> {
    let mut top = living_everyone(st);
    top.sort_by(|a, b| (b.renown + b.peak_cr / 50.0).total_cmp(&(a.renown + a.peak_cr / 50.0)));
    let mut l = vec!["# Legends of the realm".to_string(), "".into(), format!("The {n} greatest names of {} years.", st.year), "".into()];
    for (i, c) in top.iter().take(n).enumerate() {
        let t = tier_of_char(st, c);
        let house = if c.house != NONE && c.house < st.houses.len() { st.houses[c.house].name.as_str() } else { "of no house" };
        l.push(format!("{}. **{}** ({} {}, {house}), level {}, {}; {}; renown {}; born {}; {}.", i + 1, full_name(c),
                       SINGULAR[c.people.min(3)], if c.female { "woman" } else { "man" }, c.level,
                       { let k = classes_of(c); if k.is_empty() { "no class".to_string() } else { k } },
                       match t { i64::MIN..=-1 => "no magic".to_string(), 0 => "cantrips only".to_string(), _ => format!("{} tier of magic", tier_word(t)) }, nf(c.renown), c.born, fate(c)));
    }
    // and each of them in full, as their sheets read
    l.push(String::new());
    for c in top.iter().take(n) {
        l.push(crate::sheet::sheet(st, c.id));
        l.push(String::new());
    }
    l
}

fn magic(st: &State) -> Vec<String> {
    let mut l: Vec<String> = vec!["# Magic".into(), "".into(),
        "Tiers run from cantrips to the tenth. Talent caps how high anyone can climb; most never pass the third. The World Rites lie beyond the tiers.".into(),
        "".into(), "## The tier records".into(), "".into(), "| Year | Caster | Tier | Spell |".into(), "|---|---|---|---|".into()];
    for &(y, cid, t, spell) in &st.tier_events { l.push(format!("| {y} | {} | {} | {spell} |", who(st, cid), tier_word(t))); }
    l.extend(["".into(), "## World Rites spoken".into(), "".into()]);
    if st.rites.is_empty() { l.push("- none".into()); }
    for &(y, cid, rite) in &st.rites { l.push(format!("- Year {y}: {}, {rite}", who(st, cid))); }
    l.extend(["".into(), "## Power genetics now living".into(), "".into()]);
    let mut any = false;
    for &g in BLOODLINES.iter() {
        let n = st.chars.iter().filter(|c| c.alive && c.genetic.contains(&g)).count();
        if n > 0 { any = true; l.push(format!("- {}: {}", GENETIC[g], count(n as i64, "living bearer"))); }
    }
    if !any { l.push("- none".into()); }
    l.extend(["".into(), "## Highest tier reached among each people".into(), "".into(),
              format!("| Year | {} |", PEOPLES.join(" | ")), "|---|---|---|---|---|".into(),
              format!("| {} | {} |", st.year, st.people_tier.iter().map(|t| t.to_string()).collect::<Vec<_>>().join(" | ")),
              "".into(), "## The spell ladders".into(), "".into()]);
    for (s, name) in SCHOOLS.iter().enumerate() {
        l.push(format!("- **{name}:** {}", (0..11).map(|t| format!("{}: {}", TIER_WORDS[t], SPELLS[s][t])).collect::<Vec<_>>().join("; ")));
    }
    let mut casters: Vec<(&Character, i64)> = st.chars.iter().filter(|c| c.alive).map(|c| (c, st.tier(c))).filter(|x| x.1 >= 0).collect();
    casters.sort_by_key(|x| std::cmp::Reverse(x.1));
    l.extend(["".into(), "## The strongest casters living".into(), "".into()]);
    for (c, t) in casters.iter().take(10) {
        let school = st.school(c).map(|s| SCHOOLS[s]).unwrap_or("-");
        l.push(format!("- {}: {school}, {} tier, talent {:.1}", who(st, c.id), tier_word(*t), c.talent));
    }
    l
}

fn bestiary(st: &State) -> Vec<String> {
    let mut l: Vec<String> = vec!["# Bestiary".into(), "".into(), "Monsters age, breed and die. Hoards, relics and titles pass to their young.".into(), "".into(),
        format!("## The line of the {SOVEREIGN}"), "".into()];
    if st.sovereign_line.is_empty() { l.push("- never held".into()); }
    for (y, name, how) in &st.sovereign_line { l.push(format!("- Year {y}: {name}, {how}")); }
    l.extend(dragons_section(st));
    l.extend(["".into(), "## Living monsters".into(), "".into(),
              "| Name | Kind | Age | Generation | Strength | Traits | Title | Heroes slain | Hoard | Relics |".into(), "|---|---|---|---|---|---|---|---|---|---|".into()]);
    let mut ms: Vec<&world::people::Monster> = st.monsters.iter().filter(|m| m.alive).collect();
    ms.sort_by(|a, b| b.power.total_cmp(&a.power));
    for m in ms {
        let mut traits = m.traits.clone();
        traits.sort();
        let relics = m.items.iter().filter(|&&i| i < st.items.len()).map(|&i| st.items[i].label()).collect::<Vec<_>>().join(", ");
        l.push(format!("| {} | {} | {} | {} | {} | {} | {} | {} | {} | {} |", m.name, m.kind, st.year - m.born, m.generation, nf(m.power),
                       if traits.is_empty() { "-".to_string() } else { traits.join(", ") }, m.title.unwrap_or("-"), m.kills, nf(m.hoard),
                       if relics.is_empty() { "-".to_string() } else { relics }));
    }
    l
}

/// The dragons: their numbers (`State::dragon_bestiary`), every dragon living with its stage, temper, lair, who pays
/// it tithe, who worships it and whom it holds a grudge against, and the great events of their lives
/// (`State::dragon_log`).
fn dragons_section(st: &State) -> Vec<String> {
    let b: BTreeMap<&str, f64> = st.dragon_bestiary().into_iter().collect();
    let g = |k: &str| b.get(k).copied().unwrap_or(0.0) as i64;
    let mut l: Vec<String> = vec!["".into(), "## Dragons".into(), "".into(),
        format!("{} in the world's history, {} living: {}, {}, {}, {}, {}. {} hatched in the world, {} taken from the wild by riders, thieves and buyers; {} died of age.",
                count(g("dragon_ever"), "dragon"), g("dragon_alive"), count(g("dragon_wyrmlings"), "wyrmling"), count(g("dragon_young"), "young dragon"),
                count(g("dragon_adults"), "adult"), count(g("dragon_elders"), "elder"), count(g("dragon_ancients"), "ancient"), g("dragon_hatched"), g("dragon_taken"),
                g("dragon_died_of_age")),
        "".into(),
        format!("Slain: {} ({} by bands of heroes, {} by hosts, {} by calamities, {} by the defenders of towns, {} by shinobi, {} by other hands), {} of them elders or older. \
                 Flights from a beaten fight: {}; grudges come home: {}. Tithes begun: {}, stopped: {}. Faiths of a dragon: {}; pacts at a lair: {}. \
                 Eggs stolen: {}; sold: {}. Towns burnt: {}. Generations: {}. People killed: {}.",
                g("dragon_slain"), g("dragon_slain_by_bands"), g("dragon_slain_by_hosts"), g("dragon_slain_by_calamities"), g("dragon_slain_by_defenders"),
                g("dragon_slain_by_shinobi"), g("dragon_slain_otherwise"), g("dragon_slain_elder_or_older"), g("dragon_flights"), g("dragon_returns"),
                g("dragon_tributes"), g("dragon_tributes_lapsed"), g("dragon_cults"), g("dragon_pacts"), g("dragon_eggs_stolen"), g("dragon_eggs_bought"),
                g("dragon_towns_burnt"), g("dragon_generations"), g("dragon_kills")),
        "".into(), "| Dragon | Stage | Age | Temper | Size | Lair near | Strength | Hoard | Tithe from | Worshipped by | Grudges | Towns burnt | Kills | Generation |".into(),
        "|---|---|---|---|---|---|---|---|---|---|---|---|---|---|".into()];
    let mut ds: Vec<&world::people::Monster> = st.monsters.iter().filter(|m| m.alive && m.kind == "dragon").collect();
    ds.sort_by(|a, b| b.power.total_cmp(&a.power));
    for m in ds {
        let tithe = m.tributaries.iter().map(|t| format!("{} (since {})", realm_short(st, t.0), t.1)).collect::<Vec<_>>().join(", ");
        let faith = if m.cult != NONE && m.cult < st.religions.len() { st.religions[m.cult].name.clone() } else { "-".into() };
        let grudges = m.grudges.iter().map(|g| {
            let at = if g.town != NONE { town_name(st, g.town).to_string() } else { realm_short(st, g.realm).to_string() };
            format!("{at} ({}, year {}, due {})", g.why, g.year, g.due)
        }).collect::<Vec<_>>().join(", ");
        let dash = |s: String| if s.is_empty() { "-".to_string() } else { s };
        l.push(format!("| {} | {} | {} | {} | {} | {} | {} | {} | {} | {faith} | {} | {} | {} | {} |", m.name, world::monsters::dragon_stage(st.year - m.born), st.year - m.born,
                       if m.temper.is_empty() { "-" } else { m.temper }, m.size.map(|x| format!("{x:.2}")).unwrap_or_else(|| "-".into()), st.nearest_town_name(m.pos),
                       nf(m.power), nf(m.hoard), dash(tithe), dash(grudges), m.burnt, m.kills, m.generation));
    }
    l.extend(["".into(), "### The deeds of dragons".into(), "".into()]);
    if st.dragon_log.is_empty() { l.push("- none yet".into()); }
    for (y, name, stage, what, how, who) in &st.dragon_log {
        let by = |how: &str| if *who != NONE { nm(st, *who) } else { how.to_string() };
        let tale = match *what {
            "slain" => format!("is slain by {} ({how})", by(how)),
            "fled" => format!("takes wing from {} ({how})", by(how)),
            "returned" => format!("comes back for its grudge ({how}) against {}", by("those it blamed")),
            "tribute" => format!("takes tithe, paid by {}", by("a crown")),
            "lapsed" => format!("loses its tithe ({how}), under {}", by("a crown")),
            "cult" => format!("is worshipped: {} proclaims its faith", by("a prophet")),
            "pact" => format!("makes a pact with {}", by("a ruler")),
            "hatched" => "hatches".to_string(),
            "stolen" => format!("is stolen from its parent's lair by {}", by("a thief")),
            "bought" => format!("is sold for gold to {}", by("a crown")),
            "died" => "dies of age".to_string(),
            other => other.to_string(),
        };
        l.push(format!("- Year {y}: {}, {stage}, {tale}", name.split(" (").next().unwrap_or(name)));
    }
    l
}

// ---------------------------------------------------------------- the deeper books

fn world_book(st: &State) -> Vec<String> {
    let mut l: Vec<String> = vec!["# The world and its life".into(), "".into(), "## Lands".into(), "".into(),
        "| Land | Kind | Leagues | Towns by people | First found by |".into(), "|---|---|---|---|---|".into()];
    let mut lands: Vec<&world::geography::Land> = st.map.lands.iter().collect();
    lands.sort_by_key(|d| std::cmp::Reverse(d.size));
    for d in lands {
        if d.kind == "isle" && d.size < 150 { continue; }
        let mut held: Vec<(String, usize)> = vec![];
        for t in st.towns.iter().filter(|t| t.alive && t.landmass == d.id as i32) {
            let nm = realm_short(st, t.realm).to_string();
            match held.iter_mut().find(|x| x.0 == nm) { Some(x) => x.1 += 1, None => held.push((nm, 1)) }
        }
        let mut found: Vec<(i64, i64)> = vec![];
        for &(f, y) in &d.found_by { match found.iter_mut().find(|x| x.0 == f) { Some(x) => x.1 = y, None => found.push((f, y)) } }
        let fb = found.iter().map(|&(f, y)| format!("{} ({y})", if f >= 0 { realm_short(st, f as usize) } else { "pirates" })).collect::<Vec<_>>().join(", ");
        l.push(format!("| {} | {} | {} | {} | {} |", d.name, d.kind, int(d.size as i64),
                       if held.is_empty() { "wild".to_string() } else { held.iter().map(|(k, v)| format!("{k} {v}")).collect::<Vec<_>>().join(", ") },
                       if fb.is_empty() { "-".to_string() } else { fb }));
    }
    let eco = &st.eco;
    l.extend(["".into(), "## The living world".into(), "".into(),
              format!("{} species living, {} extinct.", eco.species.iter().filter(|s| s.extinct.is_none()).count(), eco.species.iter().filter(|s| s.extinct.is_some()).count()),
              "".into(), "| Species | Kind | Mythic | Population | Peak | Where it thrives | Origin | Extinct |".into(), "|---|---|---|---|---|---|---|---|".into()]);
    let mut order: Vec<usize> = (0..eco.species.len()).collect();
    order.sort_by(|&a, &b| eco.species[b].peak.total_cmp(&eco.species[a].peak));
    for i in order {
        let sp = &eco.species[i];
        let pop = eco.pop.get(i).map(|p| p.as_slice()).unwrap_or(&[]);
        let tot: f64 = pop.iter().sum();
        let mut where_ = "-".to_string();
        if tot > 0.0 && eco.ew > 0 {
            let mut best = 0;
            for (j, &v) in pop.iter().enumerate() { if v > pop[best] { best = j; } }
            let key = (best / eco.ew / 4, best % eco.ew / 4);
            where_ = match eco.region_names.iter().find(|r| r.0 == key) {
                Some(r) => r.1.clone(),
                None => match eco.biome.get(best).map(|&b| BIOMES[b.min(8)]).unwrap_or("wild") {
                    "forest" => "the forests".to_string(), "swamp" => "the swamps".to_string(), "desert" => "the deserts".to_string(), "mountain" => "the mountains".to_string(),
                    "wild" => "the wilds".to_string(), b => format!("the {b}"),      // the plains, the hills, the shallows, the deep sea, the tundra
                },
            };
        }
        let kind = match sp.troph { 1 => "grazer", 2 => "predator", _ => "apex" };
        l.push(format!("| {} | {kind} | {} | {} | {} | {where_} | {} | {} |", sp.name, if sp.mythic { "yes" } else { "" }, nf(tot), nf(sp.peak),
                       sp.origin, sp.extinct.map(|y| y.to_string()).unwrap_or_default()));
    }
    l.extend(["".into(), "## What happened to the wild".into(), "".into()]);
    for (y, t) in &eco.events { l.push(format!("- Year {y}: {t}")); }
    l
}

fn myths_book(st: &State) -> Vec<String> {
    let item = |i: usize| if i != NONE && i < st.items.len() { st.items[i].name.clone() } else { "none".to_string() };
    let mut l: Vec<String> = vec!["# Myths, curses and legends".into(), "".into(), "## The curses of return".into(), "".into()];
    if st.cycles.is_empty() { l.extend(["- none yet".into(), "".into()]); }
    for cy in &st.cycles {
        let sealed = cy.state == "sealed";
        l.extend([format!("### {}, {}", cy.villain, cy.title), "".into(),
                  format!("Bound to {} since year {}; it seeks {}. Sworn blade: {}. State: **{}**{}.", land_name(st, cy.landmass as i64), cy.born, item(cy.relic),
                          if cy.blade != NONE { item(cy.blade) } else { "none yet".into() }, cy.state,
                          if sealed { format!(", next return year {}", cy.next_return) } else { String::new() }), "".into()]);
        for (n, a) in cy.ages.iter().enumerate() { l.push(format!("- Age {}: {a}", n + 1)); }
        if !sealed && cy.state != "broken" {
            let ruling = if cy.state == "triumphant" && cy.ruler != NONE && cy.ruler < st.chars.len() {
                format!("it rules as {} from the stolen throne", nm(st, cy.ruler))
            } else { "it walks the land".to_string() };
            l.push(format!("- Age {} (still unfolding): {ruling}; marked hero {}; seer {}", cy.ages.len() + 1, nm_or(st, cy.hero, "not yet born"), nm_or(st, cy.seer, "none")));
        }
        l.push(String::new());
    }
    l.extend(["## Curses".into(), "".into(), "| Kind | On | Laid by | Since | Lifted |".into(), "|---|---|---|---|---|".into()]);
    for cu in &st.curses {
        let on = match cu.kind {
            "blood" => st.houses.get(cu.house).map(|h| h.name.clone()).unwrap_or_default(),
            "item" => item(cu.item),
            "land" => land_name(st, cu.land as i64).to_string(),
            _ => st.cycles.get(cu.cycle).map(|c| c.villain.clone()).unwrap_or_default(),
        };
        l.push(format!("| {} | {on} | {} | {} | {} |", cu.kind, cu.source, cu.since, cu.lifted.map(|y| y.to_string()).unwrap_or_else(|| "no".into())));
    }
    l.extend(["".into(), "## Legendary weapons".into(), "".into()]);
    if !st.items.iter().any(|it| it.rarity == 5 && it.special == Some("vs_monster") && it.origin.starts_with("forged by")) { l.push("- none forged yet".into()); }
    for it in st.items.iter().filter(|it| it.rarity == 5 && it.special == Some("vs_monster") && it.origin.starts_with("forged by")) {
        let b = it.bearers.iter().filter(|&&b| b < st.chars.len()).map(|&b| full_name(&st.chars[b])).collect::<Vec<_>>().join(", ");
        l.push(format!("- **{}** ({}, year {}): borne by {}", it.name, it.origin, it.year, if b.is_empty() { "none yet".to_string() } else { b }));
    }
    l.extend(["".into(), "## Dragonriders and merged blood".into(), "".into()]);
    if st.dragon_riders.is_empty() && st.merges.is_empty() { l.push("- none yet".into()); }
    for (y, c, n, how) in &st.dragon_riders {
        if *c < st.chars.len() { l.push(format!("- Year {y}: {} ({}) {how} the dragon {n}", full_name(&st.chars[*c]), PEOPLES[st.chars[*c].people.min(3)])); }
    }
    for (y, c, k, n) in &st.merges { l.push(format!("- Year {y}: {} merged blood with {n} the {k}", nm(st, *c))); }
    l.extend(["".into(), "## The tales".into(), "".into()]);
    if st.myths.is_empty() { l.push("- none told yet".into()); }
    for (y, t, x) in &st.myths { l.push(format!("- **{t}** (year {y}): {x}")); }
    l
}

fn dungeons_book(st: &State) -> Vec<String> {
    let mut l: Vec<String> = vec!["# Dungeons".into(), "".into(), "| Dungeon | Land | Kind | Floors | Deepest cleared | Boss | State | Conquests |".into(),
        "|---|---|---|---|---|---|---|---|".into()];
    let mut rs: Vec<&world::people::Ruin> = st.ruins.iter().filter(|r| r.floors > 0).collect();
    rs.sort_by_key(|r| std::cmp::Reverse(r.floors));
    for r in rs {
        let lm = if r.pos.0 < st.map.h && r.pos.1 < st.map.w { st.map.landmass.at(r.pos.0, r.pos.1) } else { -1 };
        let land = if lm >= 0 { land_name(st, lm as i64) } else { "?" };
        l.push(format!("| {} | {land} | {}{} | {} | {} | {} | {} | {} |", r.name, r.kind, if r.grand { " (grand)" } else { "" }, r.floors, r.floor,
                       r.boss.0, match r.conquered { Some(y) => format!("conquered {y}"), None => "unconquered".into() }, r.conquests.len()));
    }
    l.extend(["".into(), "## Conquests".into(), "".into()]);
    for (y, h, n, b, f) in &st.dungeon_log { l.push(format!("- Year {y}: {} cleared {n} ({}), killing {b}", nm(st, *h), count(*f as i64, "floor"))); }
    l
}

fn seas_book(st: &State) -> Vec<String> {
    let mut l: Vec<String> = vec!["# The seas".into(), "".into(), "| Realm | Warships | Merchantmen | Best ship | Lord Admiral | Colonies | Lands known |".into(),
        "|---|---|---|---|---|---|---|".into()];
    for k in &st.realms {
        let adm = if k.council[5] != NONE && k.council[5] < st.chars.len() { full_name(&st.chars[k.council[5]]) } else { "-".into() };
        l.push(format!("| {} | {:.0} | {:.0} | {} | {adm} | {} | {} |", k.name, k.warships, k.merchants, clip(&SHIP_NAMES, k.ship_tier as usize), k.colonies, k.known.len()));
    }
    l.extend(["".into(), "## Discoveries".into(), "".into()]);
    for k in &st.realms {
        for &(y, lid, by) in &k.discoveries {
            l.push(format!("- Year {y}: {} ({}), by {} of {}", land_name(st, lid as i64), land_kind(st, lid as i64),
                           if by != NONE && by < st.chars.len() { full_name(&st.chars[by]) } else { "sailors".into() }, k.name));
        }
    }
    l.extend(["".into(), format!("## Naval battles ({})", st.naval_battles.len()), "".into()]);
    let from = st.naval_battles.len().saturating_sub(40);
    for (y, where_, w, lo, ws, ls) in &st.naval_battles[from..] { l.push(format!("- Year {y}: {w} over {lo} at {where_} ({ws} against {ls})")); }
    l
}

/// The markets' book: the goods and what they cost through the ages, the busiest lanes, and what each realm sells.
fn trade_book(st: &State) -> Vec<String> {
    use world::goods::{G, GOODS};
    let t = &st.trade;
    let price = crate::sheet::price;
    let mut l: Vec<String> = vec!["# Trade".into(), "".into()];
    if t.markets.is_empty() { l.push("No market has opened yet.".into()); return l; }
    l.extend([format!("{} A price is in gold for a thousand loads; a load of food feeds one person for a year.", crate::sheet::trade_head(st)), "".into(),
              "Every town is a market. Each year word travels the roads and the seas of what a good would cost landed, and each town short of it sends to the cheapest seller it has heard of, as far as eight links away. Where that seller has too little to spare of a victual or a staple, word is told again that season of the sellers that still have some, by the roads that still have room, and the town sends to another.".into(), "".into(),
              "## The goods".into(), "".into(), "| Good | Kind | Price | Base | Cheapest at | Dearest at | Made | Sold on | Want met |".into(), "|---|---|---|---|---|---|---|---|---|".into()]);
    for row in crate::sheet::goods_rows(st, None) { l.push(format!("| {} | {} | {} | {} | {} | {} | {} | {} | {} |", row[0], row[1], row[2], row[3], row[5], row[6], row[7], row[8], row[9])); }
    // prices through the ages: the rings, the oldest kept first
    let traded: Vec<usize> = (0..G).filter(|&g| t.want.0[g] > 0.0 || t.made.0[g] > 0.0).collect();
    for (ring, every, what) in [(3usize, 1000i64, "millennium"), (2, 100, "century"), (1, 10, "decade")] {
        let Some(h) = t.hist.get(ring).filter(|h| h.len() > 1) else { continue };
        let last = st.year - st.year.rem_euclid(every);
        let shown: Vec<(i64, &world::goods::Goods)> = h.iter().enumerate().map(|(i, x)| (last - (h.len() - 1 - i) as i64 * every, x)).rev().take(12).collect::<Vec<_>>().into_iter().rev().collect();
        l.extend(["".into(), format!("## Prices by {what}"), "".into(), format!("| Good | {} |", shown.iter().map(|x| format!("{}", x.0)).collect::<Vec<_>>().join(" | ")),
                  format!("|---|{}", "---|".repeat(shown.len()))]);
        for &g in &traded { l.push(format!("| {} | {} |", GOODS[g].name, shown.iter().map(|x| price(x.1 .0[g])).collect::<Vec<_>>().join(" | "))); }
    }
    l.extend(["".into(), format!("## The busiest lanes of year {}", st.year), "".into(), "| From | To | By | Good | Loads | Worth | Tolls | Lost |".into(), "|---|---|---|---|---|---|---|---|".into()]);
    for row in crate::sheet::lane_rows(st, None).iter().take(40) { l.push(format!("| {} |", row.join(" | "))); }
    l.extend(["".into(), "## The great markets".into(), "".into(), "| Town | Realm | Worth of what entered it | Sells most | Lacks most |".into(), "|---|---|---|---|---|".into()]);
    let mut great: Vec<&world::trade::Market> = t.markets.iter().filter(|m| m.through > 0.0 && m.town < st.towns.len()).collect();
    great.sort_by(|a, b| b.through.total_cmp(&a.through).then(a.town.cmp(&b.town)));
    for m in great.iter().take(15) {
        let sells = (0..G).filter(|&g| m.sold.0[g] > 0.0).max_by(|&a, &b| (m.sold.0[a] * m.price.0[a]).total_cmp(&(m.sold.0[b] * m.price.0[b])).then(b.cmp(&a)));
        let lacks = (0..G).filter(|&g| m.demand.0[g] > 0.0 && m.supply.0[g] < 0.6).min_by(|&a, &b| m.supply.0[a].total_cmp(&m.supply.0[b]).then(a.cmp(&b)));
        let name = |g: Option<usize>| g.map(|g| GOODS[g].name).unwrap_or("-");
        l.push(format!("| {} | {} | {:.1} | {} | {} |", st.towns[m.town].name, st.realms[st.towns[m.town].realm].name, 10.0 * m.through, name(sells), name(lacks)));
    }
    l.extend(["".into(), "## The leagues".into(), "".into()]);
    if t.leagues.is_empty() { l.push("No ports have bound themselves into a league.".into()); } else {
        l.extend(["| League | Sea | Sworn | Ended | Seat | Ports | Shut out |".into(), "|---|---|---|---|---|---|---|".into()]);
        let sea = |s: i32| st.map.sea_names.iter().find(|x| x.0 as i32 == s).map(|x| x.1.clone()).unwrap_or_else(|| "the open sea".into());
        for g in &t.leagues {
            let shut = if g.ended == 0 && g.grudge != world::people::NONE && g.grudge_until >= st.year { format!("{} until {}", st.realms[g.grudge].name, g.grudge_until) } else { "-".into() };
            l.push(format!("| {} | {} | {} | {} | {} | {} | {} |", g.name, sea(g.sea), g.founded, if g.ended == 0 { "-".to_string() } else { g.ended.to_string() },
                           st.towns[g.seat].name, g.members.iter().map(|&x| st.towns[x].name.as_str()).collect::<Vec<_>>().join(", "), shut));
        }
    }
    l.extend(["".into(), "## The merchant houses".into(), "".into()]);
    let risen: Vec<&world::people::House> = st.houses.iter().filter(|h| h.merchant.0 > 0 && h.merchant.1 < st.towns.len()).collect();
    if risen.is_empty() { l.push("No merchant family has grown great yet.".into()); } else {
        l.extend(["| House | Grew great in | Year | Holds a great market now |".into(), "|---|---|---|---|".into()]);
        for h in risen { l.push(format!("| {} | {} | {} | {} |", h.name, st.towns[h.merchant.1].name, h.merchant.0, if t.houses.iter().any(|e| e.0 == h.id) { "yes" } else { "no" })); }
    }
    l.extend(land_book(st));
    l.extend(["".into(), format!("## The lots of year {}", st.year), "".into()]);
    if t.lots.is_empty() { l.push("No singular thing changed hands between realms this year.".into()); } else {
        l.push(format!("Things that are not goods, one of a kind between two trading partners in a year at most: {}.", crate::sheet::lot_counts(st)));
        l.extend(["".into(), "| Lot | From | To | What | Gold |".into(), "|---|---|---|---|---|".into()]);
        for x in t.lots.iter().take(40) {
            l.push(format!("| {} | {} | {} | {} | {} |", world::trade::LOT_KINDS[x.kind as usize % 4], st.realms[x.from].name, st.realms[x.to].name, crate::sheet::lot_what(st, x),
                           if x.gold > 0.0 { format!("{:.0}", x.gold) } else { "-".into() }));
        }
    }
    l.extend(["".into(), "## The gods' hand on the markets".into(), "".into()]);
    let hand = crate::sheet::gods_hand(st);
    if hand.is_empty() { l.push("The gods have laid no hand on the markets.".into()); } else { for h in hand { l.push(format!("- {h}")); } }
    l.extend(["".into(), "## The realms".into(), "".into(), "| Realm | Sold abroad | Bought abroad | Balance | Customs | Freight | Chief export | Chief import | Lacks |".into(), "|---|---|---|---|---|---|---|---|---|".into()]);
    for row in crate::sheet::trade_rows(st) { l.push(format!("| {} |", row.join(" | "))); }
    l
}

/// The herds, the fisheries, the salt pans and the cloth towns (rules 30), for the markets' book.
fn land_book(st: &State) -> Vec<String> {
    use world::goods::{CLOTH, FISH, MEAT, WOOL};
    let t = &st.trade;
    let towns: Vec<usize> = (0..st.towns.len()).filter(|&i| st.towns[i].alive).collect();
    let people: f64 = towns.iter().map(|&i| st.towns[i].pop.max(0.0)).sum();
    let herd: f64 = towns.iter().map(|&i| st.towns[i].herd.unwrap_or(0.0)).sum();
    let made: [f64; 3] = std::array::from_fn(|k| towns.iter().map(|&i| st.towns[i].made[k]).sum());
    let mut l: Vec<String> = vec!["".into(), "## Herds, fisheries and cloth".into(), "".into()];
    l.push(format!("The towns' pastures carry {} head of beasts ({:.2} a person; a head is a cow, or ten sheep or swine). This year their tilled land gave {} loads of grain, their own waters and fleets {} of fish, and their herds {} of meat and milk: {:.1}% of their food was not grain, with the salted fish they bought.",
                   nf(herd), herd / people.max(1.0), nf(made[0]), nf(made[1]), nf(made[2]), non_grain(st)));
    l.push(String::new());
    let gone: Vec<String> = st.murrains.iter().rev().take(8).map(|&(y, land, kill)| {
        let name = if land >= 0 { st.map.lands.get(land as usize).map_or("a land", |x| x.name.as_str()).to_string() } else { "the open sea".into() };
        format!("{y}, {name} ({:.0}% of the beasts)", 100.0 * kill)
    }).collect();
    l.push(if gone.is_empty() { "No murrain is remembered.".into() } else { format!("Murrains remembered, latest first: {}.", gone.join("; ")) });
    l.push(String::new());
    l.push(format!("The fleets salted {} loads of fish for sale this year and sold {} to other towns; {} loads of meat went to market, {} of them sold.",
                   nf(t.made.0[FISH]), nf(t.moved.0[FISH]), nf(t.made.0[MEAT]), nf(t.moved.0[MEAT])));
    let pans: Vec<&str> = towns.iter().copied().filter(|&i| st.salt_pans(i)).map(|i| st.towns[i].name.as_str()).collect();
    l.push(if pans.is_empty() { "No coast is warm and dry enough for salt pans.".into() }
           else { format!("Salt pans on the warm, dry coasts: {}{}.", pans.iter().take(12).copied().collect::<Vec<_>>().join(", "), if pans.len() > 12 { format!(" and {} more", pans.len() - 12) } else { String::new() }) });
    l.push(String::new());
    l.push(format!("Wool shorn for the market this year: {} sacks, {} of them sold between towns. Broadcloths woven: {}, {} of them sold between towns.",
                   nf(t.made.0[WOOL]), nf(t.moved.0[WOOL]), nf(t.made.0[CLOTH]), nf(t.moved.0[CLOTH])));
    // the weavers' guilds are chapters since rules 40 (`guilds.rs`): kept where the looms are many enough
    let mut guilds: Vec<(f64, usize, usize)> = (0..st.chapters.len()).filter(|&c| st.chapters[c].kind == "weavers").map(|c| (st.hands(st.chapters[c].town, "weavers"), st.chapters[c].town, c)).collect();
    guilds.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    if guilds.is_empty() { l.push(String::new()); l.push("No town has weavers enough for a guild.".into()); } else {
        l.extend(["".into(), "| Weavers' guild | Weavers and fullers | Cloth sold this year | Wool bought | Privileges |".into(), "|---|---|---|---|---|".into()]);
        for &(n, i, c) in guilds.iter().take(15) {
            let m = st.market_of(i);
            l.push(format!("| {} | {} | {} | {} | {} |", st.chapter_name(c), nf(n), m.map_or("-".into(), |m| nf(m.sold.0[CLOTH])), m.map_or("-".into(), |m| nf(m.bought.0[WOOL])),
                           world::guilds::privilege_words(st.chapters[c].privileges)));
        }
    }
    l
}

fn pirates_book(st: &State) -> Vec<String> {
    let mut pir: Vec<&Character> = st.pirates.iter().filter(|&&i| i < st.chars.len()).map(|&i| &st.chars[i]).collect();
    pir.sort_by(|a, b| b.infamy.total_cmp(&a.infamy));
    let mut l: Vec<String> = vec!["# Pirates".into(), "".into(), "## Pirate Kings".into(), "".into()];
    if st.pirate_kings.is_empty() { l.push("- none yet".into()); }
    for &(y, i) in &st.pirate_kings { l.push(format!("- Year {y}: {}", nm(st, i))); }
    l.extend(["".into(), "## The most infamous, and their records".into(), "".into()]);
    for p in pir.iter().take(15) {
        l.extend([format!("### {} ({}), infamy {}", full_name(p), SINGULAR[p.people.min(3)], nf(p.infamy)), "".into(),
                  format!("Ship: {} ({}, {}). Fate: {}.", p.ship.0, clip(&SHIP_NAMES, p.ship.1.min(4)), count(p.ship.2, "hand"), fate(p)), "".into()]);
        for line in &p.resume { l.push(format!("- {line}")); }
        l.push(String::new());
    }
    l
}

/// The guilds' chapters in the towns (rules 40, `guilds.rs`): each with its hands, warden, roll, purse and privileges,
/// the largest first; how masters came into their trades; the guilds' politics; and the chartered towns.
fn guild_chapters(st: &State) -> Vec<String> {
    use world::guilds::{privilege_words, WAYS};
    let mut l: Vec<String> = vec!["".into(), "## Guild chapters in the towns".into(), "".into()];
    let b = &st.guild_books;
    let ways: Vec<String> = WAYS.iter().zip(b.entered).map(|(w, n)| format!("{w} {}", nf(n as f64))).collect();
    l.push(format!("The world's named masters came into their trades {}; a post found no one to take it up {} times. Of the trades that keep chapters (smith, enchanter, merchant): {}.",
                   ways.join(", "), nf(b.empty as f64), WAYS.iter().zip(b.guild_entered).map(|(w, n)| format!("{w} {}", nf(n as f64))).collect::<Vec<_>>().join(", ")));
    l.push(String::new());
    l.push(format!("Apprentices bound {}, terms served {}. Privileges granted {}, taken away or lapsed {}. Strikes {}, taxes refused {}, charters bought {}.",
                   nf(b.bound as f64), nf(b.served as f64), nf(b.granted as f64), nf(b.revoked as f64), nf(b.strikes as f64), nf(b.refusals as f64), nf(b.charters as f64)));
    if st.chapters.is_empty() { l.push(String::new()); l.push("No town has hands enough of a trade to keep a guild hall.".into()); return l; }
    let mut order: Vec<(f64, usize)> = (0..st.chapters.len()).map(|c| (st.hands(st.chapters[c].town, st.chapters[c].kind), c)).collect();
    order.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    l.extend(["".into(), "| Chapter | Founded | Hands | Warden | Masters | Journeymen | Apprentices | Purse | Privileges | Granted by |".into(), "|---|---|---|---|---|---|---|---|---|---|".into()]);
    for &(hands, c) in order.iter().take(40) {
        let ch = &st.chapters[c];
        let by = if ch.privileges != 0 { nm_or(st, ch.grantor, "-") } else { "-".into() };
        l.push(format!("| {} | {} | {} | {} | {} | {} | {} | {} | {} | {by} |", st.chapter_name(c), ch.founded, nf(hands), nm_or(st, ch.warden, "-"), ch.masters.len(),
                       ch.journeymen.len(), ch.apprentices.len(), nf(ch.purse), privilege_words(ch.privileges)));
    }
    if order.len() > 40 { l.push(format!("\n...and {} more.", order.len() - 40)); }
    let chartered: Vec<String> = st.towns.iter().filter(|t| t.alive && t.charter.0 > 0).map(|t| format!("{} ({})", t.name, t.charter.0)).collect();
    l.push(String::new());
    l.push(if chartered.is_empty() { "No town holds a charter of its crown.".into() } else { format!("Towns holding a charter of their crown, and since when: {}.", chartered.join(", ")) });
    l
}

fn society_book(st: &State) -> Vec<String> {
    let mut l: Vec<String> = vec!["# Society".into(), "".into(), "## Guilds".into(), "".into(), "| Guild | Guildmaster | Since | Guildmasters | Members | Gold |".into(), "|---|---|---|---|---|---|".into()];
    for g in &st.guilds_soc {
        let since = g.masters.last().map_or("-".into(), |m| m.0.to_string());
        l.push(format!("| {} | {} | {since} | {} | {} | {} |", g.name, nm_or(st, g.master, "-"), g.masters.len(), g.members.len(), nf(g.gold)));
    }
    l.extend(guild_chapters(st));
    l.extend(["".into(), "## Faiths".into(), "".into(), "| Faith | Deity | Founded | By | Followers | Tenets |".into(), "|---|---|---|---|---|---|".into()]);
    let mut rs: Vec<&world::people::Religion> = st.religions.iter().collect();
    rs.sort_by(|a, b| b.followers.total_cmp(&a.followers));
    for r in rs { l.push(format!("| {} | {} | {} | {} | {} | {} |", r.name, r.deity, r.founded, nm_or(st, r.founder, "of old"), nf(r.followers), r.tenets.join(", "))); }
    l.extend(["".into(), "## The greatest of the age".into(), "".into()]);
    if st.greatest.is_empty() { l.push("- no one has been named the greatest of any craft yet".into()); }
    for (w, i) in &st.greatest { l.push(format!("- The greatest {w}: {}", nm(st, *i))); }
    l.extend(["".into(), "## Crime".into(), "".into()]);
    for (k, rm) in st.realms.iter().enumerate() {
        let towns = alive_towns(st, k);
        if !towns.is_empty() {
            l.push(format!("- {}: mean crime {:.0}%", rm.name, 100.0 * towns.iter().map(|&t| st.towns[t].crime).sum::<f64>() / towns.len() as f64));
        }
    }
    l.extend(["".into(), "## The shinobi clans".into(), "".into()]);
    for cl in &st.clans {
        l.push(format!("- **{}**: {} shinobi, led by {}; missions won {}, lost {}; pact with {}", cl.name, cl.members.len(), nm_or(st, cl.head, "no one"), cl.won, cl.lost, cl.pact));
    }
    l.extend(["".into(), "## The tribes of the Four Tongues".into(), "".into()]);
    for t in &st.tribes {
        l.push(format!("- **{}** ({}): {} speakers, chief {}", t.name, ELEMENTS[t.element.min(3)], t.members.len(), nm_or(st, t.chief, "-")));
    }
    l.extend(["".into(), format!("## {}", cap(CONCORD[0])), "".into()]);
    if st.concord_line.is_empty() { l.push("- not yet born".into()); }
    for rec in &st.concord_line {
        if rec.id >= st.chars.len() { continue; }
        l.push(format!("- {} ({}), born year {} in a time of need ({}); revealed {}; {}{}", full_name(&st.chars[rec.id]), ELEMENTS[rec.element.min(3)], rec.born, rec.need,
                       rec.revealed.map(|y| y.to_string()).unwrap_or_else(|| "never".into()),
                       if rec.deeds.is_empty() { "no great deeds".to_string() } else { rec.deeds.join("; ") },
                       rec.died.as_ref().map(|d| format!("; died year {}: {}", d.0, d.1)).unwrap_or_default()));
    }
    l
}

fn works_book(st: &State) -> Vec<String> {
    let works = &st.works;
    let wh = |i: usize| if i != NONE && i < st.chars.len() { full_name(&st.chars[i]) } else { "an unknown hand".to_string() };
    let artistic = world::people::gene("artistic");
    let gifted = st.chars.iter().filter(|c| c.alive && c.genetic.contains(&artistic)).count();
    let where_ = |w: &world::works::Work| -> String {
        if let Some(y) = w.lost { return format!("lost (year {y})"); }
        if ["treatise", "chronicle", "epic", "scripture", "theology", "philosophy"].contains(&w.kind) {
            return format!("{} cop{}", w.copies.len(), if w.copies.len() == 1 { "y" } else { "ies" });
        }
        let k = if w.realm != NONE { realm_name(st, w.realm).to_string() } else { "no one".to_string() };
        if w.kind == "heirloom" { return format!("held by {}", wh(w.holder)); }
        format!("in {} ({k})", if w.town != NONE && w.town < st.towns.len() { town_name(st, w.town) } else { "the court" })
    };
    let mut l: Vec<String> = vec!["# Works".into(), "".into(),
        "Only the gifted make art and books: the artistic, about one birth in seventy, and the gift runs in families. Devout makers write holy books, which draw every town that keeps a copy toward their faith; a new faith's founder leaves its scripture. Natural philosophy comes from the learned among the gifted and from learned geniuses: medicine saves lives, agronomy raises yields, astronomy times the sowing, mathematics and engineering raise houses faster, alchemy lifts the arcane trades, and all of it feeds its people's research. Lesser pieces are made, sold and forgotten; these are the ones the world kept.".into(),
        "".into(), format!("{} works remembered ({} still in the world); {gifted} artistic people living.", works.len(), works.iter().filter(|w| w.lost.is_none()).count()), "".into()];
    let sections: [(&str, &[&str]); 6] = [("Monuments", &["monument"]), ("Masterpieces", &["painting", "carving", "tapestry", "song"]),
        ("Books", &["chronicle", "epic", "treatise"]), ("Holy books", &["scripture", "theology"]), ("Natural philosophy", &["philosophy"]), ("Heirlooms", &["heirloom"])];
    for (name, kinds) in sections {
        let mut ws: Vec<&world::works::Work> = works.iter().filter(|w| kinds.contains(&w.kind)).collect();
        ws.sort_by(|a, b| b.quality.total_cmp(&a.quality));
        l.extend([format!("## {name} ({})", ws.len()), "".into()]);
        for w in ws.iter().take(40) {
            let maker = if w.kind == "heirloom" { String::new() } else { format!(" by {}, year {}", wh(w.maker), w.year) };
            let faith = if w.faith != NONE && w.faith < st.religions.len() { st.religions[w.faith].name.clone() } else { "an unknown faith".into() };
            let about = match w.kind {
                "treatise" => format!("Teaches {}.", sector_name(w.sector)),
                "philosophy" => format!("On {}.", w.field),
                "scripture" => format!("Scripture of {faith}."),
                _ => format!("Of {}.", w.subject),
            };
            l.push(format!("- **{}** ({}{maker}; {}). {about}", w.title, w.kind, where_(w)));
            l.push(format!("  History: {}", w.history.iter().map(|(y, t)| format!("{y}: {t}")).collect::<Vec<_>>().join("; ")));
        }
        if ws.is_empty() { l.push("- none yet".into()); }
        l.push(String::new());
    }
    let mut makers: BTreeMap<usize, Vec<&world::works::Work>> = BTreeMap::new();
    for w in works.iter().filter(|w| w.kind != "heirloom") { makers.entry(w.maker).or_default().push(w); }
    let mut ms: Vec<(usize, Vec<&world::works::Work>)> = makers.into_iter().collect();
    ms.sort_by(|a, b| {
        let qa: f64 = a.1.iter().map(|w| w.quality).sum();
        let qb: f64 = b.1.iter().map(|w| w.quality).sum();
        qb.total_cmp(&qa)
    });
    l.extend(["## The great makers".into(), "".into()]);
    for (m, ws) in ms.iter().take(15) {
        let best = ws.iter().fold(ws[0], |b, w| if w.quality > b.quality { w } else { b });
        l.push(format!("- {}: {}, best *{}*", wh(*m), count(ws.len() as i64, "work"), best.title));
    }
    l
}

// ---------------------------------------------------------------- realms and statecraft

/// What `a` thinks of `b`, as the named terms the sum is made of; whatever the named terms leave is the realm's rule and the court.
fn opinion_terms(st: &State, a: usize, b: usize) -> (i64, Vec<(String, i64)>) {
    let (ca, cb) = (&st.chars[a], &st.chars[b]);
    let y = st.year;
    let mut t: Vec<(String, i64)> = vec![];
    for &p in &ca.personality {
        if cb.personality.contains(&p) { t.push((format!("shares their {} nature", PERSONALITY[p]), 10)); }
        else if cb.personality.contains(&(p ^ 1)) { t.push((format!("{}, and they are {}", PERSONALITY[p], PERSONALITY[p ^ 1]), -10)); }
    }
    t.push(("their diplomacy".into(), ((cb.attr(0, y) - 6.0) * 1.5).round() as i64));
    if cb.has(world::people::gene("comely")) { t.push(("beautiful".into(), 5)); }
    if ca.people == cb.people { t.push(("same people".into(), 5)); } else { t.push(("a foreigner".into(), -10)); }
    if ca.religion == cb.religion { t.push(("same faith".into(), 10)); }
    else if st.religions.get(ca.religion).is_some_and(|r| r.has("holy war")) { t.push(("a heathen".into(), -30)); }
    else { t.push(("another faith".into(), -15)); }
    if b == ca.father || b == ca.mother || a == cb.father || a == cb.mother { t.push(("parent or child".into(), 20)); }
    else if (ca.father != NONE && ca.father == cb.father) || (ca.mother != NONE && ca.mother == cb.mother) { t.push(("sibling".into(), 20)); }
    if ca.spouse == b { t.push(("spouse".into(), 25)); }
    if ca.house != NONE && ca.house == cb.house { t.push(("same dynasty".into(), 10)); }
    if st.fostered_by(a, b) || st.fostered_by(b, a) { t.push(("raised in one house".into(), world::court::FOSTER_BOND as i64)); }
    if let Some(&(_, friend)) = ca.relations.iter().find(|r| r.0 == b) { t.push((if friend { "friend" } else { "rival" }.into(), if friend { 60 } else { -60 })); }
    if ca.rival_ruler == b { t.push(("rival ruler".into(), -40)); }
    if ca.realm < st.realms.len() && st.realms[ca.realm].ruler == b && a != b {
        t.push(("legitimacy".into(), ((cb.legitimacy.unwrap_or(50.0) - 50.0) / 2.5).round() as i64));
        if cb.tyranny > 5.0 { t.push(("tyranny".into(), -((cb.tyranny / 2.0).round() as i64))); }
        if let Some((_, start, _)) = cb.ruled { let reign = y - start; if reign < 10 { t.push(("short reign".into(), -(10 - reign) * 2)); } }
        if st.realms[ca.realm].council.contains(&a) { t.push(("on the council".into(), 10)); }
    }
    for m in ca.memories.iter().filter(|m| m.0 == b) { t.push((m.1.to_string(), m.2.round() as i64)); }
    let total = st.opinion(a, b) as i64;
    let named: i64 = t.iter().map(|x| x.1).sum();
    if total != named { t.push(("how the realm is ruled and the court".into(), total - named)); }
    t.retain(|x| x.1 != 0);
    (total, t)
}

fn realms_book(st: &State) -> Vec<String> {
    let mut l: Vec<String> = vec!["# Realms, civilisation and statecraft".into(), "".into(), "## The peoples' learning".into(), "".into(),
        "| People | Era | Innovations | Traditions | Ethos | Trend of the times |".into(), "|---|---|---|---|---|---|".into()];
    for cu in &st.cultures {
        let tr = cu.traditions.iter().map(|&t| TRADITIONS[t].0).collect::<Vec<_>>().join(", ");
        l.push(format!("| {} | {} | {} | {} | {} | {} |", PEOPLES[cu.people.min(3)], clip(&ERAS, cu.era), cu.innovations.len(), if tr.is_empty() { "-".into() } else { tr },
                       ETHOS[cu.people.min(3)], ideology_label(&cu.trend)));
    }
    l.extend(["".into(), "## Living realms".into(), "".into(),
              "| Realm | People | Rank | Government | Crown | Agenda | Towns | Treasury | Levy | Men-at-arms | Strategic resources | Vassals / limit | Overlord | Court (grandeur / expected) |".into(),
              "|---|---|---|---|---|---|---|---|---|---|---|---|---|---|".into()]);
    let mut live: Vec<usize> = (0..st.realms.len()).filter(|&k| !st.realms[k].extinct).collect();
    live.sort_by_key(|&k| std::cmp::Reverse(alive_towns(st, k).len()));
    let vassals_of = |k: usize| -> BTreeMap<usize, &Character> {
        let r = st.realms[k].ruler;
        let mut m = BTreeMap::new();
        for d in st.duchies.values() {
            if d.ctrl == k && d.holder != NONE && d.holder != r && d.holder < st.chars.len() && st.chars[d.holder].alive { m.insert(d.holder, &st.chars[d.holder]); }
        }
        m
    };
    for &k in &live {
        let rm = &st.realms[k];
        let strat: Vec<&str> = rm.held.iter().map(|&x| &RESOURCES[x]).filter(|r| r.kind == "strategic").map(|r| r.name).collect();
        let maa = rm.maa.iter().map(|&(m, n)| format!("{n} {}", MAA[m].0)).collect::<Vec<_>>().join(", ");
        let ov = if rm.overlord != NONE { realm_name(st, rm.overlord).to_string() } else { "-".into() };
        let court = match &rm.court { Some(ct) => format!("{:.0} / {} ({})", ct.grandeur, court_expected(rm.rank), ct.kind), None => "-".into() };
        l.push(format!("| {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} / {:.0} | {ov} | {court} |", rm.name, PEOPLES[rm.people.min(3)], rm.rank, rm.gov,
                       rm.crown_law, rm.agenda, alive_towns(st, k).len(), nf(rm.gold), nf(rm.levy), if maa.is_empty() { "-".into() } else { maa },
                       if strat.is_empty() { "-".into() } else { strat.join(", ") }, vassals_of(k).len(), rm.vassal_limit));
    }
    l.extend(["".into(), "## The great vassals, and what they think of their rulers".into(), "".into()]);
    for &k in live.iter().take(12) {
        let rm = &st.realms[k];
        if rm.ruler == NONE || rm.ruler >= st.chars.len() { continue; }
        let dukes = vassals_of(k);
        if dukes.is_empty() { continue; }
        l.push(format!("**{}**, under {}:", rm.name, full_name(&st.chars[rm.ruler])));
        for (&d, c) in dukes.iter().take(6) {
            let (tot, terms) = opinion_terms(st, d, rm.ruler);
            let mut top = terms;
            top.sort_by_key(|t| std::cmp::Reverse(t.1.abs()));
            let mut tags = vec![];
            if st.dread(rm.ruler) > st.boldness(d) { tags.push("intimidated".to_string()); }
            if st.chars[rm.ruler].hooks.iter().any(|h| h.0 == d) { tags.push("hooked".to_string()); }
            // how far they rule their duchies as their own, and under what charter (rules 31)
            let auto = c.duchies.iter().filter_map(|dk| st.duchies.get(dk)).filter(|x| x.ctrl == k).map(|x| x.autonomy).fold(0.0, f64::max);
            if auto >= world::war::RESTLESS { tags.push(format!("restless, autonomy {auto:.0}")); } else if auto >= 1.0 { tags.push(format!("autonomy {auto:.0}")); }
            if c.duchies.iter().filter_map(|dk| st.duchies.get(dk)).any(|x| x.charter == k) { tags.push("chartered".to_string()); }
            l.push(format!("- {}{}: {tot:+}: {}", full_name(c), if tags.is_empty() { String::new() } else { format!(" ({})", tags.join(", ")) },
                           top.iter().take(5).map(|(n, v)| format!("{n} {v:+}")).collect::<Vec<_>>().join(", ")));
        }
        l.push(String::new());
    }
    l.extend(["".into(), "## Royal courts".into(), "".into()]);
    if !live.iter().any(|&k| st.realms[k].court.is_some()) { l.push("- no realm keeps a royal court yet".into()); }
    for &k in &live {
        let rm = &st.realms[k];
        let Some(ct) = &rm.court else { continue };
        let pos = ct.pos.iter().filter(|(_, c)| *c < st.chars.len()).map(|(p, c)| format!("{p}: {}", full_name(&st.chars[*c]))).collect::<Vec<_>>().join(", ");
        let mut arts: Vec<String> = rm.treasury.iter().filter(|&&i| st.items[i].rarity >= 3).map(|&i| st.items[i].name.clone()).collect();
        if rm.ruler != NONE && rm.ruler < st.chars.len() { arts.extend(st.chars[rm.ruler].items.iter().filter(|&&i| st.items[i].rarity >= 3).map(|&i| st.items[i].name.clone())); }
        arts.truncate(5);
        let amen = ["food", "lodging", "fashion", "servants"].iter().zip(ct.amen.iter()).map(|(a, v)| format!("{a} {v}")).collect::<Vec<_>>().join(", ");
        l.push(format!("- **{}** ({} court since year {}): amenities {amen}; {pos}{}{}", rm.name, ct.kind, ct.since,
                       if arts.is_empty() { String::new() } else { format!("; on display: {}", arts.join(", ")) },
                       ct.events.last().map(|e| format!("; lately {}", e.1)).unwrap_or_default()));
    }
    l.extend(["".into(), "## How the realms hold together".into(), "".into()]);
    let held = l.len();
    for &k in &live {
        let rm = &st.realms[k];
        let restless: Vec<String> = st.duchies.values().filter(|d| d.ctrl == k && d.autonomy >= world::war::RESTLESS && d.holder != rm.ruler).map(|d| format!("{} ({:.0})", d.name, d.autonomy)).collect();
        let chartered: Vec<&str> = st.duchies.values().filter(|d| d.charter == k && d.ctrl == k).map(|d| d.name.as_str()).collect();
        if rm.frays == 0 && restless.is_empty() && chartered.is_empty() { continue; }
        let mut parts = vec![];
        let times = match rm.frays { 1 => "once".to_string(), 2 => "twice".to_string(), n => count(n as i64, "time") };
        if rm.frays > 0 { parts.push(format!("frayed {times}, last in year {}", rm.frayed)); }
        if !restless.is_empty() { parts.push(format!("restless: {}", restless.join(", "))); }
        if !chartered.is_empty() { parts.push(format!("chartered: {}", chartered.join(", "))); }
        l.push(format!("- **{}**: {}", rm.name, parts.join("; ")));
    }
    if l.len() == held { l.push("- every realm holds what it has".into()); }
    let mut ends: Vec<(&str, usize)> = vec![];
    for k in st.realms.iter().filter(|k| k.extinct && !k.ended_by.is_empty()) {
        match ends.iter_mut().find(|e| e.0 == k.ended_by) { Some(e) => e.1 += 1, None => ends.push((k.ended_by, 1)) }
    }
    if !ends.is_empty() {
        ends.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
        l.push(format!("- Realms that ended: {}", ends.iter().map(|(e, n)| format!("{n} by {e}")).collect::<Vec<_>>().join(", ")));
    }
    l.extend(["".into(), "## Great decisions and the forming of realms".into(), "".into()]);
    let brk = breakaways(st);
    if brk.is_empty() { l.push("- none".into()); }
    for &(y, n, o, c) in &brk {
        // what became of it, while the roll still holds it (a place on the roll is taken again only long after)
        let fate = st.realms.get(n).filter(|r| r.founded_year == y).map(|r| match r.ended {
            Some(e) if !r.ended_by.is_empty() => format!("; ended in year {e} by {}", r.ended_by),
            Some(e) => format!("; ended in year {e}"),
            None => "; standing".to_string(),
        }).unwrap_or_default();
        l.push(format!("- Year {y}: {}: broke from {} under {}{fate}", realm_name(st, n), realm_name(st, o), nm(st, c)));
    }
    l.extend(["".into(), "## Wars".into(), "".into(), "| Ended | Attacker | Defender | Casus belli | Years | Outcome |".into(), "|---|---|---|---|---|---|".into()]);
    let from = st.war_log.len().saturating_sub(80);
    for w in &st.war_log[from..] { l.push(format!("| {} | {} | {} | {} | {} | {} |", w.0, w.1, w.2, w.6, w.4, w.3)); }
    l.extend(war_book(st));
    l.extend(["".into(), "## Wars now".into(), "".into()]);
    if st.wars.is_empty() { l.push("- none".into()); }
    for w in &st.wars {
        let allies = |side: bool| w.allies.iter().filter(|x| x.1 == side).map(|x| realm_name(st, x.0).to_string()).collect::<Vec<String>>();
        let (aa, da) = (allies(true), allies(false));
        let with = |v: &Vec<String>| if v.is_empty() { String::new() } else { format!(" (with {})", v.join(", ")) };
        l.push(format!("- {}{} against {}{} ({}, since {}, warscore {:+.0}; worn {:.0} and {:.0})", realm_name(st, w.attacker), with(&aa), realm_name(st, w.defender), with(&da),
                       w.cb, w.start, nz(w.score, 0), w.exhaustion[0], w.exhaustion[1]));
    }
    l.extend(["".into(), "## Hosts in the field".into(), "".into()]);
    if st.armies.is_empty() { l.push("- none".into()); }
    for a in &st.armies {
        // what the host is made of (rules 43): levies, its realm's regiments, hired companies, nobles, engines, food
        let paid = (a.men - a.levies - a.hired).max(0.0);
        let mut parts: Vec<String> = vec![];
        if a.levies >= 0.5 { parts.push(count(a.levies.round() as i64, "levy")); }
        if paid >= 0.5 { let n = paid.round() as i64; parts.push(if n == 1 { "1 man-at-arms".to_string() } else { format!("{} men-at-arms", int(n)) }); }
        if a.hired >= 0.5 { parts.push(format!("{} hired", int(a.hired.round() as i64))); }
        if !a.nobles.is_empty() { parts.push(format!("{} with it: {}", count(a.nobles.len() as i64, "noble"), a.nobles.iter().take(3).map(|&n| nm(st, n)).collect::<Vec<_>>().join(", "))); }
        if a.train >= 1.0 { parts.push(count(a.train as i64, "siege engine")); }
        if !a.rebel { parts.push(format!("food for {:.1} seasons", if a.men > 0.0 { a.supply / (a.men * world::hosts::SEASON_FOOD) } else { 0.0 })); }
        let of = if parts.is_empty() { String::new() } else { format!(" ({})", parts.join("; ")) };
        l.push(format!("- {}: {}{of}{}", a.name, count(a.men.round().max(1.0) as i64, "man"), if a.siege > 0.0 { format!(", besieging (progress {:.0}%)", a.siege) } else { String::new() }));
    }
    l.extend(["".into(), "## Captives".into(), "".into()]);
    if st.captives.is_empty() { l.push("- none".into()); }
    for c in &st.captives {
        let what = if c.until > 0 { format!("a hostage until year {}", c.until) } else { format!("a prisoner since year {}, {} gold of ransom still owed", c.since, int(c.ransom as i64)) };
        l.push(format!("- {} of {}, held by {}: {what}", nm(st, c.who), realm_name(st, c.of), realm_name(st, c.by)));
    }
    l.extend(["".into(), "## Great battles".into(), "".into()]);
    let mut bs: Vec<&(i64, String, String, String, i64, i64, i64)> = st.battles_fought.iter().collect();
    bs.sort_by_key(|b| std::cmp::Reverse(b.6));
    for (y, w, wn, ln, wm, lm, d) in bs.into_iter().take(20) {
        l.push(format!("- Year {y}: {}: {wn} ({}) against {ln} ({}); {} fell", world::war::clash_name(w, *wm, *lm), int(*wm), int(*lm), int(*d)));
    }
    l.extend(["".into(), "## Famines, plagues, risings, bankruptcies".into(), "".into()]);
    let hard_times = l.len();
    let fam: Vec<String> = st.famines.iter().filter(|f| f.2 > 1000.0).map(|&(y, n, d)| format!("- Famine, year {y}: {}, {} dead", count(n as i64, "town"), nf(d))).collect();
    l.extend(fam[fam.len().saturating_sub(15)..].iter().cloned());
    let epi: Vec<String> = st.epidemics.iter().filter(|e| e.deaths > 2000.0 || e.great).map(|e| {
        const NTH: [&str; 10] = ["first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth", "ninth", "tenth"];
        let nth = NTH.get((e.wave as usize).saturating_sub(1)).map_or_else(|| world::prose::ordinal(e.wave as i64), |w| w.to_string());
        let what = if e.great { format!(" (a great pandemic of {})", e.kind) } else if e.wave > 0 { format!(" ({}, its {nth} return)", e.kind) } else { format!(" ({})", e.kind) };
        format!("- {}{what}, {} to {}: {}, {} dead{}{}", cap(&e.name), e.start, e.end.map(|x| x.to_string()).unwrap_or_else(|| "...".into()), count(e.towns.len() as i64, "town"), nf(e.deaths),
                epidemic_dead(e), epidemic_deeds(st, e))
    }).collect();
    l.extend(epi[epi.len().saturating_sub(15)..].iter().cloned());
    let from = st.risings.len().saturating_sub(15);
    for &(y, t, k, w) in &st.risings[from..] {
        // who led it, and how it ended (rules 35)
        let lead = st.rising_leaders.iter().find(|e| e.0 == y && e.1 == t);
        let led = match lead.map(|e| e.2).filter(|&c| st.chars.has(c)) {
            Some(c) => format!(", led by {}{}", st.chars[c].name, st.chars[c].trade.map(|tr| format!(" the {tr}")).unwrap_or_default()),
            None if lead.is_some() => ", with no one at its head".into(),
            None => String::new(),
        };
        let end = match lead.map(|e| e.5) { Some("crushed") => "; crushed", Some("won") => "; it won", Some("spent") | Some("scattered") => "; its men went home", _ => "" };
        l.push(format!("- Rising, year {y}: {} against {} over {w}{led}{end}", town_name(st, t), realm_name(st, k)));
    }
    for &(y, k) in &st.bankruptcies { l.push(format!("- Bankruptcy, year {y}: {}", realm_name(st, k))); }
    if l.len() == hard_times { l.push("- none great enough to be remembered".into()); }
    l.extend(["".into(), "## Great works".into(), "".into()]);
    if st.realms.iter().all(|k| k.great_works.is_empty()) { l.push("- none yet".into()); }
    for k in &st.realms { for n in &k.great_works { l.push(format!("- {n} ({})", k.name)); } }
    if !st.strongholds.is_empty() {
        l.extend(["".into(), "## Strongholds".into(), "".into()]);
        for sh in &st.strongholds {
            let status = if sh.alive { "standing" } else { "fallen" };
            l.push(format!("- **{}** ({status}): {} floors, defense {:.0}, garrison {}, founded year {} at {}", sh.name, sh.floors.len(), sh.total_defense(), sh.npc_count, sh.founded, if sh.town < st.towns.len() { st.towns[sh.town].name.clone() } else { "unknown".into() }));
            if !sh.lore.is_empty() { l.push(format!("  {}", &sh.lore[..sh.lore.len().min(200)])); }
        }
    }
    l.extend(["".into(), "## Culture history".into(), "".into()]);
    for cu in &st.cultures {
        let from = cu.history.len().saturating_sub(25);
        l.push(format!("- **{}:** {}", PEOPLES[cu.people.min(3)], cu.history[from..].iter().map(|(y, t)| format!("{y} {t}")).collect::<Vec<_>>().join("; ")));
    }
    l
}

// ---------------------------------------------------------------- titles

/// The titles book (rules 42, #76 phase 1 and #74 step 3): each duchy as a title (its lands by right and its seat, its
/// law, its people and standing, its holder, what they owe the crown and what the crown granted them, its holders
/// through time, the claims on it), each kingdom title and the claims on it, and the claims of the living counted.
fn titles_book(st: &State) -> Vec<String> {
    use world::claims::{claim_words, Claim, Title};
    use world::titles::{COURTS, ENDED, EXEMPT, GAINED, G_CROWN, MARKET};
    let mut on: BTreeMap<Title, Vec<(usize, &Claim)>> = BTreeMap::new();
    for (&c, v) in &st.claims { for cl in v { on.entry(cl.title).or_default().push((c, cl)); } }
    // the claimants of each title strongest first: strong, fewer generations down, the older claim, the elder person
    let rank = |x: &(usize, &Claim)| (x.1.strong, std::cmp::Reverse(x.1.gen), std::cmp::Reverse(x.1.since), std::cmp::Reverse(x.0));
    for v in on.values_mut() { v.sort_by_key(|x| std::cmp::Reverse(rank(x))); }
    let claims_on = |t: Title, holder: usize| -> String {
        let v: Vec<&(usize, &Claim)> = on.get(&t).map(|v| v.iter().filter(|x| x.0 != holder).collect()).unwrap_or_default();
        if v.is_empty() { return "none".into(); }
        let shown: Vec<String> = v.iter().take(6).map(|(c, cl)| format!("{} ({})", nm(st, *c), claim_words(cl))).collect();
        if v.len() > shown.len() { format!("{}; and {} more", shown.join("; "), v.len() - shown.len()) } else { shown.join("; ") }
    };
    let faith = |f: usize| st.religions.get(f).map(|r| r.name.clone()).unwrap_or_else(|| "no faith".into());
    let mut l: Vec<String> = vec!["# Titles: the duchies and the kingdom titles, their holders, laws and claims".into(), "".into(),
        "A duchy's lands by right are the towns that lie in it, whoever holds them now. Its law is the custom of its people when it was last granted; under it the duchy and the lordships of its lands pass at a death. Claims are those of the living.".into()];
    let mut live: Vec<usize> = (0..st.realms.len()).filter(|&k| !st.realms[k].extinct).collect();
    live.sort_by_key(|&k| (std::cmp::Reverse(alive_towns(st, k).len()), k));
    let none: Vec<usize> = vec![NONE];
    for &k in live.iter().chain(none.iter()) {
        let mut ds: Vec<(&world::people::DKey, &world::people::Duchy)> = st.duchies.iter().filter(|(_, d)| d.ctrl == k).collect();
        if ds.is_empty() { continue; }
        ds.sort_by(|a, b| a.1.name.cmp(&b.1.name).then(a.0.cmp(b.0)));
        l.extend(["".into(), if k == NONE { "## Duchies held by no realm".to_string() } else { format!("## The duchies of {}", realm_name(st, k)) }]);
        for (dk, d) in ds {
            let towns: Vec<&world::people::Town> = st.towns.iter().filter(|t| t.alive && t.duchy == Some(*dk)).collect();
            let mut held: Vec<(usize, usize)> = vec![];
            for t in &towns { match held.iter_mut().find(|x| x.0 == t.realm) { Some(x) => x.1 += 1, None => held.push((t.realm, 1)) } }
            let by = held.iter().map(|&(r, n)| format!("{n} of {}", realm_name(st, r))).collect::<Vec<_>>().join(", ");
            let drift = if d.drift.0 != NONE { format!("; held by the crown of {} since year {}, outside it", realm_name(st, d.drift.0), d.drift.1) } else { String::new() };
            l.extend(["".into(), format!("### {}", cap(&d.name)),
                format!("- Seat: {}; lands by right: {} ({by}); in {} by right{drift}.", town_name(st, d.seat), count(towns.len() as i64, "town"),
                        st.ktitles.get(&d.kt).map(|x| x.name.as_str()).unwrap_or("no kingdom title"))]);
            l.push(format!("- Law: {}{}.", d.law, match (d.law, d.women) { ("partible", false) => ", shared among the sons; no woman inherits", ("partible", true) => ", shared among the sons, daughters after them",
                                                                        (_, true) => ", daughters after sons", _ => ", no woman inherits" }));
            let wealth: f64 = towns.iter().map(|t| t.wealth.max(0.0)).sum();
            let dev = if towns.is_empty() { 0.0 } else { towns.iter().map(|t| t.bld.iter().map(|&b| b as f64).sum::<f64>()).sum::<f64>() / towns.len() as f64 };
            l.push(format!("- Its people: {}; its faith: {}; wealth {}, buildings {dev:.1} a town, autonomy {:.0}.", PEOPLES[d.people.min(3)], faith(d.faith), nf(wealth), d.autonomy));
            let open = d.holders.last().filter(|t| t.to.is_none());
            match open {
                Some(t) if d.holder != NONE => l.push(format!("- Holder: {}, since year {} ({}); their house has held it {}.", nm(st, d.holder), t.from, GAINED[t.how as usize % GAINED.len()],
                                                             count(st.house_tenure(*dk), "year"))),
                _ => l.push("- Holder: none.".into()),
            }
            if k != NONE && d.holder != NONE && open.is_some_and(|t| t.how != G_CROWN) {
                let (tax, levy) = st.owed(*dk, k);
                l.push(format!("- Owes the crown of {}: {} of its taxes, {} of its levy, and counsel.", realm_name(st, k), pct(tax), pct(levy)));
            } else if k != NONE && d.holder != NONE {
                l.push("- The crown's own: its taxes and its levy go to the crown whole, but for what its autonomy keeps.".into());
            }
            let mut privs = vec![];
            if d.privileges & COURTS != 0 { privs.push("its own courts"); }
            if d.privileges & EXEMPT != 0 { privs.push("a share of the crown's taxes"); }
            if d.privileges & MARKET != 0 { privs.push("markets and fairs for its towns"); }
            l.push(format!("- Privileges by charter: {}.", if privs.is_empty() { "none".to_string() } else { privs.join(", ") }));
            let past: Vec<String> = d.holders.iter().rev().take(6).rev().map(|t| match t.to {
                Some(e) => format!("{} ({}-{e}, {}; {})", nm(st, t.who), t.from, GAINED[t.how as usize % GAINED.len()], ENDED[t.end as usize % ENDED.len()]),
                None => format!("{} ({}-, {})", nm(st, t.who), t.from, GAINED[t.how as usize % GAINED.len()]),
            }).collect();
            let earlier = d.holders.len().saturating_sub(6);
            l.push(format!("- Holders: {}{}.", if earlier > 0 { format!("{} before; then ", count(earlier as i64, "holder")) } else { String::new() }, if past.is_empty() { "none on record".to_string() } else { past.join("; ") }));
            l.push(format!("- Claims: {}.", claims_on(Title::Duchy(*dk), d.holder)));
        }
    }
    l.extend(["".into(), "## The kingdom titles".into(), "".into(), "| Kingdom title | Held by | Duchies by right | Claims on it |".into(), "|---|---|---|---|".into()]);
    for (kt, kd) in &st.ktitles {
        let n = st.duchies.values().filter(|d| d.kt == *kt).count();
        if n == 0 { continue; }
        let holder = st.title_holder(Title::Kingdom(*kt));
        let by = if kd.ctrl != NONE && kd.ctrl < st.realms.len() { format!("{} ({})", realm_name(st, kd.ctrl), nm(st, holder)) } else { "no one".into() };
        l.push(format!("| {} | {by} | {n} | {} |", cap(&kd.name), claims_on(Title::Kingdom(*kt), holder)));
    }
    let c = st.claims_table();
    let all: usize = c.by_how.iter().sum();
    let living = st.living.iter().filter(|&&i| st.chars[i].alive).count();
    l.extend(["".into(), "## The claims of the living".into(), "".into(),
        format!("- {} claims, held by {} of the {} living ({}); {} of them strong; {} claimants have as many as anyone keeps ({}).", int(all as i64), int(st.claims.len() as i64),
                int(living as i64), pct(st.claims.len() as f64 / living.max(1) as f64), pct(c.strong as f64 / all.max(1) as f64), c.full, world::claims::CLAIMS_MOST),
        format!("- By road: {} by blood, {} by marriage, {} by holding, {} by grant, {} forged. On lordships {}, on duchies {}, on kingdom titles {}.",
                c.by_how[0], c.by_how[1], c.by_how[2], c.by_how[3], c.by_how[4], c.by_rank[0], c.by_rank[1], c.by_rank[2]),
        format!("- Forged charters brought out: {}; forgeries uncovered: {}. Duchies that came by long holding to another kingdom title: {}.",
                st.times_told(world::metrics::FORGED_TOLD), st.times_told(world::metrics::UNCOVERED_TOLD), st.times_told(world::metrics::DRIFT_TOLD))]);
    l
}

// ---------------------------------------------------------------- calibration

/// The war book (rules 43): the last forty wars that ended, each with its sides and allies, what it was fought for, how
/// it ended, what each side won and lost in it, the ransoms paid in it and the terms of its peace.
fn war_book(st: &State) -> Vec<String> {
    let mut l: Vec<String> = vec!["".into(), "## The war book".into(), "".into()];
    if st.war_book.is_empty() { l.push("- none".into()); return l; }
    let from = st.war_book.len().saturating_sub(40);
    for w in &st.war_book[from..] {
        let side = |name: &str, allies: &str| if allies.is_empty() { name.to_string() } else { format!("{name} (with {allies})") };
        let how = match w.outcome { "attacker" => format!("won by {}", w.attacker), "defender" => format!("won by {}", w.defender), "white" => "a white peace".into(), o => o.to_string() };
        // each side's campaigns: what it won (battles, sieges, raids) and the men it lost
        let won = |i: usize, name: &str| {
            let deeds: Vec<String> = [(w.won[i][0], "battle"), (w.won[i][1], "siege"), (w.won[i][2], "raid")].iter().filter(|x| x.0 > 0).map(|x| count(x.0 as i64, x.1)).collect();
            let deeds = if deeds.is_empty() { "nothing".to_string() } else { world::prose::list(&deeds) };
            let name = if i == 0 { cap(name) } else { name.to_string() };
            format!("{name} won {deeds} and lost {}", count(w.lost[i].round() as i64, "man"))
        };
        let ransoms = if w.ransoms >= 1.0 { format!("; {} gold was paid in ransoms", int(w.ransoms as i64)) } else { String::new() };
        let terms = if w.terms.is_empty() { String::new() } else { format!(" Terms: {}.", w.terms) };
        l.push(format!("- **{} to {}:** {} against {}, {}; {how}. {}; {}{ransoms}.{terms}", w.start, w.end, side(&w.attacker, &w.allies[0]), side(&w.defender, &w.allies[1]),
                       w.cb, won(0, &w.attacker), won(1, &w.defender)));
    }
    l
}

/// One measured number of the calibration book with the band the historical record allows. `need` is the smallest
/// sample a verdict is given on, and `places` the decimals it is printed and judged to.
pub struct Band { pub key: &'static str, pub name: &'static str, pub value: f64, pub lo: f64, pub hi: f64, pub sample: usize, pub need: usize, pub places: usize }

impl Band {
    /// Judged as printed, so a value shown inside its band is never called outside it.
    pub fn inside(&self) -> bool { let m = 10f64.powi(self.places as i32); let v = (self.value * m).round() / m; v >= self.lo && v <= self.hi }
    fn verdict(&self) -> &'static str { if self.sample < self.need || !self.value.is_finite() { "too few to judge" } else if self.inside() { "inside" } else { "OUTSIDE" } }
    fn shown(&self) -> String { if self.sample == 0 || !self.value.is_finite() { "-".to_string() } else { format!("{:.*}", self.places, nz(self.value, self.places as i32)) } }
}

/// Who an epidemic killed (rules 34): its children, grown men and women, and the well-off among its dead.
fn epidemic_dead(e: &world::people::Epidemic) -> String {
    if e.deaths <= 0.0 { return String::new(); }
    let of = |x: f64| format!("{:.0}%", 100.0 * x / e.deaths);
    format!(" ({} children, {} grown men, {} grown women; {} of them the well-off)", of(e.young), of(e.men), of((e.deaths - e.young - e.men).max(0.0)), of(e.rich))
}

/// What towns did against an epidemic (rules 34): the faiths blamed for it, and the quarantines that held it off.
fn epidemic_deeds(st: &State, e: &world::people::Epidemic) -> String {
    let mut l = String::new();
    if !e.blamed.is_empty() {
        let killed: f64 = e.blamed.iter().map(|b| b.2).sum();
        let first = e.blamed.iter().take(3).map(|b| format!("the followers of {} in {}", st.religions.get(b.1).map_or("a faith", |r| r.name.as_str()), town_name(st, b.0))).collect::<Vec<_>>();
        l += &format!("; blamed on {}{}, {} killed", world::prose::list(&first), if e.blamed.len() > 3 { format!(" and in {}", count(e.blamed.len() as i64 - 3, "more town")) } else { String::new() }, nf(killed));
    }
    if e.held > 0 { l += &format!("; quarantine held it off {}", count(e.held as i64, "time")); }
    l
}

/// The calibration rows that have a numeric band, measured on the human notables born to parents in the world
/// after year 50 and at least 80 years ago (so their lives are complete or nearly). The test suite holds worlds to
/// these bands; the book prints them with a verdict.
pub fn calibration_bands(st: &State) -> Vec<Band> {
    let year = st.year;
    let human: Vec<&Character> = st.chars.iter()
        .filter(|c| c.people == 0 && c.born > 50 && c.born < year - 80 && (c.father != NONE || c.mother != NONE)).collect();
    let born = human.len();
    let span = |c: &Character| c.died.unwrap_or(year) - c.born;
    let share = |n: usize| if born > 0 { 100.0 * n as f64 / born as f64 } else { f64::NAN };
    let ages: Vec<i64> = human.iter().filter(|c| !c.alive && span(c) >= 20).map(|c| span(c)).collect();
    let mothers: Vec<usize> = human.iter().filter(|c| c.female && c.spouse != NONE && !c.alive && span(c) > 44).map(|c| c.children.len()).collect();
    // the marriages of the cohort's women, each counted once at the bride: a remarriage when she or her husband had
    // been wed before (her place in her own list of spouses, or hers in his, is not the first)
    let order = |c: &Character, s: usize| if c.spouse == s { Some(c.former.len()) } else { c.former.iter().position(|&f| f == s) };
    let (mut weddings, mut again) = (0usize, 0usize);
    for w in human.iter().filter(|c| c.female && c.spouse != NONE) {
        for (i, &h) in w.former.iter().chain(std::iter::once(&w.spouse)).enumerate() {
            weddings += 1;
            if i > 0 || st.chars.get(h).and_then(|m| order(m, w.id)).is_some_and(|j| j > 0) { again += 1; }
        }
    }
    let mean = |v: &[f64]| if v.is_empty() { f64::NAN } else { v.iter().sum::<f64>() / v.len() as f64 };
    let towns: Vec<&world::people::Town> = st.towns.iter().filter(|t| t.alive && t.jobs.iter().sum::<f64>() > 0.0).collect();
    // a death in childbirth is set against the births it happened among: every child born to a human mother after
    // year 50, and every mother such a birth killed (not against the cohort, which counts men and infants as well)
    let births = st.chars.iter().filter(|c| c.born > 50 && c.mother != NONE && st.chars[c.mother].people == 0).count();
    let childbed = st.chars.iter().filter(|c| c.people == 0 && c.died.is_some_and(|d| d > 50) && c.cause.as_deref() == Some("died in childbirth")).count();
    let b = |key, name, value, lo, hi, sample| Band { key, name, value, lo, hi, sample, need: 30, places: 1 };
    let land = 100.0 * towns.iter().map(|t| t.jobs[0]).sum::<f64>() / towns.iter().map(|t| t.jobs.iter().sum::<f64>()).sum::<f64>().max(1.0);
    vec![
        b("infant_deaths_pct", "Infant deaths (first year), %", share(human.iter().filter(|c| !c.alive && span(c) < 1).count()), 22.0, 32.0, born),
        b("deaths_before_15_pct", "Deaths before 15, %", share(human.iter().filter(|c| !c.alive && span(c) < 15).count()), 38.0, 55.0, born),
        b("age_at_death_from_20", "Mean age at death, for those reaching 20", mean(&ages.iter().map(|&a| a as f64).collect::<Vec<_>>()), 44.0, 52.0, ages.len()),
        b("children_per_mother", "Children per married woman (completed)", mean(&mothers.iter().map(|&n| n as f64).collect::<Vec<_>>()), 4.5, 7.0, mothers.len()),
        b("remarriage_pct", "Remarriages (a widow or widower weds), % of marriages", if weddings > 0 { 100.0 * again as f64 / weddings as f64 } else { f64::NAN }, 20.0, 35.0, weddings),
        b("childbed_deaths_pct", "Deaths in childbirth, % of births", if births > 0 { 100.0 * childbed as f64 / births as f64 } else { f64::NAN }, 1.0, 1.7, births),
        b("land_workers_pct", "Share of workers on the land, %", land, 55.0, 90.0, towns.len()),
    ]
}

/// The risings by cause, who led them and how they ended, and the petitions short of them (rules 35, #75 part 7), as
/// rows of the calibration book's table of events. `research/2026-12-09-risings/` says where each reference comes from.
fn rising_rows(st: &State) -> Vec<String> {
    let n = st.risings.len();
    let causes: Vec<String> = ["bread", "the plague", "the taxes", "the tyrant", "their lord", "the labour laws", "the occupiers"].iter()
        .map(|&w| (w, st.risings.iter().filter(|r| r.3 == w).count())).filter(|x| x.1 > 0).map(|(w, c)| format!("{w} {c}")).collect();
    let led: Vec<&(i64, usize, usize, &str, i64, &str)> = st.rising_leaders.iter().filter(|e| e.2 != NONE).collect();
    let kin = |c: &Character| c.father != NONE || c.mother != NONE || c.spouse != NONE || !c.children.is_empty() || !c.former.is_empty();
    let with_kin = led.iter().filter(|e| st.chars.get(e.2).is_some_and(kin)).count();
    let met = led.iter().filter(|e| st.folk_met.iter().any(|m| m.3 == e.2)).count();
    let by = |g: &str| led.iter().filter(|e| e.3 == g).count();
    let hanged = led.iter().filter(|e| st.chars.get(e.2).is_some_and(|c| c.cause.as_deref().is_some_and(|w| w.starts_with("was hanged")))).count();
    let how = |h: &str| st.rising_leaders.iter().filter(|e| e.5 == h).count();
    let p = st.petitions;
    vec![
        format!("| Peasant risings by cause | most tax revolts; food riots sporadic, and wage protests rare after the plague (Cohn 2006) | {} |",
                if n == 0 { "none".to_string() } else { causes.join(", ") }),
        format!("| Leaders of risings | one of the town's own: an archer back from the wars, a radical priest, a weaver, village officials \"who mainly held some land and goods\" (1381); a rich farmer (Flanders, 1323); a woolcomber (Florence, 1378) | {} of {} led by one of their town's own with kin ({} met as townsfolk), {} with no one at their head; by what moved them: debt {}, standing in the town {}, soldiers home from the wars {}, hedge priests {}, kin put to death by the crown {}, kin fallen in its wars {} |",
                with_kin, st.rising_leaders.len(), met, st.rising_leaders.len() - led.len(), by("debt"), by("standing"), by("war"), by("faith"), by("kin"), by("fallen")),
        format!("| How risings ended | \"punishments were usually meted out to the main leaders\" and \"governments chose rather to negotiate\" (Cohn 2006); 1381: at least 1,500 executed or killed, and no poll tax again | {} crushed ({} leaders hanged), {} won, {} went home, {} still in the field |",
                how("crushed"), hanged, how("won"), how("spent") + how("scattered"), how("")),
        format!("| Petitions short of rising | the villeins of Darnhall petitioned their king, his justiciar, Parliament and the queen for sixty years, refused every time | {} granted relief, {} had their customs and faith confirmed, {} refused |", p[0], p[1], p[2]),
    ]
}

/// Whether a ruler's end was murder: killed by a plotter, a regent, a hired knife or a shinobi, or deposed and not
/// left alive.
fn murdered(cause: &str) -> bool {
    cause.starts_with("was murdered") || cause.starts_with("was killed by a shinobi") || cause == "died in mysterious circumstances" || cause.contains("did not survive it")
}

/// The world's own numbers that have a band: hosts, pestilence, food, clergy, great towns, growth, the courts'
/// marriages and the murder of rulers. They are read off one world as it stands (or over its whole history) and a single world swings widely,
/// so the book prints them with a verdict and the test suite does not hold worlds to them.
/// Hosts' losses to hunger and sickness, % of all their losses (rules 43): more than half, as sickness at Harfleur cost
/// Henry V many times what Agincourt did. The upper bound leaves room for battle.
pub const UNFOUGHT: (f64, f64) = (50.0, 95.0);

pub fn world_bands(st: &State) -> Vec<Band> {
    let towns: Vec<&world::people::Town> = st.towns.iter().filter(|t| t.alive).collect();
    let people = towns.iter().map(|t| t.pop).sum::<f64>().max(1.0);

    // the host a realm could put in the field this year: six tenths of its levy and every regiment it keeps
    let hosts: Vec<(f64, f64)> = (0..st.realms.len()).filter(|&k| st.active(k)).map(|k| {
        let r = &st.realms[k];
        (0.6 * r.levy + r.maa.iter().map(|x| x.1 as f64).sum::<f64>() * world::war::REGIMENT, pop_of(st, k))
    }).filter(|x| x.1 > 0.0).collect();
    let host = 100.0 * hosts.iter().map(|x| x.0).sum::<f64>() / hosts.iter().map(|x| x.1).sum::<f64>().max(1.0);
    let large: Vec<f64> = hosts.iter().filter(|x| x.1 >= 5000.0).map(|x| 100.0 * x.0 / x.1).collect();
    let great: Vec<&world::people::Epidemic> = st.epidemics.iter().filter(|e| e.great && e.at_risk > 0.0).collect();
    let plague = 100.0 * great.iter().map(|e| e.deaths).sum::<f64>() / great.iter().map(|e| e.at_risk).sum::<f64>().max(1.0);
    // the returns of a great pestilence, pooled by which return it was, among the people who had known it: in a town
    // the plague had never reached, a return was its first coming (`Epidemic::fresh`, rules 34)
    let wave = |lo: u32, hi: u32| {
        let w: Vec<&world::people::Epidemic> = st.epidemics.iter().filter(|e| e.wave >= lo && e.wave <= hi && e.at_risk - e.fresh[1] > 0.0).collect();
        (if w.is_empty() { f64::NAN } else { 100.0 * w.iter().map(|e| e.deaths - e.fresh[0]).sum::<f64>() / w.iter().map(|e| e.at_risk - e.fresh[1]).sum::<f64>().max(1.0) }, w.len())
    };
    // the children among the dead of a great pestilence's returns (rules 34), pooled
    let returns: Vec<&world::people::Epidemic> = st.epidemics.iter().filter(|e| e.wave > 0 && e.deaths - e.fresh[0] > 0.0).collect();
    let return_children = (if returns.is_empty() { f64::NAN } else { 100.0 * returns.iter().map(|e| e.young - e.fresh[2]).sum::<f64>() / returns.iter().map(|e| e.deaths - e.fresh[0]).sum::<f64>() }, returns.len());
    let fin = finished_reigns(st);
    // the houses that first held land a century ago or more, and those of them whose last member died within it
    let lines = st.landed_lines(100);
    // people in towns over a line, counting a town's people who do not work the land: a town's record holds its
    // villages too, and historians draw the line on a settlement that is mostly not farming (Malanima 2009, p. 18). A
    // line of 10,000 turns on whether one town has crossed it in a world of a few hundred thousand, so the lower
    // lines historians use for small regions are read beside it (#75 part 4)
    let proper = |t: &world::people::Town| { let all: f64 = t.jobs.iter().sum(); if all > 0.0 { t.pop * (1.0 - t.jobs[0] / all) } else { 0.0 } };
    let urban = |line: f64| 100.0 * towns.iter().map(|t| proper(t)).filter(|&n| n > line).sum::<f64>() / people;
    let growth = match (st.pop_log.first(), st.pop_log.last()) {
        (Some(&a), Some(&z)) if st.pop_log.len() > 1 && a > 0.0 && z > 0.0 => 100.0 * (z / a).ln() / (st.pop_log.len() - 1) as f64,
        _ => f64::NAN,
    };
    // the human courts' marriages (`dynasty::marriages`), the people the record calibrates
    use world::dynasty::{WED_ABROAD, WED_ALLIANCE, WED_HOME, WED_LESSER};
    let w = &st.court_weddings[0];
    let weddings: u64 = [WED_HOME, WED_ALLIANCE, WED_ABROAD, WED_LESSER].iter().map(|&i| w[i]).sum();
    let wed_share = |kinds: &[usize]| if weddings > 0 { 100.0 * kinds.iter().map(|&i| w[i]).sum::<u64>() as f64 / weddings as f64 } else { f64::NAN };
    let b = |key, name, value, lo, hi, sample, need, places| Band { key, name, value, lo, hi, sample, need, places };
    vec![
        b("field_host_pct", "Field hosts the realms can raise, % of all their people", host, 0.3, 0.6, hosts.len(), 1, 2),
        b("largest_host_pct", "Largest such host among realms of 5,000 or more, % of its people", large.iter().copied().fold(f64::NAN, f64::max), 0.3, 1.0, large.len(), 1, 2),
        b("pestilence_deaths_pct", "Great pestilence: deaths, % of the people in the towns it reached", if great.is_empty() { f64::NAN } else { plague }, 35.0, 55.0, great.len(), 1, 1),
        b("first_return_deaths_pct", "Its first return: deaths, % of the people reached who had known it", wave(1, 1).0, 10.0, 20.0, wave(1, 1).1, 1, 1),
        b("second_return_deaths_pct", "Its second return: deaths, % of the people reached who had known it", wave(2, 2).0, 10.0, 15.0, wave(2, 2).1, 1, 1),
        b("later_return_deaths_pct", "Its later returns: deaths, % of the people reached who had known it", wave(3, u32::MAX).0, LATER_RETURNS.0, LATER_RETURNS.1, wave(3, u32::MAX).1, 1, 1),
        b("return_children_pct", "Its returns: children among the dead who had known it, %", return_children.0, RETURN_CHILDREN.0, RETURN_CHILDREN.1, return_children.1, 1, 1),
        b("food_per_head", "Food grown per head (after seed, beasts and losses), in years of need", towns.iter().map(|t| t.food_prod).sum::<f64>() / people, 0.9, 1.05, towns.len(), 30, 2),
        b("non_grain_food_pct", "Food that is not grain (fish, meat and milk), % of the food the towns made and the salted fish they bought", non_grain(st), 10.0, 25.0, towns.len(), 30, 1),

        b("clergy_pct", "Clergy, % of the people", 100.0 * towns.iter().map(|t| t.jobs[4]).sum::<f64>() / people, 1.2, 1.5, towns.len(), 30, 2),
        b("urban_2k_pct", "People in towns of over 2,000 (those not working the land), %", urban(2000.0), URBAN_2K.0, URBAN_2K.1, towns.len(), 30, 1),
        b("urban_5k_pct", "People in towns of over 5,000 (those not working the land), %", urban(5000.0), URBAN_5K.0, URBAN_5K.1, towns.len(), 30, 1),
        // judged only in a world of a million people or more, where more than one town can stand past the line
        b("urban_pct", "People in towns of over 10,000 (those not working the land), %", urban(10000.0), 3.0, 6.0, (people / 1000.0) as usize, 1000, 1),
        b("growth_pct", "Growth of the world's people, % a year since the first year", growth, 0.3, 0.7, st.pop_log.len(), 100, 2),
        // the human courts' marriages (`dynasty::marriages`, #75 part 2): made into another realm, and to a spouse made up
        // for the match (a child of the realm's townsfolk, the last resort)
        b("marriages_between_realms_pct", "Human court marriages made with a house of another realm, % of them", wed_share(&[WED_ALLIANCE, WED_ABROAD]),
          BETWEEN_REALMS.0, BETWEEN_REALMS.1, weddings as usize, 100, 1),
        b("spouses_made_up_pct", "Human court marriages to a spouse made up for the match (a townsfolk child), % of them", wed_share(&[WED_LESSER]),
          MADE_UP.0, MADE_UP.1, weddings as usize, 100, 1),
        b("landed_lines_ended_pct", "Houses of land that died out within a century of first holding it, %", if lines.0 > 0 { 100.0 * lines.1 as f64 / lines.0 as f64 } else { f64::NAN },
          LINES_ENDED.0, LINES_ENDED.1, lines.0, 30, 1),
        // the risings over the world's life, against the record's rate for a world of this size (Cohn's count, scaled:
        // the events table gives the reference); judged on a century at least
        b("risings_per_century", "Peasant risings, per century", if st.year > 0 { 100.0 * (st.risings.len() as f64 + st.forgotten.of("risings") as f64) / st.year as f64 } else { f64::NAN },
          RISINGS.0, RISINGS.1, st.year.max(0) as usize, 100, 1),
        // what the hosts lost away from battle (rules 43): Harfleur's sickness (up to 5,000 dead and 1,330 sent home in
        // five weeks) against Agincourt's 100 to 250 English dead; `research/2026-12-09-armies-and-wars/`
        b("host_losses_unfought_pct", "Hosts' losses to hunger and sickness, % of all they lost (in battle, to hunger and to sickness)", {
            let all: f64 = st.host_losses.iter().sum();
            if all > 0.0 { 100.0 * (all - st.host_losses[world::hosts::BATTLE]) / all } else { f64::NAN }
        }, UNFOUGHT.0, UNFOUGHT.1, st.host_losses.iter().sum::<f64>() as usize, 100, 1),
    ].into_iter().chain((0..4).map(|p| {
        // each people's rulers against their own band: the human band, scaled by lifespan as the demography is
        let (years, _, killed, _) = fin[p];
        let scaled = |x: f64| (x * LIFESPAN[0] / LIFESPAN[p] * 100.0).round() / 100.0;
        b(MURDER_KEYS[p], MURDER_NAMES[p], if years > 0 { 100.0 * killed as f64 / years as f64 } else { f64::NAN },
          scaled(MURDERS.0), scaled(MURDERS.1), years.max(0) as usize, 300, 2)
    })).chain(std::iter::once({
        let (_, reigns, killed, _) = fin[0];
        b("reigns_murdered_pct", "Finished human reigns that ended in murder, %", if reigns > 0 { 100.0 * killed as f64 / reigns as f64 } else { f64::NAN },
          REIGNS_MURDERED.0, REIGNS_MURDERED.1, reigns, 30, 1)
    })).chain(fraying_bands(st)).chain(upbringing_bands(st)).chain(guild_bands(st)).collect()
}

/// The guilds in the towns (#76 phase 5, rules 40; `research/2026-12-09-guilds/`): the share of the masters of the
/// trades that keep chapters who came in by an apprenticeship served, over the world's life; and the hands of the
/// chapters as a share of the people of the towns that keep them.
fn guild_bands(st: &State) -> Vec<Band> {
    let b = |key, name, value, lo, hi, sample, need, places| Band { key, name, value, lo, hi, sample, need, places };
    let e = st.guild_books.guild_entered;
    let came: u32 = e.iter().sum();
    let mut towns: Vec<usize> = st.chapters.iter().map(|c| c.town).collect();
    towns.sort_unstable();
    towns.dedup();
    let people: f64 = towns.iter().map(|&t| st.towns[t].pop.max(0.0)).sum();
    let hands: f64 = st.chapters.iter().map(|c| st.hands(c.town, c.kind)).sum();
    vec![
        b("masters_apprenticed_pct", "New masters of the guild trades who served an apprenticeship, %", if came > 0 { 100.0 * e[0] as f64 / came as f64 } else { f64::NAN },
          APPRENTICED.0, APPRENTICED.1, came as usize, 30, 1),
        b("guild_hands_pct", "Guild hands (masters, journeymen, apprentices) in the towns that keep chapters, % of their people", if people > 0.0 { 100.0 * hands / people } else { f64::NAN },
          GUILD_HANDS.0, GUILD_HANDS.1, towns.len(), 10, 1),
    ]
}

/// The share of London's new freemen who came in by apprenticeship: 27% in the early fourteenth century, almost 90% by
/// the sixteenth (Lombardi's thesis, summarised at medievalists.net). The world's guilds are young and its named few,
/// so the band is the whole span.
const APPRENTICED: (f64, f64) = (25.0, 90.0);
/// Guild masters of every trade were 5% of the inhabitants of Paris, Florence or Turin, 9-10% of Barcelona, Rouen or
/// Venice, 12-13% of London or Augsburg (Ogilvie 2014, p.173), in towns of 21 guilds (Florence, Fulda) to 72 companies
/// (London). The world keeps chapters of three trades only (smiths, merchants, weavers), counting their journeymen and
/// apprentices with them: the band runs from well under the record's floor to its top (design).
const GUILD_HANDS: (f64, f64) = (2.0, 13.0);

/// How realms hold together and end (#75 part 9): frays per realm-century by people, breakaways still standing after
/// 25 years, and the shares by which realms ended. `research/2026-12-09-fraying-realms/` says where each band comes
/// from and which are design.
fn fraying_bands(st: &State) -> Vec<Band> {
    let year = st.year;
    let mut lived = [0i64; 4];
    let mut frays = [0u32; 4];
    for k in &st.realms {
        lived[k.people.min(3)] += (k.ended.unwrap_or(year) - k.founded_year).max(0);
        frays[k.people.min(3)] += k.frays;
    }
    let b = |key, name, value, lo, hi, sample, need, places| Band { key, name, value, lo, hi, sample, need, places };
    let mut v: Vec<Band> = (0..4).map(|p| {
        let (lo, hi) = if p == 3 { ORC_FRAYS } else { let s = LIFESPAN[0] / LIFESPAN[p]; ((FRAYS.0 * s * 1000.0).round() / 1000.0, (FRAYS.1 * s * 1000.0).round() / 1000.0) };
        // judged only on realm-years enough to expect one fray at the band's floor: a world that holds fewer says nothing
        let need = (100.0 / lo).ceil() as usize;
        b(FRAY_KEYS[p], FRAY_NAMES[p], if lived[p] > 0 { 100.0 * frays[p] as f64 / lived[p] as f64 } else { f64::NAN }, lo, hi, lived[p].max(0) as usize, need, 3)
    }).collect();
    let old: Vec<&world::people::Realm> = st.realms.iter().filter(|k| k.parent != NONE && k.founded_year <= year - 25).collect();
    let stood = old.iter().filter(|k| k.ended.unwrap_or(year) - k.founded_year >= 25).count();
    v.push(b("breakaways_25_pct", "Breakaway realms standing after 25 years, % of those 25 years old", if old.is_empty() { f64::NAN } else { 100.0 * stood as f64 / old.len() as f64 },
             BREAKAWAY_25.0, BREAKAWAY_25.1, old.len(), 20, 1));
    let ended: Vec<&str> = st.realms.iter().filter(|k| k.extinct && !k.ended_by.is_empty()).map(|k| k.ended_by).collect();
    for &(key, name, kind, lo, hi) in ENDS.iter() {
        let n = ended.iter().filter(|&&e| e == kind).count();
        v.push(b(key, name, if ended.is_empty() { f64::NAN } else { 100.0 * n as f64 / ended.len() as f64 }, lo, hi, ended.len(), 20, 1));
    }
    v
}

/// Frays per realm-century, humans: a fray is a realm losing duchies in a year by overstretch, a won or yielded demand
/// for independence or a release in peace (`Realm::frays`); a partition among heirs is not one. Design on the record:
/// the lasting secessions of the Latin kingdoms (Portugal 1128-43, Scotland 1296-1328, the Swiss from 1291) come to
/// under 0.1 per realm-century, and the top allows short-lived breaks like the Anarchy's. Elves and dwarves are scaled by
/// lifespan, since most moments of weakness are successions, as the murder band is.
const FRAYS: (f64, f64) = (0.03, 0.3);
/// The same for orcs, design on the steppe: great hordes split 29 to 150 years after their founding, at the khan's
/// death (Fletcher 1986), and the many small warbands have nothing to split.
const ORC_FRAYS: (f64, f64) = (0.3, 1.2);
const FRAY_KEYS: [&str; 4] = ["frays_humans", "frays_elves", "frays_dwarves", "frays_orcs"];
const FRAY_NAMES: [&str; 4] = ["Human realms' frays, per realm-century",
    "Elven realms' frays, per realm-century (band scaled by lifespan)",
    "Dwarven realms' frays, per realm-century (band scaled by lifespan)",
    "Orc realms' frays, per realm-century (the steppe's band)"];
/// Breakaway realms still standing 25 years on, % of those 25 years old: an exponential life of mean 220 years
/// (Arbesman 2011) or median 130 (Taagepera 1997) gives 88-89%, and 15 of 17 steppe successors passed 25 years; short-
/// lived breakaways go unrecorded, so the floor is low.
const BREAKAWAY_25: (f64, f64) = (50.0, 90.0);
/// How realms ended, % of those that did: conquest "much the most frequent" (Davies 2011), about 70% of state deaths
/// violent (Fazal); reunion, partition, union and dying out are design (the Xiongnu and the Golden Horde gathered again,
/// Burgundy divided in 1477, Aragon merged).
const ENDS: [(&str, &str, &str, f64, f64); 5] = [
    ("realms_reunited_pct", "Realms that ended taken back by the realm they broke from, %", "reunion", 5.0, 30.0),
    ("realms_conquered_pct", "Realms that ended by conquest, %", "conquest", 50.0, 85.0),
    ("realms_divided_pct", "Realms that ended divided among several, %", "partition", 3.0, 25.0),
    ("realms_joined_pct", "Realms that ended joined to another (an oath, a confederacy, two crowns), %", "union", 2.0, 20.0),
    ("realms_died_out_pct", "Realms that ended with their towns emptied, %", "dying out", 0.0, 10.0),
];


/// The upbringing the world keeps a record of (#75 part 10): every human it remembers who came of age with an
/// education, by station (`State::station` in the year they came of age), each education counted, and of those born to
/// parents in the world how many were raised in another house; and for every people, how many finished each lifestyle
/// path. Reads the world and draws nothing.
pub struct Upbringing { pub by_station: [[usize; 5]; 4], pub fostered: [(usize, usize); 4], pub nobles: [usize; 5], pub finished: [[usize; 3]; 5] }

pub fn upbringing(st: &State) -> Upbringing {
    let mut u = Upbringing { by_station: [[0; 5]; 4], fostered: [(0, 0); 4], nobles: [0; 5], finished: [[0; 3]; 5] };
    for c in st.chars.iter() {
        let Some((f, _)) = c.education else { continue };
        for (t, tree) in LIFESTYLES[f].iter().enumerate() {
            if c.perk_list.iter().filter(|p| p.0 == tree.0).count() >= 3 { u.finished[f][t] += 1; }
        }
        if c.people != 0 { continue; }
        let station = st.station(c.id, c.born + ADULT[0] as i64);
        u.by_station[station][f] += 1;
        if c.house != NONE { u.nobles[f] += 1; }
        if c.house != NONE && (c.father != NONE || c.mother != NONE) {
            u.fostered[station].0 += 1;
            if c.fostered != NONE { u.fostered[station].1 += 1; }
        }
    }
    u
}

/// The upbringing rows of the calibration book: human nobles raised in intrigue (the record has intrigue learnt at
/// court, not in the nursery; until rules 32 a third of them were raised in it), heirs raised at arms or to rule,
/// younger sons at arms and to learning (the church and the law), daughters to household, estate, letters and piety,
/// the nobles raised in another house, and the floor that every lifestyle path is finished by someone in a world of
/// 300 years. The bands are drawn from the record where it speaks and are design where it does not
/// (`research/2026-12-09-upbringing/`).
fn upbringing_bands(st: &State) -> Vec<Band> {
    let u = upbringing(st);
    let share = |n: usize, of: usize| if of > 0 { 100.0 * n as f64 / of as f64 } else { f64::NAN };
    let row = |s: usize| u.by_station[s].iter().sum::<usize>();
    let nobles: usize = u.nobles.iter().sum();
    let raised: (usize, usize) = u.fostered[..3].iter().fold((0, 0), |a, x| (a.0 + x.0, a.1 + x.1));
    let unseen = u.finished.iter().flatten().filter(|&&n| n == 0).count();
    let b = |key, name, value, lo, hi, sample, need| Band { key, name, value, lo, hi, sample, need, places: 1 };
    vec![
        b("nobles_intrigue_pct", "Human nobles raised in intrigue, %", share(u.nobles[3], nobles), UPBRINGING_BANDS[0].0, UPBRINGING_BANDS[0].1, nobles, 100),
        b("heirs_arms_or_rule_pct", "Human heirs raised at arms or to rule (martial or stewardship), %", share(u.by_station[0][1] + u.by_station[0][2], row(0)),
          UPBRINGING_BANDS[1].0, UPBRINGING_BANDS[1].1, row(0), 100),
        b("younger_sons_arms_pct", "Human younger sons raised at arms, %", share(u.by_station[1][1], row(1)), UPBRINGING_BANDS[2].0, UPBRINGING_BANDS[2].1, row(1), 100),
        b("younger_sons_learning_pct", "Human younger sons raised to learning (the church and the law), %", share(u.by_station[1][4], row(1)),
          UPBRINGING_BANDS[3].0, UPBRINGING_BANDS[3].1, row(1), 100),
        b("daughters_household_pct", "Human daughters raised to household and estate, letters and piety (diplomacy, stewardship or learning), %",
          share(u.by_station[2][0] + u.by_station[2][2] + u.by_station[2][4], row(2)), UPBRINGING_BANDS[4].0, UPBRINGING_BANDS[4].1, row(2), 100),
        b("nobles_fostered_pct", "Human nobles born in the world who were raised in another house, %", share(raised.1, raised.0),
          UPBRINGING_BANDS[5].0, UPBRINGING_BANDS[5].1, raised.0, 100),
        Band { key: "paths_unfinished", name: "Lifestyle paths no one has finished (of 15)", value: unseen as f64, lo: 0.0, hi: 0.0,
               sample: st.year.max(0) as usize, need: 300, places: 0 },
    ]
}

/// The upbringing bands, in the order of `upbringing_bands`, in per cent. Intrigue: at most a tenth (the record shows
/// no child raised in it; design). Heirs at arms or to rule: 50-85 (the page, squire and knight, and the mirrors for
/// princes; design around the record). Younger sons at arms 40-70, and to learning 15-35: the church was the usual
/// living for a younger son (Edward I to the pope, 1282, in Cambridge's "Jobs for the boys?"), and of early-modern
/// gentry sons 13% went to a university and nearly one in ten to the Inns of Court (Wallis and Webb 2009, pp. 14-15),
/// after the church had lost its pull. Daughters to household, estate, letters and piety: 80-100 (Christine de Pizan
/// 1405; design). Fostered: 25-60 (the English about 1500 sent "every one" out from seven or nine, the Italian
/// Relation, pp. 24-25; a lord's household took fewer than that; design).
const UPBRINGING_BANDS: [(f64, f64); 6] = [(0.0, 10.0), (50.0, 85.0), (40.0, 70.0), (15.0, 35.0), (80.0, 100.0), (25.0, 60.0)];
/// A great pestilence's later returns (its third and after), deaths % of the people reached who had known it: Gottfried
/// gives England's plague of 1471 "as much as 10–15 per cent" and that of 1479-80 "as high as 20 per cent" (Black Death in
/// England), while London's of 1375 killed perhaps 1,500 (Sloane). The band was 5-10 before rules 34, from no source.
const LATER_RETURNS: (f64, f64) = (5.0, 20.0);

/// Children among the dead of a great pestilence's returns, %: under 9% of Siena's buried in 1348 were children, 88.5% in
/// 1383 (Cohn 2002); the returns after 1351 fell on "children and young people, especially those who had been born since
/// the last major outbreak" (Gelman 1982). A return the world grows takes most of its dead from the young.
const RETURN_CHILDREN: (f64, f64) = (50.0, 90.0);

/// People in towns of over 2,000, % of all: England about 1290 had 9% (Campbell 2008, EcHR 61(4), table 7), Scotland
/// and Ireland 3%; a line of 2,000 is where a northern settlement is mostly not farming (Malanima 2009, p. 18).
const URBAN_2K: (f64, f64) = (4.0, 15.0);
/// People in towns of over 5,000, % of all: Europe about 9.5% in 1300 (Bairoch, in Malanima 2009, table 1), England
/// and Wales about 6% (Campbell 2008); a Brabant or a northern Italy, at 27-41%, is a core this world is not.
const URBAN_5K: (f64, f64) = (2.0, 10.0);
/// Court marriages made with a house of another realm, %: kings married abroad about two times in three (France,
/// 987-1514) to four in five (England, 1066-1486), a king's children about two in five (Edward III's); a court is mostly
/// children, grandchildren and siblings, and small realms married abroad the more (`research/2026-12-09-marriage-market/`).
const BETWEEN_REALMS: (f64, f64) = (30.0, 70.0);
/// Court marriages to a spouse made up for the match, %: a royal match beneath the nobility is the rare case the record
/// remembers (one English queen called a commoner in four centuries), so the world's last resort is kept as rare.
const MADE_UP: (f64, f64) = (0.0, 5.0);
/// Houses of land that died out within a century of first holding it, %: of the 215 noble lineages of thirteenth-century
/// Forez, 30.7% were gone before 1300, 53.6% of those left in 1300-1400 and 55% in 1400-1500 (Perroy 1962, "the
/// nobility loses half its members within any given century"); about a quarter of English noble families failed in the
/// male line each generation (McFarlane 1973). A house here also goes on through a daughter when hers is the greater
/// house, as a male line's name did not.
const LINES_ENDED: (f64, f64) = (30.0, 60.0);
/// Finished human reigns that ended in murder, %: 14-15% of European monarchs 600-1800 (Eisner 2011; 2014, p. 36),
/// 12% clear assassinations and more with the doubtful deaths (Keywood and Baten 2017), 21.8% in 600-1200 (Bagge 2019).
const REIGNS_MURDERED: (f64, f64) = (10.0, 22.0);

/// Peasant risings per century: Cohn counts 1,112 revolts in Flanders, France and Italy in 1200-1425, about five a year
/// among some tens of millions, two to five a century in a world of this one's people (research/2026-12-09-risings).
const RISINGS: (f64, f64) = (2.0, 5.0);

/// Rulers murdered per 100 years of finished reigns, for humans: about one a year in a hundred (Eisner 2011, European
/// monarchs 600-1800). The other peoples' bands are this, scaled by their lifespan (`LIFESPAN`).
const MURDERS: (f64, f64) = (0.5, 1.5);
const MURDER_KEYS: [&str; 4] = ["rulers_murdered_humans", "rulers_murdered_elves", "rulers_murdered_dwarves", "rulers_murdered_orcs"];
const MURDER_NAMES: [&str; 4] = ["Human rulers murdered, per 100 years of finished reigns",
    "Elven rulers murdered, per 100 years of finished reigns (band scaled by lifespan)",
    "Dwarven rulers murdered, per 100 years of finished reigns (band scaled by lifespan)",
    "Orc rulers murdered, per 100 years of finished reigns (band scaled by lifespan)"];

/// Each people's finished reigns, from the realms' own records (`Reign::how`): (years reigned, reigns, murdered,
/// of those by a hired knife). A reign still running is left out, so a living ruler a century on the throne does not
/// thin the rate that the others, whose reigns ended, actually faced (#75 part 1).
pub fn finished_reigns(st: &State) -> [(i64, usize, usize, usize); 4] {
    let mut fin = [(0i64, 0usize, 0usize, 0usize); 4];
    for k in st.realms.iter() {
        for r in k.reigns.iter() {
            let (Some(end), Some(how)) = (r.end, r.how.as_deref()) else { continue };
            let f = &mut fin[k.people.min(3)];
            f.0 += end - r.start;
            f.1 += 1;
            if murdered(how) {
                f.2 += 1;
                if how.contains("Quiet Hand") { f.3 += 1; }
            }
        }
    }
    fin
}

/// The share of the world's food that is not grain (rules 30), in per cent: the fish and the meat and milk the towns made
/// for their own tables, and the salted fish they bought and ate, against all their food and that fish.
pub fn non_grain(st: &State) -> f64 {
    use world::goods::FISH;
    let made: [f64; 3] = std::array::from_fn(|k| st.towns.iter().filter(|t| t.alive).map(|t| t.made[k]).sum());
    let bought = st.trade.used.0[FISH];
    let all = made.iter().sum::<f64>() + bought;
    if all > 0.0 { 100.0 * (made[1] + made[2] + bought) / all } else { f64::NAN }
}

fn calibration(st: &State) -> Vec<String> {
    let year = st.year;
    let per_century = |n: usize| if year > 0 { n as f64 * 100.0 / year as f64 } else { 0.0 };
    let towns: Vec<&world::people::Town> = st.towns.iter().filter(|t| t.alive).collect();
    let mut l: Vec<String> = vec!["# Calibration".into(), "".into(),
        "The rates below were set from commonly cited figures for medieval Europe (approximate, and varying a".into(),
        "great deal by place and century). Humans are calibrated directly; the other peoples are scaled by their".into(),
        "lifespan. The first rows are measured on the human notables born to parents in the world after year 50 and at".into(),
        "least 80 years ago (so their lives are complete or nearly): an elite sample, as the records it is set against".into(),
        "mostly are. Counted events are also given per century of this world.".into(), "".into(),
        "| Measure | Band (medieval Europe, approximate) | This run | Verdict |".into(), "|---|---|---|---|".into()];
    for b in calibration_bands(st) {
        l.push(format!("| {} | {}-{} | {} (of {}) | {} |", b.name, b.lo, b.hi, b.shown(), b.sample, b.verdict()));
    }
    l.extend(["".into(), "The next rows are read off the whole world: as it stands this year, or over all its years.".into(), "".into(),
        "| Measure | Band (medieval Europe, approximate) | This run | Verdict |".into(), "|---|---|---|---|".into()]);
    for b in world_bands(st) {
        l.push(format!("| {} | {}-{} | {} (of {}) | {} |", b.name, b.lo, b.hi, b.shown(), b.sample, b.verdict()));
    }
    l.extend(["".into(), "| Event | Reference | This run (per century) |".into(), "|---|---|---|".into()]);
    let great: Vec<&world::people::Epidemic> = st.epidemics.iter().filter(|e| e.great).collect();
    l.push(format!("| Great pandemics (Black Death scale) | about one in 500-800 years in a region (Justinian's plague, the Black Death); 30-60% mortality where it reaches | {} ({:.2}); {} |", great.len(), per_century(great.len()),
                   if great.is_empty() { "none".to_string() } else { great.iter().take(4).map(|e| format!("{} ({}, {} dead, {} of the people it reached)", e.name, e.start, nf(e.deaths), pct(e.deaths / e.at_risk.max(1.0)))).collect::<Vec<_>>().join(", ") }));
    let returns: Vec<&world::people::Epidemic> = st.epidemics.iter().filter(|e| e.wave > 0).collect();
    l.push(format!("| Returns of a great pestilence | every 6-13 years for a century and a half (England after 1348: 1361, 1369, 1375 and on) | {} ({:.1}){} |", returns.len(), per_century(returns.len()),
                   if returns.is_empty() { String::new() } else { format!("; in the years {}", returns.iter().take(16).map(|e| e.start.to_string()).collect::<Vec<_>>().join(", ")) }));
    let small = st.epidemics.len() - great.len() - returns.len();
    let kinds = world::disease::KINDS.iter().map(|k| format!("{} {}", k.name, st.epidemics.iter().filter(|e| !e.great && e.wave == 0 && e.kind == k.name).count())).collect::<Vec<_>>();
    l.push(format!("| Small epidemics | local outbreaks every few years somewhere: plague, the flux in camps and sieges, the pox in children, the sweating sickness in summer | {small} ({:.1}): {} |",
                   per_century(small), kinds.join(", ")));
    let blamed: usize = st.epidemics.iter().map(|e| e.blamed.len()).sum();
    l.push(format!("| Towns that blamed a faith for a sickness | by 1351, 350 massacres of Jews in the Empire (Strasbourg, 14 February 1349: about two thousand) | {blamed} ({:.1}) |", per_century(blamed)));
    let held: u32 = st.epidemics.iter().map(|e| e.held).sum();
    l.push(format!("| Towns keeping quarantine, and the passages it held off | Ragusa from 1377 (thirty days), Venice's forty days from 1448 | {} towns now; {held} passages held off |",
                   towns.iter().filter(|t| t.quarantine > 0).count()));
    l.push(format!("| Laws binding labourers to the old wages | England's Ordinance of 1349 and Statute of 1351 (the wages of 1346), poorly enforced; farm wages doubled between 1350 and 1450 | {} ({:.1}); {} standing now |",
                   st.labour_laws.len(), per_century(st.labour_laws.len()), st.realms.iter().filter(|k| !k.extinct && k.labour_law > 0).count()));
    l.push(format!("| Famines (killing over 1,000) | great famines a few per century (1315-17 across northern Europe) | {} ({:.1}) |", st.famines.len(), per_century(st.famines.len())));
    l.push(format!("| Murrains | a few a century in a region (sheep murrains 1201, 1225, 1258; the scab of 1279-80 took 47% of the demesne flocks; the cattle plague of 1319-20 about 62% of the cattle) | {} ({:.1}) |",
                   st.murrains.len(), per_century(st.murrains.len())));
    {
        use world::goods::{CLOTH, WOOL};
        let t = &st.trade;
        l.push(format!("| Wool and cloth this year | the largest trade of medieval Europe: England sold 25,000 to 45,000 sacks of wool a year abroad, then 10,000 to 60,000 cloths (1280-1450) | {} sacks of wool shorn for the market, {} sold between towns; {} broadcloths woven, {} sold between towns |",
                       nf(t.made.0[WOOL]), nf(t.moved.0[WOOL]), nf(t.made.0[CLOTH]), nf(t.moved.0[CLOTH])));
    }
    l.push(format!("| Peasant risings | hundreds per century across Europe (Cohn counts 1,112 in Flanders, France and Italy, 1200-1425); at that rate a world this size, two to five | {} ({:.1}) |", st.risings.len(), per_century(st.risings.len())));
    l.extend(rising_rows(st));
    let hired: usize = finished_reigns(st).iter().map(|f| f.3).sum();
    l.push(format!("| Rulers killed by hired knives (the Quiet Hand's contracts), counted among the murders above | a small part of regicide: most murdered rulers fell to their own kin and court | {hired} ({:.1}) |", per_century(hired)));
    l.push(format!("| Bankrupt crowns | a handful per century (Edward III's default in the 1340s broke the Bardi and Peruzzi) | {} ({:.1}) |", st.bankruptcies.len(), per_century(st.bankruptcies.len())));
    // hosts and wars (rules 43)
    {
        use world::hosts::*;
        let c = &st.war_counts;
        let held = st.captives.iter().filter(|x| x.until == 0).count();
        l.push(format!("| Nobles taken in war | ransom the custom of the age: John II (Poitiers, 1356; 3 million écus), du Guesclin (Auray, 1364; Nájera, 1367), Charles of Orléans (Agincourt, 1415; held 25 years) | {} ({:.1}): {} ransomed, {} died in captivity, {held} held now |",
                       c[TAKEN], per_century(c[TAKEN] as usize), c[RANSOMED], c[DIED_CAPTIVE]));
        l.push(format!("| Hostages given for a truce | Brétigny (1360): two of John II's sons, nobles and burgesses of nineteen towns | {} ({:.1}) |", c[HOSTAGES], per_century(c[HOSTAGES] as usize)));
        let ended = |o: &str| st.war_book.iter().filter(|w| w.outcome == o).count();
        l.push(format!("| Wars ended, by how | most medieval wars ended in truces when both sides were spent (Calais, 1347) or on terms (Brétigny, 1360) | won by the attacker {}, by the defender {}, a white peace {}; {} ended when a side was worn out, {} sealed by a marriage |",
                       ended("attacker"), ended("defender"), ended("white"), c[EXHAUSTED], c[PEACE_MARRIAGES]));
        l.push(format!("| Truces broken | rare, and ruinous to the breaker (Fougères, 1449: Normandy lost, the English government brought down) | {} ({:.1}) |", c[TRUCES_BROKEN], per_century(c[TRUCES_BROKEN] as usize)));
        l.push(format!("| Allies who answered a call | kin and allies by marriage came to each other's wars | {} ({:.1}) |", c[ALLIES], per_century(c[ALLIES] as usize)));
        l.push(format!("| Raids (the chevauchée) | most campaigning was raiding: 500 villages burned in the Black Prince's raid of 1355 | {} ({:.1}) |", c[RAIDS], per_century(c[RAIDS] as usize)));
        l.push(format!("| Unpaid soldiers | the Army of Flanders mutinied at least 45 times in 1572-1607; the free companies lived by plunder after 1360 | {} regiments deserted, {} mutinies; {} men hired from the free companies |",
                       c[DESERTED], c[MUTINIES], c[HIRED]));
    }
    l.push(format!("| Forced loans (seizing merchants' gold) | common in crises (Edward III's wool seizures, Philip IV's levies on the Lombards) | {} ({:.1}) |", st.stats_forced.len(), per_century(st.stats_forced.len())));
    // the realms' economy by class, from the towns
    let ks: Vec<usize> = (0..st.realms.len()).filter(|&k| !st.realms[k].extinct).collect();
    if !ks.is_empty() {
        let mut pop = 0.0;
        let mut poor = 0.0;
        let mut people = [0.0f64; 3];
        let mut top = 0.0;
        for &k in &ks {
            let ts = alive_towns(st, k);
            let kp: f64 = ts.iter().map(|&t| st.towns[t].pop).sum();
            let communal = matches!(st.realms[k].gov, "tribal" | "clan");
            let mut assets = [0.0f64; 3];
            for &t in &ts {
                let tt = &st.towns[t];
                for ci in 0..3 {
                    let (pp, _, pv) = tt.cls[ci];
                    people[ci] += pp;
                    poor += pp * pv;
                    let land = tt.land_value * [if communal { 0.5 } else { 0.0 }, 0.15, if communal { 0.35 } else { 0.85 }][ci];
                    let house = tt.housing.unwrap_or(0.0) * 0.02 * [0.3, 0.35, 0.35][ci];
                    let coin = tt.coin.unwrap_or(0.0) * [0.10, 0.35, 0.55][ci];
                    assets[ci] += land + house + tt.stock[ci] + coin;
                }
            }
            top += assets[2] / assets.iter().sum::<f64>().max(1e-9) * kp;
            pop += kp;
        }
        let pop = pop.max(1.0);
        let tp = towns.iter().map(|t| t.pop).sum::<f64>().max(1.0);
        let packed = towns.iter().filter(|t| t.crowded > 0.1).map(|t| t.pop).sum::<f64>() / tp;
        l.extend(["".into(), "| Economy | Reference | This run |".into(), "|---|---|---|".into()]);
        l.push(format!("| Townsfolk in overcrowded housing | common in growing towns | {} |", pct(packed)));
        l.push(format!("| Poor (below subsistence) | about 30-50% near or below the line in hard times | {} now |", pct(poor / pop)));
        l.push(format!("| Classes (lower / middle / upper) | about 80 / 15 / 5 | {} / {} / {} |", pct(people[0] / pop), pct(people[1] / pop), pct(people[2] / pop)));
        l.push(format!("| Wealth held by the upper class | the richest 5-10% held about 50-70% | {} (mostly the land split the world assumes: an input, not a finding) |", pct(top / pop)));
    }
    // the upbringing of the human notables, by station, and the lifestyle paths finished (#75 part 10)
    let u = upbringing(st);
    l.extend(["".into(), "| Upbringing of the humans remembered, by station when they came of age | Heirs | Younger sons | Daughters | Of no house |".into(), "|---|---|---|---|---|".into()]);
    for (f, name) in ["Diplomacy", "Martial", "Stewardship", "Intrigue", "Learning"].iter().enumerate() {
        let cell = |s: usize| { let n: usize = u.by_station[s].iter().sum(); if n > 0 { format!("{:.0}%", 100.0 * u.by_station[s][f] as f64 / n as f64) } else { "-".into() } };
        l.push(format!("| {name} | {} | {} | {} | {} |", cell(0), cell(1), cell(2), cell(3)));
    }
    let fost = |s: usize| { let (n, k) = u.fostered[s]; if n > 0 { format!("{:.0}%", 100.0 * k as f64 / n as f64) } else { "-".into() } };
    l.push(format!("| Raised in another house (of a house, born to parents in the world) | {} | {} | {} | - |", fost(0), fost(1), fost(2)));
    l.push(format!("| Educated | {} | {} | {} | {} |", u.by_station[0].iter().sum::<usize>(), u.by_station[1].iter().sum::<usize>(), u.by_station[2].iter().sum::<usize>(), u.by_station[3].iter().sum::<usize>()));
    l.extend(["".into(), "| Lifestyle | People who finished each path, every people |".into(), "|---|---|".into()]);
    for (f, name) in ["Diplomacy", "Martial", "Stewardship", "Intrigue", "Learning"].iter().enumerate() {
        l.push(format!("| {name} | {} |", LIFESTYLES[f].iter().enumerate().map(|(t, tree)| format!("{} {}", tree.0, u.finished[f][t])).collect::<Vec<_>>().join(", ")));
    }
    l.extend(houses_and_land(st));
    l.extend(claims_and_duchies(st));
    l.extend(["".into(), "## The parameters".into(), "".into(),
        "- Crude birth and death rates (humans): 40 and 35 per thousand a year at their base; births run from three tenths of that on 0.7 of need to 1.4 times it just above need, by what is eaten (the harvest and the granary), and deaths rise three per cent for each per cent of need missing, to 1.6 times.".into(),
        "- The land: a town reaps at most 1.15 times its need (a harvest needs hands; the rest lies fallow), so food grown per head follows the people, not the acres.".into(),
        "- Child mortality: 27% in the first year, 4.5% a year to five, 1.1% a year to fifteen.".into(),
        "- Adult mortality: 0.8% a year plus 0.4% growing about 8.5% a year past thirty (doubling every eight years).".into(),
        "- Marital fertility: 50% a year for a married woman, halving in her last fertile years and falling 8% with each child, by any husband.".into(),
        "- Remarriage: a widower may wed again from the year after the death, as readily as one never wed to 44 and less to nought at 60; a widow after a year's mourning, at 60% of those odds to 30, less to nought at 44, and a fifth less for each child she is still raising. A reigning widow or widower with no child weds as readily as one never wed.".into(),
        "- Court marriages: each of a court free to wed seeks a match nine years in twenty, among the nobles of their own people free to wed and of an age with them (a husband up to 15 years older, a wife up to 5): in their own realm first, then in the realms allied with it, bordering it or of its faith, then in any other at peace with it; outside the fourth degree of kinship, then by dispensation down to the third (never first cousins); a match into another realm's royal family weighs as an alliance, more for a stronger realm and a neighbour. Only when no house has a match does a court wed a child of its realm's townsfolk.".into(),
        "- Childbirth: 1.2% of births kill the mother.".into(),
        "- Harvests: a smooth regional field with 13% spread; an eruption that takes summers away about one year in fifty somewhere.".into(),
        "- Stores: a town's granary holds at most three months of its need and loses 15% of what it holds a year; its merchants carry up to 5% of its need from a full harvest to a lean year; each crown keeps up to a month of its seat's need, sold to the seat in a dear year.".into(),
        "- Famine: a shortfall of up to 15% after the granary is borne; of what is short beyond that, 15% die, and the hungry migrate.".into(),
        "- Settlement: the world begins settled (each seat with its villages, 55,000 to 60,000 people in all); a town sends a fifth of its people out when its land is nearly all worked, to open land at least five cells from any town; the young move to better-supplied towns within 25 cells.".into(),
        "- Seats: a realm's towns send its seat up to 15% of each harvest, and one in a hundred of their people a year while it has bread to give; deaths in a town rise 30% for each 2.7-fold of its size past 2,000 (the urban graveyard).".into(),
        "- Markets: the greatest town of each landmass, once it holds 3,000, buys up to half the grain the other towns there have to spare, as much as it needs, and draws the young from the country about it.".into(),
        "- Sickness: small outbreaks about one year in forty (plague in a port, the flux in a hungry town, the pox in a crowded one, the sweating sickness in a summer), and the flux in about one besieging host in thirty a year; a great pestilence of plague has a 0.4% chance a year from year 150, and once 300 years have passed since the last (nine in ten of those open to it sicken wherever it reaches, and 42-60% of the sick die). A sickness goes between neighbours on a road under 12 cells, and along the roads and sea legs the year's trade used, the busier the readier: the plague and the sweating sickness three towns on a year (the Black Death crossed most of Europe in three), the flux and the pox one.".into(),
        "- Its returns: the same sickness, every 6 to 13 years for a century and a half after its first coming, breaking out among the towns it last struck. Those who lived through the plague or the pox are immune, their share of a town fading as they die and children are born (2.8% a year for humans), so a return falls on those born since it last came.".into(),
        "- Against it: the well-off flee a town where it kills 2% of those open to it (three in five of them spared, the shops shut, and the sickness carried to the near towns); a town that knows the plague and keeps a council may keep quarantine (3% a year), holding off half of what comes to it and a fifth of its own sick; healers save some of the dying of their own town; a town that loses a twentieth may blame a faith not its own.".into(),
        "- After it: rents fall by the share of a town's houses empty beyond a tenth, and the hands' share rises with it, while less of the land's other wealth is taken; a crown of lords that a pestilence struck in the last three years, and whose towns want 15% of their hands, may bind its labourers to the old wages (30% a year), holding back half the fall and souring its hands, until the hands wanted fall under 5%.".into(),
        "- Hosts: a levy of 5-12% of a realm's people by its government (as many as its harvest feeds) and regiments of 300, all counted at one man in thirty, so a field host is about half of one per cent of the people. A crown keeps only the regiments its ordinary revenue (taxes, customs, tribute, royalties, less its buildings' upkeep and its interest) pays year after year; what it cannot pay it owes, and the unpaid desert or, a year unpaid, mutiny. Regiments lost in the field are lost to the realm. Levies serve a season and go home at the harvest unless kept, at a cost to the next harvest; a host carries a season's food, is fed by purveyance at home and forages abroad, and loses men to hunger and to sickness (worse before a town and in winter). Nobles of a beaten host are taken for ransom (a ruler's is two years of the crown's revenue). Wars call allies by marriage and tribute, are scored by battles, sieges, occupation and raids, and end when a side is worn out, on terms: land, gold, a hostage, a marriage, a truce of five to fifteen years.".into(),
        "- Clergy: the church wants 2.2% of the people; with hands short, rather fewer serve.".into(),
        "- Plots: a ruler with plotters at court (the great who are ambitious, hold a grudge or dislike them) faces one roll a year: 1.5% for each point of the most cunning plotter's intrigue over the guard (the spymaster's cunning and a bodyguard), at most 8%, half again with four plotters and twice with nine, at most 12%, slower for the long-lived by their lifespan. The hand that strikes is likeliest the cunning and the driven: a vendetta, a claim of blood, the regency, hatred.".into(),
        "- Technology: four eras (Tribal to Late Medieval), each taking two to four centuries, like 500-1500 in Europe.".into(),
        "- Upbringing: a child's education is drawn at coming of age from their people's custom for their station (a human heir to arms and stewardship, a younger son to arms or the church and the law, a daughter to household, estate, letters and piety), moved by their nature, their gifts, their family's work and office, the household that raised them, and the realm's need. Half of human noble children are sent at seven to be raised in their liege's, a kinsman's or an ally's household, where one will take them. A lifestyle path is chosen by fit and need; a titled human finishes the first in about twenty years, the second in about forty-five, and the long-lived peoples go at the pace they grow up.".into(), "".into(),
        format!("Population now: {} in {} towns, the largest of {}; people have moved from town to town {} times since the beginning, for bread, room or safety.",
                nf(towns.iter().map(|t| t.pop).sum::<f64>()), towns.len(), nf(towns.iter().map(|t| t.pop).fold(0.0, f64::max)), nf(st.migrants)),
        format!("Over its {} years the world has seen {} wars end, {} battles and {} towns taken by siege; {} people of note have lived in it.",
                year, st.war_log.len(), st.battles_fought.len(), st.sieges_won, st.chars.len())]);
    l
}


/// The houses by how they began and their part in the thrones, and how the lordships are held and change hands (#74):
/// what judges whether the great of the world climb or are made up on the spot.
fn houses_and_land(st: &State) -> Vec<String> {
    use world::metrics::{BEGAN_N, BEGAN_NAMES};
    let t = st.house_table();
    let (years, recent) = (t.years.iter().sum::<f64>().max(1.0), t.recent.iter().sum::<f64>().max(1.0));
    let mut l: Vec<String> = vec!["".into(), "## Houses, thrones and land".into(), "".into(),
        "How each house began, read from its record, and its part in the world's thrones: the years its rulers reigned, over the world's whole history and in its last hundred years, and the thrones its people hold now.".into(), "".into(),
        "| How the house began | Houses | Ever ruled | Share of the years on thrones | In the last 100 years | Thrones now |".into(), "|---|---|---|---|---|---|".into()];
    for b in 0..BEGAN_N {
        if t.houses[b] == 0 && t.thrones[b] == 0 { continue; }
        l.push(format!("| {} | {} | {} | {} | {} | {} |", BEGAN_NAMES[b], int(t.houses[b] as i64), t.ruled[b], pct(t.years[b] / years), pct(t.recent[b] / recent), t.thrones[b]));
    }
    let (held, of, housed) = st.lordships_now();
    let r = &st.lordship_routes;
    l.extend(["".into(),
        format!("- Houses founded by heroes: {}, of which {} came to rule; by merchants: {}, of which {} came to rule.", t.heroes.0, t.heroes.1, t.merchants.0, t.merchants.1),
        format!("- Crownings told as a new dynasty: {}; rulers raised up as a nobody out of the ruin of the realm: {}.", st.times_told("**A new dynasty.**"), st.times_told("nobody raised up out of the ruin")),
        format!("- Lordships held now: {held} of the {of} towns that are not a realm's seat ({}); their lords of a house: {}.", pct(held as f64 / of.max(1) as f64), pct(housed as f64 / held.max(1) as f64)),
        format!("- Lordships that changed hands: {} granted for service, {} to heroes knighted for their deeds, {} bought, {} inherited, {} fallen to the crown, {} forfeit for treason, {} taken without cause.",
                r[0], r[1], r[2], r[3], r[4], r[5], r[6])]);
    l
}

/// The claims of the living and the duchies as titles, counted (rules 42, #74 step 3 and #76 phase 1): how the claims
/// came and how strong they are, the duchies' laws, how their holders came by them, and the charters and forgeries.
fn claims_and_duchies(st: &State) -> Vec<String> {
    let c = st.claims_table();
    let all: usize = c.by_how.iter().sum();
    let living = st.living.iter().filter(|&&i| st.chars[i].alive).count();
    vec!["".into(), "## Claims and duchies".into(), "".into(),
        format!("- Claims of the living: {} held by {} claimants ({} of the living), {} of them strong; by blood {}, by marriage {}, by holding {}, by grant {}, forged {}.",
                int(all as i64), int(st.claims.len() as i64), pct(st.claims.len() as f64 / living.max(1) as f64), pct(c.strong as f64 / all.max(1) as f64),
                c.by_how[0], c.by_how[1], c.by_how[2], c.by_how[3], c.by_how[4]),
        format!("- Duchies by law: primogeniture {}, partible {}, seniority {}, elective {}, tanistry {}; women inherit in {} of {}.",
                c.laws[0], c.laws[1], c.laws[2], c.laws[3], c.laws[4], c.women, st.duchies.len()),
        format!("- Duchies' holders through time: {} tenures; of the {} held by vassals, {} came by inheritance ({}).", int(c.tenures as i64), int(c.vassal_tenures as i64),
                int(c.inherited as i64), pct(c.inherited as f64 / c.vassal_tenures.max(1) as f64)),
        format!("- Forged claims brought out: {}; forgeries uncovered: {}. Duchies that came by long holding to another kingdom title: {}. Market charters: {}; duchies with their own courts: {}.",
                st.times_told(world::metrics::FORGED_TOLD), st.times_told(world::metrics::UNCOVERED_TOLD), st.times_told(world::metrics::DRIFT_TOLD),
                st.duchies.values().filter(|d| d.privileges & world::titles::MARKET != 0).count(), st.duchies.values().filter(|d| d.privileges & world::titles::COURTS != 0).count())]
}

// ---------------------------------------------------------------- minds

/// The minds of the world in plain words: what each kind is, what it sees, what each one leans towards and why, and
/// what it has learnt. Every sentence about a mind comes from `State::explain`, so the book, the pages and the
/// Minds tab say the same thing.
pub fn minds_book(st: &State) -> Vec<String> {
    use world::explain::{lean_mark, MindOf, POLICY_WORDS};
    use world::prose::list;
    use world::minds::*;
    let mut l = vec![format!("# Minds, year {}", st.year), String::new(),
        "Three kinds of mind steer choices in this world: the heroes' guilds, the ruling houses and the peoples. Each is a small neural network: it is shown a situation as a handful of numbers, and answers with how much it favours each thing it could do. None of them is scripted, and the same seed always grows the same minds.".into(), String::new(),
        "**Where to follow a mind.** A house's page tells its mind. A realm's page tells what its ruling house sees and leans to this year. A person's page tells why they hold their ambition, and for a living hero what their guild would have them do. The names in this book open those pages.".into(), String::new(),
        "**How to read a leaning.** A house leans towards a thing (a little), favours it (plainly) or strongly favours it, and every question has two sides: a house that does not favour thrift may favour open-handed spending. A reason is found by asking the mind again with one thing it sees put back to the ordinary: what moves its answer most is why.".into(), String::new()];

    // ---- the guilds
    l.push("## The heroes' guilds: which deed a hero is sent to".into());
    l.push(String::new());
    if let Some(e) = st.explain(MindOf::Guild(0)) { l.push(e.what); l.push(String::new()); l.push(e.why.join(" ")); l.push(String::new()); }
    l.push(format!("**What a guild sees** of a hero and their year: {}.", world::heroes::GUILD_INPUTS.join(", ")));
    l.push(String::new());
    for (p, g) in st.hero_guilds.iter().enumerate() {
        let Some(e) = st.explain(MindOf::Guild(p)) else { continue };
        l.push(format!("### The heroes' guild of the {}", PEOPLES[g.people.min(3)]));
        l.push(String::new());
        l.push(format!("- **Reads:** {}", e.sees));
        l.push(format!("- **Would do:** {}", e.leans));
        if let Some(c) = &e.chose { l.push(format!("- **Has done:** {c}")); }
        l.push(format!("- **What it has learnt:** {}", e.learnt.join(" ")));
        if !e.also.is_empty() { l.push(format!("- **What would change its mind:** {}", e.also.join(" "))); }
        l.push(String::new());
    }
    l.push("What each guild's heroes have done, as shares of all the years it has directed:".into());
    l.push(String::new());
    l.push(format!("| Guild | Hero-years | Heroes | Deaths | {} |", world::heroes::DEEDS.join(" | ")));
    l.push(format!("|---|---|---|---|{}", "---|".repeat(world::heroes::DEED_N)));
    for g in &st.hero_guilds {
        let total: u32 = g.acts.iter().sum();
        let acts: Vec<String> = g.acts.iter().map(|&a| if total == 0 { "-".to_string() } else { pct(a as f64 / total as f64) }).collect();
        l.push(format!("| {} | {} | {} | {} | {} |", PEOPLES[g.people.min(3)], total, g.heroes_total, g.deaths_total, acts.join(" | ")));
    }
    l.push(String::new());

    // ---- the houses
    l.push("## The ruling houses: how a realm is ruled".into());
    l.push(String::new());
    let ruled: Vec<(usize, usize)> = st.realms.iter().enumerate().filter(|(_, r)| !r.extinct && r.ruler != NONE)
        .map(|(k, r)| (st.chars[r.ruler].house, k)).filter(|&(h, _)| st.houses.get(h).is_some_and(|x| x.mind.is_some())).collect();
    let mut ruling: Vec<usize> = vec![];
    for &(h, _) in &ruled { if !ruling.contains(&h) { ruling.push(h); } }
    if let Some(e) = ruling.first().and_then(|&h| st.explain(MindOf::House(h))) {
        l.push(e.what);
        l.push(String::new());
        l.push(e.why.join(" "));
        l.push(String::new());
    }
    l.push(format!("**What a house sees** of its realm and its ruler: {}. A doctrine is the house's leaning in a settled year (some poverty, no debt, at peace, a middling ruler); in a hard year the same mind may lean another way.", POLICY_INPUTS.join(", ")));
    l.push(String::new());
    l.push(format!("**The six questions**, and the two sides of each: {}.", POLICY_WORDS.iter().map(|w| format!("{} or {}", w.0, w.1)).collect::<Vec<_>>().join("; ")));
    l.push(String::new());
    if ruling.is_empty() {
        l.push("_No ruling house has a mind yet._".into());
        l.push(String::new());
    } else {
        l.push("The doctrines side by side. `+`, `++` and `+++` are a lean, a preference and a strong one for the first side of the question; `-`, `--` and `---` the same for the second; `.` is no lean.".into());
        l.push(String::new());
        l.push(format!("| House | Rules | {} |", POLICY.join(" | ")));
        l.push(format!("|---|---|{}", "---|".repeat(POLICY_N)));
        for &h in &ruling {
            let Some(m) = st.houses[h].mind.as_ref() else { continue };
            let realms: Vec<String> = ruled.iter().filter(|x| x.0 == h).map(|x| st.realms[x.1].name.clone()).collect();
            l.push(format!("| {} | {} | {} |", st.houses[h].name, realms.join(", "), m.doctrine().iter().map(|&x| lean_mark(x)).collect::<Vec<_>>().join(" | ")));
        }
        l.push(String::new());
    }
    for &h in &ruling {
        let Some(e) = st.explain(MindOf::House(h)) else { continue };
        let realms: Vec<usize> = ruled.iter().filter(|x| x.0 == h).map(|x| x.1).collect();
        l.push(format!("### {}, ruling {}", cap(&st.houses[h].name), list(&realms.iter().map(|&k| st.realms[k].name.clone()).collect::<Vec<_>>())));
        l.push(String::new());
        l.push(format!("- **Believes:** {}", e.leans));
        if !e.effects().is_empty() { l.push(format!("- **Which means:** {}.", e.effects().join("; "))); }
        l.push(format!("- **How it has changed:** {}", e.learnt.join(" ")));
        l.push(format!("- **Besides:** {}", e.also.join(" ")));
        for &k in &realms {
            let Some(y) = st.explain(MindOf::Realm(k)) else { continue };
            l.push(format!("- **In {} this year it sees:** {} {} {}", st.realms[k].name, y.sees, y.leans, y.why.join(" ")));
        }
        l.push(String::new());
    }
    let minds: Vec<&HouseMind> = st.houses.iter().filter_map(|h| h.mind.as_deref()).collect();
    if !minds.is_empty() {
        let deep = minds.iter().map(|m| m.generation).max().unwrap_or(0);
        let born = minds.iter().filter(|m| m.lineage != NONE).count();
        let mut mean = [0.0; POLICY_N];
        for m in &minds { let d = m.doctrine(); for i in 0..POLICY_N { mean[i] += d[i] / minds.len() as f64; } }
        let together: Vec<String> = (0..POLICY_N).filter(|&p| mean[p].abs() >= world::explain::LEAN_SLIGHT).map(|p| world::explain::policy_words(p, mean[p])).collect();
        l.push(format!("**All the houses.** {} houses have a mind, and {} of them took it from another house. The longest line of minds has been changed {} times. Taken together, {}", minds.len(), born, deep,
                       if together.is_empty() { "they lean no way at all: for every house that favours a thing, another favours its opposite.".to_string() } else { format!("the average house {}.", list(&together)) }));
        l.push(String::new());
        // houses that hold no throne today still carry their mind, and may rule again
        let mut others: Vec<usize> = st.houses.ids().filter(|&h| st.houses[h].mind.is_some() && !ruling.contains(&h)).collect();
        others.sort_by(|&a, &b| st.houses[b].prestige.total_cmp(&st.houses[a].prestige).then(a.cmp(&b)));
        if !others.is_empty() {
            l.push(format!("**Houses off the throne** keep their minds, and each is told in full on its own page. The {} of most standing:", others.len().min(OFF_THRONE_MOST)));
            l.push(String::new());
            for &h in others.iter().take(OFF_THRONE_MOST) { if let Some(e) = st.explain(MindOf::House(h)) { l.push(format!("- {}", e.summary)); } }
            if others.len() > OFF_THRONE_MOST { l.push(format!("- ... and {} more.", others.len() - OFF_THRONE_MOST)); }
            l.push(String::new());
        }
    }

    l.push("## Doctrines that turned".into());
    l.push(String::new());
    l.push("A doctrine that swings from one side of a question to the other between two reigns is told in the chronicle, for war, thrift and relief of the poor.".into());
    l.push(String::new());
    if st.doctrine_turns.is_empty() { l.push("_None yet._".into()); }
    for (y, h, k, what) in st.doctrine_turns.iter().rev().take(40) {
        l.push(format!("- Year {y}: {} of {} turned {what}.", st.houses[*h].name, st.realms[*k].name));
    }
    l.push(String::new());

    // ---- the peoples
    l.push("## The peoples: what the young set their hearts on".into());
    l.push(String::new());
    if let Some(e) = st.explain(MindOf::People(0)) { l.push(e.what); l.push(String::new()); l.push(e.why.join(" ")); l.push(String::new()); }
    l.push(format!("**What a people sees** of a youth, each thing true of them or not: {}.", AMBITION_FEATURES.join(", ")));
    l.push(String::new());
    let names = world::explain::AMBITION_WORDS;
    for (p, m) in st.ambition_minds.iter().enumerate() {
        let Some(e) = st.explain(MindOf::People(p)) else { continue };
        l.push(format!("### {}", PEOPLES[p.min(3)]));
        l.push(String::new());
        l.push(format!("- **Draws its young to:** {}", e.leans));
        if let Some(c) = &e.chose { l.push(format!("- **They chose:** {c}")); }
        l.push(format!("- **What it has learnt:** {}", e.learnt.join(" ")));
        l.push(String::new());
        l.push("| Ambition | Chosen | Reached | Not reached | Reached of those judged |".into());
        l.push("|---|---|---|---|---|".into());
        for i in 0..AMBITION_N {
            let judged = m.met[i] + m.unmet[i];
            let rate = if judged > 0 { format!("{:.0}%", 100.0 * m.met[i] as f64 / judged as f64) } else { "-".into() };
            l.push(format!("| {} | {} | {} | {} | {rate} |", names[i], m.chosen[i], m.met[i], m.unmet[i]));
        }
        l.push(String::new());
    }
    l
}

/// How many houses that hold no throne the minds book names before it counts the rest.
const OFF_THRONE_MOST: usize = 12;

// ---------------------------------------------------------------- library of composed works

fn library_book(st: &State) -> Vec<String> {
    let mut l = vec!["# The Library".into(), String::new(), "Books and treatises whose full text has been composed by their authors.".into(), String::new()];
    let mut any = false;
    for w in st.works.ids() {
        let work = &st.works[w];
        if work.content.is_empty() { continue; }
        any = true;
        let maker = if st.chars.has(work.maker) { st.chars[work.maker].name.clone() } else { "an unknown author".into() };
        l.push(format!("## {}", work.title));
        l.push(String::new());
        l.push(format!("*{} by {maker}, year {}. Quality: {:.0}.*", cap(work.kind), work.year, work.quality));
        l.push(String::new());
        l.push(work.content.clone());
        l.push(String::new());
        l.push("---".into());
        l.push(String::new());
    }
    if !any { l.push("No works have been composed yet.".into()); }
    l
}

fn write_library_json(st: &State, dir: &Path) -> std::io::Result<()> {
    let mut books: Vec<serde_json::Value> = Vec::new();
    for w in st.works.ids() {
        let work = &st.works[w];
        if work.content.is_empty() { continue; }
        let maker = if st.chars.has(work.maker) { st.chars[work.maker].name.clone() } else { String::new() };
        books.push(serde_json::json!({
            "title": work.title,
            "kind": work.kind,
            "author": maker,
            "year": work.year,
            "subject": work.subject,
            "quality": work.quality,
            "field": work.field,
            "content": work.content,
        }));
    }
    if !books.is_empty() {
        let json = serde_json::to_string_pretty(&serde_json::json!({"books": books}))?;
        crate::files::write(&dir.join("library.json"), json)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A world founded under settings or on a land of its own says so in its summary, under its seed and its size; a
    /// plain world's summary is, line for line, what it always was.
    #[test]
    fn a_summary_names_what_its_world_was_founded_with() {
        let (s, i) = world::engine::seed_state(3);
        let mut st = State::new_world(96, 54, s, i);
        st.run_years(3);
        let plain = summary(&st, 3, &[]);
        assert!(plain[2].starts_with("Seed 3, a 96 by 54 world.") && plain[4] == "## The realms", "{:?}", &plain[..6]);
        assert!(!plain.iter().any(|l| l.contains("Founded with")));
        let told = summary(&st, 3, &["Land (share of the map): 45%".to_string(), "a land of its own (terrain.png)".to_string()]);
        assert_eq!(told[4], "Founded with: Land (share of the map): 45%; a land of its own (terrain.png).");
        assert_eq!((told[5].as_str(), told[6].as_str()), ("", "## The realms"));
        let mut rest = told.clone();
        rest.drain(4..6);
        assert_eq!(rest, plain, "the line and the blank after it are all that is added");
    }

    /// Worlds grown for 300 years must keep the demography the calibration table promises. One world's sample is a
    /// few hundred notables and a single seed swings by more than a band's width, so the seeds are pooled, each
    /// weighted by its sample, before the band is applied.
    #[test]
    fn worlds_stay_inside_the_calibration_bands() {
        // Twelve worlds, not three: a mean is held to its band with no slack, and the mean of three worlds moves by a
        // third of a child between two draws of the same rules (children per married woman read 4.82 to 5.01 on seeds
        // 1, 4 and 7 under rules 12, and 4.37 to 4.96 under rules 13, against a floor of 4.5, while twelve worlds read
        // 4.77 to 5.17 under both). The worlds grow side by side, so the test takes about as long as three did.
        let worlds: Vec<(u64, Vec<Band>, Vec<Band>)> = std::thread::scope(|sc| {
            let runs: Vec<_> = (1u64..=12).map(|seed| sc.spawn(move || {
                let (s, i) = world::engine::seed_state(seed);
                let mut st = State::new_world(480, 270, s, i);
                st.run_years(300);
                assert!(!minds_book(&st).is_empty());
                (seed, calibration_bands(&st), upbringing_bands(&st))
            })).collect();
            runs.into_iter().map(|r| r.join().expect("a world failed to grow")).collect()
        });
        // the upbringing (#75 part 10): every lifestyle path is finished by someone in each world of 300 years, and the
        // shares of the twelve worlds pooled lie inside their bands (their own rows are printed, not held, in the book)
        let mut raised: Vec<(&'static str, f64, f64, f64, usize)> = vec![];
        for (seed, _, up) in &worlds {
            for (j, b) in up.iter().enumerate() {
                if b.key == "paths_unfinished" { assert_eq!(b.value, 0.0, "seed {seed}: {} lifestyle paths were never finished", b.value); continue; }
                assert!(b.sample >= 100, "seed {seed}: {} has only {} to measure", b.name, b.sample);
                if raised.len() <= j { raised.push((b.name, 0.0, b.lo, b.hi, 0)); }
                raised[j].1 += b.value * b.sample as f64;
                raised[j].4 += b.sample;
            }
        }
        let off: Vec<String> = raised.iter().filter(|r| r.4 > 0).map(|&(n, sum, lo, hi, k)| (n, sum / k as f64, lo, hi)).filter(|&(_, v, lo, hi)| !(lo..=hi).contains(&v))
            .map(|(n, v, lo, hi)| format!("{n} is {v:.1} over seeds 1 to 12, outside {lo}-{hi}")).collect();
        assert!(off.is_empty(), "{}", off.join("\n"));
        let mut pooled: Vec<(&'static str, f64, f64, f64, usize)> = vec![];
        for (seed, bands, _) in worlds {
            for (j, b) in bands.into_iter().enumerate() {
                assert!(b.sample >= 30, "seed {seed}: {} has only {} to measure", b.name, b.sample);
                if pooled.len() <= j { pooled.push((b.name, 0.0, b.lo, b.hi, 0)); }
                pooled[j].1 += b.value * b.sample as f64;
                pooled[j].4 += b.sample;
            }
        }
        // A share counted on k cases carries the error of the draw (a rare one most of all: some sixty mothers in
        // five thousand births), so a band's edge is given two standard errors of slack; a mean is held to the band.
        let slack = |n: &str, v: f64, k: usize| if n.contains('%') { 2.0 * (v * (100.0 - v) / k.max(1) as f64).max(0.0).sqrt() } else { 0.0 };
        let out: Vec<String> = pooled.iter().map(|&(n, sum, lo, hi, k)| (n, sum / k as f64, lo, hi, slack(n, sum / k as f64, k)))
            .filter(|&(_, v, lo, hi, s)| !(lo - s..=hi + s).contains(&v)).map(|(n, v, lo, hi, s)| format!("{n} is {v:.2} over seeds 1 to 12, outside {lo}-{hi} by more than its sampling error ({s:.2})")).collect();
        assert!(out.is_empty(), "{}", out.join("\n"));
    }

    /// The minds book is told in words: a block for every guild, every ruling house and every people, each saying
    /// what `State::explain` says, with no table of raw weights anywhere in it.
    #[test]
    fn the_minds_book_is_told_in_words() {
        use world::explain::MindOf;
        let (s, i) = world::engine::seed_state(3);
        let mut st = State::new_world(120, 68, s, i);
        // before a year has run the guilds have learnt nothing, and the book says so instead of naming a favourite
        let first = minds_book(&st).join("\n");
        assert_eq!(first.matches("It has learnt nothing yet and rates every deed alike").count(), 4, "{first}");
        st.run_years(150);
        let book = minds_book(&st).join("\n");
        for head in ["# Minds, year 150", "**Where to follow a mind.**", "**How to read a leaning.**", "## The heroes' guilds: which deed a hero is sent to",
                     "## The ruling houses: how a realm is ruled", "**The six questions**", "## Doctrines that turned", "## The peoples: what the young set their hearts on"] {
            assert!(book.contains(head), "the minds book has no {head:?}");
        }
        for p in 0..4 {
            let (g, a) = (st.explain(MindOf::Guild(p)).unwrap(), st.explain(MindOf::People(p)).unwrap());
            assert!(book.contains(&format!("### The heroes' guild of the {}", PEOPLES[p])) && book.contains(&g.leans), "the guild of the {} is not told as it explains itself", PEOPLES[p]);
            assert!(book.contains(&format!("### {}\n", PEOPLES[p])) && book.contains(&a.leans), "the {} are not told as they explain themselves", PEOPLES[p]);
        }
        let mut ruling = 0;
        for (k, r) in st.realms.iter().enumerate() {
            if r.extinct || r.ruler == NONE { continue; }
            let h = st.chars[r.ruler].house;
            let (Some(doctrine), Some(year)) = (st.explain(MindOf::House(h)), st.explain(MindOf::Realm(k))) else { continue };
            ruling += 1;
            assert!(book.contains(&format!("### {}, ruling ", cap(&st.houses[h].name))), "{} has no block", st.houses[h].name);
            assert!(book.contains(&format!("- **Believes:** {}", doctrine.leans)), "{} is not told as it explains itself", st.houses[h].name);
            assert!(book.contains(&format!("- **In {} this year it sees:** {}", r.name, year.sees)), "{} this year is not told", r.name);
            assert!(book.contains(&year.why.join(" ")));
        }
        assert!(ruling > 0, "no ruling house had a mind after 150 years");
        // names over numbers: no signed decimals of a doctrine, no court weights, and nothing the house style forbids
        for bad in ["+0.", "| -0.", "skill 1.", "Generation", "old table", "\u{2014}", "\u{2013}", "NaN", "learned"] { assert!(!book.contains(bad), "the minds book still holds {bad:?}"); }
        for line in book.lines().filter(|l| l.starts_with("- **")) { assert!(line.ends_with('.'), "an unfinished line: {line}"); }
    }

    /// Every cause a rising can have (`populace::rise`) is counted in the book's row and in the metrics: a rising over
    /// the labour laws (rules 34) was told but missing from both, so the causes summed short of the risings.
    #[test]
    fn every_cause_of_a_rising_is_counted() {
        let (s, i) = world::engine::seed_state(3);
        let mut st = State::new_world(120, 68, s, i);
        st.run_years(5);
        let t = st.towns.iter().position(|t| t.alive).unwrap();
        let k = st.towns[t].realm;
        let n = st.risings.len();
        for why in ["bread", "the plague", "the taxes", "the tyrant", "their lord", "the labour laws", "the occupiers"] { st.risings.push((st.year, t, k, why)); }
        let row = rising_rows(&st).into_iter().next().unwrap();
        assert!(row.contains("the labour laws 1"), "{row}");
        let m = st.metrics();
        let get = |key: &str| m.numbers.iter().find(|x| x.0 == key).map(|x| x.1).unwrap();
        let causes: f64 = ["risings_over_bread", "risings_over_plague", "risings_over_taxes", "risings_over_tyrant", "risings_over_lord",
                           "risings_over_labour_laws", "risings_against_occupiers"].iter().map(|k| get(k)).sum();
        assert_eq!(causes as usize, st.risings.len(), "{n} before");
    }
}
