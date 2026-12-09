//! What each founding setting does (`settings.rs`), measured against the plain world of the same seed: the land and
//! its shape, the peoples and their seats, the towns a realm begins with, the riches, ruins, herds and mana, and how
//! long a world remembers. A world founded without one of the peoples holds together for three centuries, and that
//! people never appears in it.

use _core::economy::VILLAGE_LEAST;
use _core::engine::seed_state;
use _core::grid::Grid;
use _core::settings::{preset, Dial, Homelands, WorldSettings};
use _core::state::State;
use _core::tables::{DESERT, FOREST, HILLS, MOUNTAIN, OCEAN, PLAINS};

const W: usize = 240;
const H: usize = 135;

fn founded(seed: u64, set: &WorldSettings) -> State {
    let (s, i) = seed_state(seed);
    State::new_world_with(W, H, s, i, set, None)
}

/// Seed 3, founded with the settings `change` makes from the plain world's.
fn with(change: impl FnOnce(&mut WorldSettings)) -> State {
    let mut set = WorldSettings::default();
    change(&mut set);
    assert_eq!(set.check(), Ok(()), "the test asks for settings no world may have");
    founded(3, &set)
}

fn plain() -> State { founded(3, &WorldSettings::default()) }

/// The cells of the map whose terrain is one of `of`.
fn cells(st: &State, of: &[i8]) -> usize { st.map.terrain.v.iter().filter(|&&t| of.contains(&t)).count() }

/// The lands of the map of one kind ("continent", "great isle" or "isle").
fn lands(st: &State, kind: &str) -> usize { st.map.lands.iter().filter(|l| l.kind == kind).count() }

/// The realms of each people, humans, elves, dwarves and orcs.
fn realms_of(st: &State) -> [usize; 4] {
    let mut n = [0; 4];
    for k in &st.realms { n[k.people] += 1; }
    n
}

/// Everyone living in a town.
fn people(st: &State) -> f64 { st.towns.iter().filter(|t| t.alive).map(|t| t.pop).sum() }

/// The living towns of each realm, in the order of the realms.
fn held(st: &State) -> Vec<usize> {
    (0..st.realms.len()).map(|k| st.towns.iter().filter(|t| t.alive && t.realm == k).count()).collect()
}

/// No town a number of towns founds is smaller than `VILLAGE_LEAST`: not a village, and not a town that sent one.
/// (A seat that sent none may be smaller: it is as its people were drawn.)
fn no_village_too_small(st: &State, what: &str) {
    let h = held(st);
    for t in st.towns.iter().filter(|t| t.alive) {
        if t.capital && h[t.realm] == 1 { continue; }
        assert!(t.pop >= VILLAGE_LEAST, "{what}: {} of realm {} begins with {:.0} people", t.name, t.realm, t.pop);
    }
}

/// Land 50% makes more land than the plain world's 33%, and half the cells inside the rim of sea, within three
/// points. (The cells on the seams between two shaped lands are left sea after the cut, so the share runs a little
/// under what was asked.)
#[test]
fn land_is_the_share_of_the_map_it_is_set_to() {
    let (half, third) = (with(|s| s.land_pct = 50), plain());
    let land = |st: &State| W * H - cells(st, &[OCEAN]);
    assert!(land(&half) > land(&third), "land 50% holds {} cells and 33% holds {}", land(&half), land(&third));
    let share = land(&half) as f64 / ((W - 4) * (H - 4)) as f64;
    assert!((share - 0.5).abs() <= 0.03, "land 50% is {:.1}% of the cells inside the rim", 100.0 * share);
}

/// Two landmasses shape fewer great lands than fourteen. The isles are not counted: the chains of isles are drawn
/// after the landmasses, so they fall differently in the two worlds.
#[test]
fn more_landmasses_shape_more_great_lands() {
    let great = |st: &State| lands(st, "continent") + lands(st, "great isle");
    let (two, fourteen) = (with(|s| s.landmasses = 2), with(|s| s.landmasses = 14));
    assert!(great(&two) < great(&fourteen), "2 landmasses shape {} great lands and 14 shape {}", great(&two), great(&fourteen));
}

