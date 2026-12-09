//! Herds, fisheries, sea salt, wool and cloth (rules 30): a town's food is what its ploughmen, fishers and herders made;
//! herds give meat, milk and wool, are thinned by raiders and murrain and grow back over years; ports fish the open sea
//! and salt the catch for sale; sea salt is made only on warm, dry coasts; and cloth is woven of wool and sold between
//! towns.

use _core::economy::{herd_grows, HERD_GROWTH, MURRAIN_MOST, RAIDED_HERD};
use _core::engine::seed_state;
use _core::goods::*;
use _core::state::State;

const W: usize = 120;
const H: usize = 68;

fn world(seed: u64, years: i64) -> State {
    let (s, i) = seed_state(seed);
    let mut st = State::new_world(W, H, s, i);
    st.run_years(years);
    st
}

fn live(st: &State) -> Vec<usize> { (0..st.towns.len()).filter(|&t| st.towns[t].alive).collect() }

/// A town's food is the grain of its tilled land, the fish of its waters and catch, and the meat and milk of its herds,
/// each made by those who make it, and nothing else: in every town of three worlds that has had a land's year, every
/// decade of two centuries. Herds
/// give meat and wool, and ports' fleets salt fish for sale, in every world.
#[test]
fn herds_and_fisheries_make_meat_wool_and_fish() {
    for seed in [1u64, 3, 5] {
        let mut st = world(seed, 0);
        for _ in 0..20 {
            st.run_years(10);
            // (a town founded this year has not yet had a land's year: it holds what its founders brought)
            for t in live(&st).into_iter().filter(|&t| st.towns[t].founded < st.year) {
                let s = &st.towns[t];
                let sum: f64 = s.made.iter().sum();
                assert!((s.food_prod - sum).abs() <= 1e-9 * s.food_prod.max(1.0), "seed {seed} year {}: {} grew {} and made {:?}", st.year, s.name, s.food_prod, s.made);
                assert!(s.made.iter().all(|&x| x >= 0.0 && x.is_finite()) && s.herd.is_some_and(|h| h >= 0.0 && h.is_finite()), "seed {seed} year {}: {} made {:?} with a herd of {:?}", st.year, s.name, s.made, s.herd);
            }
        }
        let towns = live(&st);
        let meat: f64 = towns.iter().map(|&t| st.towns[t].made[2]).sum();
        let fish: f64 = towns.iter().map(|&t| st.towns[t].made[1]).sum();
        let food: f64 = towns.iter().map(|&t| st.towns[t].food_prod).sum();
        assert!(meat > 0.02 * food && meat < 0.4 * food, "seed {seed}: the herds gave {meat:.0} of {food:.0} loads of food");
        assert!(fish > 0.0, "seed {seed}: no town fished");
        assert!(st.trade.made.0[FISH] > 0.0 && st.trade.made.0[WOOL] > 0.0, "seed {seed}: the fleets salted {} loads of fish and the herds gave {} sacks of wool", st.trade.made.0[FISH], st.trade.made.0[WOOL]);
        assert!(towns.iter().any(|&t| st.towns[t].port && st.towns[t].made[1] > 0.0), "seed {seed}: no port ate fish of its own");
    }
}

/// Raiders who take a town drive off `RAIDED_HERD` of its beasts; a herd grows back toward what its pasture carries, from
/// half to nine tenths in about eleven years, and no further; one above its pasture is culled back toward it.
#[test]
fn a_raid_thins_a_herd_that_then_grows_back() {
    let mut st = world(2, 60);
    let t = live(&st).into_iter().filter(|&t| st.towns[t].herd.unwrap_or(0.0) > 10.0 && st.towns[t].pop > 200.0)
        .max_by(|&a, &b| st.towns[a].herd.unwrap_or(0.0).total_cmp(&st.towns[b].herd.unwrap_or(0.0))).expect("no town with a herd at year 60");
    let before = st.towns[t].herd.unwrap();
    let m = st.new_monster("troll", st.towns[t].pos, 1e9, Some("the Test Troll".into()), &[], true, false);
    st.assault(m, t, 0.0);
    assert_eq!(st.towns[t].raided, Some("lost"), "the troll did not take {}", st.towns[t].name);
    let after = st.towns[t].herd.unwrap();
    assert!((after - before * (1.0 - RAIDED_HERD)).abs() <= 1e-9 * before, "{} had {before:.1} head and has {after:.1} after the raid", st.towns[t].name);
    // the herd's year, from half its pasture
    let carries = 1000.0;
    let mut h = 0.5 * carries;
    let mut years = 0;
    while h < 0.9 * carries { h = herd_grows(h, carries); years += 1; assert!(h <= carries, "a herd grew past its pasture"); }
    assert!((9..=13).contains(&years), "half to nine tenths took {years} years at {HERD_GROWTH} a year");
    for _ in 0..200 { h = herd_grows(h, carries); }
    assert!(h <= carries && h > 0.999 * carries, "a herd left to itself holds {h:.1} of a pasture of {carries}");
    assert!(herd_grows(2.0 * carries, carries) < 2.0 * carries && herd_grows(0.0, carries) > 0.0, "a herd above its pasture is not culled, or one wiped out never comes back");
}

