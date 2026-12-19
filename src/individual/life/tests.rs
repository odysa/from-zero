use super::*;
use crate::{Sector, GRAIN};
use crate::individual::labor_choice::ChoiceScenario;

fn draw_state(dies: bool, risk: u64) -> u64 {
    (0..1_000_000).find(|&s| (Rng(s).next() % 1_000_000 < risk) == dies).unwrap()
}
fn boundary(day: u64, dies: bool) -> LifeScenario {
    // Synthetic valid late-life state, not an elapsed simulation or public age edit.
    let mut s = LifeScenario::new(42, 2, 1, 0, 9).unwrap();
    s.advance(9, 1, LaborChoice::Rest).unwrap();
    s.world.day = day-1; s.sequence = day-1; s.age = INITIAL_AGE+day-1;
    s.status = Status::alive_at(s.age);
    let p = &mut s.world.pops[1];
    p.adults = i64::from(s.status == Status::WorkingAge);
    p.elderly = i64::from(s.status == Status::Retired);
    let status = s.status;
    let r = s.last.as_mut().unwrap();
    r.paid.day = day-1; r.age_days = s.age; r.opening_status = status; r.closing_status = status;
    r.outcome = Outcome::for_day(status, r.choice, None);
    if status == Status::Retired {
        r.paid.opening_cash = r.paid.closing_cash + r.paid.food_paid + r.paid.rent_paid;
        r.paid.pooled_transfer = 0;
    }
    s.rng = Rng(draw_state(dies, if status == Status::WorkingAge { 200 } else { 5000 }));
    s.validate().unwrap(); s
}
fn assert_replay(s: &mut LifeScenario, choice: LaborChoice) -> LifeDay {
    let mut restored = LifeScenario::load(&s.save()).unwrap();
    let total = s.cash_total();
    let day = s.day()+1;
    let a = s.advance(9, day, choice).unwrap();
    assert_eq!(a, restored.advance(9, day, choice).unwrap());
    assert_eq!(s.save(), restored.save());
    assert_eq!(s.cash_total(), total);
    s.validate().unwrap(); a
}

#[test]
fn first29days_match_ind2_and_old_horizons_stay_closed() {
    for source in 0..3 {
        let mut life = LifeScenario::new(42, 3, 2, source, 9).unwrap();
        let mut old = ChoiceScenario::new(42, 3, 2, source, 9).unwrap();
        let mut plain = Scenario::new(42, 3, 2, source, 9).unwrap();
        let rng = life.rng.0;
        for day in 1..30 {
            let choice = [LaborChoice::AnyJob, LaborChoice::Rest, LaborChoice::Sector(Sector::Shop)][day as usize%3];
            let old_r = old.advance(9, day, choice).unwrap();
            let r = assert_replay(&mut life, choice);
            assert_eq!(r.paid, old_r.personal);
            // Inner World parsed from IND2 is private to sibling; compare all
            // economics via a temporary legacy Scenario built only in this test.
            let legacy = Scenario { world: life.world.clone(), person: life.person.clone(), source_index: source,
                controller: 9, accepted_sequence: day, last: Some(r.paid.clone()) };
            let old_bytes = old.save();
            let inner_at = 44; // IND2 magic/version/receipt tags/length.
            let len = u64::from_le_bytes(old_bytes[36..44].try_into().unwrap()) as usize;
            assert_eq!(legacy.save(), old_bytes[inner_at..inner_at+len]);
            plain.advance(9, day).unwrap();
            assert_eq!(life.rng.0, rng);
        }
        assert_eq!(old.advance(9,30,LaborChoice::Rest), Err(Error::HorizonReached));
        assert_eq!(plain.advance(9,30), Err(Error::HorizonReached));
        life.rng = Rng(draw_state(false,200));
        assert_replay(&mut life,LaborChoice::AnyJob);
        assert_eq!(life.day(),30);
    }
}

#[test]
fn monthly_survival_updates_npcs_once_and_clears_current_employment() {
    for day in [30,60] {
        let mut s = boundary(day,false);
        let mut rng = s.rng.clone(); rng.next();
        let old_npc_rng = s.world.rng.0;
        let r = assert_replay(&mut s,LaborChoice::AnyJob);
        assert_eq!(s.status(),Status::WorkingAge);
        assert_eq!(s.world.pops[1].population(),1);
        assert_eq!(s.rng.0,rng.0);
        assert_ne!(s.world.rng.0,old_npc_rng);
        assert_eq!(s.world.workers(),0);
        assert!(r.paid_workers > 0);
        assert_eq!(s.person.employed_at,None);
        assert_eq!(s.population(),s.world.initial_population+s.world.total_births-s.world.total_deaths);
        let state = s.rng.0;
        assert_replay(&mut s,LaborChoice::Rest);
        assert_eq!(s.rng.0,state);
    }
}