#[test]
fn a_world_without_island_chains_has_fewer_isles_than_one_with_many() {
    let (none, many) = (with(|s| s.island_chains = Dial::Low), with(|s| s.island_chains = Dial::High));
    assert!(lands(&none, "isle") < lands(&many, "isle"), "no chains leave {} isles and many leave {}", lands(&none, "isle"), lands(&many, "isle"));
}

#[test]
fn an_arid_world_has_more_desert_and_less_forest_than_a_lush_one() {
    let (arid, lush) = (with(|s| s.rainfall = Dial::Low), with(|s| s.rainfall = Dial::High));
    assert!(cells(&arid, &[DESERT]) > cells(&lush, &[DESERT]), "desert: arid {}, lush {}", cells(&arid, &[DESERT]), cells(&lush, &[DESERT]));
    assert!(cells(&arid, &[FOREST]) < cells(&lush, &[FOREST]), "forest: arid {}, lush {}", cells(&arid, &[FOREST]), cells(&lush, &[FOREST]));
}

#[test]
fn many_mountains_raise_more_hills_and_mountains_than_few() {
    let (few, many) = (with(|s| s.mountains = Dial::Low), with(|s| s.mountains = Dial::High));
    let high = |st: &State| cells(st, &[HILLS, MOUNTAIN]);
    assert!(high(&few) < high(&many), "hills and mountains: few {}, many {}", high(&few), high(&many));
}

/// The mana is scaled before it is held to 1, so more magic means more cells of strong mana, and less fewer.
#[test]
fn magic_scales_the_mana_in_the_land() {
    let strong = |st: &State| st.map.mana.v.iter().filter(|&&m| m > 0.6).count();
    let (low, mid, high) = (with(|s| s.magic_pct = 25), plain(), with(|s| s.magic_pct = 200));
    assert!(strong(&low) < strong(&mid) && strong(&mid) < strong(&high),
            "cells of mana above 0.6: magic 25% {}, 100% {}, 200% {}", strong(&low), strong(&mid), strong(&high));
}

#[test]
fn seats_are_the_most_realms_a_people_begins_with() {
    let two = realms_of(&with(|s| s.seats = [2; 4]));
    assert!(two.iter().all(|&n| (1..=2).contains(&n)), "two seats a people founded {two:?} realms of the four peoples");
    let eight = realms_of(&plain());
    assert!(eight.iter().any(|&n| n > 2), "the plain world founds {eight:?}: the test proves nothing");
}

#[test]
fn a_people_given_no_seats_has_no_realm_and_no_town() {
    let st = with(|s| s.seats = [8, 0, 8, 8]);
    let n = realms_of(&st);
    assert_eq!(n[1], 0, "a world without elves founded {} elven realms", n[1]);
    assert!(n[0] > 0 && n[2] > 0 && n[3] > 0, "the other peoples were not all seated: {n:?}");
    assert!(!st.towns.iter().any(|t| t.culture == 1), "an elven town stands in a world without elves");
}

/// The lands of the map that are continents or great isles, the largest first.
fn great_lands(st: &State) -> Vec<i32> {
    let mut great: Vec<(usize, i32)> = st.map.lands.iter().filter(|l| l.kind != "isle").map(|l| (l.size, l.id as i32)).collect();
    great.sort_by_key(|x| std::cmp::Reverse(x.0));
    great.into_iter().map(|x| x.1).collect()
}

/// The peoples with a seat on the land `lid` at the founding, lowest first.
fn seated_on(st: &State, lid: i32) -> Vec<usize> {
    let mut on: Vec<usize> = st.towns.iter().filter(|t| t.alive && t.capital && t.landmass == lid).map(|t| st.realms[t.realm].people).collect();
    on.sort_unstable();
    on.dedup();
    on
}

