//! One history, whatever a world remembers (rules 46, `memory.rs`): a seed grown under two memories, a year at a time,
//! and the first year in which the two worlds are not one. After every year it holds the dice against each other, and
//! a print of the roll's length, of the living (who they are, their realm, home and spouse), of every realm (its ruler,
//! gold, treasury and towns) and of every town (whose it is, its people, its food and its name). A memory of 0 forgets
//! nothing. It prints one line for each seed: how long the two grew as one, or the year they parted and in what, and
//! how many people each had forgotten by then (two worlds that have forgotten no one prove nothing).
//!
//!     cargo run --release -p ageforge_core --example memory -- [--seeds 1,4] [--years 1300] [--size 240x135] [--memories 200,1000]

use _core::engine::seed_state;
use _core::state::State;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

fn arg(args: &[String], key: &str) -> Option<String> { args.iter().position(|a| a == key).and_then(|i| args.get(i + 1).cloned()) }

fn hash<T: Hash>(x: T) -> u64 {
    let mut d = DefaultHasher::new();
    x.hash(&mut d);
    d.finish()
}

/// What must be the same whatever is forgotten, part by part.
fn print_of(st: &State) -> Vec<(String, u64)> {
    let living: Vec<(usize, &str, usize, usize, usize)> = st.living.iter().map(|&c| { let p = &st.chars[c]; (c, p.name.as_str(), p.realm, p.home, p.spouse) }).collect();
    let mut out = vec![("the roll's length".to_string(), st.chars.len() as u64), ("the living".to_string(), hash(&living))];
    for k in &st.realms {
        let towns = st.towns.iter().filter(|t| t.alive && t.realm == k.id).count();
        out.push((format!("realm {}", k.id), hash((k.ruler, k.extinct, k.gold.to_bits(), &k.treasury, towns))));
    }
    for t in &st.towns { out.push((format!("town {}", t.id), hash((t.alive, t.realm, t.pop.to_bits(), t.food.to_bits(), &t.name)))); }
    out
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let seeds: Vec<u64> = arg(&args, "--seeds").map_or(vec![1], |s| s.split(',').map(|n| n.parse().expect("--seeds N,N")).collect());
    let years: i64 = arg(&args, "--years").map_or(1300, |s| s.parse().expect("--years N"));
    let (w, h): (usize, usize) = arg(&args, "--size").map_or((240, 135), |s| {
        let (w, h) = s.split_once('x').expect("--size WxH");
        (w.parse().expect("--size WxH"), h.parse().expect("--size WxH"))
    });
    let (a, b): (i64, i64) = arg(&args, "--memories").map_or((200, 1000), |s| {
        let (a, b) = s.split_once(',').expect("--memories A,B");
        (a.parse().expect("--memories A,B"), b.parse().expect("--memories A,B"))
    });
    for seed in seeds {
        let (s, i) = seed_state(seed);
        let (mut x, mut y) = (State::new_world(w, h, s, i), State::new_world(w, h, s, i));
        x.memory_years = a;
        y.memory_years = b;
        let mut told = format!("one history for {years} years");
        for _ in 0..years {
            x.run_years(1);
            y.run_years(1);
            if (x.rng.state, x.mind_rng.state) != (y.rng.state, y.mind_rng.state) {
                told = format!("the dice part in year {}", x.year);
                break;
            }
            let (px, py) = (print_of(&x), print_of(&y));
            if px != py {
                let parts: Vec<&str> = px.iter().zip(&py).filter(|(p, q)| p != q).map(|(p, _)| p.0.as_str()).take(8).collect();
                let more = if px.len() != py.len() { "; they do not hold the same realms and towns" } else { "" };
                told = format!("the worlds part in year {} with the dice still as one, in {}{more}", x.year, parts.join(", "));
                break;
            }
        }
        println!("seed {seed} at {w} x {h}, memories of {a} and {b} years: {told}; forgotten by then, {} and {} people", x.forgotten.people, y.forgotten.people);
    }
}
