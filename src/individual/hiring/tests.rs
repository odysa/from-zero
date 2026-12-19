use super::*;
#[test]
fn prefix_selection_matches_linear_reference_exhaustively() {
    for a in 0..=3 {for b in 0..=3 {for c in 0..=3 {
        let mut weights=vec![a,b,c];let mut t=Tree::new(&weights);
        while t.total>0 {
            for rank in 0..t.total {
                let mut r=rank as i64;
                let expected=weights.iter().position(|&w| {if r<w {true}else{r-=w;false}}).unwrap();
                assert_eq!(t.select(rank),expected);
            }
            let i=t.select(t.total/2);t.remove(i);weights[i]-=1;
            assert_eq!(t.total,weights.iter().sum::<i64>() as u64);
        }
    }}}
    let max=snapshot::MAX_HEADCOUNT;
    let t=Tree::new(&[max,0,max]);assert_eq!(t.select(max as u64-1),0);assert_eq!(t.select(max as u64),2);
}
#[test]
fn exact_choice_tree_has_proportional_expectations() {
    // At depth k every rank branch has denominator A-k, so leaf counts are an
    // exact rational enumeration with common denominator A!/(A-H)!.
    fn walk(w:&mut [i64;3],h:i64,used:&mut [i64;3],leaves:&mut i64,sums:&mut [i64;3]) {
        if h==0 {*leaves+=1;for i in 0..3{sums[i]+=used[i];}return;}
        let tree=Tree::new(w);
        for rank in 0..tree.total {
            let i=tree.select(rank);w[i]-=1;used[i]+=1;
            walk(w,h-1,used,leaves,sums);used[i]-=1;w[i]+=1;
        }
    }
    for a in 0..=2 {for b in 0..=2 {for c in 0..=2 {
        let weights=[a,b,c];let total=a+b+c;
        for h in 0..=total {
            let mut leaves=0;let mut sums=[0;3];
            walk(&mut weights.clone(),h,&mut [0;3],&mut leaves,&mut sums);
            for i in 0..3 {assert_eq!(sums[i]*total,leaves*h*weights[i]);}
        }
    }}}
}
#[test]
fn stream_golden_rejection_threshold_and_consumption() {
    let mut r=Rng(0);assert_eq!(r.next(),0xe220a8397b1dcdaf);assert_eq!(r.next(),0x6e789e6aa1b965f4);
    let (mut draws,mut rejects)=(0,0);let mut words=[0,5,6].into_iter();
    assert_eq!(uniform_with(10,||words.next().unwrap(),&mut draws,&mut rejects),6);
    assert_eq!((draws,rejects),(3,2));
    assert_eq!(uniform_with(1,||0,&mut draws,&mut rejects),0);
    assert_eq!(uniform_with(u64::MAX,||u64::MAX,&mut draws,&mut rejects),0);
    for weights in [vec![],vec![0],vec![0,2,0,3],vec![snapshot::MAX_HEADCOUNT,1]] {
        let mut r=Rng(7);let a=sample(&weights,0,&mut r);assert_eq!(r.0,7);assert_eq!(a.draws,0);
        let a=sample(&weights,3,&mut r);assert_eq!(a.seats,3.min(weights.iter().sum::<i64>()) as u64);
        assert_eq!(a.draws,a.seats+a.rejections);
    }
    let mut r=Rng(7);let a=sample(&[0,2,1],10,&mut r);assert_eq!(a.hires,vec![0,2,1]);assert_eq!(a.seats,3);assert!(a.draws>=3);
}
#[test]
fn labor_all_anyjob_preserves_firm_totals_and_vector_permutation() {
    for seed in 0..5 {
        let mut old=World::new(42,4,2);let mut new=old.clone();let mut perm=old.clone();
        let account=old.pops[0].account;perm.pops.reverse();
        let mut run=Run{housing:super::super::food_reserve::Policy::Legacy,housing_fork:false,rng:Rng(seed),observe:true,full:true,firms:vec![]};let mut other=run.clone();
        let mut d=crate::Daily::default();let mut e=d;let mut f=d;
        old.labor(&mut d,&mut None,Some((account,LaborChoice::AnyJob)));
        new.labor_with_hiring(&mut e,&mut None,Some((account,LaborChoice::AnyJob)),Some(&mut run));
        perm.labor_with_hiring(&mut f,&mut None,Some((account,LaborChoice::AnyJob)),Some(&mut other));
        assert_eq!(d.wages,e.wages);assert_eq!(e.wages,f.wages);assert_eq!(run.firms,other.firms);
        assert_eq!(run.rng.0,other.rng.0);assert_eq!(new.ledger.cash,perm.ledger.cash);
        assert_eq!(old.inventory,new.inventory);assert_eq!(old.rng.0,new.rng.0);
        for (a,b) in old.firms.iter().zip(&new.firms) {assert_eq!(a.workers,b.workers);assert_eq!(old.cash_of(a.account),new.cash_of(b.account));}
        assert_eq!(old.cash_total(),new.cash_total());
        for a in run.firms {
            assert_eq!(a.total_hires as u64,a.seats);assert_eq!(a.seats,(a.budget as u64).min(a.eligible_adults));
            assert_eq!(a.allocations.iter().map(|r|r.hires).sum::<i64>(),a.total_hires);
            assert!(a.allocations.iter().all(|r|r.hires<=r.available));
        }
    }
}
#[test]
fn replay_conversion_choices_and_atomic_rejection() {
    let mut old=PoolScenario::new(42,3,2,2,9).unwrap();old.advance(9,1,LaborChoice::Rest).unwrap();
    let old_bytes=old.save();let mut s=HiringScenario::from_pool(&old,7).unwrap();
    assert_eq!(s.last(),old.last());assert_eq!(s.cash(),old.cash());assert_eq!(old.save(),old_bytes);
    assert_eq!(&s.save()[36..s.save().len()-8],old_bytes);
    for day in 2..=90 {
        let choice=[LaborChoice::AnyJob,LaborChoice::Rest,LaborChoice::Sector(Sector::Shop)][day as usize%3];
        let mut plain=HiringScenario::load(&s.save()).unwrap();let mut audit=plain.clone();
        let (r,o)=s.advance_observed(9,day,choice).unwrap();
        assert_eq!(plain.advance(9,day,choice).unwrap(),r);assert_eq!(plain.save(),s.save());
        let (ar,ao)=audit.advance_audited(9,day,choice).unwrap();assert_eq!(ar,r);assert_eq!(audit.save(),s.save());
        assert!(o.firms.iter().all(|f|f.allocations.is_empty()));
        assert_eq!(o.firms.iter().filter(|f|f.hired).count(),usize::from(r.paid.employer.is_some()));
        assert_eq!(o.firms.iter().map(|f|f.wage).sum::<i64>(),r.paid.wage);
        assert_eq!(o.firms.iter().map(|f|f.total_hires).sum::<i64>(),r.paid_workers);
        for f in ao.firms {
            assert_eq!(f.allocations.iter().map(|r|r.available as u64).sum::<u64>(),f.eligible_adults);
            assert_eq!(f.allocations.iter().map(|r|r.hires).sum::<i64>(),f.total_hires);
            assert_eq!(f.seats,f.eligible_adults.min(f.budget as u64));
            if !choice.accepts(f.sector) || f.already_employed {assert!(!f.player_eligible && !f.hired);}
            if f.player_eligible {assert_eq!(f.inclusion_probability(),Some((f.seats,f.eligible_adults)));}
            else {assert_eq!(f.inclusion_probability(),None);}
        }
        assert_eq!(s.cash_total(),old.cash_total());
        assert_eq!(o.retail.served,r.paid.food_served);
    }
    let before=s.save();
    assert_eq!(s.advance(8,91,LaborChoice::Rest),Err(Error::WrongController));
    assert_eq!(s.advance(9,90,LaborChoice::Rest),Err(Error::Sequence));
    assert_eq!(s.advance_inner(9,91,LaborChoice::AnyJob,true,true,1),Err(Error::BoundReached));
    assert_eq!(s.save(),before);
}
#[test]
fn envelopes_reject_malformed_and_cross_format() {
    let old=PoolScenario::new(42,1,1,0,9).unwrap();let s=HiringScenario::from_pool(&old,u64::MAX).unwrap();let b=s.save();
    assert!(PoolScenario::load(&b).is_err());assert!(life::LifeScenario::load(&b).is_err());
    assert!(Scenario::load(&b).is_err());assert!(labor_choice::ChoiceScenario::load(&b).is_err());
    assert!(HiringScenario::load(&old.save()).is_err());
    for n in 0..b.len() {assert!(HiringScenario::load(&b[..n]).is_err());}
    for at in [4,12,28,36,40] {
        let mut x=b.clone();x[at]^=2;let end=x.len()-8;let h=snapshot::fnv1a64(&x[..end]);x[end..].copy_from_slice(&h.to_le_bytes());
        assert!(HiringScenario::load(&x).is_err());
    }
    let mut x=b.clone();let end=x.len()-8;x.insert(end,0);let end=x.len()-8;
    let h=snapshot::fnv1a64(&x[..end]);x[end..].copy_from_slice(&h.to_le_bytes());assert!(HiringScenario::load(&x).is_err());
    let mut x=b;x[20]^=1;assert!(HiringScenario::load(&x).is_err());
}