/// Together, every seat of every people stands on one land, the largest. Apart, each people stands on a land of its
/// own while there are lands enough: on as many as the world has continents and great isles, up to four, the largest
/// of them.
#[test]
fn homelands_together_seat_every_people_on_one_land_and_apart_on_as_many_as_there_are() {
    let seats = |st: &State| -> Vec<(usize, i32)> { st.towns.iter().filter(|t| t.alive && t.capital).map(|t| (t.culture, t.landmass)).collect() };
    let peoples = |s: &[(usize, i32)]| (0..4).filter(|&p| s.iter().any(|x| x.0 == p)).count();
    let st = with(|s| s.homelands = Homelands::Together);
    let together = seats(&st);
    assert!(peoples(&together) >= 2, "together seated {} peoples: the test proves nothing", peoples(&together));
    assert!(together.iter().all(|s| s.1 == together[0].1), "together, the seats stand on more than one land: {together:?}");
    assert!(st.map.lands.len() >= 2, "the test's world has one land, so the largest is the only one");
    assert_eq!(together[0].1, great_lands(&st)[0], "together, the peoples do not stand on the largest land");
    let st = with(|s| s.homelands = Homelands::Apart);
    let apart = seats(&st);
    assert_eq!(peoples(&apart), 4, "apart, not every people was seated: {apart:?}");
    for p in 0..4 {
        let mut on: Vec<i32> = apart.iter().filter(|s| s.0 == p).map(|s| s.1).collect();
        on.sort_unstable();
        on.dedup();
        assert_eq!(on.len(), 1, "apart, people {p} is seated on {} lands", on.len());
    }
    let great = lands(&st, "continent") + lands(&st, "great isle");
    let want = (if great == 0 { st.map.lands.len() } else { great }).min(4);
    let mut on: Vec<i32> = apart.iter().map(|s| s.1).collect();
    on.sort_unstable();
    on.dedup();
    assert_eq!(on.len(), want, "apart, the four peoples stand on {} lands of a world with {great} continents and great isles", on.len());
    if great >= want {
        let mut largest = great_lands(&st)[..want].to_vec();
        largest.sort_unstable();
        assert_eq!(on, largest, "apart, the peoples do not stand on the {want} largest of the continents and great isles");
    }
}

/// Apart on a land with two great lands and no more, as a player might draw: the first people the seed draws has the
/// larger to itself, and the three left over share the last. Which people is first is the seed's draw, so over a few
/// seeds it is not always the same one.
#[test]
fn apart_on_two_great_lands_the_peoples_left_over_share_the_last() {
    let (w, h) = (120, 68);
    let mut land = Grid::new(h, w, OCEAN);
    for r in 10..58 { for c in 10..70 { land.set(r, c, PLAINS); } }
    for r in 16..52 { for c in 80..112 { land.set(r, c, PLAINS); } }
    let set = WorldSettings { homelands: Homelands::Apart, seats: [2; 4], ..Default::default() };
    let mut alone: Vec<usize> = vec![];
    for seed in 1..=6 {
        let (s, i) = seed_state(seed);
        let st = State::new_world_with(w, h, s, i, &set, Some(&land));
        assert_eq!((lands(&st, "continent"), lands(&st, "great isle"), lands(&st, "isle")), (1, 1, 0), "seed {seed}: the land drawn is not a continent and a great isle");
        let great = great_lands(&st);
        let (first, last) = (seated_on(&st, great[0]), seated_on(&st, great[1]));
        assert_eq!((first.len(), last.len()), (1, 3), "seed {seed}: {first:?} are seated on the larger land and {last:?} on the smaller");
        assert!(!last.contains(&first[0]), "seed {seed}: people {} is seated on both lands", first[0]);
        alone.push(first[0]);
    }
    alone.sort_unstable();
    alone.dedup();
    assert!(alone.len() >= 2, "the same people ({alone:?}) had the larger land to itself under every seed, so the draw was never seen to decide it");
}

