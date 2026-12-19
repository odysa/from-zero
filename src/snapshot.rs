//! Versioned, deterministic binary snapshots of a `World`.
//!
//! Format v1 (all integers little-endian):
//!   magic "FZSV" | u16 format | u16 rules | u32 engine_len | engine bytes
//!   | world body (see `write_body`) | u64 FNV-1a over every preceding byte.
//!
//! `load` treats its input as untrusted: lengths are checked against the
//! remaining bytes and hard limits before anything is allocated, and the
//! decoded state is checked with `Result`-based rules before a `World` is
//! built. It never calls the assert-based `World::validate`, and it never
//! panics on malformed input. The checksum only detects accidental
//! corruption; it is not the validation.
//!
//! `rules` holds experiment switches. 0 is the baseline rule set, so a baseline
//! save is byte-identical to one written when the field was a reserved zero.
//! Codes are allocated once across all branches and never reused:
//! 1 = mill-input rule (archived, rejected), 2 = stalled-shop resale (archived,
//! rejected), 3 = joint shop wage + input budget (this branch). Only 0 and 3 load
//! here; every other code is rejected.
//!
//! Diagnostics are returned by the tick API and are not part of `World`, so
//! they are not saved.

use super::*;

pub const MAGIC: &[u8; 4] = b"FZSV";
pub const FORMAT_VERSION: u16 = 1;
pub const RULES_BASELINE: u16 = 0;
pub const RULES_SHOP_BUDGET: u16 = 3;
pub const ENGINE: &str = concat!("from-zero-sim/", env!("CARGO_PKG_VERSION"));

/// Hard limits applied to untrusted input before allocation.
pub const MAX_SAVE_BYTES: usize = 64 * 1024 * 1024;
pub const MAX_POPS: usize = 100_000;
pub const MAX_FIRMS: usize = 300_000;
const MAX_ENGINE_LEN: usize = 256;
/// Per-field magnitude bounds that keep every product inside `tick` within i64.
pub const MAX_HEADCOUNT: i64 = 1_000_000_000; // per POP age band
const MAX_CAPACITY: i64 = 1_000_000_000;
const MAX_PRICE: i64 = 1_000_000; // `adjust_price` clamps to this
const MAX_QUANTITY: i64 = 1_000_000_000_000_000;
const MAX_HOUSING: i64 = 1_000_000_000_000;
/// Bound on each good summed over all accounts. `World::stock` sums slots, and a
/// day adds at most firms * capacity * 8 (< 3 * 10^15) on top, so this keeps
/// stock and the demand/supply arithmetic of a tick far inside i64.
pub const MAX_TOTAL_GOOD: i64 = 1_000_000_000_000_000;
/// Supported simulated-day range. Loads above it are rejected and the bridge
/// stops advancing at it, so `day` never overflows and always fits a JS number.
pub const MAX_DAY: u64 = 1_000_000_000;
/// Bound on initial population and cumulative births/deaths. One monthly
/// update adds at most 100,000 POPs * 10^9 adults * 1% = 10^12 births, so a
/// counter at this bound still has ample headroom for the next tick.
pub const MAX_COUNTER: i64 = 1_000_000_000_000_000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LoadError {
    TooLarge,
    Truncated,
    BadMagic,
    UnsupportedVersion(u16),
    BadChecksum,
    TrailingBytes,
    /// Decoded fine but breaks a semantic rule; the string names the rule.
    Invalid(&'static str),
}

impl LoadError {
    /// Stable numeric code used by the WASM bridge.
    pub fn code(&self) -> u32 {
        match self {
            LoadError::TooLarge => 10,
            LoadError::Truncated => 11,
            LoadError::BadMagic => 12,
            LoadError::UnsupportedVersion(_) => 13,
            LoadError::BadChecksum => 14,
            LoadError::TrailingBytes => 15,
            LoadError::Invalid(_) => 16,
        }
    }
}

impl std::fmt::Display for LoadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LoadError::TooLarge => write!(f, "save exceeds {MAX_SAVE_BYTES} bytes"),
            LoadError::Truncated => write!(f, "save is truncated"),
            LoadError::BadMagic => write!(f, "not a From Zero save (bad magic)"),
            LoadError::UnsupportedVersion(v) => write!(f, "unsupported save format version {v}"),
            LoadError::BadChecksum => write!(f, "checksum mismatch (file corrupted)"),
            LoadError::TrailingBytes => write!(f, "unexpected bytes after world data"),
            LoadError::Invalid(rule) => write!(f, "invalid world state: {rule}"),
        }
    }
}

