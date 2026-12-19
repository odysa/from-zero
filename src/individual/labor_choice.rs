//! Daily player intentions, isolated from legacy IND1 command behavior.
use super::*;
use crate::Sector;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LaborChoice { AnyJob, Sector(Sector), Rest }
impl LaborChoice {
    pub(crate) fn accepts(self, sector: Sector) -> bool {
        match self { Self::AnyJob => true, Self::Sector(s) => s == sector, Self::Rest => false }
    }
    pub(super) fn tag(self) -> u64 {
        match self { Self::AnyJob => 0, Self::Sector(Sector::Farm) => 1,
            Self::Sector(Sector::Mill) => 2, Self::Sector(Sector::Shop) => 3, Self::Rest => 4 }
    }
    pub(super) fn from_tag(n: u64) -> Result<Self, Error> {
        match n { 0 => Ok(Self::AnyJob), 1 => Ok(Self::Sector(Sector::Farm)),
            2 => Ok(Self::Sector(Sector::Mill)), 3 => Ok(Self::Sector(Sector::Shop)),
            4 => Ok(Self::Rest), _ => Err(Error::Invalid("labor choice")) }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LaborOutcome { Rested, Employed, NotMatched }
impl LaborOutcome {
    pub(super) fn tag(self) -> u64 { match self { Self::Rested => 0, Self::Employed => 1, Self::NotMatched => 2 } }
    pub(super) fn from_tag(n: u64) -> Result<Self, Error> {
        match n { 0 => Ok(Self::Rested), 1 => Ok(Self::Employed), 2 => Ok(Self::NotMatched),
            _ => Err(Error::Invalid("labor outcome")) }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChoiceDay {
    pub choice: LaborChoice,
    pub outcome: LaborOutcome,
    pub personal: PersonalDay,
}
#[derive(Clone, Debug)]
pub struct ChoiceScenario {
    // Exactly one World/ledger. The nested canonical IND1 encoding stores that
    // state; the public IND2 envelope is required for labor intention/outcome.
    inner: Scenario,
    last: Option<ChoiceDay>,
}
impl ChoiceScenario {
    pub fn new(seed: u64, groups: usize, firms_per_sector: usize,
               source_index: usize, controller: u64) -> Result<Self, Error> {
        Ok(Self { inner: Scenario::new(seed, groups, firms_per_sector, source_index, controller)?, last: None })
    }
    pub fn person(&self) -> &Person { self.inner.person() }
    pub fn day(&self) -> u64 { self.inner.day() }
    pub fn cash(&self) -> Money { self.inner.cash() }
    pub fn cash_total(&self) -> Money { self.inner.cash_total() }
    pub fn population(&self) -> i64 { self.inner.population() }
    pub fn adults(&self) -> i64 { self.inner.adults() }
    pub fn last(&self) -> Option<&ChoiceDay> { self.last.as_ref() }

    pub fn advance(&mut self, controller: u64, sequence: u64, choice: LaborChoice) -> Result<ChoiceDay, Error> {
        if controller != self.inner.controller { return Err(Error::WrongController); }
        if sequence != self.inner.accepted_sequence + 1 { return Err(Error::Sequence); }
        if self.day() >= HORIZON { return Err(Error::HorizonReached); }
        self.validate()?;
        let mut next = self.clone();
        let observations = next.inner.world.tick_with_labor_choice(next.inner.person.account, choice);
        let personal = PersonalDay::from_row(next.day(), &observations.pops[next.inner.source_index + 1]);
        let outcome = if choice == LaborChoice::Rest { LaborOutcome::Rested }
            else if personal.employer.is_some() { LaborOutcome::Employed } else { LaborOutcome::NotMatched };
        let receipt = ChoiceDay { choice, outcome, personal };
        next.inner.person.employed_at = receipt.personal.employer;
        next.inner.last = Some(receipt.personal.clone());
        next.inner.accepted_sequence = sequence;
        next.last = Some(receipt.clone());
        next.validate()?;
        *self = next;
        Ok(receipt)
    }

    fn validate(&self) -> Result<(), Error> {
        self.inner.validate()?;
        match &self.last {
            None => require(self.day() == 0 && self.inner.last.is_none(), "missing choice receipt")?,
            Some(r) => {
                require(self.inner.last.as_ref() == Some(&r.personal), "choice receipt binding")?;
                let expected = if r.choice == LaborChoice::Rest { LaborOutcome::Rested }
                    else if r.personal.employer.is_some() { LaborOutcome::Employed } else { LaborOutcome::NotMatched };
                require(r.outcome == expected, "choice outcome")?;
                if let Some(a) = r.personal.employer {
                    let firm = self.inner.world.firms.iter().find(|f| f.account == a)
                        .ok_or(Error::Invalid("choice employer"))?;
                    require(r.choice.accepts(firm.sector), "ineligible employer")?;
                } else { require(r.personal.wage == 0, "unemployed wage")?; }
            }
        }
        Ok(())
    }

    pub fn save(&self) -> Vec<u8> {
        let mut b = b"IND2".to_vec();
        put(&mut b, 1); // IND2 format version; not a World policy code
        put(&mut b, u64::from(self.last.is_some()));
        if let Some(r) = &self.last { put(&mut b, r.choice.tag()); put(&mut b, r.outcome.tag()); }
        let inner = self.inner.save();
        put(&mut b, inner.len() as u64);
        b.extend_from_slice(&inner);
        let hash = snapshot::fnv1a64(&b);
        put(&mut b, hash);
        b
    }
    pub fn load(bytes: &[u8]) -> Result<Self, Error> {
        require(bytes.len() <= snapshot::MAX_SAVE_BYTES && bytes.len() >= 12, "choice save size")?;
        require(&bytes[..4] == b"IND2", "choice save magic")?;
        let end = bytes.len() - 8;
        require(snapshot::fnv1a64(&bytes[..end]) == u64::from_le_bytes(bytes[end..].try_into().unwrap()), "choice checksum")?;
        let mut r = Reader { bytes: &bytes[4..end], at: 0 };
        require(r.u64()? == 1, "choice version")?;
        let tags = if r.boolean()? { Some((LaborChoice::from_tag(r.u64()?)?, LaborOutcome::from_tag(r.u64()?)?)) } else { None };
        let len = r.usize()?;
        let inner = Scenario::load(r.take(len)?)?;
        require(r.at == r.bytes.len(), "choice trailing bytes")?;
        let last = match tags {
            Some((choice, outcome)) => Some(ChoiceDay { choice, outcome,
                personal: inner.last.clone().ok_or(Error::Invalid("missing inner receipt"))? }),
            None => None,
        };
        let scenario = Self { inner, last };
        scenario.validate()?;
        require(scenario.save() == bytes, "noncanonical choice save")?;
        Ok(scenario)
    }
}

#[cfg(test)]
mod tests;