/// In the plain world (homelands shared) two peoples share the largest continent: the first two the seed draws, so
/// which two they are differs from seed to seed. (With one continent all four are sent to it, and such a seed is
/// passed over here.)
#[test]
fn shared_which_two_peoples_share_the_largest_land_is_the_seeds_draw() {
    let mut pairs: Vec<Vec<usize>> = vec![];
    for seed in 1..=8 {
        let st = founded(seed, &WorldSettings::default());
        if lands(&st, "continent") < 2 { continue; }
        let on = seated_on(&st, great_lands(&st)[0]);
        assert!(on.len() <= 2, "seed {seed}: the peoples {on:?} are seated on the largest of {} continents", lands(&st, "continent"));
        if on.len() == 2 { pairs.push(on); }
    }
    assert!(pairs.len() >= 4, "only {} of the eight seeds seat two peoples on the largest of two continents or more: the test proves little", pairs.len());
    pairs.sort();
    pairs.dedup();
    assert!(pairs.len() >= 2, "the same two peoples ({pairs:?}) share the largest land under every seed, so it is no draw of the seed's");
}

/// A small map of many islands has one continent or none. Apart, the peoples are not all sent to it, where some would
/// find no room and be left out of the world: each has a great isle of its own, and every people is seated. (Seeds 1
/// to 6 of the `archipelago` preset at this size; sent to the one continent, seeds 1, 3, 4 and 5 each lost a people
/// or two.)
#[test]
fn apart_on_a_map_of_islands_every_people_is_seated() {
    let set = preset("archipelago").unwrap();
    for seed in 1..=6 {
        let st = founded(seed, &set);
        let n = realms_of(&st);
        assert!(n.iter().all(|&x| x > 0), "seed {seed}: the archipelago seated {n:?} realms of the four peoples, on a land of {} continents and {} great isles",
                lands(&st, "continent"), lands(&st, "great isle"));
    }
}

/// Apart, a people given no seats takes no land from the others: whichever of the four is absent, the three that are
/// here stand on the three largest lands, one each. (The lands were once dealt out before the absent people was passed
/// over, so one drawn early kept the largest land empty and two of the others shared the last.)
#[test]
fn apart_a_people_that_is_absent_takes_no_land() {
    for gone in 0..4 {
        let mut seats = [8; 4];
        seats[gone] = 0;
        let st = with(|s| { s.homelands = Homelands::Apart; s.seats = seats; });
        let mut great: Vec<(usize, i32)> = st.map.lands.iter().filter(|l| l.kind != "isle").map(|l| (l.size, l.id as i32)).collect();
        great.sort_by_key(|x| std::cmp::Reverse(x.0));
        assert!(great.len() >= 3, "the test's world has {} great lands: it proves nothing", great.len());
        let mut want: Vec<i32> = great[..3].iter().map(|x| x.1).collect();
        want.sort_unstable();
        let mut on: Vec<i32> = st.towns.iter().filter(|t| t.alive && t.capital).map(|t| t.landmass).collect();
        on.sort_unstable();
        on.dedup();
        assert_eq!(on, want, "without people {gone}, the seats stand on the lands {on:?}, and the three largest are {want:?}");
        for p in (0..4).filter(|&p| p != gone) {
            let mut own: Vec<i32> = st.towns.iter().filter(|t| t.alive && t.capital && t.culture == p).map(|t| t.landmass).collect();
            own.sort_unstable();
            own.dedup();
            assert_eq!(own.len(), 1, "without people {gone}, people {p} is seated on {} lands", own.len());
        }
    }
}

