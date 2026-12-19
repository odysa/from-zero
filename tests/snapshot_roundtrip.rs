use from_zero_sim::snapshot::{self, LoadError};
use from_zero_sim::World;

fn run(w: &mut World, days: u64) { for _ in 0..days { w.tick(); } }

/// Recompute the trailing checksum so a test reaches semantic validation.
fn reseal(mut b: Vec<u8>) -> Vec<u8> {
    let n = b.len() - 8;
    let sum = snapshot::fnv1a64(&b[..n]);
    b[n..].copy_from_slice(&sum.to_le_bytes());
    b
}

#[test]
fn save_load_continue_matches_uninterrupted_run() {
    for (seed, groups, firms, n, m) in [(42, 50, 6, 400, 500), (7, 20, 4, 31, 3650)] {
        let mut straight = World::new(seed, groups, firms);
        run(&mut straight, n + m);
        let mut first = World::new(seed, groups, firms);
        run(&mut first, n);
        let bytes = snapshot::save(&first);
        let mut resumed = snapshot::load(&bytes).expect("own save loads");
        assert_eq!(format!("{first:?}"), format!("{resumed:?}"), "load is exact");
        resumed.validate();
        run(&mut resumed, m);
        assert_eq!(snapshot::save(&straight), snapshot::save(&resumed), "seed {seed}: bytes differ");
        assert_eq!(format!("{straight:?}"), format!("{resumed:?}"));
    }
}

#[test]
fn save_is_deterministic_and_versioned() {
    let mut w = World::new(1, 10, 3);
    run(&mut w, 10);
    let a = snapshot::save(&w);
    assert_eq!(a, snapshot::save(&w.clone()));
    assert_eq!(&a[..4], b"FZSV");
    assert_eq!(snapshot::engine_of(&a).unwrap(), snapshot::ENGINE);
    let mut v2 = a.clone();
    v2[4] = 2;
    assert_eq!(snapshot::load(&v2).unwrap_err(), LoadError::UnsupportedVersion(2));
}

#[test]
fn every_truncation_is_rejected() {
    let mut w = World::new(3, 5, 2);
    run(&mut w, 35);
    let b = snapshot::save(&w);
    for len in 0..b.len() {
        assert!(snapshot::load(&b[..len]).is_err(), "prefix {len} accepted");
    }
    let mut longer = b.clone();
    longer.push(0);
    assert!(snapshot::load(&longer).is_err());
    assert!(snapshot::load(&reseal({ let mut x = b.clone(); x.insert(b.len() - 8, 0); x })).is_err());
}

#[test]
fn bit_flips_are_caught_by_checksum() {
    let mut w = World::new(3, 5, 2);
    run(&mut w, 35);
    let b = snapshot::save(&w);
    for i in 12..b.len() {
        let mut x = b.clone();
        x[i] ^= 0x10;
        assert!(snapshot::load(&x).is_err(), "flip at {i} accepted");
    }
}

#[test]
fn semantic_validation_rejects_tampered_saves() {
    let mut w = World::new(3, 5, 2);
    run(&mut w, 35);
    // Field offsets inside the body, after the 12-byte fixed header and engine string.
    let body = 12 + snapshot::ENGINE.len();
    let b = snapshot::save(&w);
    let set = |off: usize, v: i64| { let mut x = b.clone(); x[off..off + 8].copy_from_slice(&v.to_le_bytes()); reseal(x) };
    let fertility = body + 16;
    let housing = body + 48;
    let landlord = body + 56;
    let grain_price = body + 64;
    let pops_len = body + 64 + 32 + 23 * 8;
    let first_pop_account = pops_len + 8;
    let first_pop_children = first_pop_account + 8;
    let cases = [
        (set(fertility, 20_000), "fertility"),
        (set(housing, -1), "housing"),
        (set(landlord, 0), "landlord shares an account"),
        (set(landlord, 1 << 40), "landlord out of range"),
        (set(grain_price, 0), "zero price"),
        (set(pops_len, u32::MAX as i64), "huge POP count"),
        (set(pops_len, 4), "POP count shorter than data"),
        (set(first_pop_account, 1), "duplicate POP account"),
        (set(first_pop_children, w.pops[0].children + 1), "population identity"),
        (set(first_pop_children, -5), "negative headcount"),
    ];
    for (bytes, what) in cases {
        assert!(snapshot::load(&bytes).is_err(), "{what} accepted");
    }
}