#[test]
fn incremental_pool_exactly_matches_rebuilt_sampling_and_stream() {
    for seed in 0..50 {
        let mut weights=vec![0,1,3,2,5];let mut pool=DayPool::new(weights.clone());
        let mut a=Rng(seed);let mut b=a.clone();
        for firm in 0..12 {
            let excluded=if firm%3==0 {Some(1)}else{None};let budget=firm%7;
            let mut eligible=weights.clone();if let Some(i)=excluded {eligible[i]=0;}
            let expected=sample(&eligible,budget,&mut a);let got=pool.sample(budget,excluded,&mut b,true);
            assert_eq!(expected.available,got.available);assert_eq!(expected.budget,got.budget);
            assert_eq!(expected.seats,got.seats);assert_eq!(expected.draws,got.draws);assert_eq!(expected.rejections,got.rejections);
            assert_eq!(got.opening_weights.as_ref().unwrap(),&eligible);assert_eq!(a.0,b.0);
            let mut dense=vec![0;weights.len()];for (i,n) in got.hires {dense[i]=n;}
            assert_eq!(expected.hires,dense);
            for i in 0..weights.len(){weights[i]-=dense[i];assert_eq!(pool.weight(i),weights[i]);}
            assert_eq!(pool.tree.total,weights.iter().sum::<i64>() as u64);
        }
    }
}