/// Each seat's people are drawn as they always are and then doubled, and the villages sent out carry people from
/// their seat without making or losing any, so the founding holds twice the people.
#[test]
fn starting_population_doubles_the_people() {
    let (twice, once) = (people(&with(|s| s.seat_pop_pct = 200)), people(&plain()));
    assert!(once > 0.0 && (twice / once - 2.0).abs() < 2e-6, "population 200% founds {twice} people against {once}");
}

#[test]
fn resources_scale_the_cells_that_hold_them() {
    let rich = |st: &State| st.res_grid.v.iter().filter(|&&r| r >= 0).count();
    let (none, once, twice) = (with(|s| s.resources_pct = 0), plain(), with(|s| s.resources_pct = 200));
    assert_eq!(rich(&none), 0, "resources 0% left resources in the land");
    assert!(rich(&once) > 0 && rich(&twice) > rich(&once), "cells with a resource: 100% {}, 200% {}", rich(&once), rich(&twice));
}

/// The count of ruins is six to each great land times the share, and nothing else lays a ruin before the first year.
#[test]
fn ruins_scale_the_ruins() {
    let (none, once, twice) = (with(|s| s.ruins_pct = 0), plain(), with(|s| s.ruins_pct = 200));
    assert!(!once.ruins.is_empty(), "the plain world has no ruins: the test proves nothing");
    assert_eq!(twice.ruins.len(), 2 * once.ruins.len());
    assert_eq!(none.ruins.len(), 0);
}

/// Every herd is drawn as it always is and then scaled, so half the share is half the beasts.
#[test]
fn wildlife_halves_the_first_herds() {
    let herds = |st: &State| st.eco.pop.iter().flatten().sum::<f64>();
    let (half, whole) = (herds(&with(|s| s.wildlife_pct = 50)), herds(&plain()));
    assert!(whole > 0.0 && (half / whole - 0.5).abs() < 1e-9, "wildlife 50% begins with {half} head against {whole}");
}

#[test]
fn memory_is_carried_into_the_world() {
    assert_eq!(with(|s| s.memory_years = 0).memory_years, 0);
    assert_eq!(with(|s| s.memory_years = 200).memory_years, 200);
    assert_eq!(plain().memory_years, _core::memory::HORIZON);
}

/// Many settings at once found the same world twice and grow it the same, to the last bit of every field a snapshot
/// carries and every line of the chronicle; and the world read back from its snapshot at year 15 runs on to year 30
/// as the one never closed.
#[test]
fn the_same_settings_found_and_grow_the_same_world_twice_and_through_a_snapshot() {
    let set = WorldSettings { land_pct: 45, landmasses: 4, rainfall: Dial::High, seats: [6, 3, 0, 5], homelands: Homelands::Apart,
                              seat_pop_pct: 150, towns: 5, resources_pct: 150, ruins_pct: 50, magic_pct: 200, wildlife_pct: 75,
                              memory_years: 300, ..Default::default() };
    assert_eq!(set.check(), Ok(()));
    let (mut a, mut b) = (founded(5, &set), founded(5, &set));
    assert!(a.to_snapshot("") == b.to_snapshot(""), "the same settings founded two worlds");
    a.run_years(15);
    b.run_years(15);
    let mut c = State::from_snapshot(&a.to_snapshot("")).unwrap_or_else(|e| panic!("the world of year 15 does not read back: {e}")).0;
    a.run_years(15);
    b.run_years(15);
    c.run_years(15);
    assert_eq!(a.log, b.log, "the chronicles parted");
    assert!(a.to_snapshot("") == b.to_snapshot(""), "the two worlds differ by year 30");
    assert!(a.to_snapshot("") == c.to_snapshot(""), "the world read back at year 15 ran on differently from the one never closed");
}

