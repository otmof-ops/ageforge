//! Plague along the lanes (rules 18): a sickness goes by the ways people and goods went that year (`trade::Ways`),
//! the roads the markets used and the roads between near neighbours, and the sea legs their ships sailed. A town the
//! gods have shut is reached by no road and no ship, and one that breaks out there stays there; with every harbour
//! shut a sickness never leaves the land it broke out on; and a year of plague grows the same however it is grown.

use _core::engine::seed_state;
use _core::people::Epidemic;
use _core::state::State;

const W: usize = 120;
const H: usize = 68;
/// The size of the sea test's worlds and the year by which it looks for ships sailing between two lands: on a map as
/// small as the other tests' the lands seldom trade over the sea at all (in none of 24 worlds by year 250 under rules
/// 46), where at this size two of the first six do within 125 years.
const SEA_W: usize = 240;
const SEA_H: usize = 135;
const SEA_YEARS: i64 = 150;

fn world(seed: u64, years: i64) -> State {
    let (s, i) = seed_state(seed);
    let mut st = State::new_world(W, H, s, i);
    st.run_years(years);
    st
}

/// A fast sickness that kills few, breaking out in `town` next year: the flux, which goes a town a year and leaves no one
/// immune (rules 34), so what it reaches is where the ways took it.
fn outbreak(st: &mut State, name: &str, town: usize) {
    st.epidemics.push(Epidemic::new(name.into(), _core::disease::KINDS[_core::disease::FLUX].name, st.year + 1, 0.02, 1.0, false, town, 0.3));
}

/// A port that sent a ship to another land this year, if the world has one.
fn sea_port(st: &State) -> Option<usize> {
    let w = &st.scratch.ways;
    w.towns.iter().copied().find(|&t| w.of(t).iter().any(|c| c.by_sea && st.towns[w.towns[c.to as usize]].landmass != st.towns[t].landmass))
}

fn reached<'a>(st: &'a State, name: &str) -> &'a std::collections::HashSet<usize> {
    &st.epidemics.iter().find(|e| e.name == name).expect("the sickness is in the world's record").towns
}

/// Every way of the year joins two living towns that were living when it was drawn, both ways round, and a sea leg
/// joins two ports and carried something.
fn ways_are_sound(st: &State) {
    let w = &st.scratch.ways;
    assert_eq!(w.year, st.year, "the ways were not drawn this year");
    assert_eq!(w.start.len(), w.towns.len() + 1);
    for (i, &t) in w.towns.iter().enumerate() {
        for c in w.of(t) {
            let o = w.towns[c.to as usize];
            assert_ne!(o, t, "a town meets itself");
            assert!(w.of(o).iter().any(|b| b.to as usize == i && b.by_sea == c.by_sea), "town {t} meets {o} and not the other way round");
            if c.by_sea {
                assert!(st.towns[t].port && st.towns[o].port && c.loads > 0.0, "a sea leg from {t} to {o} that is not between two ports, or carried nothing");
            } else {
                assert!(st.towns[t].landmass == st.towns[o].landmass, "a road from {t} to {o} crosses the sea");
                assert!(c.near > 0.0 || c.loads > 0.0, "a road from {t} to {o} that no one used");
            }
        }
    }
}

/// A town the gods have closed meets no one: an outbreak next door never reaches it, and one that breaks out inside
/// it never leaves.
#[test]
fn a_shut_town_is_reached_by_no_road_and_no_ship() {
    let mut st = world(7, 150);
    ways_are_sound(&st);
    // a town with a near neighbour on a road
    let w = &st.scratch.ways;
    let (town, next) = w.towns.iter().find_map(|&t| w.of(t).iter().find(|c| !c.by_sea && c.near >= 1.0).map(|c| (t, w.towns[c.to as usize])))
        .expect("seed 7 has two neighbours on a road");
    st.trade.closed.push((town, st.year + 60));
    outbreak(&mut st, "the Test Fever", next);
    outbreak(&mut st, "the Shut Fever", town);
    for _ in 0..30 {
        st.run_years(1);
        ways_are_sound(&st);
        if st.towns[town].alive { assert!(st.scratch.ways.of(town).is_empty(), "year {}: a shut town has a way to another", st.year); }
    }
    let out = reached(&st, "the Test Fever");
    assert!(out.len() > 1, "the sickness next door went nowhere, so this proves nothing");
    assert!(!out.contains(&town), "a sickness reached a town the gods had shut");
    assert!(reached(&st, "the Shut Fever").iter().all(|&t| t == town), "a sickness left a town the gods had shut");
}

