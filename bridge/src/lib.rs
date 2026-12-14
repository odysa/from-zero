//! Dependency-free C ABI over `from_zero_sim` for a browser Web Worker.
//!
//! One world per WASM instance. All entry points take and return 32-bit
//! integers (plus pointers into linear memory). Every scalar argument is
//! range-checked here before it reaches the engine, whose `assert!`s would
//! otherwise trap. Save bytes are untrusted and fully validated by
//! `snapshot::load`. Pointer arguments are NOT validated: the ABI assumes a
//! trusted host (our Worker) that passes only buffers it obtained from
//! `fz_alloc` with the same length, initialized before `fz_load`.
//! A trap (engine invariant failure) leaves the instance unusable; the Worker
//! must re-instantiate the module and reload its last good save.
//!
//! Status codes: 0 OK, 1 NO_WORLD, 2 BAD_ARG, 10..=16 save-load errors
//! (see `snapshot::LoadError::code`). `fz_error_ptr/len` give a UTF-8 message
//! for the most recent failure.

use from_zero_sim::snapshot::{self, MAX_DAY, MAX_SAVE_BYTES};
use from_zero_sim::World;
use std::cell::RefCell;

pub const ABI_VERSION: u32 = 1;
pub const OK: u32 = 0;
pub const NO_WORLD: u32 = 1;
pub const BAD_ARG: u32 = 2;
/// The next tick would leave the supported (save/reloadable) state space.
pub const LIMIT: u32 = 3;

/// Upper bound on days per `fz_step` call, so one call cannot block a Worker
/// for minutes and cancellation between calls stays responsive.
pub const MAX_STEP_DAYS: u32 = 3_650;
pub const MAX_GROUPS: u32 = 100_000;
pub const MAX_FIRMS_PER_SECTOR: u32 = 100_000;
pub const MAX_HOUSING_PER_CALL: u32 = 10_000_000;

/// Field order of the stats vector (i64 each). Version 1; append-only.
pub const STATS_FIELDS: &str = "stats_version,day,population,adults,employed,\
grain_price,wholesale_food_price,retail_food_price,daily_rent,\
food_consumed,food_demand,food_supply,food_traded,\
housing_occupied,housing_demand,housing_units,\
wages,rent_paid,dividends,births,deaths,cash_total";
const STATS_LEN: usize = 22;

struct State {
    world: Option<World>,
    stats: Vec<i64>,
    save: Vec<u8>,
    error: String,
}

thread_local! {
    static STATE: RefCell<State> = RefCell::new(State {
        world: None, stats: vec![0; STATS_LEN], save: Vec::new(), error: String::new(),
    });
}

fn with<R>(f: impl FnOnce(&mut State) -> R) -> R { STATE.with(|s| f(&mut s.borrow_mut())) }

fn fail(s: &mut State, code: u32, msg: impl Into<String>) -> u32 {
    s.error = msg.into();
    code
}

fn refresh_stats(s: &mut State) {
    let Some(w) = &s.world else { return };
    let d = w.last;
    let v = [
        1, w.day as i64, w.population(), w.adults(), w.workers(),
        w.prices.grain, w.prices.wholesale_food, w.prices.retail_food, w.prices.daily_rent,
        d.food_consumed, d.retail_food.demand, d.retail_food.supply, d.retail_food.traded,
        d.housing_occupied, d.housing_demand, w.housing_units,
        d.wages, d.rent_paid, d.dividends, d.births, d.deaths, w.cash_total(),
    ];
    s.stats.copy_from_slice(&v);
}

#[no_mangle]
pub extern "C" fn fz_abi_version() -> u32 { ABI_VERSION }
#[no_mangle]
pub extern "C" fn fz_max_step_days() -> u32 { MAX_STEP_DAYS }

/// Create a new world, replacing any current one.
#[no_mangle]
pub extern "C" fn fz_new(seed_lo: u32, seed_hi: u32, groups: u32, firms_per_sector: u32) -> u32 {
    with(|s| {
        if !(1..=MAX_GROUPS).contains(&groups) {
            return fail(s, BAD_ARG, format!("groups must be 1..={MAX_GROUPS}"));
        }
        if !(1..=MAX_FIRMS_PER_SECTOR).contains(&firms_per_sector) {
            return fail(s, BAD_ARG, format!("firms per sector must be 1..={MAX_FIRMS_PER_SECTOR}"));
        }
        let seed = (seed_hi as u64) << 32 | seed_lo as u64;
        let w = World::new(seed, groups as usize, firms_per_sector as usize);
        // Every state the ABI exposes must be save/reloadable.
        if let Err(e) = snapshot::validate_world(&w) {
            return fail(s, LIMIT, format!("new world outside supported range: {e}"));
        }
        s.world = Some(w);
        refresh_stats(s);
        OK
    })
}

