//! Fixed IND5/IND6 reserve panel, one complete path per invocation.
use from_zero_sim::{Sector,individual::{labor_choice::LaborChoice as C,life::{LifeDay,Status,Outcome,access::Retail},pool_rounding::PoolAudit,food_reserve::ReserveScenario,hiring::{HiringScenario,HiringAccessDay}}};
use std::{fs,io::{Write,BufWriter},path::PathBuf};
macro_rules! row {($w:expr,$($x:expr),+ $(,)?)=>{writeln!($w,"{}",vec![$(format!("{}",$x)),+].join(",")).unwrap()};}
fn choice(day:u64,strategy:usize)->C {
    if strategy==0 {C::AnyJob} else {[C::AnyJob,C::Rest,C::Sector(Sector::Farm),C::Sector(Sector::Mill),C::Sector(Sector::Shop)][((day-1) as usize+usize::from(strategy==2))%5]}
}
fn daily(w:&mut impl Write,seed:u64,source:usize,strategy:usize,mode:usize,hire:i64,opening:i64,pop:i64,adults:i64,r:&LifeDay,retail:&Retail,pool:&PoolAudit,wages:i64,account:usize,sector:&str) {
    let p=&r.paid;let estate=r.estate.as_ref().map_or(0,|e|e.amount);
    assert_eq!(p.opening_cash+p.wage-p.food_paid-p.rent_paid+p.pooled_transfer-estate,r.final_cash);
    assert_eq!(p.food_served+p.food_unaffordable+p.food_unserved,1);
    assert_eq!(pool.rows.iter().map(|x|x.paid as i128).sum::<i128>(),pool.pool as i128);
    if pool.weight>0 {assert!(pool.max_abs_error<pool.weight);}
    let mut personal=(0,0,0,0);
    for x in &pool.rows {assert!((x.paid as i128*pool.weight-pool.pool as i128*x.weight as i128).abs()<pool.weight);
        if x.account==account {personal=(x.weight,x.floor,x.remainder,x.paid-x.floor);assert_eq!(x.paid,p.pooled_transfer);}}
    row!(w,seed,source,strategy,mode,p.day,format!("{:?}",r.closing_status),opening,pop,adults,r.paid_workers,wages,retail.total_served,
        p.opening_cash,p.wage,p.food_served,p.food_unaffordable,p.food_unserved,p.food_paid,p.rent_paid,u8::from(p.housed),p.pooled_transfer,estate,r.final_cash,
        pool.pool,pool.weight,pool.max_abs_error,pool.sum_abs_error,pool.residual_cents,pool.residual_recipients,personal.0,personal.1,personal.2,personal.3,
        hire,format!("{:?}",r.outcome),sector);
}
fn check_hiring(r:&LifeDay,o:&HiringAccessDay) {
    assert_eq!(o.firms.iter().map(|f|f.total_hires).sum::<i64>(),r.paid_workers);
    assert_eq!(o.firms.iter().map(|f|f.wage).sum::<i64>(),r.paid.wage);
    assert_eq!(o.firms.iter().filter(|f|f.hired).count(),usize::from(r.outcome==Outcome::Employed));
    for f in &o.firms {
        assert_eq!(f.seats,f.eligible_adults.min(f.budget as u64));assert_eq!(f.total_hires as u64,f.seats);
        assert_eq!(f.total_hires+f.residual,f.budget);assert_eq!(f.draws,f.seats+f.rejections);
        if f.hired {assert!(f.player_eligible && !f.already_employed);}
        if !f.allocations.is_empty() {
            assert_eq!(f.allocations.iter().map(|x|x.available as u64).sum::<u64>(),f.eligible_adults);
            assert_eq!(f.allocations.iter().map(|x|x.hires).sum::<i64>(),f.total_hires);
            assert!(f.allocations.iter().all(|x|x.hires>=0 && x.hires<=x.available));
        }
    }
}

