//! Explicit opt-in one-day food cash reservation before housing.
use super::*;
use super::hiring::{HiringScenario,HiringAccessDay};
use super::life::{LifeDay,Status};
use super::labor_choice::LaborChoice;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(crate) enum Policy {Legacy,OneDay}
/// Inputs are validated nonnegative money/population and a positive quote.
pub(crate) fn budget(cash:Money,population:i64,quote:Money,policy:Policy)->(i128,Money) {
    assert!(cash>=0 && population>=0 && quote>0);
    let target=if policy==Policy::OneDay {(population as i128).checked_mul(quote as i128).expect("bounded product")} else {0};
    (target,i64::try_from((cash as i128-target).max(0)).expect("budget <= cash"))
}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct ForkRow {
    pub account:Account,pub population:i64,pub cash:Money,pub need:i64,pub affordable:i64,
    pub target:i128,pub budget:Money,pub eligible:i64,pub control_served:i64,pub reserve_served:i64,
    pub control_cash:Money,pub reserve_cash:Money,
}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct HousingFork {
    pub day:u64,pub food_quote:Money,pub rent:Money,pub supply:i64,
    pub control_demand:i64,pub reserve_demand:i64,pub control_rent:Money,pub reserve_rent:Money,
    pub rows:Vec<ForkRow>,
}
pub(crate) fn fork(w:&World)->HousingFork {
    let mut a=w.clone();let mut b=w.clone();
    let mut da=crate::Daily::default();let mut db=crate::Daily::default();
    a.housing_policy(&mut da,Policy::Legacy);b.housing_policy(&mut db,Policy::OneDay);
    // Full snapshots normalized ONLY for the permitted housing mutations must agree.
    for changed in [&mut a,&mut b] {
        let mut normalized=changed.clone();normalized.ledger=w.ledger.clone();normalized.prices.daily_rent=w.prices.daily_rent;
        assert_eq!(format!("{normalized:?}"),format!("{w:?}"));
        assert_eq!(changed.ledger.total(),w.ledger.total());
    }
    let mut rows=Vec::new();let start=(w.day%w.pops.len() as u64) as usize;
    for k in 0..w.pops.len() {
        let p=&w.pops[(start+k)%w.pops.len()];let cash=w.cash_of(p.account);
        let (target,budget)=budget(cash,p.population(),w.prices.retail_food,Policy::OneDay);
        rows.push(ForkRow{account:p.account,population:p.population(),cash,need:p.households(),affordable:p.households().min(cash/w.prices.daily_rent),target,budget,
            eligible:p.households().min(budget/w.prices.daily_rent),control_served:(cash-a.cash_of(p.account))/w.prices.daily_rent,
            reserve_served:(cash-b.cash_of(p.account))/w.prices.daily_rent,control_cash:a.cash_of(p.account),reserve_cash:b.cash_of(p.account)});
    }
    HousingFork{day:w.day+1,food_quote:w.prices.retail_food,rent:w.prices.daily_rent,supply:w.housing_units,
        control_demand:da.housing_demand,reserve_demand:db.housing_demand,control_rent:a.prices.daily_rent,reserve_rent:b.prices.daily_rent,rows}
}
#[derive(Clone,Debug)]
pub struct ReserveScenario {inner:HiringScenario}
impl ReserveScenario {
    pub fn new(seed:u64,groups:usize,firms_per_sector:usize,source_index:usize,controller:u64,hiring_seed:u64)->Result<Self,Error> {
        Self::from_hiring(&HiringScenario::new(seed,groups,firms_per_sector,source_index,controller,hiring_seed)?)
    }
    pub fn from_hiring(inner:&HiringScenario)->Result<Self,Error> {
        let n=Self{inner:HiringScenario::load(&inner.save())?};n.check_size(snapshot::MAX_SAVE_BYTES)?;Ok(n)
    }
    fn check_size(&self,limit:usize)->Result<(),Error> {
        if self.inner.save().len().checked_add(36).map_or(true,|n|n>limit) {return Err(Error::BoundReached);}Ok(())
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
    pub fn advance(&mut self,controller:u64,sequence:u64,choice:LaborChoice)->Result<LifeDay,Error> {
        self.advance_inner(controller,sequence,choice,false,snapshot::MAX_SAVE_BYTES).map(|x|x.0)
    }
    pub fn advance_observed(&mut self,controller:u64,sequence:u64,choice:LaborChoice)->Result<(LifeDay,HiringAccessDay),Error> {
        self.advance_inner(controller,sequence,choice,true,snapshot::MAX_SAVE_BYTES).map(|(r,o)|(r,o.unwrap()))
    }
    fn advance_inner(&mut self,controller:u64,sequence:u64,choice:LaborChoice,observe:bool,limit:usize)->Result<(LifeDay,Option<HiringAccessDay>),Error> {
        let mut n=self.clone();let r=n.inner.advance_policy(controller,sequence,choice,observe,false,snapshot::MAX_SAVE_BYTES,Policy::OneDay,false)?;
        n.check_size(limit)?;*self=n;Ok(r)
    }
    pub fn save(&self)->Vec<u8> {
        let inner=self.inner.save();let mut b=b"IND6".to_vec();
        for x in [1,1,inner.len() as u64] {put(&mut b,x);}b.extend_from_slice(&inner);
        let h=snapshot::fnv1a64(&b);put(&mut b,h);b
    }
    pub fn load(bytes:&[u8])->Result<Self,Error> {
        require(bytes.len()>=36 && bytes.len()<=snapshot::MAX_SAVE_BYTES,"reserve size")?;
        require(&bytes[..4]==b"IND6","reserve magic")?;let end=bytes.len()-8;
        require(snapshot::fnv1a64(&bytes[..end])==u64::from_le_bytes(bytes[end..].try_into().unwrap()),"reserve checksum")?;
        let mut r=Reader{bytes:&bytes[4..end],at:0};require(r.u64()?==1 && r.u64()?==1,"reserve version/policy")?;
        let len=r.usize()?;let inner=HiringScenario::load(r.take(len)?)?;require(r.at==r.bytes.len(),"reserve trailing data")?;
        let n=Self{inner};n.check_size(snapshot::MAX_SAVE_BYTES)?;require(n.save()==bytes,"reserve noncanonical")?;Ok(n)
    }
}
#[cfg(test)] mod tests;
