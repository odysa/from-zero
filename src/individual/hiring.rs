//! Opt-in adult-weighted hiring. Old modes retain their queue and RNG behavior.
use super::*;
use super::labor_choice::LaborChoice;
use super::life::{LifeDay,Status,access::{Retail,Housing}};
use super::pool_rounding::{PoolScenario,PoolAudit};
use crate::{Rng,Sector};

#[derive(Clone,Debug,PartialEq,Eq)]
pub struct AllocationRow {pub account:Account,pub available:i64,pub hires:i64}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct FirmAccess {
    pub firm:Account,pub sector:Sector,pub order:usize,
    pub planned:i64,pub wage_affordable:i64,pub budget:i64,
    pub eligible_adults:u64,pub seats:u64,pub player_eligible:bool,pub already_employed:bool,
    pub hired:bool,pub wage:Money,pub total_hires:i64,pub residual:i64,
    pub draws:u64,pub rejections:u64,
    /// Present only with advance_audited; never serialized.
    pub allocations:Vec<AllocationRow>,
}
impl FirmAccess {
    /// Exact numerator/denominator, conditional on eligibility at firm opening.
    pub fn inclusion_probability(&self)->Option<(u64,u64)> {
        self.player_eligible.then_some((self.seats,self.eligible_adults))
    }
}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct HiringAccessDay {
    pub day:u64,pub account:Account,pub effective_choice:LaborChoice,
    pub firms:Vec<FirmAccess>,pub retail:Retail,pub housing:Housing,pub pool:Option<PoolAudit>,pub aggregate_wages:Money,
}
#[derive(Clone,Debug)]
pub(crate) struct Run {pub housing:super::food_reserve::Policy,pub housing_fork:bool,pub rng:Rng,pub observe:bool,pub full:bool,pub firms:Vec<FirmAccess>}

struct Tree {nodes:Vec<u64>,total:u64}
impl Tree {
    fn new(weights:&[i64])->Self {
        let mut nodes=vec![0u64;weights.len()+1];let mut total=0u64;
        for (i,&w) in weights.iter().enumerate() {
            let w=u64::try_from(w).expect("validated available adults");
            total=total.checked_add(w).expect("snapshot bounded adult total");
            nodes[i+1]=w;
        }
        for i in 1..nodes.len() {
            let parent=i+(i & i.wrapping_neg());
            if parent<nodes.len() {nodes[parent]=nodes[parent].checked_add(nodes[i]).expect("bounded prefix");}
        }
        Self{nodes,total}
    }
    fn select(&self,mut rank:u64)->usize {
        assert!(rank<self.total);
        let mut at=0;let mut step=1usize;
        while step<self.nodes.len() {step<<=1;}
        while step>0 {
            let next=at+step;
            if next<self.nodes.len() && self.nodes[next]<=rank {at=next;rank-=self.nodes[next];}
            step>>=1;
        }
        at
    }
    fn remove(&mut self,index:usize) {self.remove_n(index,1)}
    fn remove_n(&mut self,index:usize,n:u64) {
        let mut i=index+1;
        while i<self.nodes.len() {self.nodes[i]-=n;i+=i & i.wrapping_neg();}
        self.total-=n;
    }
    fn add_n(&mut self,index:usize,n:u64) {
        let mut i=index+1;
        while i<self.nodes.len() {self.nodes[i]=self.nodes[i].checked_add(n).expect("bounded prefix");i+=i & i.wrapping_neg();}
        self.total=self.total.checked_add(n).expect("bounded adults");
    }
}
fn uniform_with(bound:u64,mut next:impl FnMut()->u64,draws:&mut u64,rejections:&mut u64)->u64 {
    assert!(bound>0);
    let threshold=bound.wrapping_neg()%bound;
    loop {
        let x=next();*draws=draws.checked_add(1).expect("draw count");
        if x>=threshold {return x%bound;}
        *rejections=rejections.checked_add(1).expect("rejection count");
    }
}
#[cfg(test)]
pub(crate) struct Sample {pub hires:Vec<i64>,pub budget:i64,pub available:u64,pub seats:u64,pub draws:u64,pub rejections:u64}
#[cfg(test)]
pub(crate) fn sample(weights:&[i64],budget:i64,rng:&mut Rng)->Sample {
    assert!(budget>=0);
    let mut tree=Tree::new(weights);let available=tree.total;
    let seats=available.min(budget as u64);
    let mut result=Sample{hires:vec![0;weights.len()],budget,available,seats,draws:0,rejections:0};
    for _ in 0..seats {
        let rank=uniform_with(tree.total,||rng.next(),&mut result.draws,&mut result.rejections);
        let index=tree.select(rank);result.hires[index]+=1;tree.remove(index);
    }
    assert_eq!(result.hires.iter().sum::<i64>(),seats as i64);
    assert!(result.hires.iter().zip(weights).all(|(&n,&w)|n>=0 && n<=w));
    result
}