/// Advance up to `days`, capped at MAX_STEP_DAYS and at the supported day
/// limit `snapshot::MAX_DAY`. Returns days actually run.
///
/// Advancement is transactional per tick: after each tick the world must
/// still pass `snapshot::validate_world` (the exact load criterion), so every
/// state this ABI exposes can be saved and reloaded. If a tick would leave
/// that space, the world is restored to the last valid day (by replaying from
/// a clone taken at the start of the call; the engine is deterministic), the
/// call returns the days that were valid, and the error is LIMIT.
#[no_mangle]
pub extern "C" fn fz_step(days: u32) -> u32 {
    with(|s| {
        let Some(w) = s.world.as_mut() else { fail(s, NO_WORLD, "no world"); return 0 };
        let left = MAX_DAY.saturating_sub(w.day);
        let n = (days.min(MAX_STEP_DAYS) as u64).min(left) as u32;
        if n == 0 && days > 0 {
            fail(s, LIMIT, format!("day limit {MAX_DAY} reached"));
            return 0;
        }
        let start = w.clone();
        let mut valid = 0;
        let mut limit = None;
        for _ in 0..n {
            w.tick();
            match snapshot::validate_world(w) {
                Ok(()) => valid += 1,
                Err(e) => { limit = Some(e); break; }
            }
        }
        if let Some(e) = limit {
            *w = start;
            for _ in 0..valid { w.tick(); }
            let day = w.day;
            fail(s, LIMIT, format!("stopped at day {day}: the next day leaves the supported range ({e})"));
        }
        refresh_stats(s);
        valid
    })
}

#[no_mangle]
pub extern "C" fn fz_has_world() -> u32 { with(|s| s.world.is_some() as u32) }
#[no_mangle]
pub extern "C" fn fz_stats_ptr() -> *const i64 { with(|s| s.stats.as_ptr()) }
#[no_mangle]
pub extern "C" fn fz_stats_len() -> u32 { STATS_LEN as u32 }
#[no_mangle]
pub extern "C" fn fz_stats_fields_ptr() -> *const u8 { STATS_FIELDS.as_ptr() }
#[no_mangle]
pub extern "C" fn fz_stats_fields_len() -> u32 { STATS_FIELDS.len() as u32 }
#[no_mangle]
pub extern "C" fn fz_error_ptr() -> *const u8 { with(|s| s.error.as_ptr()) }
#[no_mangle]
pub extern "C" fn fz_error_len() -> u32 { with(|s| s.error.len() as u32) }

/// Monthly births per million adults, 0..=10_000.
#[no_mangle]
pub extern "C" fn fz_set_fertility(ppm: u32) -> u32 {
    with(|s| {
        if ppm > 10_000 { return fail(s, BAD_ARG, "fertility must be 0..=10000 ppm"); }
        let Some(w) = s.world.as_mut() else { return fail(s, NO_WORLD, "no world") };
        w.set_fertility(ppm as i64);
        OK
    })
}

#[no_mangle]
pub extern "C" fn fz_add_housing(units: u32) -> u32 {
    with(|s| {
        if units > MAX_HOUSING_PER_CALL {
            return fail(s, BAD_ARG, format!("at most {MAX_HOUSING_PER_CALL} units per call"));
        }
        let Some(w) = s.world.as_mut() else { return fail(s, NO_WORLD, "no world") };
        if w.housing_units.checked_add(units as i64).map_or(true, |h| h > 1_000_000_000_000) {
            return fail(s, BAD_ARG, "housing stock limit reached");
        }
        w.add_housing(units as i64);
        refresh_stats(s);
        OK
    })
}

/// Serialize the current world into the bridge's save buffer. Returns its
/// length (read it at `fz_save_ptr`), or 0 if there is no world.
#[no_mangle]
pub extern "C" fn fz_save() -> u32 {
    with(|s| {
        let Some(w) = &s.world else { fail(s, NO_WORLD, "no world"); return 0 };
        s.save = snapshot::save(w);
        s.save.len() as u32
    })
}
#[no_mangle]
pub extern "C" fn fz_save_ptr() -> *const u8 { with(|s| s.save.as_ptr()) }

/// Validate and load a save from linear memory. On any error the current
/// world is left untouched.
///
/// # Safety
/// Trusted host only: `ptr..ptr+len` must be an initialized buffer obtained
/// from `fz_alloc(len)`. The bytes themselves are untrusted and validated.
#[no_mangle]
pub unsafe extern "C" fn fz_load(ptr: *const u8, len: u32) -> u32 {
    let bytes = if len == 0 { &[][..] } else { std::slice::from_raw_parts(ptr, len as usize) };
    load_bytes(bytes)
}