#[test]
fn retirement_boundary_preserves_paid_wage_then_stops_labor_and_pool_weight() {
    let mut s = boundary(RETIREMENT_AGE-INITIAL_AGE,false);
    // Person leads the day16919 rotation in the three participant list? Place
    // the NPC groups out of labor to guarantee the person is the sole candidate.
    for i in [0,2] { let n=s.world.pops[i].adults; s.world.pops[i].adults=0; s.world.pops[i].elderly+=n; s.world.pops[i].employed=0; }
    for f in &mut s.world.firms { f.workers=0; }
    s.last.as_mut().unwrap().paid_workers=0;
    // No grain/food stock ensures at least one funded farm opening.
    for q in &mut s.world.inventory { *q=[0;GOODS]; }
    let landlord=s.world.landlord;
    let farm=s.world.firms.iter().find(|f| f.sector==Sector::Farm).unwrap().account;
    let donor=s.world.pops[0].account;
    s.world.ledger.transfer(donor,farm,300);
    let mut dying=s.clone(); dying.rng=Rng(draw_state(true,200));
    let death=assert_replay(&mut dying,LaborChoice::AnyJob);
    assert_eq!(death.paid.wage,300);
    assert_eq!(death.opening_status,Status::WorkingAge);
    assert_eq!(death.closing_status,Status::Dead);
    assert!(death.paid.employer.is_some());
    assert_eq!(dying.person.employed_at,None);
    let r=assert_replay(&mut s,LaborChoice::AnyJob);
    assert_eq!(r.outcome,Outcome::Employed);
    assert_eq!(r.paid.wage,300);
    assert_eq!(s.age,RETIREMENT_AGE);
    assert_eq!(s.status,Status::Retired);
    assert_eq!(s.world.pops[1].elderly,1);
    assert_eq!(s.world.pops[1].adults,0);
    assert!(r.paid.employer.is_some());
    assert_eq!(s.person.employed_at,None);
    let r=assert_replay(&mut s,LaborChoice::AnyJob);
    assert_eq!(r.outcome,Outcome::Retired);
    assert_eq!(r.paid.wage,0); assert_eq!(r.paid.pooled_transfer,0);
    assert_eq!(r.paid.food_served+r.paid.food_unaffordable+r.paid.food_unserved,1);
    assert_eq!(s.world.inventory[landlord],[0;GOODS]);
}

#[test]
fn adult_retired_and_retirement_day_death_transfer_once_and_end() {
    for day in [30,RETIREMENT_AGE-INITIAL_AGE,RETIREMENT_AGE-INITIAL_AGE+30] {
        let mut s=boundary(day,true);
        let initial=s.cash_total();
        let r=assert_replay(&mut s,LaborChoice::AnyJob);
        let e=r.estate.unwrap();
        assert_eq!(e.amount,r.paid.closing_cash);
        assert_eq!(e.beneficiary,s.person.source_account);
        assert_eq!(e.beneficiary_before+e.amount,e.beneficiary_after);
        assert_eq!(s.cash(),0); assert_eq!(s.status,Status::Dead);
        assert_eq!(s.world.pops[1].population(),0);
        assert_eq!(s.cash_total(),initial);
        let bytes=s.save();
        let mut restored=LifeScenario::load(&bytes).unwrap();
        for seq in [day,day+1] { assert_eq!(restored.advance(9,seq,LaborChoice::AnyJob),Err(Error::PersonDead)); }
        assert_eq!(restored.save(),bytes);
    }
}

#[test]
fn zero_cash_estate_records_event_and_dead_person_cannot_receive_pool_again() {
    let mut s=boundary(RETIREMENT_AGE-INITIAL_AGE+30,true);
    let amount=s.cash();
    s.world.ledger.transfer(s.person.account,s.person.source_account,amount);
    let r=s.last.as_mut().unwrap();
    r.paid.opening_cash=0; r.paid.food_paid=0; r.paid.rent_paid=0; r.paid.housed=false;
    r.paid.food_served=0; r.paid.food_unaffordable=1; r.paid.food_unserved=0;
    r.paid.closing_cash=0; r.final_cash=0;
    let r=assert_replay(&mut s,LaborChoice::Rest);
    assert_eq!(r.estate.unwrap().amount,0);
    assert_eq!(r.paid.pooled_transfer,0);
    assert_eq!(r.final_cash,0);
}