/// A realm asked to begin with one town begins with its seat alone.
#[test]
fn towns_one_founds_no_village() {
    let st = with(|s| s.towns = 1);
    assert!(!st.realms.is_empty(), "no one was settled");
    assert!(held(&st).iter().all(|&n| n == 1), "towns 1 founded realms of {:?} towns", held(&st));
    assert!(held(&plain()).iter().any(|&n| n > 1), "the plain world founds no village either: the test proves nothing");
}

/// Six towns is the most any realm begins with, and some realm begins with more than the land and its seat's numbers
/// alone would give it: the elves among them, whose seats are below the plain founding's least sender (`HOME_MIN`).
/// The villages carry people from the towns that send them, without making or losing any: the seats' people are the
/// same draws in both worlds, so the two hold the same people, but for the order the sum is taken in.
#[test]
fn towns_six_founds_up_to_six_a_realm_and_more_than_the_land_alone_gives_some() {
    let (six, plain) = (with(|s| s.towns = 6), plain());
    let (a, b) = (held(&six), held(&plain));
    assert_eq!(a.len(), b.len(), "the two worlds were not founded with the same seats");
    assert!(a.iter().all(|&n| (1..=6).contains(&n)), "towns 6 founded realms of {a:?} towns");
    assert!(a.iter().zip(&b).any(|(x, y)| x > y), "towns 6 gave no realm more towns than the plain world: {a:?} against {b:?}");
    assert!((0..six.realms.len()).any(|k| six.realms[k].people == 1 && a[k] > 1), "no elven realm sent a village out: {a:?}");
    assert!((people(&six) / people(&plain) - 1.0).abs() < 1e-9, "towns 6 founds {} people against {}", people(&six), people(&plain));
    no_village_too_small(&six, "towns 6");
}

/// The villages a number of towns founds live: ten years on, at least three in four still stand (a village may yet be
/// razed in a war or by a beast, as any town may), and of every fifty no more than one has been emptied and abandoned,
/// so none in a world of fewer. A crowded world sets some of its hundred and fifty villages down where the land and
/// the beasts about it will not keep them, and one such empties about its tenth year, sooner or later as the year's
/// rules fall: seed 3's Aldgate, in a wyvern's range, is abandoned in year 10 under rules 46 and stood at 17 people in
/// year 9 under rules 45. Measured on the presets that set towns and on the smallest seats a player can ask for.
#[test]
fn the_villages_a_number_of_towns_founds_are_alive_ten_years_on() {
    let mut worlds: Vec<(String, WorldSettings)> = ["crowded", "sparse", "many-small-realms", "few-great-realms"].iter()
        .map(|&p| (p.to_string(), WorldSettings { max_realms: 0, monsters_pct: 100, dragons_pct: 100, weather: Dial::Normal, ..preset(p).unwrap() }))
        .collect();
    worlds.push(("towns 6 at a quarter of the people".to_string(), WorldSettings { towns: 6, seat_pop_pct: 25, ..Default::default() }));
    for (what, set) in &worlds {
        let mut st = founded(3, set);
        no_village_too_small(&st, what);
        let villages: Vec<(usize, String)> = st.towns.iter().enumerate().filter(|(_, t)| t.alive && !t.capital).map(|(i, t)| (i, t.name.clone())).collect();
        assert!(!villages.is_empty(), "{what}: no village was founded");
        st.run_years(10);
        st.check_invariants().unwrap_or_else(|e| panic!("{what}: {e}"));
        let standing = |v: &(usize, String)| st.towns[v.0].alive && st.towns[v.0].name == v.1;
        let emptied: Vec<&String> = villages.iter().filter(|v| !standing(v)).map(|v| &v.1)
            .filter(|name| st.log.iter().any(|e| e.2.contains("abandoned") && e.2.contains(&format!("{name} ("))))
            .collect();
        assert!(50 * emptied.len() <= villages.len(), "{what}: {} of {} villages emptied in their first ten years: {emptied:?}", emptied.len(), villages.len());
        let alive = villages.iter().filter(|v| standing(v)).count();
        assert!(4 * alive >= 3 * villages.len(), "{what}: {alive} of {} villages stand at year 10", villages.len());
    }
}

