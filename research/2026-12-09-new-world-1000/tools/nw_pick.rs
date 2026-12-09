//! The realm a wave of the New World run is set down in: `pick DIR PEOPLE [EXCLUDE...]` prints the id of the standing realm
//! with the most towns, of the given people ("any" for any), not among the excluded; `list DIR` lists the standing realms.
use _core::state::State;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let bytes = std::fs::read(format!("{}/world.snap", a[2])).expect("snap");
    let (st, _) = State::from_snapshot(&bytes).expect("read");
    let mut realms: Vec<(usize, usize)> = (0..st.realms.len()).filter(|&k| st.active(k)).map(|k| (st.alive_towns_of(k).len(), k)).collect();
    realms.sort_by(|x, y| y.0.cmp(&x.0).then(x.1.cmp(&y.1)));
    if a[1] == "list" {
        for (t, k) in realms { println!("{k}\t{}\t{}\ttowns {t}", st.realms[k].name, _core::tables::PEOPLES[st.realms[k].people.min(3)]); }
        return;
    }
    let people = a[3].as_str();
    let ex: Vec<usize> = a[4..].iter().filter_map(|x| x.parse().ok()).collect();
    let ok = |k: usize| people == "any" || _core::tables::PEOPLES[st.realms[k].people.min(3)].eq_ignore_ascii_case(people);
    let pick = realms.iter().find(|r| ok(r.1) && !ex.contains(&r.1)).or_else(|| realms.iter().find(|r| ok(r.1))).or_else(|| realms.first()).map(|r| r.1).unwrap();
    println!("{pick}");
}