#[test]
fn command_failures_and_day_limit_leave_rng_ledger_and_receipt_unchanged() {
    let mut s=LifeScenario::new(42,2,1,0,9).unwrap();
    let b=s.save();
    assert_eq!(s.advance(8,1,LaborChoice::Rest),Err(Error::WrongController));
    assert_eq!(s.advance(9,2,LaborChoice::Rest),Err(Error::Sequence));
    assert_eq!(s.save(),b);
    assert_replay(&mut s,LaborChoice::Rest);
    let b=s.save(); assert_eq!(s.advance(9,1,LaborChoice::Rest),Err(Error::Sequence)); assert_eq!(s.save(),b);
    // Guard is evaluated before advancing a state already at the numeric day cap.
    s.world.day=snapshot::MAX_DAY;
    s.sequence=snapshot::MAX_DAY;
    let b=s.save(); assert_eq!(s.advance(9,snapshot::MAX_DAY+1,LaborChoice::Rest),Err(Error::BoundReached)); assert_eq!(s.save(),b);
}

#[test]
fn demographic_headcount_and_counter_limit_roll_back_cloned_tick() {
    let mut s=boundary(30,false);
    let max=snapshot::MAX_HEADCOUNT;
    let old=s.world.pops[0].population();
    s.world.pops[0].children=max; s.world.pops[0].adults=max-1000;
    s.world.initial_population+=s.world.pops[0].population()-old;
    s.validate().unwrap();
    let bytes=s.save();
    assert_eq!(s.advance(9,30,LaborChoice::Rest),Err(Error::BoundReached));
    assert_eq!(s.save(),bytes);
    let mut s=boundary(30,false);
    s.world.total_births=snapshot::MAX_COUNTER; s.world.total_deaths=snapshot::MAX_COUNTER;
    s.validate().unwrap();
    // Force enough NPC birth mass to cross the cumulative bound deterministically.
    let old=s.world.pops[0].population(); s.world.pops[0].adults=1_000_000;
    s.world.initial_population+=s.world.pops[0].population()-old;
    let bytes=s.save();
    assert_eq!(s.advance(9,30,LaborChoice::Rest),Err(Error::BoundReached));
    assert_eq!(s.save(),bytes);
}

#[test]
fn multi_month_mixed_commands_replay_with_status_and_population_conservation() {
    for seed in [42,7,1234,2026,9001] {
        let mut s=LifeScenario::new(seed,20,4,3,9).unwrap();
        for day in 1..=360 {
            let choice=[LaborChoice::AnyJob,LaborChoice::Rest,LaborChoice::Sector(Sector::Shop)][day%3];
            let r=assert_replay(&mut s,choice);
            if r.closing_status==Status::Dead { break; }
        }
    }
}

#[test]
fn malformed_lifecycle_states_reject_even_with_valid_checksums() {
    let mut s=boundary(30,true); assert_replay(&mut s,LaborChoice::AnyJob);
    let bytes=s.save();
    let mut cases=Vec::new();
    let mut x=s.clone(); x.last.as_mut().unwrap().estate=None; cases.push(x);
    let mut x=s.clone(); x.last.as_mut().unwrap().estate.as_mut().unwrap().beneficiary=x.person.account; cases.push(x);
    let mut x=s.clone(); x.last.as_mut().unwrap().estate.as_mut().unwrap().amount+=1; cases.push(x);
    let mut x=s.clone(); x.last.as_mut().unwrap().opening_status=Status::Retired; cases.push(x);
    let mut x=s.clone(); x.status=Status::WorkingAge; cases.push(x);
    let mut x=s.clone(); x.age+=1; cases.push(x);
    let mut x=s.clone(); x.person.employed_at=Some(x.world.firms[0].account); cases.push(x);
    let mut x=s.clone(); x.last.as_mut().unwrap().final_cash=1; cases.push(x);
    let mut x=s.clone(); x.last.as_mut().unwrap().paid.day+=1; cases.push(x);
    for x in cases { assert!(LifeScenario::load(&x.save()).is_err()); }
    for n in 0..bytes.len() { assert!(LifeScenario::load(&bytes[..n]).is_err()); }
    let mut b=bytes.clone(); b[4]=2;
    let end=b.len()-8; let h=snapshot::fnv1a64(&b[..end]); b[end..].copy_from_slice(&h.to_le_bytes());
    assert!(LifeScenario::load(&b).is_err());
    assert!(Scenario::load(&bytes).is_err()); assert!(ChoiceScenario::load(&bytes).is_err());
    assert!(LifeScenario::load(&Scenario::new(42,1,1,0,9).unwrap().save()).is_err());
    assert!(LifeScenario::load(&ChoiceScenario::new(42,1,1,0,9).unwrap().save()).is_err());
    assert_eq!(s.save(),bytes);
}