/// With every harbour blockaded no ship sails, so a sickness stays on the land it broke out on; in the same world with
/// the harbours open, ships carry the same sickness from the same port over the sea.
#[test]
fn a_sickness_crosses_the_sea_only_where_ships_sailed() {
    // the first world whose ships sail between two lands by then: which seed does is its own history (seed 3 did by
    // year 150 under rules 16; under rules 17 and 18 none of seeds 1 to 6 ships before year 170, and seeds 2 and 3
    // cross the sea by year 250; under rules 30 none of seeds 1 to 12 does, and under rules 46 none of 24: all on maps
    // of 120 x 68), so the test looks rather than resting on one, and looks on maps with room for trade between lands
    // ... and, of those, the first where the fever, its harbours open, crosses the sea within the thirty years (whether it
    // does in a world is its own history too: under rules 37 the first world with ships between lands kept it at home)
    let crossed = (1..=12u64).find_map(|s| {
        let (state, inc) = seed_state(s);
        let mut open = State::new_world(SEA_W, SEA_H, state, inc);
        open.run_years(SEA_YEARS);
        let port = sea_port(&open)?;
        let land = open.towns[port].landmass;
        // the same world, as it stood, for the harbours shut
        let at = open.to_snapshot("");
        ways_are_sound(&open);
        outbreak(&mut open, "the Ship Fever", port);
        for _ in 0..30 { open.run_years(1); ways_are_sound(&open); }
        reached(&open, "the Ship Fever").iter().any(|&t| open.towns[t].landmass != land).then_some((at, port, land))
    });
    let (at, port, land) = crossed.expect("in none of seeds 1 to 12 did a fever cross the sea with its harbours open, so this proves nothing");
    let (mut shut, _) = State::from_snapshot(&at).unwrap_or_else(|e| panic!("{e}"));
    outbreak(&mut shut, "the Ship Fever", port);
    for _ in 0..30 {
        // every realm, the new ones too, and for longer than any blockade the world itself would set
        let y = shut.year;
        for k in shut.realms.iter_mut() { k.blockaded = k.blockaded.max(y + 2); }
        shut.run_years(1);
        ways_are_sound(&shut);
        assert!(shut.scratch.ways.contacts.iter().all(|c| !c.by_sea), "year {}: a ship sailed from a blockaded harbour", shut.year);
    }
    assert!(reached(&shut, "the Ship Fever").iter().all(|&t| shut.towns[t].landmass == land), "with every harbour shut, a sickness crossed the sea");
}

/// The ways are kept outside the world and drawn again each year, so a world grown twice, or closed in the middle of a
/// plague and opened again, grows the same plague to the bit.
#[test]
fn a_plague_grows_the_same_however_it_is_grown() {
    let mut a = world(5, 120);
    let town = a.scratch.ways.towns[a.scratch.ways.towns.len() / 2];
    outbreak(&mut a, "the Twice Fever", town);
    a.run_years(3);
    assert!(a.epidemics.iter().any(|e| e.name == "the Twice Fever" && e.end.is_none()), "the sickness ended before the world was closed");
    let (mut back, _) = State::from_snapshot(&a.to_snapshot("")).unwrap();
    let mut b = world(5, 120);
    outbreak(&mut b, "the Twice Fever", town);
    b.run_years(3);
    for st in [&mut a, &mut back, &mut b] { st.run_years(20); }
    assert!(a.to_snapshot("") == b.to_snapshot(""), "one seed and one sickness grew two worlds");
    assert!(a.to_snapshot("") == back.to_snapshot(""), "a world closed in a plague and opened again grew another plague");
    assert!(reached(&a, "the Twice Fever").len() > 1, "the sickness went nowhere, so this proves little");
}