pub fn fnv1a64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

// ---------------------------------------------------------------- writing

struct W(Vec<u8>);
impl W {
    fn u8(&mut self, v: u8) { self.0.push(v); }
    fn u16(&mut self, v: u16) { self.0.extend_from_slice(&v.to_le_bytes()); }
    fn u32(&mut self, v: u32) { self.0.extend_from_slice(&v.to_le_bytes()); }
    fn u64(&mut self, v: u64) { self.0.extend_from_slice(&v.to_le_bytes()); }
    fn i64(&mut self, v: i64) { self.0.extend_from_slice(&v.to_le_bytes()); }
    fn flow(&mut self, f: &Flow) { for v in [f.demand, f.supply, f.traded, f.turnover] { self.i64(v); } }
}

fn sector_tag(s: Sector) -> u8 { match s { Sector::Farm => 0, Sector::Mill => 1, Sector::Shop => 2 } }

/// Serialize the complete simulation state. Same state, same bytes.
pub fn save(world: &World) -> Vec<u8> {
    let mut w = W(Vec::new());
    w.0.extend_from_slice(MAGIC);
    w.u16(FORMAT_VERSION);
    w.u16(if world.shop_budget { RULES_SHOP_BUDGET } else { RULES_BASELINE });
    w.u32(ENGINE.len() as u32);
    w.0.extend_from_slice(ENGINE.as_bytes());
    write_body(&mut w, world);
    let sum = fnv1a64(&w.0);
    w.u64(sum);
    w.0
}

fn write_body(w: &mut W, x: &World) {
    // Destructure so a new World field is a compile error here until it is saved.
    let World {
        day, pops, firms, prices, housing_units, last, ledger, inventory, landlord, rng,
        fertility_ppm, initial_population, total_births, total_deaths,
        shop_budget: _, // stored in the header's rules field
    } = x;
    w.u64(*day);
    w.u64(rng.0);
    w.i64(*fertility_ppm);
    w.i64(*initial_population);
    w.i64(*total_births);
    w.i64(*total_deaths);
    w.i64(*housing_units);
    w.u64(*landlord as u64);
    let Prices { grain, wholesale_food, retail_food, daily_rent } = prices;
    for v in [*grain, *wholesale_food, *retail_food, *daily_rent] { w.i64(v); }
    let Daily {
        wages, rent_paid, dividends, grain, wholesale_food, retail_food, grain_produced,
        grain_used, food_produced, food_consumed, housing_demand, housing_occupied, births, deaths,
    } = last;
    for v in [*wages, *rent_paid, *dividends] { w.i64(v); }
    for f in [grain, wholesale_food, retail_food] { w.flow(f); }
    for v in [*grain_produced, *grain_used, *food_produced, *food_consumed,
              *housing_demand, *housing_occupied, *births, *deaths] { w.i64(v); }
    w.u64(pops.len() as u64);
    for p in pops {
        let Pop { account, children, adults, elderly, employed } = p;
        w.u64(*account as u64);
        for v in [*children, *adults, *elderly, *employed] { w.i64(v); }
    }
    w.u64(firms.len() as u64);
    for f in firms {
        let Firm { account, sector, capacity, workers, wage } = f;
        w.u64(*account as u64);
        w.u8(sector_tag(*sector));
        for v in [*capacity, *workers, *wage] { w.i64(v); }
    }
    let Ledger { cash, initial } = ledger;
    w.u64(cash.len() as u64);
    for &c in cash { w.i64(c); }
    w.i64(*initial);
    w.u64(inventory.len() as u64);
    for slot in inventory { for &q in slot { w.i64(q); } }
}

// ---------------------------------------------------------------- reading