#[test]
fn unsupported_inventory_is_rejected_before_tick_and_live_receipt_cannot_claim_estate() {
    let mut s=LifeScenario::new(42,2,1,0,9).unwrap();
    let a=s.world.firms[0].account;
    s.world.inventory[a][GRAIN]=snapshot::MAX_TOTAL_GOOD+1;
    let b=s.save();
    assert!(LifeScenario::load(&b).is_err());
    assert!(s.advance(9,1,LaborChoice::Rest).is_err());
    assert_eq!(s.save(),b);
    let mut s=LifeScenario::new(42,2,1,0,9).unwrap();
    assert_replay(&mut s,LaborChoice::Rest);
    s.last.as_mut().unwrap().estate=Some(Estate { sender:s.person.account,beneficiary:s.person.source_account,
        amount:0,beneficiary_before:0,beneficiary_after:0 });
    assert!(LifeScenario::load(&s.save()).is_err());
}

fn access_fixture(source: usize, farm: bool, shop: bool) -> LifeScenario {
    let mut w=World::new(42,2,1);
    for (i,p) in w.pops.iter_mut().enumerate() {
        p.children=0; p.elderly=0; p.adults=if i==source {1} else {2};
    }
    w.initial_population=3; w.housing_units=3;
    let pool=w.landlord;
    for a in 0..w.ledger.cash.len() {
        if a!=pool { let cash=w.cash_of(a); w.ledger.transfer(a,pool,cash); }
    }
    w.ledger.transfer(pool,w.pops[source].account,500);
    for f in &mut w.firms {
        f.capacity=1;
        if (f.sector==Sector::Farm && farm)||(f.sector==Sector::Shop && shop) {
            w.ledger.transfer(pool,f.account,300);
        }
        if f.sector==Sector::Shop {w.inventory[f.account][crate::FOOD]=6;}
    }
    let s=Scenario::extract(w,source,9).unwrap();
    LifeScenario {world:s.world,person:s.person,source_index:source,controller:9,sequence:0,
        age:INITIAL_AGE,status:Status::WorkingAge,rng:Rng(42^RNG_DOMAIN),last:None}
}
fn observe(s: &mut LifeScenario, c: LaborChoice) -> (LifeDay,access::AccessDay) {
    let mut plain=LifeScenario::load(&s.save()).unwrap();
    let day=s.day()+1;
    let (r,o)=s.advance_observed(9,day,c).unwrap();
    assert_eq!(r,plain.advance(9,day,c).unwrap());
    assert_eq!(s.save(),plain.save());
    assert_eq!(o.firms.iter().map(|f|f.total_hires).sum::<i64>(),r.paid_workers);
    assert_eq!(o.firms.iter().map(|f|f.wage).sum::<i64>(),r.paid.wage);
    assert_eq!(o.retail.served,r.paid.food_served);
    assert_eq!(o.retail.affordable-o.retail.served,r.paid.food_unserved);
    assert_eq!(1-o.retail.affordable,r.paid.food_unaffordable);
    assert_eq!(o.retail.turnover,s.world.last.retail_food.turnover);
    assert_eq!(o.retail.total_served,s.world.last.retail_food.traded);
    assert_eq!(o.retail.offered,s.world.last.retail_food.supply);
    for f in &o.firms {assert_eq!(f.budget,f.total_hires+f.residual);assert_eq!(f.at_rank,f.budget-f.earlier_hires);}
    check_housing_phases(&r,&o.housing);
    assert_eq!(o.housing.aggregate_affordable,s.world.last.housing_demand);
    assert_eq!(o.housing.occupied,s.world.last.housing_occupied);
    (r,o)
}
fn check_housing_phases(r:&LifeDay,h:&access::Housing) {
    assert_eq!(h.pre_food,r.paid.opening_cash+r.paid.wage);
    assert_eq!(h.post_food,h.pre_food-r.paid.food_paid);
    assert_eq!(h.post_rent,h.post_food-r.paid.rent_paid);
    assert_eq!(h.post_pool,h.post_rent+r.paid.pooled_transfer);
    assert_eq!(r.final_cash,h.post_pool-r.estate.as_ref().map_or(0,|e|e.amount));
    assert_eq!(r.paid.rent_paid,h.served*h.rent_price);
    assert_eq!(h.need,h.served+h.unserved+h.unaffordable);
    assert_eq!(h.served,h.affordable.min(h.available_at_turn));
    assert_eq!(h.receipts,h.landlord_after-h.landlord_before);
}
#[test]
fn access_distinguishes_exhausted_and_zero_budgets() {
    let mut s=access_fixture(1,true,false);
    let (r,o)=observe(&mut s,LaborChoice::AnyJob);
    assert_eq!(r.outcome,Outcome::NotMatched);
    let farm=o.firms.iter().find(|f|f.sector==Sector::Farm).unwrap();
    assert_eq!((farm.budget,farm.earlier_hires,farm.at_rank),(1,1,0));
    assert!(!farm.visited);assert_eq!(farm.residual,0);
    let mut s=access_fixture(1,false,false);
    let (_,o)=observe(&mut s,LaborChoice::AnyJob);
    assert!(o.firms.iter().all(|f|f.budget==0 && f.earlier_hires==0 && !f.visited));
}
#[test]
fn access_records_restriction_rest_and_already_hired_without_priority() {
    let mut s=access_fixture(0,true,true);
    let (r,o)=observe(&mut s,LaborChoice::Sector(Sector::Shop));
    assert_eq!(r.outcome,Outcome::Employed);
    let farm=o.firms.iter().find(|f|f.sector==Sector::Farm).unwrap();
    assert!(!farm.accepts_sector);assert!(farm.visited);assert!(!farm.hired);
    let shop=o.firms.iter().find(|f|f.sector==Sector::Shop).unwrap();
    assert!(shop.hired && shop.visited);assert_eq!(shop.at_rank,1);
    let mut s=access_fixture(0,true,true);
    let (_,o)=observe(&mut s,LaborChoice::AnyJob);
    let shop=o.firms.iter().find(|f|f.sector==Sector::Shop).unwrap();
    assert!(shop.already_employed);assert!(!shop.hired);
    let mut s=access_fixture(0,true,true);
    let (r,o)=observe(&mut s,LaborChoice::Rest);
    assert_eq!(r.outcome,Outcome::Rested);
    assert!(o.firms.iter().all(|f|!f.accepts_sector && !f.hired));
}
#[test]
fn access_food_separates_cash_stock_and_success() {
    for (source,poor) in [(0,false),(0,true),(1,false)] {
        let mut s=access_fixture(source,false,true);
        let pool=s.world.landlord;
        let shop=s.world.firms.iter().find(|f|f.sector==Sector::Shop).unwrap().account;
        // One unit offered, but fund the joint budget for one paid worker;
        // there is no upstream food available to replenish the shelf.
        s.world.inventory[shop][crate::FOOD]=1;
        s.world.ledger.transfer(pool,shop,10_000);
        if poor {let cash=s.cash();s.world.ledger.transfer(s.person.account,pool,cash);}
        let (r,o)=observe(&mut s,LaborChoice::Rest);
        assert_eq!(o.retail.offered,1);
        if poor {
            assert_eq!(r.paid.food_unaffordable,1);assert_eq!(o.retail.at_rank,1);
        } else if source==1 {
            assert_eq!(r.paid.food_unserved,1);assert_eq!(o.retail.at_rank,0);
            assert_eq!(o.retail.earlier_served,1);
        } else {assert_eq!(r.paid.food_served,1);assert_eq!(o.retail.at_rank,1);}
    }
}
#[test]
fn access_survives_month_end_and_terminal_estate_without_state_changes() {
    for dies in [false,true] {
        let mut s=boundary(30,dies);
        let (r,o)=observe(&mut s,LaborChoice::AnyJob);
        assert!(r.paid_workers>0);assert_eq!(s.world.workers(),0);
        assert_eq!(o.day,30);
        if dies {let b=s.save();assert_eq!(s.advance_observed(9,31,LaborChoice::AnyJob),Err(Error::PersonDead));assert_eq!(s.save(),b);}
    }
    let mut s=boundary(RETIREMENT_AGE-INITIAL_AGE+30,false);
    let (r,o)=observe(&mut s,LaborChoice::AnyJob);
    assert_eq!(r.outcome,Outcome::Retired);assert_eq!(o.effective_choice,LaborChoice::Rest);
}
#[test]
fn access_rejected_commands_are_atomic_and_observer_parity_spans_rotation() {
    let mut s=LifeScenario::new(42,20,4,3,9).unwrap();
    let b=s.save();
    assert_eq!(s.advance_observed(8,1,LaborChoice::Rest),Err(Error::WrongController));
    assert_eq!(s.advance_observed(9,2,LaborChoice::Rest),Err(Error::Sequence));assert_eq!(s.save(),b);
    for day in 1..=90 {
        let c=[LaborChoice::AnyJob,LaborChoice::Rest,LaborChoice::Sector(Sector::Shop)][day%3];
        let (_,o)=observe(&mut s,c);
        assert_eq!(o.rank,(4+21-(day-1)%21)%21);
    }
}

