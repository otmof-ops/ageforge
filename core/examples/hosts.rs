//! The hosts and wars of one grown world, read from its snapshot, for judging how large the realms' hosts run against
//! their people and how their wars go (#75 part 5, #76 phase 6). It prints one line of JSON: each realm of 5,000
//! people or more with the host it could raise (six tenths of its levy and every regiment it keeps, as the
//! calibration book counts it) and what that host is made of, the field and largest host shares, the clashes by
//! size, and the wars by how and how long they ran.
//!
//!     cargo run --release -p ageforge_core --example hosts -- --dir WORLD_DIR

use _core::people::NONE;
use _core::state::State;

fn arg(args: &[String], key: &str) -> Option<String> { args.iter().position(|a| a == key).and_then(|i| args.get(i + 1).cloned()) }

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let dir = arg(&args, "--dir").expect("--dir WORLD_DIR");
    let bytes = std::fs::read(format!("{dir}/world.snap")).expect("no world.snap there");
    let (st, _) = State::from_snapshot(&bytes).expect("the snapshot cannot be read");
    let reg = _core::war::REGIMENT;
    let mut rows: Vec<String> = vec![];
    let (mut all_host, mut all_pop) = (0.0f64, 0.0f64);
    let mut large: Vec<(f64, usize)> = vec![];
    for k in 0..st.realms.len() {
        if !st.active(k) { continue; }
        let r = &st.realms[k];
        let towns = st.alive_towns_of(k);
        let pop: f64 = towns.iter().map(|&t| st.towns[t].pop).sum();
        if pop <= 0.0 { continue; }
        let regs: u32 = r.maa.iter().map(|x| x.1).sum();
        let host = 0.6 * r.levy + regs as f64 * reg;
        all_host += host;
        all_pop += pop;
        if pop >= 5000.0 {
            large.push((100.0 * host / pop, k));
            let cu = &st.cultures[r.people];
            let at_war = st.war[k].iter().any(|&w| w);
            let field: f64 = st.armies.iter().filter(|a| a.realm == k && !a.rebel).map(|a| a.men).sum();
            // the crown's books over its last ten years, by category: where the gold for its regiments came from
            let mut cats: Vec<(&str, f64)> = vec![];
            for y in st.year - 9..=st.year {
                if let Some(row) = st.ledger.get(&(y, k)) { for &(c, a) in row { match cats.iter_mut().find(|x| x.0 == c) { Some(x) => x.1 += a, None => cats.push((c, a)) } } }
            }
            cats.sort_by(|a, b| b.1.abs().total_cmp(&a.1.abs()));
            let books: Vec<String> = cats.iter().take(8).map(|(c, a)| format!("\"{c}\":{:.0}", a / 10.0)).collect();
            let kinds: Vec<String> = r.maa.iter().map(|&(m, n)| format!("\"{}\":{n}", _core::tables::MAA[m].0)).collect();
            rows.push(format!("{{\"books\":{{{}}},\"kinds\":{{{}}},\"realm\":\"{}\",\"people\":{},\"gov\":\"{}\",\"towns\":{},\"pop\":{:.0},\"levy06\":{:.1},\"regiments\":{},\"maa_men\":{:.0},\"host_pct\":{:.3},\"levy_pct\":{:.3},\"maa_pct\":{:.3},\"gold\":{:.0},\"income\":{:.1},\"levy_bonus\":{:.3},\"at_war\":{},\"in_field\":{:.0}}}", books.join(","), kinds.join(","),
                r.name.replace('"', "'"), r.people, r.gov, towns.len(), pop, 0.6 * r.levy, regs, regs as f64 * reg, 100.0 * host / pop,
                100.0 * 0.6 * r.levy / pop, 100.0 * regs as f64 * reg / pop, r.gold, r.income, cu.total("levy"), at_war, field));
        }
    }
    large.sort_by(|a, b| b.0.total_cmp(&a.0));
    let (mut skirm, mut pitched) = (0usize, 0usize);
    for b in &st.battles_fought { if _core::war::is_skirmish(b.4, b.5) { skirm += 1 } else { pitched += 1 } }
    let biggest = st.battles_fought.iter().map(|b| b.4 + b.5).max().unwrap_or(0);
    // the wars that ended: by outcome, and how long they ran
    let mut outcomes: std::collections::BTreeMap<&str, (usize, i64)> = Default::default();
    let mut lens: Vec<i64> = vec![];
    for w in &st.war_log { let e = outcomes.entry(w.5).or_default(); e.0 += 1; e.1 += w.4; lens.push(w.4); }
    lens.sort();
    let med = if lens.is_empty() { -1 } else { lens[lens.len() / 2] };
    let outs: Vec<String> = outcomes.iter().map(|(k, v)| format!("\"{k}\":[{},{:.1}]", v.0, v.1 as f64 / v.0.max(1) as f64)).collect();
    let open = st.wars.len();
    let fielded: Vec<f64> = st.armies.iter().filter(|a| !a.rebel && a.realm != NONE).map(|a| a.men).collect();
    println!("{{\"year\":{},\"field_host_pct\":{:.3},\"largest_host_pct\":{:.3},\"large\":{},\"skirmishes\":{skirm},\"pitched\":{pitched},\"biggest_clash\":{biggest},\"wars_ended\":{},\"war_median_years\":{med},\"outcomes\":{{{}}},\"wars_open\":{open},\"armies\":{},\"army_men\":{:.0},\"realms\":[{}]}}",
        st.year, 100.0 * all_host / all_pop.max(1.0), large.first().map(|x| x.0).unwrap_or(f64::NAN), large.len(), st.war_log.len(), outs.join(","),
        fielded.len(), fielded.iter().sum::<f64>(), rows.join(","));
}