#[test]
fn random_resealed_mutations_never_panic_and_survivors_are_runnable() {
    let mut w = World::new(9, 6, 2);
    run(&mut w, 65);
    let b = snapshot::save(&w);
    let mut state: u64 = 0x1234_5678;
    let mut next = || { state ^= state << 13; state ^= state >> 7; state ^= state << 17; state };
    let mut accepted = 0;
    for _ in 0..3_000 {
        let mut x = b.clone();
        for _ in 0..1 + next() % 3 {
            let i = 12 + (next() as usize) % (x.len() - 20);
            x[i] = next() as u8;
        }
        let x = reseal(x);
        let r = std::panic::catch_unwind(|| snapshot::load(&x));
        let loaded = r.expect("load panicked");
        if let Ok(mut world) = loaded {
            accepted += 1;
            let ran = std::panic::catch_unwind(move || { world.validate(); run(&mut world, 3); });
            assert!(ran.is_ok(), "accepted save panicked in validate/tick");
        }
    }
    // Some mutations are benign (e.g. RNG state, day counter); that is fine.
    eprintln!("accepted {accepted} of 3000 mutated saves");
}

// ---- boundary fixtures (review 7159bf25) ----

const BODY: usize = 12 + snapshot::ENGINE.len();
const INITIAL_POP: usize = BODY + 24;
const BIRTHS: usize = BODY + 32;
const DEATHS: usize = BODY + 40;

fn get(b: &[u8], off: usize) -> i64 { i64::from_le_bytes(b[off..off + 8].try_into().unwrap()) }
fn put(b: &mut [u8], off: usize, v: i64) { b[off..off + 8].copy_from_slice(&v.to_le_bytes()); }

#[test]
fn aggregate_inventory_is_bounded() {
    // World::new(3, 5, 2): accounts 0..5 POPs, 5..7 farms, 7..9 mills, 9..11 shops, 11 landlord.
    let mut w = World::new(3, 5, 2);
    run(&mut w, 35);
    let b = snapshot::save(&w);
    let accounts = 12;
    let inv = b.len() - 8 - accounts * 16;
    let grain = |account: usize| inv + account * 16;
    // Each slot is under the per-slot bound, but together they exceed the total bound.
    let mut x = b.clone();
    put(&mut x, grain(5), 600_000_000_000_000);
    put(&mut x, grain(6), 600_000_000_000_000);
    assert_eq!(snapshot::load(&reseal(x)).unwrap_err(), LoadError::Invalid("total stock of a good above limit"));
    let mut x = b.clone();
    put(&mut x, grain(5), snapshot::MAX_TOTAL_GOOD + 1);
    assert!(snapshot::load(&reseal(x)).is_err());
    // At the bound (one slot), the save loads and a tick runs without overflow.
    let mut x = b.clone();
    put(&mut x, grain(5), snapshot::MAX_TOTAL_GOOD - w.stock(0) + get(&b, grain(5)));
    let mut ok = snapshot::load(&reseal(x)).expect("at-bound stock loads");
    run(&mut ok, 2);
    ok.validate();
}

#[test]
fn day_is_bounded() {
    let mut w = World::new(3, 5, 2);
    run(&mut w, 3);
    for (day, accept) in [(snapshot::MAX_DAY, true), (snapshot::MAX_DAY + 1, false), (u64::MAX, false), (1 << 63, false)] {
        w.day = day;
        assert_eq!(snapshot::load(&snapshot::save(&w)).is_ok(), accept, "day {day}");
    }
}

#[test]
fn population_counters_are_bounded_with_headroom() {
    let mut w = World::new(11, 8, 3);
    run(&mut w, 29); // the next tick runs the monthly demographic update
    let b = snapshot::save(&w);
    let pop = w.population();
    let births = get(&b, BIRTHS);
    let max = snapshot::MAX_COUNTER;
    // project lead's case: initial = i64::MAX with deaths chosen so the identity holds.
    let mut x = b.clone();
    put(&mut x, INITIAL_POP, i64::MAX);
    put(&mut x, DEATHS, (i64::MAX as i128 + births as i128 - pop as i128) as i64);
    assert!(snapshot::load(&reseal(x)).is_err(), "i64::MAX initial population accepted");
    // Counters at the bound, identity intact: accepted, and the day-29 tick is safe.
    for (initial, births_v, deaths) in [(max, births, max + births - pop), (pop, max, max)] {
        let mut x = b.clone();
        put(&mut x, INITIAL_POP, initial);
        put(&mut x, BIRTHS, births_v);
        put(&mut x, DEATHS, deaths);
        let mut loaded = snapshot::load(&reseal(x)).expect("at-bound counters load");
        assert_eq!(loaded.day, 29);
        let d = loaded.tick();
        assert!(d.births > 0 || d.deaths > 0, "demographic update ran");
        loaded.validate();
    }
    // One past the bound is rejected.
    let mut x = b.clone();
    put(&mut x, INITIAL_POP, max + 1);
    put(&mut x, DEATHS, max + 1 + births - pop);
    assert!(snapshot::load(&reseal(x)).is_err());
}