#[test]
fn rounded_pool_same_state_forks_keep_economics_rng_and_settle_monthly_estates() {
    use crate::individual::pool_rounding::{PoolScenario,Policy};
    for (day,dies) in [(1,false),(30,false),(30,true),(RETIREMENT_AGE-INITIAL_AGE,false),
        (RETIREMENT_AGE-INITIAL_AGE,true),(RETIREMENT_AGE-INITIAL_AGE+30,false),
        (RETIREMENT_AGE-INITIAL_AGE+30,true)] {
        let initial=if day==1 {LifeScenario::new(42,3,2,2,9).unwrap()} else {boundary(day,dies)};
        let mut old=initial.clone();let mut new=PoolScenario::from_legacy(&initial).unwrap();
        let (a,oa)=old.advance_observed(9,day,LaborChoice::AnyJob).unwrap();
        let (b,ob)=new.advance_observed(9,day,LaborChoice::AnyJob).unwrap();
        let bytes=new.save();let n=LifeScenario::load(&bytes[28..bytes.len()-8]).unwrap();
        assert_eq!(old.rng.0,n.rng.0);assert_eq!(old.world.rng.0,n.world.rng.0);
        assert_eq!(oa.firms,ob.firms);assert_eq!(oa.retail,ob.retail);
        assert_eq!(old.world.last.wages,n.world.last.wages);
        assert_eq!(old.world.last.dividends,n.world.last.dividends);
        assert_eq!(old.population(),n.population());assert_eq!(old.world.inventory,n.world.inventory);
        assert_eq!(format!("{:?}",old.world.prices),format!("{:?}",n.world.prices));
        assert_eq!(old.status(),n.status());assert_eq!(a.paid_workers,b.paid_workers);
        let pa=oa.pool.unwrap();let pb=ob.pool.unwrap();assert_eq!(pa.pool,pb.pool);assert_eq!(pa.weight,pb.weight);
        assert_eq!(a.paid.opening_cash,b.paid.opening_cash);assert_eq!(a.paid.food_paid,b.paid.food_paid);
        assert_eq!(a.paid.rent_paid,b.paid.rent_paid);assert_eq!(a.paid.wage,b.paid.wage);
        if b.opening_status==Status::WorkingAge {assert_eq!(pb.rows.iter().find(|r|r.account==new.person().account).unwrap().paid,b.paid.pooled_transfer);}
        else {assert_eq!(b.paid.pooled_transfer,0);}
        assert_eq!(b.final_cash,b.paid.closing_cash-b.estate.as_ref().map_or(0,|e|e.amount));
        if dies {
            assert_eq!(b.closing_status,Status::Dead);assert_eq!(b.estate.unwrap().amount,b.paid.closing_cash);
            let before=new.save();assert_eq!(new.advance(9,day+1,LaborChoice::AnyJob),Err(Error::PersonDead));assert_eq!(new.save(),before);
        } else if b.closing_status==Status::Retired {
            assert_eq!(new.advance(9,day+1,LaborChoice::AnyJob).unwrap().paid.pooled_transfer,0);
        }
        let mut replay=PoolScenario::from_legacy(&initial).unwrap();
        assert_eq!(replay.advance(9,day,LaborChoice::AnyJob).unwrap(),n.last.unwrap());
        // Pure stage fixture with a last singleton and an empty source group.
        let mut world=access_fixture(1,false,false).world;
        let before=world.cash_total();let mut d=crate::Daily::default();
        let audit=world.dividends_policy(&mut d,Policy::LargestRemainder,true).unwrap();
        assert_eq!(audit.rows.len(),2);assert!(audit.max_abs_error<audit.weight);assert_eq!(world.cash_total(),before);
    }
}

