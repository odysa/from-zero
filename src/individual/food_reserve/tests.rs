use super::*;
#[test]
fn budget_boundaries_and_wide_products() {
    for population in [0i64,1,2,100] {for quote in [1,17,200] {
        let r=population*quote;
        for cash in [0,(r-1).max(0),r,r+6,r+7] {
            let (target,b)=budget(cash,population,quote,Policy::OneDay);
            assert_eq!(target,r as i128);assert_eq!(b,(cash-r).max(0));
            for need in [0,1,3] {for supply in [0,1,10] {
                let units=need.min(b/7).min(supply);let after=cash-units*7;
                assert!(after>=cash.min(r));assert!(after>=0);
            }}
        }
    }}
    let (r,b)=budget(i64::MAX,i64::MAX,i64::MAX,Policy::OneDay);
    assert_eq!(r,(i64::MAX as i128)*(i64::MAX as i128));assert_eq!(b,0);
}
#[test]
fn housing_forks_match_independent_ordered_reference() {
    for supply in [0,1,3,1000] {for cash in [0,199,200,356,357,100000] {
        let mut w=World::new(42,3,1);w.housing_units=supply;w.prices.retail_food=200;w.prices.daily_rent=157;
        for p in &w.pops {w.ledger.cash[p.account]=cash;}
        let f=fork(&w);let (mut a,mut b)=(supply,supply);
        for r in &f.rows {
            let reserve=(r.population as i128)*200;let budget=(r.cash as i128-reserve).max(0) as i64;
            let ca=r.need.min(r.cash/157);let cb=r.need.min(budget/157);
            let na=ca.min(a);let nb=cb.min(b);a-=na;b-=nb;
            assert_eq!((r.target,r.budget,r.eligible),(reserve,budget,cb));
            assert_eq!((r.control_served,r.reserve_served),(na,nb));
            assert_eq!(r.reserve_cash,r.cash-nb*157);assert!(r.reserve_cash as i128>=(r.cash as i128).min(reserve));
        }
        if f.rows.iter().all(|r|r.eligible==r.affordable) {
            assert_eq!(f.control_rent,f.reserve_rent);assert!(f.rows.iter().all(|r|r.control_cash==r.reserve_cash));
        }
    }}
}
#[test]
fn conversion_replay_and_atomic_size_failure() {
    let mut old=HiringScenario::new(42,3,2,2,9,7).unwrap();old.advance(9,1,LaborChoice::Rest).unwrap();
    let bytes=old.save();let mut s=ReserveScenario::from_hiring(&old).unwrap();
    assert_eq!(s.last(),old.last());assert_eq!(&s.save()[28..s.save().len()-8],bytes);assert_eq!(old.save(),bytes);
    let total=s.cash_total();
    for day in 2..=90 {
        let c=if day%3==0 {LaborChoice::Rest}else{LaborChoice::AnyJob};
        let before=s.save();let mut plain=ReserveScenario::load(&before).unwrap();
        let (r,o)=s.advance_observed(9,day,c).unwrap();assert_eq!(plain.advance(9,day,c).unwrap(),r);assert_eq!(plain.save(),s.save());
        assert_eq!(ReserveScenario::load(&s.save()).unwrap().save(),s.save());assert_eq!(s.cash_total(),total);
        let h=o.housing;assert_eq!(h.need,h.unaffordable+h.withheld+h.served+h.unserved);
        assert_eq!(h.post_rent,h.post_food-h.served*h.rent_price);assert!(h.post_rent as i128>=(h.post_food as i128).min(h.reserve_target));
    }
    let before=s.save();assert_eq!(s.advance(8,91,LaborChoice::Rest),Err(Error::WrongController));
    assert_eq!(s.advance(9,90,LaborChoice::Rest),Err(Error::Sequence));
    assert_eq!(s.advance_inner(9,91,LaborChoice::AnyJob,true,before.len()-1),Err(Error::BoundReached));assert_eq!(s.save(),before);
}
#[test]
fn envelope_rejects_corruption_and_cross_formats() {
    let old=HiringScenario::new(42,1,1,0,9,0).unwrap();let s=ReserveScenario::from_hiring(&old).unwrap();let b=s.save();
    assert!(HiringScenario::load(&b).is_err());assert!(ReserveScenario::load(&old.save()).is_err());
    assert!(pool_rounding::PoolScenario::load(&b).is_err());assert!(life::LifeScenario::load(&b).is_err());
    assert!(Scenario::load(&b).is_err());assert!(labor_choice::ChoiceScenario::load(&b).is_err());
    for n in 0..b.len(){assert!(ReserveScenario::load(&b[..n]).is_err());}
    for at in [4,12,20,28,32] {
        let mut x=b.clone();x[at]^=2;let end=x.len()-8;let h=snapshot::fnv1a64(&x[..end]);x[end..].copy_from_slice(&h.to_le_bytes());assert!(ReserveScenario::load(&x).is_err());
    }
    let mut x=b.clone();x.push(0);assert!(ReserveScenario::load(&x).is_err());
    let mut x=b;x[28]^=1;assert!(ReserveScenario::load(&x).is_err());
}
#[test]
fn same_state_audit_preserves_control_receipt_and_bytes() {
    let mut s=HiringScenario::new(42,3,2,0,9,0).unwrap();
    for day in 1..=40 {
        let mut plain=s.clone();let (r,o)=s.advance_housing_audited(9,day,LaborChoice::AnyJob).unwrap();
        assert_eq!(plain.advance(9,day,LaborChoice::AnyJob).unwrap(),r);assert_eq!(plain.save(),s.save());assert!(o.housing.fork.is_some());
    }
}