/// Every edge of the starting towns founds on the smallest lands a player can ask for, 16 cells a side and 16 by 64:
/// towns 0, 1 and 32 alone, and the most seats with the most towns at the least and the most land and people. Each
/// founding returns, and a world where anyone settled runs three years with its own check holding.
#[test]
fn every_edge_of_the_starting_towns_founds_on_the_smallest_lands() {
    let mut sets: Vec<WorldSettings> = [0, 1, 32].iter().map(|&towns| WorldSettings { towns, ..Default::default() }).collect();
    for land_pct in [15, 60] {
        for seat_pop_pct in [25, 400] {
            sets.push(WorldSettings { seats: [16; 4], towns: 32, land_pct, seat_pop_pct, ..Default::default() });
        }
    }
    for (w, h) in [(16, 16), (16, 64)] {
        for set in &sets {
            assert_eq!(set.check(), Ok(()), "the test asks for settings no world may have");
            for seed in 1..=6 {
                let what = format!("{w} x {h}, seed {seed}, towns {}, seats {:?}, land {}%, population {}%",
                                   set.towns, set.seats, set.land_pct, set.seat_pop_pct);
                let (s, i) = seed_state(seed);
                let mut st = State::new_world_with(w, h, s, i, set, None);
                if !st.towns.iter().any(|t| t.alive) { continue; }
                st.check_invariants().unwrap_or_else(|e| panic!("{what}, at the founding: {e}"));
                st.run_years(3);
                st.check_invariants().unwrap_or_else(|e| panic!("{what}, year {}: {e}", st.year));
            }
        }
    }
}

/// A world founded with the seats `seats` runs three centuries, its own check holding after every year, and the
/// peoples given no seats never appear in it: no realm or town of theirs is ever founded and no one of theirs ever
/// lives. Each case is its own test so that the five run side by side. (The world without elves is the one that found
/// the market selling a town's bought food from under it, in its year 153: `economy.rs`, rules 45.)
fn holds_together_without(seats: [u32; 4]) {
    let set = WorldSettings { seats, ..Default::default() };
    assert_eq!(set.check(), Ok(()));
    let absent: Vec<usize> = (0..4).filter(|&p| seats[p] == 0).collect();
    let mut st = founded(3, &set);
    assert!(!st.realms.is_empty(), "seats {seats:?}: no one was settled");
    st.check_invariants().unwrap_or_else(|e| panic!("seats {seats:?}, at the founding: {e}"));
    for _ in 0..300 {
        st.run_years(1);
        st.check_invariants().unwrap_or_else(|e| panic!("seats {seats:?}, year {}: {e}", st.year));
        for &p in &absent {
            assert!(!st.realms.iter().any(|k| k.people == p), "seats {seats:?}, year {}: a realm of people {p} was founded", st.year);
            assert!(!st.towns.iter().any(|t| t.culture == p), "seats {seats:?}, year {}: a town of people {p} was founded", st.year);
            assert!(!st.chars.iter().any(|c| c.alive && c.people == p), "seats {seats:?}, year {}: someone of people {p} lives", st.year);
        }
    }
}

#[test]
fn a_world_without_humans_holds_together_for_three_centuries() { holds_together_without([0, 8, 8, 8]); }

#[test]
fn a_world_without_elves_holds_together_for_three_centuries() { holds_together_without([8, 0, 8, 8]); }

#[test]
fn a_world_without_dwarves_holds_together_for_three_centuries() { holds_together_without([8, 8, 0, 8]); }

#[test]
fn a_world_without_orcs_holds_together_for_three_centuries() { holds_together_without([8, 8, 8, 0]); }

#[test]
fn a_world_of_humans_alone_holds_together_for_three_centuries() { holds_together_without([8, 0, 0, 0]); }
