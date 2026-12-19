//! Isolated ownership settlement; not connected to World or its save format.
//! Controller identity is supplied by a trusted host, never from a player command.
use std::collections::{BTreeMap, BTreeSet};
pub type Id = u64;
pub type Cents = i64;
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error { Invalid, Unauthorized, Missing, Funds, Shares, Sequence, Overflow, Snapshot }
type Result<T> = std::result::Result<T, Error>;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Company { pub account: Id, pub issued: u64, pub owners: BTreeMap<Id,u64> }
#[derive(Clone, Debug, PartialEq, Eq)]
struct Offer { firm: Id, seller: Id, buyer: Id, units: u64, price: Cents, expires: u64 }
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Command {
    Offer { firm: Id, buyer: Id, units: u64, price: Cents, expires: u64 },
    Accept { offer: Id }, Cancel { offer: Id },
    Contribute { firm: Id, amount: Cents }, Distribute { firm: Id, amount: Cents },
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason { SharePurchase, ShareSale, CapitalContribution, CapitalReceipt, DistributionPaid, DistributionReceived }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry { pub account: Id, pub delta: Cents, pub reason: Reason }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Receipt { pub sequence: u64, pub offer: Option<Id>, pub entries: Vec<Entry> }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Book {
    cash: BTreeMap<Id,Cents>, controllers: BTreeMap<Id,Id>, firms: BTreeMap<Id,Company>,
    offers: BTreeMap<Id,Offer>, day: u64, sequence: u64, initial: i128,
}
impl Book {
    /// Scenario initialization is trusted, not an in-game money creation API.
    pub fn new(cash: Vec<(Id,Cents)>, controllers: Vec<(Id,Id)>, firms: Vec<(Id,Company)>) -> Result<Self> {
        fn unique<K: Ord,V>(v: Vec<(K,V)>) -> Result<BTreeMap<K,V>> {
            let n=v.len(); let m:BTreeMap<_,_>=v.into_iter().collect();
            if m.len()!=n { return Err(Error::Invalid); } Ok(m)
        }
        let cash=unique(cash)?;
        let initial=cash.values().map(|&x|i128::from(x)).sum();
        let b=Self { cash, controllers:unique(controllers)?, firms:unique(firms)?, offers:BTreeMap::new(),day:0,sequence:0,initial };
        b.validate()?; Ok(b)
    }
    pub fn cash(&self,id:Id)->Option<Cents> { self.cash.get(&id).copied() }
    pub fn company(&self,id:Id)->Option<&Company> { self.firms.get(&id) }
    pub fn day(&self)->u64 {self.day}
    pub fn sequence(&self)->u64 {self.sequence}
    pub fn reserved(&self,firm:Id,owner:Id)->u64 {
        self.offers.values().filter(|o|o.firm==firm&&o.seller==owner).map(|o|o.units).sum()
    }
    fn eligible(&self,id:Id)->bool {self.cash.contains_key(&id)&&!self.firms.values().any(|f|f.account==id)}
    fn validate(&self)->Result<()> {
        if self.cash.is_empty() || self.cash.values().any(|&v|v<0) || self.cash.values().map(|&v|i128::from(v)).sum::<i128>()!=self.initial {return Err(Error::Invalid)}
        let mut accounts=BTreeSet::new();
        for f in self.firms.values() {
            if !self.cash.contains_key(&f.account)||!accounts.insert(f.account)||f.issued==0||f.owners.is_empty() {return Err(Error::Invalid)}
            let mut total=0u64;
            for (&a,&n) in &f.owners {
                if n==0||!self.eligible(a) {return Err(Error::Invalid)}
                total=total.checked_add(n).ok_or(Error::Overflow)?;
            }
            if total!=f.issued {return Err(Error::Invalid)}
        }
        if self.controllers.values().any(|&a|!self.eligible(a)) {return Err(Error::Invalid)}
        let mut reserved:BTreeMap<(Id,Id),u64>=BTreeMap::new();
        for (&id,o) in &self.offers {
            let f=self.firms.get(&o.firm).ok_or(Error::Missing)?;
            if id==0||id>self.sequence||o.expires<self.day||o.units==0||o.price<=0||o.seller==o.buyer||!self.eligible(o.buyer) {return Err(Error::Invalid)}
            let n=reserved.entry((o.firm,o.seller)).or_default();
            *n=n.checked_add(o.units).ok_or(Error::Overflow)?;
            if *n>*f.owners.get(&o.seller).unwrap_or(&0) {return Err(Error::Shares)}
        }
        Ok(())
    }
    fn transfer(&mut self,from:Id,to:Id,amount:Cents,why:(Reason,Reason),r:&mut Receipt)->Result<()> {
        if amount<0||from==to {return Err(Error::Invalid)}
        let a=*self.cash.get(&from).ok_or(Error::Missing)?;
        let b=*self.cash.get(&to).ok_or(Error::Missing)?;
        if a<amount {return Err(Error::Funds)}
        let dest=b.checked_add(amount).ok_or(Error::Overflow)?;
        self.cash.insert(from,a-amount);self.cash.insert(to,dest);
        if amount>0 {r.entries.push(Entry{account:from,delta:-amount,reason:why.0});r.entries.push(Entry{account:to,delta:amount,reason:why.1});}
        Ok(())
    }
    fn sole(&self,firm:Id,actor:Id)->Result<Id> {
        let f=self.firms.get(&firm).ok_or(Error::Missing)?;
        if f.owners.len()!=1||!f.owners.contains_key(&actor) {return Err(Error::Unauthorized)}
        Ok(f.account)
    }
    fn next(&self,seq:u64)->Result<Self> {
        if self.sequence.checked_add(1)!=Some(seq) {return Err(Error::Sequence)}
        let mut n=self.clone(); n.sequence=seq; Ok(n)
    }
    /// Atomic at the externally visible state boundary: work on a copy and commit
    /// only after every check. Receipts belong to the caller; no unbounded history.
    pub fn execute(&mut self,controller:Id,seq:u64,cmd:Command)->Result<Receipt> {
        let actor=*self.controllers.get(&controller).ok_or(Error::Unauthorized)?;
        let mut n=self.next(seq)?;
        let mut r=Receipt{sequence:seq,offer:None,entries:vec![]};
        match cmd {
            Command::Offer{firm,buyer,units,price,expires}=>{
                if units==0||price<=0||expires<n.day||buyer==actor||!n.eligible(buyer) {return Err(Error::Invalid)}
                let f=n.firms.get(&firm).ok_or(Error::Missing)?;
                let available=f.owners.get(&actor).copied().unwrap_or(0).checked_sub(n.reserved(firm,actor)).ok_or(Error::Shares)?;
                if available<units {return Err(Error::Shares)}
                n.offers.insert(seq,Offer{firm,seller:actor,buyer,units,price,expires}); r.offer=Some(seq);
            },
            Command::Accept{offer}=>{
                let o=n.offers.get(&offer).cloned().ok_or(Error::Missing)?;
                if o.buyer!=actor {return Err(Error::Unauthorized)}
                if o.expires<n.day {return Err(Error::Invalid)}
                n.transfer(actor,o.seller,o.price,(Reason::SharePurchase,Reason::ShareSale),&mut r)?;
                let f=n.firms.get_mut(&o.firm).ok_or(Error::Missing)?;
                let left=f.owners[&o.seller].checked_sub(o.units).ok_or(Error::Shares)?;
                let bought=f.owners.get(&actor).copied().unwrap_or(0).checked_add(o.units).ok_or(Error::Overflow)?;
                if left==0 {f.owners.remove(&o.seller);} else {f.owners.insert(o.seller,left);}
                f.owners.insert(actor,bought); n.offers.remove(&offer);
            },
            Command::Cancel{offer}=>{
                if n.offers.get(&offer).ok_or(Error::Missing)?.seller!=actor {return Err(Error::Unauthorized)}
                n.offers.remove(&offer);
            },
            Command::Contribute{firm,amount}=>{
                if amount<=0 {return Err(Error::Invalid)}
                let company=n.sole(firm,actor)?;
                n.transfer(actor,company,amount,(Reason::CapitalContribution,Reason::CapitalReceipt),&mut r)?;
            },
            Command::Distribute{firm,amount}=>{n.sole(firm,actor)?; n.distribute(firm,amount,&mut r)?;},
        }
        n.validate()?; *self=n; Ok(r)
    }
    fn distribute(&mut self,firm:Id,amount:Cents,r:&mut Receipt)->Result<()> {
        if amount<=0 {return Err(Error::Invalid)}
        let f=self.firms.get(&firm).ok_or(Error::Missing)?;
        if self.cash[&f.account]<amount {return Err(Error::Funds)}
        let account=f.account;
        let mut rows:Vec<(Id,Cents,u128)>=f.owners.iter().map(|(&id,&units)|{
            let x=(amount as u128)*(units as u128);(id,(x/f.issued as u128) as i64,x%f.issued as u128)
        }).collect();
        let left=amount-rows.iter().map(|x|x.1).sum::<i64>();
        rows.sort_by(|a,b|b.2.cmp(&a.2).then(a.0.cmp(&b.0)));
        for row in rows.iter_mut().take(left as usize) {row.1+=1;}
        rows.sort_by_key(|x|x.0);
        for (owner,pay,_) in rows {self.transfer(account,owner,pay,(Reason::DistributionPaid,Reason::DistributionReceived),r)?;}
        Ok(())
    }
    /// Trusted scenario operation, deliberately separate from player commands.
    pub fn scenario_distribution(&mut self,seq:u64,firm:Id,amount:Cents)->Result<Receipt> {
        let mut n=self.next(seq)?;let mut r=Receipt{sequence:seq,offer:None,entries:vec![]};
        n.distribute(firm,amount,&mut r)?;n.validate()?;*self=n;Ok(r)
    }
    /// Trusted simulation clock; expiry is inclusive (live through expires day).
    pub fn advance_day(&mut self,seq:u64,day:u64)->Result<()> {
        if day<self.day {return Err(Error::Invalid)}
        let mut n=self.next(seq)?;n.day=day;n.offers.retain(|_,o|o.expires>=day);
        n.validate()?;*self=n;Ok(())
    }
    /// Independent OWN1 format, never a World policy/snapshot code.
    pub fn snapshot(&self)->Vec<u8> {
        let mut v=b"OWN1".to_vec();
        fn put(v:&mut Vec<u8>,n:u64){v.extend(n.to_le_bytes());}
        put(&mut v,self.day);put(&mut v,self.sequence);v.extend(self.initial.to_le_bytes());
        put(&mut v,self.cash.len() as u64);for (&a,&c) in &self.cash {put(&mut v,a);put(&mut v,c as u64);}
        put(&mut v,self.controllers.len() as u64);for (&a,&c) in &self.controllers {put(&mut v,a);put(&mut v,c);}
        put(&mut v,self.firms.len() as u64);for (&id,f) in &self.firms {
            put(&mut v,id);put(&mut v,f.account);put(&mut v,f.issued);put(&mut v,f.owners.len() as u64);
            for (&a,&u) in &f.owners {put(&mut v,a);put(&mut v,u);}
        }
        put(&mut v,self.offers.len() as u64);for (&id,o) in &self.offers {
            for x in [id,o.firm,o.seller,o.buyer,o.units,o.price as u64,o.expires] {put(&mut v,x);}
        }v
    }
    pub fn restore(data:&[u8])->Result<Self> {
        struct Reader<'a>(&'a [u8]);
        impl Reader<'_> {
            fn take(&mut self,n:usize)->Result<&[u8]> {if self.0.len()<n {return Err(Error::Snapshot)}let (a,b)=self.0.split_at(n);self.0=b;Ok(a)}
            fn u(&mut self)->Result<u64>{Ok(u64::from_le_bytes(self.take(8)?.try_into().map_err(|_|Error::Snapshot)?))}
            fn count(&mut self,min_bytes:usize)->Result<usize>{let n=usize::try_from(self.u()?).map_err(|_|Error::Snapshot)?;if n>self.0.len()/min_bytes {return Err(Error::Snapshot)}Ok(n)}
        }
        fn insert<K:Ord,V>(m:&mut BTreeMap<K,V>,k:K,v:V)->Result<()> {if m.insert(k,v).is_some(){Err(Error::Snapshot)}else{Ok(())}}
        let mut r=Reader(data);if r.take(4)?!=b"OWN1" {return Err(Error::Snapshot)}
        let day=r.u()?;let sequence=r.u()?;let initial=i128::from_le_bytes(r.take(16)?.try_into().map_err(|_|Error::Snapshot)?);
        let mut cash=BTreeMap::new();for _ in 0..r.count(16)? {let a=r.u()?;let c=i64::try_from(r.u()?).map_err(|_|Error::Snapshot)?;insert(&mut cash,a,c)?;}
        let mut controllers=BTreeMap::new();for _ in 0..r.count(16)? {let a=r.u()?;let c=r.u()?;insert(&mut controllers,a,c)?;}
        let mut firms=BTreeMap::new();for _ in 0..r.count(32)? {
            let id=r.u()?;let account=r.u()?;let issued=r.u()?;let mut owners=BTreeMap::new();
            for _ in 0..r.count(16)? {let a=r.u()?;let u=r.u()?;insert(&mut owners,a,u)?;}
            insert(&mut firms,id,Company{account,issued,owners})?;
        }
        let mut offers=BTreeMap::new();for _ in 0..r.count(56)? {
            let id=r.u()?;let firm=r.u()?;let seller=r.u()?;let buyer=r.u()?;let units=r.u()?;
            let price=i64::try_from(r.u()?).map_err(|_|Error::Snapshot)?;let expires=r.u()?;
            insert(&mut offers,id,Offer{firm,seller,buyer,units,price,expires})?;
        }
        if !r.0.is_empty() {return Err(Error::Snapshot)}
        let b=Self{cash,controllers,firms,offers,day,sequence,initial}; b.validate()?;
        // Reject noncanonical order too; all accepted snapshots round-trip exactly.
        if b.snapshot()!=data {return Err(Error::Snapshot)} Ok(b)
    }
}
#[cfg(test)]
mod tests;
