use super::*;
fn alloc(weights:&[i64],p:i64,d:u64)->PoolAudit {
    allocation(&weights.iter().enumerate().map(|(i,&w)|(i*3,w)).collect::<Vec<_>>(),p,d,Policy::LargestRemainder).unwrap()
}
#[test]
fn examples_ties_zero_single_and_changing_weights() {
    let pay=|a:PoolAudit|a.rows.iter().map(|r|r.paid).collect::<Vec<_>>();
    assert_eq!(pay(alloc(&[60,60,1],1,0)),vec![1,0,0]);
    assert_eq!(pay(alloc(&[60,60,1],1,1)),vec![0,1,0]);
    assert_eq!(pay(alloc(&[1,2,3],10,0)),vec![2,3,5]);
    for d in 0..9 {let a=alloc(&[1,1,1],100,d);for (i,r) in a.rows.iter().enumerate(){assert_eq!(r.paid,33+i64::from(i==d as usize%3));}}
    assert_eq!(pay(alloc(&[1,2,3],0,0)),vec![0,0,0]);
    assert_eq!(pay(alloc(&[7],i64::MAX,0)),vec![i64::MAX]);
    assert_eq!(alloc(&[],99,0),PoolAudit::default());
    assert_eq!(pay(alloc(&[1,1],2,0)),vec![1,1]);
    assert_eq!(pay(alloc(&[1,3],2,0)),vec![1,1]);
    let a=alloc(&[snapshot::MAX_HEADCOUNT,snapshot::MAX_HEADCOUNT-1,1],i64::MAX,snapshot::MAX_DAY);
    assert_eq!(a.rows.iter().map(|r|r.paid as i128).sum::<i128>(),i64::MAX as i128);
}
#[test]
fn exhaustive_small_cases_match_reference_and_permutation() {
    // Independent reference selects each next winner by pairwise comparison.
    for x in 1..=4 {for y in 1..=4 {for z in 1..=4 {for p in 0..=40 {for day in 0..6 {
        let weights=[x,y,z];let a=alloc(&weights,p,day);let w=x+y+z;
        let mut expected=weights.map(|v|p*v/w);
        let left=p-expected.iter().sum::<i64>();let mut won=[false;3];
        for _ in 0..left {
            let winner=(0..3).filter(|&i|!won[i]).max_by(|&i,&j| {
                (p*weights[i]%w).cmp(&(p*weights[j]%w)).then_with(|| {
                    let ri=(i+3-day as usize%3)%3;let rj=(j+3-day as usize%3)%3;rj.cmp(&ri)
                })
            }).unwrap();won[winner]=true;expected[winner]+=1;
        }
        for (i,r) in a.rows.iter().enumerate(){assert_eq!(r.paid,expected[i]);assert!((r.paid*w-p*weights[i]).abs()<w);}
        assert_eq!(a.residual_recipients,left as usize);
        let b=allocation(&[(6,z),(0,x),(3,y)],p,day,Policy::LargestRemainder).unwrap();
        for r in b.rows {assert_eq!(r,a.rows.iter().find(|q|q.account==r.account).unwrap().clone());}
    }}}}}
}
#[test]
fn invalid_allocator_inputs_reject() {
    for (owners,p,day) in [(vec![(1,1),(1,2)],1,0),(vec![(1,0)],1,0),(vec![(1,-1)],1,0),
        (vec![(1,1)],-1,0),(vec![(1,snapshot::MAX_HEADCOUNT+1)],1,0),
        (vec![(usize::MAX,1)],1,0),(vec![(1,1)],1,snapshot::MAX_DAY+1)] {
        assert!(allocation(&owners,p,day,Policy::LargestRemainder).is_err());
    }
}
#[test]
fn collection_identical_no_adults_retains_pool_empty_groups_not_paid() {
    for empty in [false,true] {
        let mut old=World::new(42,3,1);
        if empty {old.pops[0].adults=0;}
        let mut new=old.clone();let mut d=crate::Daily::default();let mut e=d;
        let a=old.dividends_policy(&mut d,Policy::Legacy,true).unwrap();
        let b=new.dividends_policy(&mut e,Policy::LargestRemainder,true).unwrap();
        assert_eq!(d.dividends,e.dividends);assert_eq!(a.pool,b.pool);assert_eq!(a.weight,b.weight);
        assert_eq!(old.cash_total(),new.cash_total());
        for f in &old.firms {assert_eq!(old.cash_of(f.account),new.cash_of(f.account));}
        assert_eq!(new.cash_of(new.landlord),0);
        if empty {assert!(!b.rows.iter().any(|r|r.account==new.pops[0].account));}
        for p in &mut new.pops {p.adults=0;}
        let bytes=snapshot::save(&new);let mut d=crate::Daily::default();
        assert_eq!(new.dividends_policy(&mut d,Policy::LargestRemainder,true),Some(PoolAudit::default()));
        assert_eq!(snapshot::save(&new),bytes);assert_eq!(d.dividends,0);
    }
}
#[test]
fn envelope_conversion_replay_and_atomic_rejection() {
    let mut old=LifeScenario::new(42,3,2,2,9).unwrap();old.advance(9,1,LaborChoice::Rest).unwrap();
    let old_bytes=old.save();let mut s=PoolScenario::from_legacy(&old).unwrap();
    assert_eq!(s.last(),old.last());assert_eq!(s.cash(),old.cash());assert_eq!(old.save(),old_bytes);
    assert_eq!(&s.save()[28..s.save().len()-8],old_bytes);
    for day in 2..=65 {
        let mut plain=PoolScenario::load(&s.save()).unwrap();
        let (r,o)=s.advance_observed(9,day,LaborChoice::AnyJob).unwrap();
        assert_eq!(plain.advance(9,day,LaborChoice::AnyJob).unwrap(),r);assert_eq!(plain.save(),s.save());
        let pool=o.pool.unwrap();assert!(pool.max_abs_error<pool.weight);
        assert_eq!(pool.rows.iter().find(|x|x.account==s.person().account).unwrap().paid,r.paid.pooled_transfer);
    }
    let before=s.save();
    assert_eq!(s.advance(8,66,LaborChoice::Rest),Err(Error::WrongController));
    assert_eq!(s.advance_observed(9,65,LaborChoice::Rest),Err(Error::Sequence));
    assert_eq!(s.advance_inner(9,66,LaborChoice::Rest,true,1),Err(Error::BoundReached));
    assert_eq!(s.save(),before);
    assert!(LifeScenario::load(&before).is_err());assert!(Scenario::load(&before).is_err());
    assert!(super::super::labor_choice::ChoiceScenario::load(&before).is_err());
    assert!(PoolScenario::load(&old_bytes).is_err());
    for n in 0..before.len(){assert!(PoolScenario::load(&before[..n]).is_err());}
    for at in [4,12,20,28] {
        let mut b=before.clone();b[at]^=2;let end=b.len()-8;
        let h=snapshot::fnv1a64(&b[..end]);b[end..].copy_from_slice(&h.to_le_bytes());
        assert!(PoolScenario::load(&b).is_err());
    }
    let mut b=before.clone();let end=b.len()-8;b.insert(end,0);
    let end=b.len()-8;let h=snapshot::fnv1a64(&b[..end]);b[end..].copy_from_slice(&h.to_le_bytes());
    assert!(PoolScenario::load(&b).is_err());
    let mut b=before;b[40]^=1;assert!(PoolScenario::load(&b).is_err());
}