struct R<'a> { b: &'a [u8], at: usize }
impl<'a> R<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], LoadError> {
        let end = self.at.checked_add(n).ok_or(LoadError::Truncated)?;
        let s = self.b.get(self.at..end).ok_or(LoadError::Truncated)?;
        self.at = end;
        Ok(s)
    }
    fn u8(&mut self) -> Result<u8, LoadError> { Ok(self.take(1)?[0]) }
    fn u16(&mut self) -> Result<u16, LoadError> { Ok(u16::from_le_bytes(self.take(2)?.try_into().unwrap())) }
    fn u32(&mut self) -> Result<u32, LoadError> { Ok(u32::from_le_bytes(self.take(4)?.try_into().unwrap())) }
    fn u64(&mut self) -> Result<u64, LoadError> { Ok(u64::from_le_bytes(self.take(8)?.try_into().unwrap())) }
    fn i64(&mut self) -> Result<i64, LoadError> { Ok(i64::from_le_bytes(self.take(8)?.try_into().unwrap())) }
    fn remaining(&self) -> usize { self.b.len() - self.at }
    /// Read an element count, rejecting it unless `count * elem_bytes` fits in what is left.
    fn count(&mut self, max: usize, elem_bytes: usize) -> Result<usize, LoadError> {
        let n = self.u64()?;
        if n > max as u64 { return Err(LoadError::Invalid("vector length above limit")); }
        let n = n as usize;
        if n.checked_mul(elem_bytes).map_or(true, |need| need > self.remaining()) {
            return Err(LoadError::Truncated);
        }
        Ok(n)
    }
    fn flow(&mut self) -> Result<Flow, LoadError> {
        Ok(Flow { demand: self.i64()?, supply: self.i64()?, traded: self.i64()?, turnover: self.i64()? })
    }
}

fn check(ok: bool, rule: &'static str) -> Result<(), LoadError> {
    if ok { Ok(()) } else { Err(LoadError::Invalid(rule)) }
}
fn in_range(v: i64, lo: i64, hi: i64, rule: &'static str) -> Result<i64, LoadError> {
    check((lo..=hi).contains(&v), rule).map(|_| v)
}
fn sum_checked(xs: impl Iterator<Item = i64>, rule: &'static str) -> Result<i64, LoadError> {
    let mut t: i64 = 0;
    for x in xs { t = t.checked_add(x).ok_or(LoadError::Invalid(rule))?; }
    Ok(t)
}

/// Engine string recorded in a save, without validating the world.
pub fn engine_of(bytes: &[u8]) -> Result<String, LoadError> {
    let mut r = R { b: bytes, at: 0 };
    header(&mut r).map(|(engine, _)| engine)
}

fn header(r: &mut R) -> Result<(String, bool), LoadError> {
    if r.take(4)? != MAGIC { return Err(LoadError::BadMagic); }
    let v = r.u16()?;
    if v != FORMAT_VERSION { return Err(LoadError::UnsupportedVersion(v)); }
    let shop_budget = match r.u16()? {
        RULES_BASELINE => false,
        RULES_SHOP_BUDGET => true,
        1 | 2 => return Err(LoadError::Invalid("rules code of an archived experiment")),
        _ => return Err(LoadError::Invalid("unknown rules code in header")),
    };
    let n = r.u32()? as usize;
    if n > MAX_ENGINE_LEN { return Err(LoadError::Invalid("engine string too long")); }
    Ok((String::from_utf8_lossy(r.take(n)?).into_owned(), shop_budget))
}

/// Parse and validate untrusted bytes. On any error nothing is returned,
/// so the caller's current world is never replaced by a partial state.
pub fn load(bytes: &[u8]) -> Result<World, LoadError> {
    if bytes.len() > MAX_SAVE_BYTES { return Err(LoadError::TooLarge); }
    if bytes.len() < 4 { return Err(LoadError::Truncated); }
    if &bytes[..4] != MAGIC { return Err(LoadError::BadMagic); }
    if bytes.len() < 4 + 2 + 2 + 4 + 8 { return Err(LoadError::Truncated); }
    let (body, tail) = bytes.split_at(bytes.len() - 8);
    // Version before checksum so a newer format reports "unsupported", not "corrupt".
    let mut r = R { b: body, at: 0 };
    let (_, shop_budget) = header(&mut r)?;
    if fnv1a64(body) != u64::from_le_bytes(tail.try_into().unwrap()) {
        return Err(LoadError::BadChecksum);
    }
    let mut world = read_body(&mut r)?;
    if r.remaining() != 0 { return Err(LoadError::TrailingBytes); }
    world.shop_budget = shop_budget;
    validate_world(&world)?;
    Ok(world)
}