/// One canonical account order per day. Only selected weights change; temporarily
/// mask the restricted singleton for a firm, then restore it for later sectors.
pub(crate) struct DayPool {tree:Tree,weights:Vec<i64>,counts:Vec<i64>}
pub(crate) struct SparseSample {
    pub hires:Vec<(usize,i64)>,pub budget:i64,pub available:u64,pub seats:u64,
    pub draws:u64,pub rejections:u64,pub opening_weights:Option<Vec<i64>>,
}
impl DayPool {
    pub fn new(weights:Vec<i64>)->Self {let tree=Tree::new(&weights);let counts=vec![0;weights.len()];Self{tree,weights,counts}}
    pub fn weight(&self,index:usize)->i64 {self.weights[index]}
    pub fn sample(&mut self,budget:i64,excluded:Option<usize>,rng:&mut Rng,full:bool)->SparseSample {
        assert!(budget>=0);
        let saved=excluded.map(|i| {let w=self.weights[i];self.tree.remove_n(i,w as u64);self.weights[i]=0;(i,w)});
        let available=self.tree.total;let seats=available.min(budget as u64);
        let opening_weights=full.then(||self.weights.clone());
        let mut touched=Vec::new();let (mut draws,mut rejections)=(0,0);
        for _ in 0..seats {
            let rank=uniform_with(self.tree.total,||rng.next(),&mut draws,&mut rejections);
            let i=self.tree.select(rank);
            if self.counts[i]==0 {touched.push(i);}
            self.counts[i]+=1;self.weights[i]-=1;self.tree.remove(i);
        }
        touched.sort_unstable();
        let hires=touched.into_iter().map(|i|(i,std::mem::replace(&mut self.counts[i],0))).collect();
        if let Some((i,w))=saved {self.weights[i]=w;self.tree.add_n(i,w as u64);}
        SparseSample{hires,budget,available,seats,draws,rejections,opening_weights}
    }
}