#[test]
fn rounded_pool_rolls_back_monthly_bounds() {
    use crate::individual::pool_rounding::PoolScenario;
    let mut s=boundary(30,false);let old=s.world.pops[0].population();
    s.world.pops[0].children=snapshot::MAX_HEADCOUNT;s.world.pops[0].adults=snapshot::MAX_HEADCOUNT-1000;
    s.world.initial_population+=s.world.pops[0].population()-old;s.validate().unwrap();
    let mut n=PoolScenario::from_legacy(&s).unwrap();let b=n.save();
    assert_eq!(n.advance(9,30,LaborChoice::Rest),Err(Error::BoundReached));assert_eq!(n.save(),b);
}

#[test]
fn hiring_monthly_survival_retirement_death_and_bounds_keep_transactions() {
    use crate::individual::{hiring::HiringScenario,pool_rounding::PoolScenario};
    for (day,dies) in [(30,false),(30,true),(RETIREMENT_AGE-INITIAL_AGE,false),
        (RETIREMENT_AGE-INITIAL_AGE,true),(RETIREMENT_AGE-INITIAL_AGE+30,false),(RETIREMENT_AGE-INITIAL_AGE+30,true)] {
        let initial=boundary(day,dies);let pool=PoolScenario::from_legacy(&initial).unwrap();
        let mut n=HiringScenario::from_pool(&pool,123).unwrap();let mut replay=n.clone();
        let (r,o)=n.advance_observed(9,day,LaborChoice::AnyJob).unwrap();
        check_housing_phases(&r,&o.housing);
        assert_eq!(replay.advance(9,day,LaborChoice::AnyJob).unwrap(),r);assert_eq!(replay.save(),n.save());
        assert_eq!(n.cash_total(),initial.cash_total());assert_eq!(o.firms.iter().map(|f|f.wage).sum::<i64>(),r.paid.wage);
        let bytes=n.save();let inner_pool=&bytes[36..bytes.len()-8];
        let inner=LifeScenario::load(&inner_pool[28..inner_pool.len()-8]).unwrap();
        let mut expected=initial.rng.clone();expected.next();assert_eq!(expected.0,inner.rng.0);
        assert_eq!(inner.world.workers(),0);assert_eq!(inner.person.employed_at,None);
        if dies {
            assert_eq!(n.status(),Status::Dead);assert_eq!(r.estate.unwrap().amount,r.paid.closing_cash);assert_eq!(n.cash(),0);
            let before=n.save();assert_eq!(n.advance(9,day+1,LaborChoice::AnyJob),Err(Error::PersonDead));assert_eq!(n.save(),before);
        } else if n.status()==Status::Retired {
            let (r,o)=n.advance_observed(9,day+1,LaborChoice::AnyJob).unwrap();
            assert_eq!(r.paid.wage,0);assert_eq!(r.paid.pooled_transfer,0);assert_eq!(o.effective_choice,LaborChoice::Rest);
            assert!(o.firms.iter().all(|f|!f.player_eligible && !f.hired));
        }
    }
    let mut s=boundary(30,false);let old=s.world.pops[0].population();
    s.world.pops[0].children=snapshot::MAX_HEADCOUNT;s.world.pops[0].adults=snapshot::MAX_HEADCOUNT-1000;
    s.world.initial_population+=s.world.pops[0].population()-old;s.validate().unwrap();
    let mut n=HiringScenario::from_pool(&PoolScenario::from_legacy(&s).unwrap(),1).unwrap();let b=n.save();
    assert_eq!(n.advance(9,30,LaborChoice::Rest),Err(Error::BoundReached));assert_eq!(n.save(),b);
}

