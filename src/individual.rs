//! Opt-in, bounded individual labor/consumption scenario. Not a lifecycle model.
//!
//! A private World is a settlement adapter: its participant list contains the
//! residual groups and one singleton row for the separately identified person.
//! That row is the person's ONLY demographic/balance representation. No copied
//! ledger and no World mutator are exposed. Ordinary World behavior is unchanged.
use super::{diagnostics::PopDay, snapshot, Account, Money, Pop, World, GOODS};

pub mod labor_choice;
pub mod life;
pub mod pool_rounding;
pub mod hiring;
pub mod food_reserve;

pub const HORIZON: u64 = 29;
const MAGIC: &[u8; 4] = b"IND1";
const VERSION: u64 = 1;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    Invalid(&'static str),
    WrongController,
    Sequence,
    HorizonReached,
    PersonDead,
    BoundReached,
    Snapshot(snapshot::LoadError),
}
impl From<snapshot::LoadError> for Error {
    fn from(e: snapshot::LoadError) -> Self { Self::Snapshot(e) }
}
fn require(ok: bool, why: &'static str) -> Result<(), Error> {
    if ok { Ok(()) } else { Err(Error::Invalid(why)) }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Person {
    pub id: u64,
    pub account: Account,
    /// Stable original POP account, not the position in the rotated day order.
    pub source_account: Account,
    pub employed_at: Option<Account>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PersonalDay {
    pub day: u64,
    pub employer: Option<Account>,
    pub opening_cash: Money,
    pub wage: Money,
    pub food_served: i64,
    pub food_unaffordable: i64,
    pub food_unserved: i64,
    pub food_paid: Money,
    pub housed: bool,
    pub rent_paid: Money,
    /// Legacy domestic recycling, NOT a share dividend.
    pub pooled_transfer: Money,
    pub closing_cash: Money,
}
impl PersonalDay {
    fn from_row(day: u64, p: &PopDay) -> Self {
        Self { day, employer: p.employer_account, opening_cash: p.opening_cash,
            wage: p.wages, food_served: p.food_served,
            food_unaffordable: p.food_unaffordable, food_unserved: p.food_unserved,
            food_paid: p.food_paid, housed: p.housing_served == 1,
            rent_paid: p.rent_paid, pooled_transfer: p.distributions,
            closing_cash: p.closing_cash }
    }
}

#[derive(Clone, Debug)]
pub struct Scenario {
    world: World,
    person: Person,
    source_index: usize,
    controller: u64,
    accepted_sequence: u64,
    last: Option<PersonalDay>,
}
impl Scenario {
    /// Only new worlds enter the mode. There is deliberately no World-to-player
    /// migration API. Controller IDs are trusted local-host bindings, not auth.
    pub fn new(seed: u64, groups: usize, firms_per_sector: usize,
               source_index: usize, controller: u64) -> Result<Self, Error> {
        require(groups > 0 && groups < snapshot::MAX_POPS, "group count")?;
        require(firms_per_sector > 0 && firms_per_sector <= 100_000, "firm count")?;
        require(source_index < groups, "source group")?;
        require(controller != 0, "controller")?;
        Self::extract(World::new(seed, groups, firms_per_sector), source_index, controller)
    }

    fn extract(mut world: World, source_index: usize, controller: u64) -> Result<Self, Error> {
        require(world.day == 0 && world.total_births == 0 && world.total_deaths == 0, "new world required")?;
        require(world.pops.iter().all(|p| p.employed == 0), "existing employment")?;
        require(world.pops.iter().all(|p| p.account + 1 != world.ledger.cash.len()), "already extracted")?;
        let source = world.pops.get(source_index).ok_or(Error::Invalid("source group"))?;
        require(source.adults > 0 && source.population() > 0, "available adult")?;
        require(world.inventory[source.account] == [0; GOODS], "source inventory")?;
        let source_account = source.account;
        let grant = world.cash_of(source_account) / source.population();
        let account = world.ledger.cash.len();
        world.ledger.cash.push(0);
        world.inventory.push([0; GOODS]);
        world.ledger.transfer(source_account, account, grant);
        world.pops[source_index].adults -= 1;
        world.pops.insert(source_index + 1, Pop { account, children: 0, adults: 1, elderly: 0, employed: 0 });
        let scenario = Self { world, person: Person { id: 1, account, source_account, employed_at: None },
            source_index, controller, accepted_sequence: 0, last: None };
        scenario.validate()?;
        Ok(scenario)
    }

    pub fn person(&self) -> &Person { &self.person }
    pub fn day(&self) -> u64 { self.world.day }
    pub fn cash(&self) -> Money { self.world.cash_of(self.person.account) }
    pub fn cash_total(&self) -> Money { self.world.cash_total() }
    pub fn population(&self) -> i64 { self.world.population() }
    pub fn adults(&self) -> i64 { self.world.adults() }
    pub fn last(&self) -> Option<&PersonalDay> { self.last.as_ref() }

    /// The sole command currently exposed is daily advance. No public payer or
    /// ledger mutation; rejected/repeated commands leave the entire state intact.
    pub fn advance(&mut self, controller: u64, sequence: u64) -> Result<PersonalDay, Error> {
        if controller != self.controller { return Err(Error::WrongController); }
        if sequence != self.accepted_sequence + 1 { return Err(Error::Sequence); }
        if self.day() >= HORIZON { return Err(Error::HorizonReached); }
        self.validate()?;
        let mut next = self.clone();
        let (_, observations) = next.world.tick_with_diagnostics();
        let receipt = PersonalDay::from_row(next.day(), &observations.pops[next.source_index + 1]);
        next.person.employed_at = receipt.employer;
        next.last = Some(receipt.clone());
        next.accepted_sequence = sequence;
        next.validate()?;
        *self = next;
        Ok(receipt)
    }

    fn validate(&self) -> Result<(), Error> {
        snapshot::validate_world(&self.world)?;
        require(self.controller != 0 && self.person.id == 1, "identity/controller")?;
        require(self.day() <= HORIZON && self.accepted_sequence == self.day(), "horizon/sequence")?;
        require(self.world.total_births == 0 && self.world.total_deaths == 0, "demographics not supported")?;
        let source = self.world.pops.get(self.source_index).ok_or(Error::Invalid("source index"))?;
        let person_index = self.source_index.checked_add(1).ok_or(Error::Invalid("source index"))?;
        let p = self.world.pops.get(person_index).ok_or(Error::Invalid("person index"))?;
        require(source.account == self.person.source_account, "source account")?;
        require(p.account == self.person.account && p.account + 1 == self.world.ledger.cash.len(), "person account")?;
        require(p.children == 0 && p.adults == 1 && p.elderly == 0, "person must be one adult")?;
        require(self.world.pops.iter().filter(|q| q.account == p.account).count() == 1, "duplicate person")?;
        require(p.employed == i64::from(self.person.employed_at.is_some()), "person employment")?;
        if let Some(account) = self.person.employed_at {
            require(self.world.firms.iter().any(|f| f.account == account && f.workers > 0), "employer")?;
        }
        match &self.last {
            None => require(self.day() == 0 && p.employed == 0, "missing receipt")?,
            Some(r) => {
                require(self.day() > 0 && r.day == self.day(), "receipt day")?;
                require(r.employer == self.person.employed_at, "receipt employer")?;
                for x in [r.opening_cash, r.wage, r.food_paid, r.rent_paid, r.pooled_transfer, r.closing_cash] {
                    require(x >= 0 && x <= self.cash_total(), "receipt cash bound")?;
                }
                require([r.food_served, r.food_unaffordable, r.food_unserved].iter().all(|&n| (0..=1).contains(&n)), "food count")?;
                require(r.food_served + r.food_unaffordable + r.food_unserved == 1, "food need")?;
                require((r.food_paid > 0) == (r.food_served == 1), "food payment")?;
                require((r.rent_paid > 0) == r.housed, "housing payment")?;
                require(r.food_paid <= 1_000_000 && r.rent_paid <= 1_000_000, "receipt price")?;
                let wage = r.employer.map(|a| self.world.firms.iter().find(|f| f.account == a).unwrap().wage).unwrap_or(0);
                require(r.wage == wage, "wage/employer mismatch")?;
                let after_food = r.opening_cash as i128 + r.wage as i128 - r.food_paid as i128;
                let after_rent = after_food - r.rent_paid as i128;
                require(after_food >= 0 && after_rent >= 0, "receipt overspend")?;
                require(after_rent + r.pooled_transfer as i128 == r.closing_cash as i128 && r.closing_cash == self.cash(), "receipt reconciliation")?;
            }
        }
        Ok(())
    }

    /// Complete combined state; the internal World row is a serialization adapter
    /// for the person, not another household or another cash account.
    pub fn save(&self) -> Vec<u8> {
        let mut b = MAGIC.to_vec();
        for n in [VERSION, HORIZON, self.controller, self.source_index as u64,
                  self.person.id, self.person.account as u64, self.person.source_account as u64,
                  encode_account(self.person.employed_at), self.accepted_sequence] { put(&mut b, n); }
        put(&mut b, u64::from(self.last.is_some()));
        if let Some(r) = &self.last {
            for n in [r.day, encode_account(r.employer), r.opening_cash as u64, r.wage as u64,
                      r.food_served as u64, r.food_unaffordable as u64, r.food_unserved as u64,
                      r.food_paid as u64, u64::from(r.housed), r.rent_paid as u64,
                      r.pooled_transfer as u64, r.closing_cash as u64] { put(&mut b, n); }
        }
        let world = snapshot::save(&self.world);
        put(&mut b, world.len() as u64);
        b.extend_from_slice(&world);
        let hash = snapshot::fnv1a64(&b);
        put(&mut b, hash);
        b
    }

    pub fn load(bytes: &[u8]) -> Result<Self, Error> {
        require(bytes.len() <= snapshot::MAX_SAVE_BYTES, "save size")?;
        require(bytes.len() >= 12 && &bytes[..4] == MAGIC, "individual save magic")?;
        let end = bytes.len() - 8;
        let checksum = u64::from_le_bytes(bytes[end..].try_into().unwrap());
        require(snapshot::fnv1a64(&bytes[..end]) == checksum, "checksum")?;
        let mut r = Reader { bytes: &bytes[4..end], at: 0 };
        require(r.u64()? == VERSION && r.u64()? == HORIZON, "version/horizon")?;
        let controller = r.u64()?;
        let source_index = r.usize()?;
        let id = r.u64()?;
        let account = r.usize()?;
        let source_account = r.usize()?;
        let employed_at = r.account()?;
        let accepted_sequence = r.u64()?;
        let last = if r.boolean()? {
            Some(PersonalDay { day: r.u64()?, employer: r.account()?, opening_cash: r.money()?,
                wage: r.money()?, food_served: r.money()?, food_unaffordable: r.money()?, food_unserved: r.money()?,
                food_paid: r.money()?, housed: r.boolean()?, rent_paid: r.money()?,
                pooled_transfer: r.money()?, closing_cash: r.money()? })
        } else { None };
        let len = r.usize()?;
        let world = snapshot::load(r.take(len)?)?;
        require(r.at == r.bytes.len(), "trailing bytes")?;
        let scenario = Self { world, person: Person { id, account, source_account, employed_at },
            source_index, controller, accepted_sequence, last };
        scenario.validate()?;
        require(scenario.save() == bytes, "noncanonical save")?;
        Ok(scenario)
    }
}
fn encode_account(a: Option<Account>) -> u64 { a.map(|n| n as u64).unwrap_or(u64::MAX) }
fn put(b: &mut Vec<u8>, n: u64) { b.extend_from_slice(&n.to_le_bytes()); }
struct Reader<'a> { bytes: &'a [u8], at: usize }
impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], Error> {
        let end = self.at.checked_add(n).ok_or(Error::Invalid("length overflow"))?;
        let b = self.bytes.get(self.at..end).ok_or(Error::Invalid("truncated"))?;
        self.at = end;
        Ok(b)
    }
    fn u64(&mut self) -> Result<u64, Error> { Ok(u64::from_le_bytes(self.take(8)?.try_into().unwrap())) }
    fn usize(&mut self) -> Result<usize, Error> { self.u64()?.try_into().map_err(|_| Error::Invalid("index overflow")) }
    fn money(&mut self) -> Result<i64, Error> { self.u64()?.try_into().map_err(|_| Error::Invalid("integer overflow")) }
    fn boolean(&mut self) -> Result<bool, Error> {
        match self.u64()? { 0 => Ok(false), 1 => Ok(true), _ => Err(Error::Invalid("boolean")) }
    }
    fn account(&mut self) -> Result<Option<Account>, Error> {
        let n = self.u64()?;
        if n == u64::MAX { Ok(None) } else { Ok(Some(n.try_into().map_err(|_| Error::Invalid("account overflow"))?)) }
    }
}

#[cfg(test)]
mod tests;