/// A murrain falls on a landmass and thins its herds by a fifth to three fifths, then they grow back: in the year it is
/// told, the landmass's beasts are fewer than the year before by at least what it killed, less a year's growth; and
/// the chronicle tells it. Worlds are grown until one comes.
#[test]
fn a_murrain_thins_the_herds_of_a_land() {
    let mut seen = 0;
    for seed in 1..=8u64 {
        let mut st = world(seed, 20);
        for _ in 0..200 {
            // the herds of the towns that grazed beasts before the year: a town founded on the land since brings a full
            // herd of its own in its first year, which no murrain thinned
            let stood: Vec<usize> = live(&st).into_iter().filter(|&t| st.towns[t].herd.is_some()).collect();
            let heads = |st: &State, land: i32| -> f64 { stood.iter().filter(|&&t| st.towns[t].alive && st.towns[t].landmass == land).map(|&t| st.towns[t].herd.unwrap_or(0.0)).sum() };
            let lands: Vec<(i32, f64)> = { let mut v: Vec<i32> = live(&st).iter().map(|&t| st.towns[t].landmass).collect(); v.sort_unstable(); v.dedup(); v.into_iter().map(|l| (l, heads(&st, l))).collect() };
            let n = st.murrains.len();
            st.run_years(1);
            if st.murrains.len() == n { continue; }
            let (year, land, kill) = *st.murrains.last().unwrap();
            assert_eq!(year, st.year);
            assert!((0.2..=MURRAIN_MOST).contains(&kill), "a murrain killed {kill}");
            let was = lands.iter().find(|x| x.0 == land).map_or(0.0, |x| x.1);
            let now = heads(&st, land);
            assert!(now <= was * (1.0 - kill) * (1.0 + HERD_GROWTH) + 1.0, "seed {seed} year {}: a murrain killing {:.0}% left {now:.0} of {was:.0} head", st.year, 100.0 * kill);
            assert!(st.log.iter().rev().take(400).any(|e| e.0 == st.year && e.2.starts_with("**Murrain.**")), "seed {seed} year {}: the murrain went untold", st.year);
            seen += 1;
            if seen >= 2 { return; }
        }
    }
    panic!("only {seen} murrains in eight worlds of two centuries: the test proved too little");
}

/// Sea salt is made only in the pans of a port on a warm, dry coast; mined salt and brine springs are as they were. In
/// worlds that have both, ports with pans make salt from the sea and ports without make none.
#[test]
fn sea_salt_comes_only_from_warm_dry_coasts() {
    let (mut pans, mut others) = (0, 0);
    for seed in [1u64, 2, 3, 4] {
        let st = world(seed, 40);
        for t in live(&st) {
            let s = &st.towns[t];
            let warm_dry = st.salt_pans(t);
            // (the pans make nothing in a summer wet enough to drown them)
            let drowned = 1.6 - 0.6 * st.climate.at(&st.climate.p, s.pos) <= 0.0;
            assert_eq!(st.sea_salt(t, 10.0) > 0.0, warm_dry && !drowned, "seed {seed}: {} (port {}) makes sea salt where it should not, or none where it should", s.name, s.port);
            if warm_dry { assert!(s.port, "{} has salt pans and no shore", s.name); }
            let made = st.scratch.land_goods.get(t).map_or(0.0, |x| x[2]);
            if !warm_dry { assert_eq!(made, 0.0, "seed {seed}: {} made {made} loads of sea salt without pans", s.name); }
            if s.port { if warm_dry && made > 0.0 { pans += 1; } else if !warm_dry { others += 1; } }
        }
    }
    assert!(pans > 0 && others > 0, "{pans} ports made sea salt and {others} could not: the test proved nothing");
}

