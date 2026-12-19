//! Opt-in conserved largest-remainder transfers; legacy scenarios stay legacy.
use super::*;
use super::labor_choice::LaborChoice;
use super::life::{LifeScenario, LifeDay, Status, access::AccessDay};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Policy { Legacy, LargestRemainder }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PoolRow {
    pub account: Account,
    pub weight: i64,
    pub floor: Money,
    pub remainder: i128,
    pub tie_rank: usize,
    pub paid: Money,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PoolAudit {
    pub pool: Money,
    pub weight: i128,
    /// Absolute quota-error numerators, denominator is weight. No float math.
    pub max_abs_error: i128,
    pub sum_abs_error: i128,
    pub residual_cents: Money,
    pub residual_recipients: usize,
    pub rows: Vec<PoolRow>,
}

pub(crate) fn allocation(owners: &[(Account,i64)], pool: Money, day: u64, policy: Policy)
    -> Result<PoolAudit, Error> {
    require(pool >= 0 && owners.len() <= snapshot::MAX_POPS && day <= snapshot::MAX_DAY, "pool bounds")?;
    let mut ids: Vec<_> = owners.iter().map(|&(a,_)|a).collect(); ids.sort_unstable();
    require(ids.windows(2).all(|x|x[0]!=x[1]), "duplicate pool account")?;
    require(owners.iter().all(|&(a,w)| a <= snapshot::MAX_POPS+snapshot::MAX_FIRMS+1
        && w > 0 && w <= snapshot::MAX_HEADCOUNT), "pool owner bounds")?;
    if owners.is_empty() { return Ok(PoolAudit::default()); }
    let weight: i128 = owners.iter().map(|&(_,w)|w as i128).sum();
    let n=owners.len(); let offset=(day % n as u64) as usize;
    let mut rows:Vec<_>=owners.iter().map(|&(account,w)| {
        let numerator=pool as i128*w as i128;
        let floor=i64::try_from(numerator/weight).expect("quota <= pool");
        let rank=ids.binary_search(&account).expect("known account");
        PoolRow { account, weight:w, floor, remainder:numerator%weight,
            tie_rank:(rank+n-offset)%n, paid:floor }
    }).collect();
    let residual=pool as i128-rows.iter().map(|r|r.floor as i128).sum::<i128>();
    require(residual>=0 && residual<n as i128, "pool residual bounds")?;
    match policy {
        Policy::Legacy => rows.last_mut().unwrap().paid+=residual as i64,
        Policy::LargestRemainder => {
            let mut order:Vec<_>=(0..n).collect();
            order.sort_unstable_by_key(|&i|(-rows[i].remainder,rows[i].tie_rank));
            for &i in order.iter().take(residual as usize) { rows[i].paid+=1; }
        },
    }
    let mut a=PoolAudit { pool, weight, residual_cents:residual as i64, rows, ..Default::default() };
    let mut total=0i128; let mut signed=0i128;
    for r in &a.rows {
        let error=r.paid as i128*weight-pool as i128*r.weight as i128;
        if policy==Policy::LargestRemainder { require(error.abs()<weight, "pool quota bound")?; }
        require(r.paid>=0 && r.paid<=pool, "pool payment bounds")?;
        total+=r.paid as i128; signed+=error;
        a.max_abs_error=a.max_abs_error.max(error.abs()); a.sum_abs_error+=error.abs();
        a.residual_recipients+=usize::from(r.paid>r.floor);
    }
    require(total==pool as i128 && signed==0, "pool conservation")?;
    Ok(a)
}

#[derive(Clone, Debug)]
pub struct PoolScenario { inner: LifeScenario }
impl PoolScenario {
    pub fn new(seed:u64, groups:usize, firms_per_sector:usize, source_index:usize, controller:u64) -> Result<Self,Error> {
        Self::from_legacy(&LifeScenario::new(seed,groups,firms_per_sector,source_index,controller)?)
    }
    /// Explicit change of future policy; historical cash and receipts are kept.
    pub fn from_legacy(s:&LifeScenario) -> Result<Self,Error> {
        s.validate()?;
        let n=Self {inner:s.clone()}; n.check_size()?; Ok(n)
    }
    fn check_size(&self) -> Result<(),Error> { self.check_size_limit(snapshot::MAX_SAVE_BYTES) }
    fn check_size_limit(&self, limit:usize) -> Result<(),Error> {
        if self.inner.save().len().checked_add(36).map_or(true,|n|n>limit) {return Err(Error::BoundReached);}
        Ok(())
    }
    pub fn day(&self)->u64 {self.inner.day()}
    pub fn age_days(&self)->u64 {self.inner.age_days()}
    pub fn status(&self)->Status {self.inner.status()}
    pub fn person(&self)->&Person {self.inner.person()}
    pub fn cash(&self)->Money {self.inner.cash()}
    pub fn cash_total(&self)->Money {self.inner.cash_total()}
    pub fn population(&self)->i64 {self.inner.population()}
    pub fn adults(&self)->i64 {self.inner.adults()}
    pub fn last(&self)->Option<&LifeDay> {self.inner.last()}
    pub fn advance(&mut self, controller:u64, sequence:u64, choice:LaborChoice)->Result<LifeDay,Error> {
        self.advance_inner(controller,sequence,choice,false,snapshot::MAX_SAVE_BYTES).map(|(r,_)|r)
    }
    pub fn advance_observed(&mut self, controller:u64, sequence:u64, choice:LaborChoice)->Result<(LifeDay,AccessDay),Error> {
        self.advance_inner(controller,sequence,choice,true,snapshot::MAX_SAVE_BYTES).map(|(r,o)|(r,o.expect("access enabled")))
    }
    fn advance_inner(&mut self, controller:u64, sequence:u64, choice:LaborChoice, access:bool, limit:usize)
        ->Result<(LifeDay,Option<AccessDay>),Error> {
        let mut n=self.clone();
        let result=n.inner.advance_inner(controller,sequence,choice,access,Policy::LargestRemainder)?;
        n.check_size_limit(limit)?;
        *self=n; Ok(result)
    }
    pub(super) fn advance_hiring(&mut self, controller:u64, sequence:u64, choice:LaborChoice,
        run:&mut super::hiring::Run) -> Result<(LifeDay,Option<AccessDay>),Error> {
        let result=self.inner.advance_with_hiring(controller,sequence,choice,run.observe,Policy::LargestRemainder,Some(run))?;
        self.check_size()?; Ok(result)
    }
    pub fn save(&self)->Vec<u8> {
        let inner=self.inner.save(); let mut b=b"IND4".to_vec();
        for x in [1,1,inner.len() as u64] {put(&mut b,x);}
        b.extend_from_slice(&inner); let hash=snapshot::fnv1a64(&b); put(&mut b,hash); b
    }
    pub fn load(bytes:&[u8])->Result<Self,Error> {
        require(bytes.len()>=36 && bytes.len()<=snapshot::MAX_SAVE_BYTES,"pool save size")?;
        require(&bytes[..4]==b"IND4","pool magic")?;
        let end=bytes.len()-8;
        require(snapshot::fnv1a64(&bytes[..end])==u64::from_le_bytes(bytes[end..].try_into().unwrap()),"pool checksum")?;
        let mut r=Reader {bytes:&bytes[4..end],at:0};
        require(r.u64()?==1 && r.u64()?==1,"pool version/policy")?;
        let len=r.usize()?; let inner=LifeScenario::load(r.take(len)?)?;
        require(r.at==r.bytes.len(),"pool trailing bytes")?;
        let n=Self {inner}; n.check_size()?; require(n.save()==bytes,"pool noncanonical save")?; Ok(n)
    }
}
#[cfg(test)]
mod tests;
