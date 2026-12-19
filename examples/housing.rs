//! Fixed twelve-path food and housing observations; no policy changes.
use from_zero_sim::{Sector,individual::{labor_choice::LaborChoice as C,life::{LifeDay,Status,Outcome,access::Retail},pool_rounding::{PoolScenario,PoolAudit},hiring::{HiringScenario,HiringAccessDay}}};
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

fn phases(w:&mut impl Write,account:usize,strategy:usize,hire:i64,r:&LifeDay,retail:&Retail,h:&from_zero_sim::individual::life::access::Housing) {
    let p=&r.paid;
    assert_eq!(h.pre_food,p.opening_cash+p.wage);
    assert_eq!(h.post_food,h.pre_food-p.food_paid);
    assert_eq!(h.post_rent,h.post_food-p.rent_paid);
    assert_eq!(h.post_pool,h.post_rent+p.pooled_transfer);
    assert_eq!(r.final_cash,h.post_pool-r.estate.as_ref().map_or(0,|e|e.amount));
    assert_eq!(p.food_paid,retail.price*p.food_served);
    assert_eq!(p.rent_paid,h.rent_price*h.served);
    assert_eq!(h.need,h.unaffordable+h.served+h.unserved);
    assert_eq!(h.affordable,h.need.min(h.post_food/h.rent_price));
    assert_eq!(h.served,h.affordable.min(h.available_at_turn));
    assert_eq!(h.receipts,h.occupied*h.rent_price);
    assert_eq!(h.landlord_after-h.landlord_before,h.receipts);
    assert_eq!(h.supply,h.occupied+h.unused);
    assert!(h.unused>=0);
    row!(w,2026,500,strategy,hire,p.day,h.pre_food,h.post_food,h.post_rent,h.post_pool,
        retail.price,h.next_food_price,retail.offered,retail.at_rank,h.rent_price,h.next_rent_price,
        h.need,h.affordable,h.served,h.unaffordable,h.unserved,h.rank,h.available_at_turn,
        h.aggregate_need,h.aggregate_affordable,h.occupied,h.supply,h.unused,h.receipts,
        h.landlord_before,h.landlord_after,h.landlord_post_pool,account,p.food_served+p.food_unaffordable+p.food_unserved);
}
fn main(){
    let out=PathBuf::from(std::env::args().nth(1).expect("output directory"));fs::create_dir(&out).unwrap();
    let mut days=BufWriter::new(fs::File::create(out.join("days.csv")).unwrap());
    let mut phase=BufWriter::new(fs::File::create(out.join("phases.csv")).unwrap());
    writeln!(days,"seed,source,strategy,mode,day,status,opening_population,population,adults,paid_workers,aggregate_wages,total_food,opening_cash,wage,food_served,food_unaffordable,food_unserved,food_paid,rent,housed,transfer,estate,final_cash,pool,weight,max_error_num,sum_error_num,residual_cents,residual_recipients,personal_weight,personal_floor,personal_remainder,personal_bonus,hiring_seed,outcome,sector").unwrap();
    writeln!(phase,"seed,source,strategy,hiring_seed,day,pre_food,post_food,post_rent,post_pool,food_price,next_food_price,offered,stock_at_turn,rent_price,next_rent_price,housing_need,housing_affordable,housing_served,housing_unaffordable,housing_unserved,housing_rank,available_at_turn,aggregate_need,aggregate_affordable,occupied,supply,unused,receipts,landlord_before,landlord_after,landlord_post_pool,account,food_need").unwrap();
    let mut comparisons=0;
    for strategy in [1,2] {
        let initial=PoolScenario::new(2026,1000,100,500,1).unwrap();let account=initial.person().account;let total=initial.cash_total();
        let mut control=initial.clone();
        for day in 1..=1001 {
            let c=choice(day,strategy);let opening=control.population();let mut plain=PoolScenario::load(&control.save()).unwrap();
            let (r,o)=control.advance_observed(1,day,c).unwrap();
            assert_eq!(plain.advance(1,day,c).unwrap(),r);assert_eq!(plain.save(),control.save());
            assert_eq!(PoolScenario::load(&control.save()).unwrap().save(),control.save());comparisons+=1;
            assert_ne!(r.closing_status,Status::Dead);assert_eq!(control.cash_total(),total);
            let sector=o.firms.iter().find(|f|f.hired).map_or("None".to_string(),|f|format!("{:?}",f.sector));
            phases(&mut phase,account,strategy,-1,&r,&o.retail,&o.housing);
            daily(&mut days,2026,500,strategy,1,-1,opening,control.population(),control.adults(),&r,&o.retail,&o.pool.unwrap(),o.aggregate_wages,account,&sector);
        }
        fs::write(out.join(format!("2026-500-{strategy}-control.ind4")),control.save()).unwrap();
        println!("strategy={strategy} control complete");
        for hire in 0..5 {
            let mut s=HiringScenario::from_pool(&initial,hire).unwrap();
            for day in 1..=1001 {
                let c=choice(day,strategy);let opening=s.population();let mut plain=HiringScenario::load(&s.save()).unwrap();
                let (r,o)=s.advance_observed(1,day,c).unwrap();check_hiring(&r,&o);
                assert_eq!(plain.advance(1,day,c).unwrap(),r);assert_eq!(plain.save(),s.save());
                assert_eq!(HiringScenario::load(&s.save()).unwrap().save(),s.save());comparisons+=1;
                assert_ne!(r.closing_status,Status::Dead);assert_eq!(s.cash_total(),total);
                let sector=o.firms.iter().find(|f|f.hired).map_or("None".to_string(),|f|format!("{:?}",f.sector));
                phases(&mut phase,account,strategy,hire as i64,&r,&o.retail,&o.housing);
                daily(&mut days,2026,500,strategy,2,hire as i64,opening,s.population(),s.adults(),&r,&o.retail,&o.pool.unwrap(),o.aggregate_wages,account,&sector);
            }
            fs::write(out.join(format!("2026-500-{strategy}-{hire}.ind5")),s.save()).unwrap();
            println!("strategy={strategy} hire={hire} complete");
        }
    }
    assert_eq!(comparisons,12012);days.flush().unwrap();phase.flush().unwrap();
    fs::write(out.join("COUNTS.txt"),format!("paths=12\nobserver_byte_comparisons={comparisons}\n")).unwrap();
}