fn read_body(r: &mut R) -> Result<World, LoadError> {
    let day = r.u64()?;
    let rng = Rng(r.u64()?);
    let fertility_ppm = r.i64()?;
    let initial_population = r.i64()?;
    let total_births = r.i64()?;
    let total_deaths = r.i64()?;
    let housing_units = r.i64()?;
    let landlord = r.u64()?;
    let prices = Prices {
        grain: r.i64()?, wholesale_food: r.i64()?, retail_food: r.i64()?, daily_rent: r.i64()?,
    };
    let last = Daily {
        wages: r.i64()?, rent_paid: r.i64()?, dividends: r.i64()?,
        grain: r.flow()?, wholesale_food: r.flow()?, retail_food: r.flow()?,
        grain_produced: r.i64()?, grain_used: r.i64()?, food_produced: r.i64()?,
        food_consumed: r.i64()?, housing_demand: r.i64()?, housing_occupied: r.i64()?,
        births: r.i64()?, deaths: r.i64()?,
    };
    let n = r.count(MAX_POPS, 8 + 4 * 8)?;
    let mut pops = Vec::with_capacity(n);
    for _ in 0..n {
        let account = r.u64()?;
        let p = Pop { account: 0, children: r.i64()?, adults: r.i64()?, elderly: r.i64()?, employed: r.i64()? };
        pops.push((account, p));
    }
    let n = r.count(MAX_FIRMS, 8 + 1 + 3 * 8)?;
    let mut firms = Vec::with_capacity(n);
    for _ in 0..n {
        let account = r.u64()?;
        let sector = match r.u8()? {
            0 => Sector::Farm, 1 => Sector::Mill, 2 => Sector::Shop,
            _ => return Err(LoadError::Invalid("unknown firm sector")),
        };
        let f = Firm { account: 0, sector, capacity: r.i64()?, workers: r.i64()?, wage: r.i64()? };
        firms.push((account, f));
    }
    let accounts = pops.len() + firms.len() + 1;
    let n = r.count(MAX_POPS + MAX_FIRMS + 1, 8)?;
    check(n == accounts, "cash accounts != POPs + firms + landlord")?;
    let mut cash = Vec::with_capacity(n);
    for _ in 0..n { cash.push(r.i64()?); }
    let initial = r.i64()?;
    let n = r.count(MAX_POPS + MAX_FIRMS + 1, 8 * GOODS)?;
    check(n == accounts, "inventory slots != cash accounts")?;
    let mut inventory = Vec::with_capacity(n);
    for _ in 0..n {
        let mut slot = [0; GOODS];
        for q in &mut slot { *q = r.i64()?; }
        inventory.push(slot);
    }
    // Account roles: every index in range and used exactly once.
    let mut seen = vec![false; accounts];
    let mut claim = |a: u64| -> Result<usize, LoadError> {
        check(a < accounts as u64, "account index out of range")?;
        let a = a as usize;
        check(!seen[a], "account index used twice")?;
        seen[a] = true;
        Ok(a)
    };
    let pops = pops.into_iter()
        .map(|(a, p)| Ok(Pop { account: claim(a)?, ..p }))
        .collect::<Result<Vec<_>, LoadError>>()?;
    let firms = firms.into_iter()
        .map(|(a, f)| Ok(Firm { account: claim(a)?, ..f }))
        .collect::<Result<Vec<_>, LoadError>>()?;
    let landlord = claim(landlord)?;
    Ok(World {
        day, pops, firms, prices, housing_units, last, ledger: Ledger { cash, initial },
        inventory, landlord, rng, fertility_ppm, initial_population, total_births, total_deaths,
        shop_budget: false, // set from the header by `load`
    })
}