pub fn load_bytes(bytes: &[u8]) -> u32 {
    with(|s| match snapshot::load(bytes) {
        Ok(w) => { s.world = Some(w); refresh_stats(s); OK }
        Err(e) => fail(s, e.code(), e.to_string()),
    })
}

/// Allocate `len` bytes for the host to write into (a save to load).
/// Returns null if `len` exceeds the save size limit or memory is exhausted;
/// the size check happens before any allocation.
#[no_mangle]
pub extern "C" fn fz_alloc(len: u32) -> *mut u8 {
    if len as usize > MAX_SAVE_BYTES {
        with(|s| fail(s, snapshot::LoadError::TooLarge.code(), snapshot::LoadError::TooLarge.to_string()));
        return std::ptr::null_mut();
    }
    let mut v = Vec::<u8>::new();
    if v.try_reserve_exact(len as usize).is_err() {
        with(|s| fail(s, BAD_ARG, "out of memory allocating save buffer"));
        return std::ptr::null_mut();
    }
    let p = v.as_mut_ptr();
    std::mem::forget(v);
    p
}

#[no_mangle]
pub extern "C" fn fz_max_save_bytes() -> u32 { MAX_SAVE_BYTES as u32 }

/// # Safety
/// `ptr` and `len` must come from a single successful `fz_alloc(len)` call
/// (trusted host). Null is ignored.
#[no_mangle]
pub unsafe extern "C" fn fz_free(ptr: *mut u8, len: u32) {
    if ptr.is_null() { return; }
    drop(Vec::from_raw_parts(ptr, 0, len as usize));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn error() -> String { with(|s| s.error.clone()) }
    fn stats() -> Vec<i64> { with(|s| s.stats.clone()) }

    #[test]
    fn abi_round_trip_and_rejections() {
        assert_eq!(STATS_FIELDS.split(',').count(), STATS_LEN);
        assert_eq!(fz_step(5), 0);
        assert_eq!(fz_save(), 0);
        assert_eq!(fz_new(42, 0, 0, 1), BAD_ARG);
        assert_eq!(fz_new(42, 0, 10, MAX_FIRMS_PER_SECTOR + 1), BAD_ARG);
        assert_eq!(fz_new(42, 0, 20, 4), OK);
        assert_eq!(fz_step(u32::MAX), MAX_STEP_DAYS);
        assert_eq!(stats()[1], MAX_STEP_DAYS as i64);
        assert_eq!(fz_set_fertility(10_001), BAD_ARG);
        assert_eq!(fz_set_fertility(1_000), OK);
        let n = fz_save() as usize;
        let saved = with(|s| s.save.clone());
        assert_eq!(saved.len(), n);
        let before = stats();
        // Malformed imports fail with a message and leave the world unchanged.
        for bad in [&b""[..], b"FZSV", b"nope-not-a-save", &saved[..n - 1]] {
            assert_ne!(load_bytes(bad), OK);
            assert!(!error().is_empty());
            assert_eq!(stats(), before);
        }
        let mut corrupt = saved.clone();
        corrupt[40] ^= 1;
        assert_eq!(load_bytes(&corrupt), 14);
        assert_eq!(fz_step(10), 10);
        assert_eq!(load_bytes(&saved), OK);
        assert_eq!(stats(), before);
    }

    fn reseal(mut b: Vec<u8>) -> Vec<u8> {
        let n = b.len() - 8;
        let sum = snapshot::fnv1a64(&b[..n]);
        b[n..].copy_from_slice(&sum.to_le_bytes());
        b
    }
    fn get(b: &[u8], off: usize) -> i64 { i64::from_le_bytes(b[off..off + 8].try_into().unwrap()) }
    fn put(b: &mut [u8], off: usize, v: i64) { b[off..off + 8].copy_from_slice(&v.to_le_bytes()); }
    const BODY: usize = 12 + snapshot::ENGINE.len();
    const INITIAL_POP: usize = BODY + 24;
    const BIRTHS: usize = BODY + 32;
    const DEATHS: usize = BODY + 40;
    const FIRST_POP_CHILDREN: usize = BODY + 64 + 32 + 23 * 8 + 8 + 8;
    const FIRST_POP_ADULTS: usize = FIRST_POP_CHILDREN + 8;

    fn current_save() -> Vec<u8> { let n = fz_save() as usize; with(|s| s.save[..n].to_vec()) }

    /// Load `bytes` (must be accepted), then step across the day-29 demographic
    /// update: the bridge must stop at the last valid day, keep that world, and
    /// the world it exposes must save and reload.
    fn assert_stops_safely(bytes: Vec<u8>) {
        assert_eq!(load_bytes(&bytes), OK, "fixture must load: {}", error());
        let before = stats();
        assert_eq!(before[1], 29);
        let ran = fz_step(30);
        assert_eq!(ran, 0, "the demographic tick should hit the limit");
        assert!(error().contains("supported range"), "{}", error());
        assert_eq!(stats(), before, "world must be unchanged");
        let again = current_save();
        assert_eq!(again, bytes, "exposed world is the loaded world");
        assert_eq!(load_bytes(&again), OK);
    }

    /// Day-29 save whose first POP has `adults` adults (and `children`
    /// children), with the population identity kept by adjusting the
    /// initial population. Large bands make the month-end flows certain.
    fn fixture(children: Option<i64>, adults: i64) -> (Vec<u8>, i64) {
        let mut w = World::new(11, 8, 3);
        for _ in 0..29 { w.tick(); }
        let mut b = snapshot::save(&w);
        let c0 = get(&b, FIRST_POP_CHILDREN);
        let a0 = get(&b, FIRST_POP_ADULTS);
        let c1 = children.unwrap_or(c0);
        put(&mut b, FIRST_POP_CHILDREN, c1);
        put(&mut b, FIRST_POP_ADULTS, adults);
        let initial = get(&b, INITIAL_POP) + (c1 - c0) + (adults - a0);
        put(&mut b, INITIAL_POP, initial);
        let pop = w.population() + (c1 - c0) + (adults - a0);
        (b, pop)
    }

    #[test]
    fn counters_at_the_bound_stop_safely_at_month_end() {
        // 10^6 adults at 1,800 ppm give ~1,800 births at the month-end tick.
        let (mut x, pop) = fixture(None, 1_000_000);
        let max = snapshot::MAX_COUNTER;
        put(&mut x, BIRTHS, max);
        put(&mut x, DEATHS, max);
        put(&mut x, INITIAL_POP, pop);
        let x = reseal(x);
        let mut raw = snapshot::load(&x).expect("at-bound counters load");
        raw.tick();
        assert!(snapshot::load(&snapshot::save(&raw)).is_err(), "fixture must actually cross the bound");
        assert_stops_safely(x);
    }

    #[test]
    fn headcount_at_the_bound_stops_safely_at_month_end() {
        // 10^9 children mature at 4,630 ppm (~4.6M) into an adult band 1,000 below the bound;
        // adult deaths and retirement (~2M) do not offset it.
        let max = snapshot::MAX_HEADCOUNT;
        let (x, _) = fixture(Some(max), max - 1_000);
        let x = reseal(x);
        let mut raw = snapshot::load(&x).expect("at-bound headcount loads");
        raw.tick();
        assert!(snapshot::load(&snapshot::save(&raw)).is_err(), "fixture must actually cross the bound");
        assert_stops_safely(x);
    }

    #[test]
    fn every_exposed_state_reloads() {
        assert_eq!(fz_new(3, 0, 40, 5), OK);
        assert_eq!(load_bytes(&current_save()), OK);
        for _ in 0..40 {
            assert_eq!(fz_step(97), 97);
            let b = current_save();
            assert_eq!(load_bytes(&b), OK, "{}", error());
            assert_eq!(current_save(), b);
        }
        assert_eq!(fz_add_housing(1_000), OK);
        assert_eq!(load_bytes(&current_save()), OK);
        // Largest worlds fz_new accepts are valid too.
        assert_eq!(fz_new(1, 0, MAX_GROUPS, 1), OK);
        assert_eq!(fz_new(1, 0, 1, MAX_FIRMS_PER_SECTOR), OK);
        assert_eq!(load_bytes(&current_save()), OK);
    }

    #[test]
    fn oversized_alloc_is_refused_before_allocating() {
        assert!(fz_alloc(u32::MAX).is_null());
        assert!(fz_alloc(MAX_SAVE_BYTES as u32 + 1).is_null());
        assert!(error().contains("exceeds"));
        let p = fz_alloc(16);
        assert!(!p.is_null());
        unsafe { fz_free(p, 16); fz_free(std::ptr::null_mut(), 0); }
    }

    #[test]
    fn stepping_stops_at_the_day_limit() {
        let mut w = World::new(5, 10, 3);
        w.tick();
        w.day = MAX_DAY - 2;
        assert_eq!(load_bytes(&snapshot::save(&w)), OK);
        assert_eq!(fz_step(10), 2);
        assert_eq!(stats()[1], MAX_DAY as i64);
        assert_eq!(fz_step(1), 0);
        assert!(error().contains("day limit"));
        assert_eq!(stats()[1], MAX_DAY as i64);
        let mut over = w.clone();
        over.day = MAX_DAY + 1;
        assert_eq!(load_bytes(&snapshot::save(&over)), 16);
        over.day = u64::MAX;
        assert_eq!(load_bytes(&snapshot::save(&over)), 16);
    }
}
