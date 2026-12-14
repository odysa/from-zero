//! Write a native save for cross-checking WASM determinism:
//! cargo run --release --example native_save -- <seed> <groups> <firms> <days> <out>
use from_zero_sim::{snapshot, World};

fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.len() != 6 {
        eprintln!("usage: native_save <seed> <groups> <firms> <days> <out>");
        std::process::exit(2);
    }
    let p = |i: usize| a[i].parse::<u64>().expect("unsigned integer");
    let mut w = World::new(p(1), p(2) as usize, p(3) as usize);
    for _ in 0..p(4) { w.tick(); }
    std::fs::write(&a[5], snapshot::save(&w)).expect("write save");
}
