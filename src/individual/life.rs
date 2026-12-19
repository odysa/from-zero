//! Opt-in single-life calendar. Synthetic ages/risks, no pension or securities.
use super::*;
use super::labor_choice::LaborChoice;
use crate::Rng;
pub mod access;

pub const INITIAL_AGE: u64 = 18 * 360;
pub const RETIREMENT_AGE: u64 = 65 * 360;
const RNG_DOMAIN: u64 = 0x4c4946455f524e47;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status { WorkingAge, Retired, Dead }
impl Status {
    fn tag(self) -> u64 { match self { Self::WorkingAge => 0, Self::Retired => 1, Self::Dead => 2 } }
    fn read(r: &mut Reader) -> Result<Self, Error> {
        match r.u64()? { 0 => Ok(Self::WorkingAge), 1 => Ok(Self::Retired), 2 => Ok(Self::Dead), _ => Err(Error::Invalid("life status")) }
    }
    fn alive_at(age: u64) -> Self { if age < RETIREMENT_AGE { Self::WorkingAge } else { Self::Retired } }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome { Rested, Employed, NotMatched, Retired }
impl Outcome {
    fn tag(self) -> u64 { match self { Self::Rested => 0, Self::Employed => 1, Self::NotMatched => 2, Self::Retired => 3 } }
    fn read(r: &mut Reader) -> Result<Self, Error> {
        match r.u64()? { 0 => Ok(Self::Rested), 1 => Ok(Self::Employed), 2 => Ok(Self::NotMatched), 3 => Ok(Self::Retired), _ => Err(Error::Invalid("life outcome")) }
    }
    fn for_day(status: Status, choice: LaborChoice, employer: Option<Account>) -> Self {
        if status == Status::Retired { Self::Retired }
        else if choice == LaborChoice::Rest { Self::Rested }
        else if employer.is_some() { Self::Employed } else { Self::NotMatched }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Estate {
    pub sender: Account,
    pub beneficiary: Account,
    pub amount: Money,
    pub beneficiary_before: Money,
    pub beneficiary_after: Money,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LifeDay {
    pub choice: LaborChoice,
    pub outcome: Outcome,
    pub opening_status: Status,
    pub closing_status: Status,
    pub age_days: u64,
    /// Historical daily cash flow. employer is the PAID employer, and
    /// closing_cash is BEFORE the estate. Use final_cash for the final account.
    pub paid: PersonalDay,
    pub estate: Option<Estate>,
    pub final_cash: Money,
    /// Daily labor flow, before month-end current employment clears.
    pub paid_workers: i64,
}
#[derive(Clone, Debug)]
pub struct LifeScenario {
    world: World,
    person: Person,
    source_index: usize,
    controller: u64,
    sequence: u64,
    age: u64,
    status: Status,
    rng: Rng,
    last: Option<LifeDay>,
}
impl LifeScenario {
    pub fn new(seed: u64, groups: usize, firms_per_sector: usize, source_index: usize, controller: u64) -> Result<Self, Error> {
        let s = Scenario::new(seed, groups, firms_per_sector, source_index, controller)?;
        let s = Self { world: s.world, person: s.person, source_index, controller, sequence: 0,
            age: INITIAL_AGE, status: Status::WorkingAge, rng: Rng(seed ^ RNG_DOMAIN), last: None };
        s.validate()?;
        Ok(s)
    }
    pub fn day(&self) -> u64 { self.world.day }
    pub fn age_days(&self) -> u64 { self.age }
    pub fn status(&self) -> Status { self.status }
    pub fn person(&self) -> &Person { &self.person }
    pub fn cash(&self) -> Money { self.world.cash_of(self.person.account) }
    pub fn cash_total(&self) -> Money { self.world.cash_total() }
    pub fn population(&self) -> i64 { self.world.population() }
    pub fn adults(&self) -> i64 { self.world.adults() }
    pub fn last(&self) -> Option<&LifeDay> { self.last.as_ref() }

    pub fn advance(&mut self, controller: u64, sequence: u64, choice: LaborChoice) -> Result<LifeDay, Error> {
        self.advance_inner(controller, sequence, choice, false, super::pool_rounding::Policy::Legacy).map(|(r, _)| r)
    }

    /// Observations are transient and have no representation in IND3.
    pub fn advance_observed(&mut self, controller: u64, sequence: u64, choice: LaborChoice)
        -> Result<(LifeDay, access::AccessDay), Error> {
        self.advance_inner(controller, sequence, choice, true, super::pool_rounding::Policy::Legacy).map(|(r, o)| (r, o.expect("access enabled")))
    }

    pub(super) fn advance_inner(&mut self, controller: u64, sequence: u64, choice: LaborChoice, access: bool, policy: super::pool_rounding::Policy)
        -> Result<(LifeDay, Option<access::AccessDay>), Error> {
        self.advance_with_hiring(controller, sequence, choice, access, policy, None)
    }

    pub(super) fn advance_with_hiring(&mut self, controller:u64, sequence:u64, choice:LaborChoice,
        access:bool, policy:super::pool_rounding::Policy, hiring:Option<&mut super::hiring::Run>)
        -> Result<(LifeDay,Option<access::AccessDay>),Error> {
        if controller != self.controller { return Err(Error::WrongController); }
        if self.status == Status::Dead { return Err(Error::PersonDead); }
        if sequence != self.sequence + 1 { return Err(Error::Sequence); }
        if self.day() >= snapshot::MAX_DAY { return Err(Error::BoundReached); }
        self.validate()?;
        let mut n = self.clone();
        let opening_status = n.status;
        let effective = if n.status == Status::Retired { LaborChoice::Rest } else { choice };
        let obs = n.world.tick_with_lifecycle(n.person.account, effective, access, policy, hiring);
        let paid_workers = obs.firms.iter().map(|f| f.paid_workers).sum();
        let paid = PersonalDay::from_row(n.day(), &obs.pops[n.source_index + 1]);
        n.age = n.age.checked_add(1).ok_or(Error::BoundReached)?;
        let mut estate = None;
        if n.day() % 30 == 0 {
            let risk = if opening_status == Status::WorkingAge { 200 } else { 5_000 };
            if n.rng.rate(1, risk) == 1 {
                n.status = Status::Dead;
                let p = &mut n.world.pops[n.source_index + 1];
                p.adults = 0; p.elderly = 0;
                n.world.total_deaths += 1;
                n.world.last.deaths += 1;
                let amount = n.cash();
                let beneficiary = n.person.source_account;
                let before = n.world.cash_of(beneficiary);
                n.world.ledger.transfer(n.person.account, beneficiary, amount);
                estate = Some(Estate { sender: n.person.account, beneficiary, amount,
                    beneficiary_before: before, beneficiary_after: n.world.cash_of(beneficiary) });
            } else if n.age >= RETIREMENT_AGE {
                n.status = Status::Retired;
                let p = &mut n.world.pops[n.source_index + 1];
                p.adults = 0; p.elderly = 1;
            }
        }
        n.person.employed_at = if n.day() % 30 == 0 || n.status != Status::WorkingAge { None } else { paid.employer };
        let receipt = LifeDay { choice, outcome: Outcome::for_day(opening_status, choice, paid.employer),
            opening_status, closing_status: n.status, age_days: n.age, paid, estate,
            final_cash: n.cash(), paid_workers };
        n.sequence = sequence;
        n.last = Some(receipt.clone());
        // Valid inputs have arithmetic headroom (see REVIEW); reject supported
        // range crossings on the clone before committing, as in the bridge.
        if snapshot::validate_world(&n.world).is_err() { return Err(Error::BoundReached); }
        n.validate()?;
        *self = n;
        Ok((receipt, obs.personal_access))
    }

    pub(super) fn validate(&self) -> Result<(), Error> {
        snapshot::validate_world(&self.world)?;
        require(self.controller != 0 && self.person.id == 1 && self.sequence == self.day(), "life identity/sequence")?;
        require(INITIAL_AGE.checked_add(self.day()) == Some(self.age), "life age")?;
        let source = self.world.pops.get(self.source_index).ok_or(Error::Invalid("life source index"))?;
        let pi = self.source_index.checked_add(1).ok_or(Error::Invalid("life person index"))?;
        let p = self.world.pops.get(pi).ok_or(Error::Invalid("life person index"))?;
        require(source.account == self.person.source_account && p.account == self.person.account,
            "life account links")?;
        require(p.account + 1 == self.world.ledger.cash.len() && p.children == 0, "life person role")?;
        let (adults, elderly) = match self.status { Status::WorkingAge => (1,0), Status::Retired => (0,1), Status::Dead => (0,0) };
        require(p.adults == adults && p.elderly == elderly, "life demographic status")?;
        if self.status != Status::Dead { require(self.status == Status::alive_at(self.age), "life age/status")?; }
        require(p.employed == i64::from(self.person.employed_at.is_some()), "life employment")?;
        if self.day() % 30 == 0 {
            require(self.world.workers() == 0 && self.world.firms.iter().all(|f| f.workers == 0), "life monthly employment")?;
        }
        if self.status != Status::WorkingAge { require(self.person.employed_at.is_none(), "life inactive employment")?; }
        if let Some(a) = self.person.employed_at {
            require(self.world.firms.iter().any(|f| f.account == a && f.workers > 0), "life current employer")?;
        }
        if self.status == Status::Dead {
            require(self.cash() == 0 && self.day() > 0 && self.day() % 30 == 0, "life tombstone")?;
            require(self.world.total_deaths > 0 && self.world.last.deaths > 0, "life death counters")?;
        }
        match &self.last {
            None => require(self.day() == 0 && self.status == Status::WorkingAge && self.person.employed_at.is_none(), "life missing receipt")?,
            Some(r) => {
                require(self.day() > 0 && r.paid.day == self.day() && r.age_days == self.age && r.closing_status == self.status, "life receipt time/status")?;
                require(r.opening_status == Status::alive_at(self.age - 1), "life opening status")?;
                require(r.outcome == Outcome::for_day(r.opening_status, r.choice, r.paid.employer), "life outcome")?;
                let paid = &r.paid;
                let wage = match paid.employer {
                    Some(a) => {
                        let f = self.world.firms.iter().find(|f| f.account == a).ok_or(Error::Invalid("life paid employer"))?;
                        require(r.opening_status == Status::WorkingAge && r.choice.accepts(f.sector), "life eligible paid employer")?;
                        f.wage
                    }, None => 0,
                };
                require(paid.wage == wage, "life wage")?;
                let current = if self.day() % 30 == 0 || self.status != Status::WorkingAge { None } else { paid.employer };
                require(self.person.employed_at == current, "life paid/current employer")?;
                for x in [paid.opening_cash, paid.wage, paid.food_paid, paid.rent_paid, paid.pooled_transfer, paid.closing_cash, r.final_cash] {
                    require(x >= 0 && x <= self.cash_total(), "life receipt cash")?;
                }
                require([paid.food_served, paid.food_unaffordable, paid.food_unserved].iter().all(|&x| (0..=1).contains(&x)), "life food counts")?;
                require(paid.food_served + paid.food_unaffordable + paid.food_unserved == 1, "life food need")?;
                require((paid.food_paid > 0) == (paid.food_served == 1) && (paid.rent_paid > 0) == paid.housed, "life food/housing payment")?;
                require(paid.food_paid <= 1_000_000 && paid.rent_paid <= 1_000_000, "life prices")?;
                if r.opening_status == Status::Retired { require(paid.pooled_transfer == 0, "life retired pool weight")?; }
                let after_food = paid.opening_cash as i128 + paid.wage as i128 - paid.food_paid as i128;
                let after_rent = after_food - paid.rent_paid as i128;
                require(after_food >= 0 && after_rent >= 0 && after_rent + paid.pooled_transfer as i128 == paid.closing_cash as i128, "life pre-estate cash")?;
                let estate_out = match &r.estate {
                    Some(e) => {
                        require(self.status == Status::Dead && e.sender == p.account && e.beneficiary == source.account, "life estate roles")?;
                        require(e.amount == paid.closing_cash && e.amount >= 0, "life estate amount")?;
                        require(e.beneficiary_before >= 0 && e.beneficiary_after == self.world.cash_of(source.account)
                            && e.beneficiary_before as i128 + e.amount as i128 == e.beneficiary_after as i128, "life estate beneficiary cash")?;
                        e.amount
                    }, None => { require(self.status != Status::Dead, "life missing estate")?; 0 },
                };
                require(paid.closing_cash - estate_out == r.final_cash && r.final_cash == self.cash(), "life final cash")?;
                require(r.paid_workers >= i64::from(paid.employer.is_some()) && r.paid_workers <= self.world.last.wages, "life paid workers")?;
                if self.day() % 30 != 0 { require(r.paid_workers == self.world.workers(), "life current workers")?; }
            }
        }
        Ok(())
    }

    pub fn save(&self) -> Vec<u8> {
        let mut b = b"IND3".to_vec();
        for n in [1, INITIAL_AGE, RETIREMENT_AGE, self.controller, self.source_index as u64,
            self.person.id, self.person.account as u64, self.person.source_account as u64,
            encode_account(self.person.employed_at), self.sequence, self.age, self.status.tag(), self.rng.0,
            u64::from(self.last.is_some())] { put(&mut b, n); }
        if let Some(r) = &self.last {
            for n in [r.choice.tag(), r.outcome.tag(), r.opening_status.tag(), r.closing_status.tag(), r.age_days] { put(&mut b, n); }
            let p = &r.paid;
            for n in [p.day, encode_account(p.employer), p.opening_cash as u64, p.wage as u64, p.food_served as u64,
                p.food_unaffordable as u64, p.food_unserved as u64, p.food_paid as u64, u64::from(p.housed),
                p.rent_paid as u64, p.pooled_transfer as u64, p.closing_cash as u64, r.final_cash as u64,
                r.paid_workers as u64, u64::from(r.estate.is_some())] { put(&mut b, n); }
            if let Some(e) = &r.estate {
                for n in [e.sender as u64, e.beneficiary as u64, e.amount as u64, e.beneficiary_before as u64, e.beneficiary_after as u64] { put(&mut b, n); }
            }
        }
        let world = snapshot::save(&self.world);
        put(&mut b, world.len() as u64); b.extend_from_slice(&world);
        let hash = snapshot::fnv1a64(&b); put(&mut b, hash); b
    }
    pub fn load(bytes: &[u8]) -> Result<Self, Error> {
        require(bytes.len() >= 12 && bytes.len() <= snapshot::MAX_SAVE_BYTES, "life save size")?;
        require(&bytes[..4] == b"IND3", "life magic")?;
        let end = bytes.len()-8;
        require(snapshot::fnv1a64(&bytes[..end]) == u64::from_le_bytes(bytes[end..].try_into().unwrap()), "life checksum")?;
        let mut r = Reader { bytes: &bytes[4..end], at: 0 };
        require(r.u64()? == 1 && r.u64()? == INITIAL_AGE && r.u64()? == RETIREMENT_AGE, "life version/constants")?;
        let controller = r.u64()?; let source_index = r.usize()?;
        let person = Person { id: r.u64()?, account: r.usize()?, source_account: r.usize()?, employed_at: r.account()? };
        let sequence = r.u64()?; let age = r.u64()?; let status = Status::read(&mut r)?; let rng = Rng(r.u64()?);
        let last = if r.boolean()? {
            let choice = LaborChoice::from_tag(r.u64()?)?; let outcome = Outcome::read(&mut r)?;
            let opening_status = Status::read(&mut r)?; let closing_status = Status::read(&mut r)?; let age_days = r.u64()?;
            let paid = PersonalDay { day: r.u64()?, employer: r.account()?, opening_cash: r.money()?, wage: r.money()?,
                food_served: r.money()?, food_unaffordable: r.money()?, food_unserved: r.money()?, food_paid: r.money()?,
                housed: r.boolean()?, rent_paid: r.money()?, pooled_transfer: r.money()?, closing_cash: r.money()? };
            let final_cash = r.money()?; let paid_workers = r.money()?;
            let estate = if r.boolean()? { Some(Estate { sender: r.usize()?, beneficiary: r.usize()?, amount: r.money()?,
                beneficiary_before: r.money()?, beneficiary_after: r.money()? }) } else { None };
            Some(LifeDay { choice, outcome, opening_status, closing_status, age_days, paid, estate, final_cash, paid_workers })
        } else { None };
        let len = r.usize()?; let world = snapshot::load(r.take(len)?)?;
        require(r.at == r.bytes.len(), "life trailing bytes")?;
        let s = Self { world, person, source_index, controller, sequence, age, status, rng, last };
        s.validate()?; require(s.save() == bytes, "life noncanonical save")?; Ok(s)
    }
}
#[cfg(test)]
mod tests;