/// Result-based mirror of the engine invariants plus the bounds `tick` relies on.
pub fn validate_world(w: &World) -> Result<(), LoadError> {
    check(!w.pops.is_empty() && w.pops.len() <= MAX_POPS, "POP count out of range")?;
    check(!w.firms.is_empty() && w.firms.len() <= MAX_FIRMS, "firm count out of range")?;
    in_range(w.fertility_ppm, 0, 10_000, "fertility out of range")?;
    in_range(w.housing_units, 0, MAX_HOUSING, "housing units out of range")?;
    for p in [w.prices.grain, w.prices.wholesale_food, w.prices.retail_food, w.prices.daily_rent] {
        in_range(p, 1, MAX_PRICE, "price must be in 1..=1_000_000")?;
    }
    for p in &w.pops {
        for v in [p.children, p.adults, p.elderly] { in_range(v, 0, MAX_HEADCOUNT, "POP headcount out of range")?; }
        in_range(p.employed, 0, p.adults, "employed must be within 0..=adults")?;
    }
    for f in &w.firms {
        in_range(f.capacity, 1, MAX_CAPACITY, "firm capacity out of range")?;
        in_range(f.workers, 0, f.capacity, "firm workers must be within 0..=capacity")?;
        in_range(f.wage, 1, MAX_PRICE, "firm wage out of range")?;
    }
    check(w.ledger.cash.iter().all(|&c| c >= 0), "negative cash")?;
    let total = sum_checked(w.ledger.cash.iter().copied(), "cash total overflows")?;
    check(total == w.ledger.initial, "cash total != recorded initial cash")?;
    check(w.day <= MAX_DAY, "day beyond supported range")?;
    check(w.inventory.iter().flatten().all(|&q| (0..=MAX_TOTAL_GOOD).contains(&q)), "inventory out of range")?;
    for good in 0..GOODS {
        let total = sum_checked(w.inventory.iter().map(|slot| slot[good]), "good total overflows")?;
        in_range(total, 0, MAX_TOTAL_GOOD, "total stock of a good above limit")?;
    }
    for p in &w.pops { check(w.inventory[p.account] == [0; GOODS], "household holds inventory between ticks")?; }
    check(w.inventory[w.landlord] == [0; GOODS], "landlord holds inventory")?;
    let population = sum_checked(w.pops.iter().map(|p| p.children + p.adults + p.elderly), "population overflows")?;
    in_range(w.initial_population, 0, MAX_COUNTER, "initial population out of range")?;
    in_range(w.total_births, 0, MAX_COUNTER, "cumulative births out of range")?;
    in_range(w.total_deaths, 0, MAX_COUNTER, "cumulative deaths out of range")?;
    let expected = w.initial_population.checked_add(w.total_births)
        .and_then(|x| x.checked_sub(w.total_deaths)).ok_or(LoadError::Invalid("population identity overflows"))?;
    check(population == expected, "population != initial + births - deaths")?;
    let employed = sum_checked(w.pops.iter().map(|p| p.employed), "employment overflows")?;
    let staffed = sum_checked(w.firms.iter().map(|f| f.workers), "staffing overflows")?;
    check(employed == staffed, "employed POP members != firm workers")?;
    let d = &w.last;
    for v in [d.grain_produced, d.grain_used, d.food_produced, d.food_consumed,
              d.housing_demand, d.housing_occupied, d.births, d.deaths] {
        in_range(v, 0, MAX_QUANTITY, "daily quantity out of range")?;
    }
    for v in [d.wages, d.rent_paid, d.dividends] {
        in_range(v, 0, total, "daily cash flow out of range")?;
    }
    check(d.housing_occupied <= w.housing_units, "occupied housing exceeds stock")?;
    for m in [d.grain, d.wholesale_food, d.retail_food] {
        for v in [m.demand, m.supply, m.traded] { in_range(v, 0, MAX_QUANTITY, "market quantity out of range")?; }
        in_range(m.turnover, 0, total, "market turnover out of range")?;
        check(m.traded <= m.supply && m.traded <= m.demand, "traded exceeds supply or demand")?;
    }
    Ok(())
}