fn phases(w:&mut impl Write,seed:u64,source:usize,account:usize,strategy:usize,hire:i64,r:&LifeDay,retail:&Retail,h:&from_zero_sim::individual::life::access::Housing) {
    let p=&r.paid;
    assert_eq!(h.pre_food,p.opening_cash+p.wage);
    assert_eq!(h.post_food,h.pre_food-p.food_paid);
    assert_eq!(h.post_rent,h.post_food-p.rent_paid);
    assert_eq!(h.post_pool,h.post_rent+p.pooled_transfer);
    assert_eq!(r.final_cash,h.post_pool-r.estate.as_ref().map_or(0,|e|e.amount));
    assert_eq!(p.food_paid,retail.price*p.food_served);
    assert_eq!(p.rent_paid,h.rent_price*h.served);
    assert_eq!(h.need,h.unaffordable+h.withheld+h.served+h.unserved);
    assert_eq!(h.affordable,h.need.min(h.post_food/h.rent_price));
    assert_eq!(h.served,h.eligible.min(h.available_at_turn));
    assert_eq!(h.receipts,h.occupied*h.rent_price);
    assert_eq!(h.landlord_after-h.landlord_before,h.receipts);
    assert_eq!(h.supply,h.occupied+h.unused);
    assert!(h.unused>=0);
    row!(w,seed,source,strategy,hire,p.day,h.pre_food,h.post_food,h.post_rent,h.post_pool,
        retail.price,h.next_food_price,retail.offered,retail.at_rank,h.rent_price,h.next_rent_price,
        h.need,h.affordable,h.served,h.unaffordable,h.unserved,h.rank,h.available_at_turn,
        h.aggregate_need,h.aggregate_affordable,h.occupied,h.supply,h.unused,h.receipts,
        h.landlord_before,h.landlord_after,h.landlord_post_pool,account,p.food_served+p.food_unaffordable+p.food_unserved,h.reserve_population,h.reserve_target,h.spendable,h.eligible,h.withheld,u8::from(h.underfunded),h.aggregate_submitted,h.aggregate_withheld,h.aggregate_underfunded);
}
fn main(){
    let args:Vec<_>=std::env::args().collect();let out=PathBuf::from(&args[1]);
    let seed:u64=args[2].parse().unwrap();let source:usize=args[3].parse().unwrap();let strategy:usize=args[4].parse().unwrap();let hire:u64=args[5].parse().unwrap();let mode:usize=args[6].parse().unwrap();assert!(mode==2 || mode==3);
    fs::create_dir(&out).unwrap();
    let mut days=BufWriter::new(fs::File::create(out.join("days.csv")).unwrap());
    let mut phase=BufWriter::new(fs::File::create(out.join("phases.csv")).unwrap());
    let mut forks=BufWriter::new(fs::File::create(out.join("forks.csv")).unwrap());
    writeln!(days,"seed,source,strategy,mode,day,status,opening_population,population,adults,paid_workers,aggregate_wages,total_food,opening_cash,wage,food_served,food_unaffordable,food_unserved,food_paid,rent,housed,transfer,estate,final_cash,pool,weight,max_error_num,sum_error_num,residual_cents,residual_recipients,personal_weight,personal_floor,personal_remainder,personal_bonus,hiring_seed,outcome,sector").unwrap();
    writeln!(phase,"seed,source,strategy,hiring_seed,day,pre_food,post_food,post_rent,post_pool,food_price,next_food_price,offered,stock_at_turn,rent_price,next_rent_price,housing_need,housing_affordable,housing_served,housing_unaffordable,housing_unserved,housing_rank,available_at_turn,aggregate_need,aggregate_affordable,occupied,supply,unused,receipts,landlord_before,landlord_after,landlord_post_pool,account,food_need,reserve_population,reserve_target,spendable,eligible,withheld,underfunded,aggregate_submitted,aggregate_withheld,aggregate_underfunded").unwrap();
    writeln!(forks,"day,food_quote,rent,supply,control_demand,reserve_demand,control_rent,reserve_rent,rank,account,population,cash,need,affordable,target,budget,eligible,control_served,reserve_served,control_cash,reserve_cash").unwrap();
    let mut control=HiringScenario::new(seed,1000,100,source,1,hire).unwrap();let mut treatment=ReserveScenario::from_hiring(&control).unwrap();let total=control.cash_total();let account=control.person().account;
    let initial=if mode==2 {control.save()}else{treatment.save()};fs::write(out.join("initial.bin"),initial).unwrap();
    let mut comparisons=0;
    for day in 1..=1001 {
        let c=choice(day,strategy);let opening=if mode==2 {control.population()}else{treatment.population()};
        let (r,o,pop,adults)=if mode==2 {
            let mut plain=HiringScenario::load(&control.save()).unwrap();
            let (r,o)=if [1,37,38,39,360,957,965,1001].contains(&day) {control.advance_housing_audited(1,day,c).unwrap()}else{control.advance_observed(1,day,c).unwrap()};
            assert_eq!(plain.advance(1,day,c).unwrap(),r);assert_eq!(plain.save(),control.save());assert_eq!(HiringScenario::load(&control.save()).unwrap().save(),control.save());assert_eq!(control.cash_total(),total);
            (r,o,control.population(),control.adults())
        }else{
            let mut plain=ReserveScenario::load(&treatment.save()).unwrap();let (r,o)=treatment.advance_observed(1,day,c).unwrap();
            assert_eq!(plain.advance(1,day,c).unwrap(),r);assert_eq!(plain.save(),treatment.save());assert_eq!(ReserveScenario::load(&treatment.save()).unwrap().save(),treatment.save());assert_eq!(treatment.cash_total(),total);
            (r,o,treatment.population(),treatment.adults())
        };
        check_hiring(&r,&o);comparisons+=1;
        if let Some(f)=&o.housing.fork {for (rank,x) in f.rows.iter().enumerate() {
            row!(forks,f.day,f.food_quote,f.rent,f.supply,f.control_demand,f.reserve_demand,f.control_rent,f.reserve_rent,rank,x.account,x.population,x.cash,x.need,x.affordable,x.target,x.budget,x.eligible,x.control_served,x.reserve_served,x.control_cash,x.reserve_cash);
        }}
        let h=&o.housing;
        assert_eq!(h.spendable,(h.post_food as i128-h.reserve_target).max(0) as i64);
        assert_eq!(h.eligible,h.need.min(h.spendable/h.rent_price));assert_eq!(h.withheld,h.affordable-h.eligible);
        assert!(h.post_rent as i128>=(h.post_food as i128).min(h.reserve_target));
        let sector=o.firms.iter().find(|f|f.hired).map_or("None".to_string(),|f|format!("{:?}",f.sector));
        phases(&mut phase,seed,source,account,strategy,hire as i64,&r,&o.retail,h);
        daily(&mut days,seed,source,strategy,mode,hire as i64,opening,pop,adults,&r,&o.retail,&o.pool.unwrap(),o.aggregate_wages,account,&sector);
        if r.closing_status==Status::Dead {break;}
    }
    let final_bytes=if mode==2 {control.save()}else{treatment.save()};fs::write(out.join("final.bin"),final_bytes).unwrap();
    days.flush().unwrap();phase.flush().unwrap();forks.flush().unwrap();
    fs::write(out.join("COUNTS.txt"),format!("observer_byte_comparisons={comparisons}\n")).unwrap();
}
