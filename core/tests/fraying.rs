//! Realms hold together and fray (rules 31, #75 part 9): in a grown world every realm that ended says how it ended,
//! every fray told is a breakaway made, a realm counts no more frays than it lost duchies to breakaways in different
//! years, and no warband is swallowed in the year it broke away.

use _core::engine::seed_state;
use _core::people::NONE;
use _core::state::State;
use _core::war::END_KINDS;

#[test]
fn a_grown_world_tells_how_its_realms_frayed_and_ended() {
    let (s, i) = seed_state(5);
    let mut st = State::new_world(240, 135, s, i);
    st.run_years(150);
    let ended: Vec<&_core::people::Realm> = st.realms.iter().filter(|k| k.extinct).collect();
    assert!(!ended.is_empty(), "no realm ended in 150 years");
    for k in &ended {
        assert!(END_KINDS.contains(&k.ended_by), "{} ended in year {:?} by {:?}", k.name, k.ended, k.ended_by);
    }
    for k in st.realms.iter().filter(|k| !k.extinct) { assert_eq!(k.ended_by, "", "{} stands, yet says it ended", k.name); }
    // a fray told is followed by the breakaway it made, in the same year
    let log = &st.log;
    for (i, e) in log.iter().enumerate() {
        if !(e.2.starts_with("**The realm frays.**") || e.2.starts_with("**The horde breaks.**") || e.2.starts_with("**Let go in peace.**")) { continue; }
        assert!(log[i + 1..].iter().take_while(|n| n.0 == e.0).any(|n| n.2.starts_with("**A new realm.**")), "year {}: {} made no realm", e.0, e.2);
    }
    // each realm's frays: at most one a year, and never more than the years it lost duchies to its own breakaways
    for (k, realm) in st.realms.iter().enumerate() {
        let mut years: Vec<i64> = st.breakaways.iter().filter(|b| b.2 == k).map(|b| b.0).collect();
        years.dedup();
        assert!(realm.frays as usize <= years.len(), "{} counts {} frays in {} years of breakaways", realm.name, realm.frays, years.len());
        if realm.frays > 0 { assert!(years.contains(&realm.frayed), "{} last frayed in {}, with no breakaway that year", realm.name, realm.frayed); }
    }
    // no breakaway was gathered back into anything in the year it broke away
    for &(y, nid, _, _) in &st.breakaways {
        let r = &st.realms[nid];
        if r.founded_year == y && r.parent != NONE && matches!(r.ended_by, "reunion" | "union") { assert!(r.ended != Some(y), "{} broke away and was gathered in year {y}", r.name); }
    }
}