#[test]
fn hiring_empty_source_single_candidate_and_no_adults() {
    use crate::individual::{hiring::HiringScenario,pool_rounding::PoolScenario};
    let mut initial=access_fixture(1,true,true);
    for p in &mut initial.world.pops {
        if p.account!=initial.person.account {p.elderly+=p.adults;p.adults=0;}
    }
    initial.validate().unwrap();
    let mut n=HiringScenario::from_pool(&PoolScenario::from_legacy(&initial).unwrap(),0).unwrap();
    let (r,o)=n.advance_audited(9,1,LaborChoice::Sector(Sector::Shop)).unwrap();
    assert_eq!(r.outcome,Outcome::Employed);assert_eq!(r.paid.wage,300);
    for f in o.firms {
        assert_eq!(f.eligible_adults,u64::from(f.sector==Sector::Shop));
        assert_eq!(f.total_hires,i64::from(f.sector==Sector::Shop));
        assert_eq!(f.draws,u64::from(f.sector==Sector::Shop));
    }
    let mut n=HiringScenario::from_pool(&PoolScenario::from_legacy(&initial).unwrap(),0).unwrap();
    let (r,o)=n.advance_audited(9,1,LaborChoice::Rest).unwrap();assert_eq!(r.paid.wage,0);
    assert!(o.firms.iter().all(|f|f.eligible_adults==0 && f.draws==0 && f.total_hires==0));
}