#[derive(Clone,Debug)]
pub struct HiringScenario {inner:PoolScenario,rng:Rng}
impl HiringScenario {
    pub fn new(seed:u64,groups:usize,firms_per_sector:usize,source_index:usize,controller:u64,hiring_seed:u64)->Result<Self,Error> {
        Self::from_pool(&PoolScenario::new(seed,groups,firms_per_sector,source_index,controller)?,hiring_seed)
    }
    pub fn from_pool(inner:&PoolScenario,hiring_seed:u64)->Result<Self,Error> {
        let n=Self{inner:PoolScenario::load(&inner.save())?,rng:Rng(hiring_seed)};
        n.check_size(snapshot::MAX_SAVE_BYTES)?;Ok(n)
    }
    fn check_size(&self,limit:usize)->Result<(),Error> {
        if self.inner.save().len().checked_add(44).map_or(true,|n|n>limit) {return Err(Error::BoundReached);}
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
    pub fn advance(&mut self,controller:u64,sequence:u64,choice:LaborChoice)->Result<LifeDay,Error> {
        self.advance_inner(controller,sequence,choice,false,false,snapshot::MAX_SAVE_BYTES).map(|x|x.0)
    }
    pub fn advance_observed(&mut self,controller:u64,sequence:u64,choice:LaborChoice)->Result<(LifeDay,HiringAccessDay),Error> {
        self.advance_inner(controller,sequence,choice,true,false,snapshot::MAX_SAVE_BYTES).map(|(r,o)|(r,o.expect("observed")))
    }
    /// Full per-firm eligible weights and allocations, for selected audit states.
    pub fn advance_audited(&mut self,controller:u64,sequence:u64,choice:LaborChoice)->Result<(LifeDay,HiringAccessDay),Error> {
        self.advance_inner(controller,sequence,choice,true,true,snapshot::MAX_SAVE_BYTES).map(|(r,o)|(r,o.expect("observed")))
    }
    fn advance_inner(&mut self,controller:u64,sequence:u64,choice:LaborChoice,observe:bool,full:bool,limit:usize)
        ->Result<(LifeDay,Option<HiringAccessDay>),Error> {
        self.advance_policy(controller,sequence,choice,observe,full,limit,super::food_reserve::Policy::Legacy,false)
    }
    pub(super) fn advance_policy(&mut self,controller:u64,sequence:u64,choice:LaborChoice,observe:bool,full:bool,limit:usize,housing:super::food_reserve::Policy,housing_fork:bool)
        ->Result<(LifeDay,Option<HiringAccessDay>),Error> {
        let mut n=self.clone();
        let mut run=Run{housing,housing_fork,rng:n.rng.clone(),observe,full,firms:Vec::new()};
        let (receipt,access)=n.inner.advance_hiring(controller,sequence,choice,&mut run)?;
        n.rng=run.rng;
        n.check_size(limit)?;
        let observation=access.map(|a| {
            assert!(a.firms.is_empty(),"lottery has no queue hiring observations");
            HiringAccessDay{day:a.day,account:a.account,effective_choice:a.effective_choice,firms:run.firms,
                retail:a.retail,housing:a.housing,pool:a.pool,aggregate_wages:a.aggregate_wages}
        });
        *self=n;Ok((receipt,observation))
    }
    /// Independent same-state housing-stage forks; does not alter the live path.
    pub fn advance_housing_audited(&mut self,controller:u64,sequence:u64,choice:LaborChoice)->Result<(LifeDay,HiringAccessDay),Error> {
        self.advance_policy(controller,sequence,choice,true,false,snapshot::MAX_SAVE_BYTES,super::food_reserve::Policy::Legacy,true).map(|(r,o)|(r,o.unwrap()))
    }
    pub fn save(&self)->Vec<u8> {
        let inner=self.inner.save();let mut b=b"IND5".to_vec();
        for x in [1,1,self.rng.0,inner.len() as u64] {put(&mut b,x);}
        b.extend_from_slice(&inner);let h=snapshot::fnv1a64(&b);put(&mut b,h);b
    }
    pub fn load(bytes:&[u8])->Result<Self,Error> {
        require(bytes.len()>=44 && bytes.len()<=snapshot::MAX_SAVE_BYTES,"hiring size")?;
        require(&bytes[..4]==b"IND5","hiring magic")?;let end=bytes.len()-8;
        require(snapshot::fnv1a64(&bytes[..end])==u64::from_le_bytes(bytes[end..].try_into().unwrap()),"hiring checksum")?;
        let mut r=Reader{bytes:&bytes[4..end],at:0};
        require(r.u64()?==1 && r.u64()?==1,"hiring version/policy")?;
        let rng=Rng(r.u64()?);let len=r.usize()?;let inner=PoolScenario::load(r.take(len)?)?;
        require(r.at==r.bytes.len(),"hiring trailing bytes")?;
        let n=Self{inner,rng};n.check_size(snapshot::MAX_SAVE_BYTES)?;
        require(n.save()==bytes,"hiring noncanonical save")?;Ok(n)
    }
}
#[cfg(test)] mod tests;