/// Cloth is woven of wool: with no wool come to any loom last year, no cloth is made this year, while the same world
/// left alone weaves it and sells it between towns. And cloth sells far: among the busiest lanes of the next twenty
/// years some goes beyond a town's neighbours, two links or more. (Until rules 39 this asked that cloth go as far as
/// grain, in one year and then in six; grain bought against hunger goes farther in most worlds, and the claim held by
/// chance where it held.) The weavers' guilds' privileges are lifted: a guild that holds its cloth dear and keeps
/// others' out sells it less far (rules 40), which is the guilds' doing and not the cloth's. Whose cloth goes far in
/// which twenty years is a world's own history (under rules 46 seeds 1 to 8 send it 3, 0, 2, 4, 2, 3, 3 and 6 links),
/// so the test looks rather than resting on one: the first of seeds 1 to 8 that weaves, sells and sends its cloth two
/// links. No world tried weaves without wool.
#[test]
fn cloth_is_woven_of_wool_and_sold_far() {
    let mut reach: Vec<(u64, Option<usize>)> = vec![];
    for seed in 1..=8u64 {
        let st = world(seed, 100);
        let at = st.to_snapshot("");
        let (mut bare, _) = State::from_snapshot(&at).unwrap_or_else(|e| panic!("{e}"));
        let (mut kept, _) = State::from_snapshot(&at).unwrap_or_else(|e| panic!("{e}"));
        for m in bare.trade.markets.iter_mut() { m.supply.0[WOOL] = 0.0; }
        bare.run_years(1);
        kept.run_years(1);
        assert_eq!(bare.trade.made.0[CLOTH], 0.0, "seed {seed}: with no wool at any loom, {} broadcloths were woven", bare.trade.made.0[CLOTH]);
        // a world that weaves no cloth yet, or sells none of it to another town, says nothing of how far cloth goes
        if !(kept.trade.made.0[CLOTH] > 0.0 && kept.trade.used.0[WOOL] > 0.0 && kept.trade.moved.0[CLOTH] > 0.0) { reach.push((seed, None)); continue; }
        let mut far = 0;
        for _ in 0..20 {
            for c in kept.chapters.iter_mut().filter(|c| c.kind == "weavers") { c.privileges = 0; }
            far = far.max(kept.trade.lanes.iter().filter(|l| l.good as usize == CLOTH).map(|l| l.links as usize).max().unwrap_or(0));
            kept.run_years(1);
        }
        reach.push((seed, Some(far)));
        if far >= 2 { return; }
    }
    panic!("in none of seeds 1 to 8 did a world weave cloth of wool, sell it between towns and send it two links or more in twenty years: cloth sells far for its worth (seed, links; none where it wove or sold no cloth): {reach:?}");
}

/// Fish and meat are no longer a slice of the grain no one made: the fleets' salted catch and the herds' meat are sold
/// between towns, and neither is dear beyond three times its base at year 200, as both were before. What a food costs
/// in one world is that world's own history (under rules 46 fish stands at 0.45 to 0.69 times its base in seeds 1 to 6
/// and meat at 1.93 to 2.31), so the claim is of the middle world of six and not of one chosen: in most of the six fish
/// is sold between towns and meat is offered, and the middle price of each is under three times its base.
#[test]
fn fish_and_meat_are_made_and_sold() {
    let worlds: Vec<State> = std::thread::scope(|s| {
        let runs: Vec<_> = (1..=6u64).map(|seed| s.spawn(move || world(seed, 200))).collect();
        runs.into_iter().map(|h| h.join().unwrap_or_else(|e| std::panic::resume_unwind(e))).collect()
    });
    let (fish, meat) = (worlds.iter().filter(|st| st.trade.moved.0[FISH] > 0.0).count(), worlds.iter().filter(|st| st.trade.made.0[MEAT] > 0.0).count());
    assert!(fish >= 4 && meat >= 4, "fish was sold between towns in {fish} worlds of six, and meat offered in {meat}");
    for g in [FISH, MEAT] {
        let mut rel: Vec<f64> = worlds.iter().map(|st| st.trade.world.0[g] / GOODS[g].base).collect();
        rel.sort_by(f64::total_cmp);
        let middle = (rel[2] + rel[3]) / 2.0;
        assert!(middle > 0.0 && middle < 3.0, "{} is {middle:.2} times its base in the middle world of six (each: {rel:.2?})", GOODS[g].name);
    }
}