#[test]
fn housing_observation_separates_need_affordability_and_supply() {
    for (price,supply,cash) in [(1,0,500),(1,3,500),(1_000_000,3,0),(120,0,500)] {
        let mut s=access_fixture(1,false,false);
        s.world.prices.daily_rent=price;s.world.housing_units=supply;
        let a=s.person.account;let current=s.cash();
        if current>cash {s.world.ledger.transfer(a,s.world.landlord,current-cash);}
        let (_,o)=observe(&mut s,LaborChoice::Rest);
        assert_eq!(o.housing.rent_price,price);
        assert_eq!(o.housing.supply,supply);
        if supply==0 {assert_eq!(o.housing.served,0);assert_eq!(o.housing.unserved,o.housing.affordable);}
        if cash==0 {assert_eq!(o.retail.affordable,0);assert_eq!(o.housing.affordable,0);assert_eq!(o.housing.unaffordable,1);}
    }
}
#[test]
fn rent_price_integer_boundaries_are_explicit() {
    assert_eq!(crate::adjust_price(1,0,1),1);
    assert_eq!(crate::adjust_price(1_000_000,2,1),1_000_000);
    assert_eq!(crate::adjust_price(120,3,3),120);
    assert_eq!(crate::adjust_price(120,0,0),120);
    assert_eq!(crate::adjust_price(1,2,1),2);
}

#[test]
fn reserve_monthly_survival_retirement_death_and_bounds_keep_transactions() {
    use crate::individual::{hiring::HiringScenario,food_reserve::ReserveScenario,pool_rounding::PoolScenario};
    for (day,dies) in [(30,false),(30,true),(RETIREMENT_AGE-INITIAL_AGE,false),
        (RETIREMENT_AGE-INITIAL_AGE,true),(RETIREMENT_AGE-INITIAL_AGE+30,false),(RETIREMENT_AGE-INITIAL_AGE+30,true)] {
        let initial=boundary(day,dies);let pool=PoolScenario::from_legacy(&initial).unwrap();
        let mut n=ReserveScenario::from_hiring(&HiringScenario::from_pool(&pool,123).unwrap()).unwrap();let mut replay=n.clone();
        let (r,o)=n.advance_observed(9,day,LaborChoice::AnyJob).unwrap();
        let h=&o.housing;assert_eq!(h.need,h.unaffordable+h.withheld+h.served+h.unserved);
        assert_eq!(h.post_pool,h.post_rent+r.paid.pooled_transfer);
        assert_eq!(replay.advance(9,day,LaborChoice::AnyJob).unwrap(),r);assert_eq!(replay.save(),n.save());
        assert_eq!(n.cash_total(),initial.cash_total());assert_eq!(o.firms.iter().map(|f|f.wage).sum::<i64>(),r.paid.wage);
        let outer=n.save();let bytes=&outer[28..outer.len()-8];let inner_pool=&bytes[36..bytes.len()-8];
        let inner=LifeScenario::load(&inner_pool[28..inner_pool.len()-8]).unwrap();
        let mut expected=initial.rng.clone();expected.next();assert_eq!(expected.0,inner.rng.0);
        assert_eq!(inner.world.workers(),0);assert_eq!(inner.person.employed_at,None);
        if dies {
            assert_eq!(n.status(),Status::Dead);assert_eq!(r.estate.unwrap().amount,r.paid.closing_cash);assert_eq!(n.cash(),0);
            let before=n.save();assert_eq!(n.advance(9,day+1,LaborChoice::AnyJob),Err(Error::PersonDead));assert_eq!(n.save(),before);
        } else if n.status()==Status::Retired {
            let (r,o)=n.advance_observed(9,day+1,LaborChoice::AnyJob).unwrap();
            assert_eq!(r.paid.wage,0);assert_eq!(r.paid.pooled_transfer,0);assert_eq!(o.effective_choice,LaborChoice::Rest);
            assert!(o.firms.iter().all(|f|!f.player_eligible && !f.hired));
        }
    }
    let mut s=boundary(30,false);let old=s.world.pops[0].population();
    s.world.pops[0].children=snapshot::MAX_HEADCOUNT;s.world.pops[0].adults=snapshot::MAX_HEADCOUNT-1000;
    s.world.initial_population+=s.world.pops[0].population()-old;s.validate().unwrap();
    let mut n=ReserveScenario::from_hiring(&HiringScenario::from_pool(&PoolScenario::from_legacy(&s).unwrap(),1).unwrap()).unwrap();let b=n.save();
    assert_eq!(n.advance(9,30,LaborChoice::Rest),Err(Error::BoundReached));assert_eq!(n.save(),b);
}
