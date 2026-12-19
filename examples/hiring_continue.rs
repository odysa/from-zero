//! Deterministic continuation: all controls and remaining treatments, partitioned by ordinal.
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
fn main(){
    let args:Vec<_>=std::env::args().collect();
    let first:usize=args[2].parse().unwrap();let worker:usize=args[3].parse().unwrap();let workers:usize=args[4].parse().unwrap();
    assert!((1..=361).contains(&first) && (1..=4).contains(&workers) && worker<workers);
    let out=PathBuf::from(args[1].clone());fs::create_dir(&out).unwrap();
    let mut days=BufWriter::new(fs::File::create(out.join("days.csv")).unwrap());
    let mut forks=BufWriter::new(fs::File::create(out.join("forks.csv")).unwrap());
    let mut firms=BufWriter::new(fs::File::create(out.join("fork-firms.csv")).unwrap());
    let mut full=BufWriter::new(fs::File::create(out.join("selected-allocations.csv")).unwrap());
    writeln!(days,"seed,source,strategy,mode,day,status,opening_population,population,adults,paid_workers,aggregate_wages,total_food,opening_cash,wage,food_served,food_unaffordable,food_unserved,food_paid,rent,housed,transfer,estate,final_cash,pool,weight,max_error_num,sum_error_num,residual_cents,residual_recipients,personal_weight,personal_floor,personal_remainder,personal_bonus,hiring_seed,outcome,sector").unwrap();
    writeln!(forks,"seed,source,strategy,day,hiring_seed,old_jobs,new_jobs,old_wages,new_wages,old_personal_wage,new_personal_wage,old_food,new_food").unwrap();
    writeln!(firms,"seed,source,strategy,day,hiring_seed,firm,sector,order,planned,wage_affordable,budget,eligible,seats,player_eligible,already_employed,hired,wage,total_hires,residual,draws,rejections").unwrap();
    writeln!(full,"seed,source,strategy,day,hiring_seed,firm,account,available,hires").unwrap();
    let mut ordinal=0;let mut cells=0;let mut comparisons=0;let mut fork_count=0;let mut full_allocations=0;
    for seed in [42,7,1234,2026,9001]{for source in [0,250,500,999]{for strategy in 0..3 {
        let initial=PoolScenario::new(seed,1000,100,source,1).unwrap();let total=initial.cash_total();let account=initial.person().account;
        ordinal+=1;
        if (ordinal-1)%workers==worker {
        let mut control=initial.clone();
        for day in 1..=1001 {
            let c=choice(day,strategy);let selected=[1,2,3,30,360,1001].contains(&day);
            let opening=control.population();let mut plain=PoolScenario::load(&control.save()).unwrap();
            let before=if selected {Some(control.clone())}else{None};
            let (r,o)=control.advance_observed(1,day,c).unwrap();
            assert_eq!(plain.advance(1,day,c).unwrap(),r);assert_eq!(control.save(),plain.save());comparisons+=1;
            assert_eq!(control.cash_total(),total);
            if let Some(state)=before {for hiring_seed in 0..5 {
                let mut f=HiringScenario::from_pool(&state,hiring_seed).unwrap();
                let keep_full=seed==42 && source==999 && strategy==0 && hiring_seed==0;
                let (fr,fo)=if keep_full {f.advance_audited(1,day,c)}else{f.advance_observed(1,day,c)}.unwrap();
                check_hiring(&fr,&fo);assert_eq!(f.cash_total(),total);
                if c==C::AnyJob {assert_eq!(r.paid_workers,fr.paid_workers);assert_eq!(o.aggregate_wages,fo.aggregate_wages);
                    for (a,b) in o.firms.iter().zip(&fo.firms) {assert_eq!(a.firm,b.firm);assert_eq!(a.total_hires,b.total_hires);}}
                row!(forks,seed,source,strategy,day,hiring_seed,r.paid_workers,fr.paid_workers,o.aggregate_wages,fo.aggregate_wages,r.paid.wage,fr.paid.wage,r.paid.food_served,fr.paid.food_served);
                for a in &fo.firms {
                    row!(firms,seed,source,strategy,day,hiring_seed,a.firm,format!("{:?}",a.sector),a.order,a.planned,a.wage_affordable,a.budget,a.eligible_adults,a.seats,u8::from(a.player_eligible),u8::from(a.already_employed),u8::from(a.hired),a.wage,a.total_hires,a.residual,a.draws,a.rejections);
                    if keep_full {for x in &a.allocations {row!(full,seed,source,strategy,day,hiring_seed,a.firm,x.account,x.available,x.hires);}full_allocations+=1;}
                }
                fork_count+=1;
            }}
            let sector=o.firms.iter().find(|f|f.hired).map_or("None".to_string(),|f|format!("{:?}",f.sector));
            daily(&mut days,seed,source,strategy,1,-1,opening,control.population(),control.adults(),&r,&o.retail,&o.pool.unwrap(),o.aggregate_wages,account,&sector);
            if r.closing_status==Status::Dead {break;}
        }
        fs::write(out.join(format!("{seed}-{source}-{strategy}-control.ind4")),control.save()).unwrap();cells+=1;
        println!("panel_ordinal {ordinal}/360 seed={seed} source={source} strategy={strategy} control days={}",control.day());
        }
        for hiring_seed in 0..5 {
            ordinal+=1;if ordinal<first || (ordinal-1)%workers!=worker {continue;}
            let mut s=HiringScenario::from_pool(&initial,hiring_seed).unwrap();
            for day in 1..=1001 {
                let c=choice(day,strategy);let opening=s.population();let mut plain=HiringScenario::load(&s.save()).unwrap();
                let (r,o)=s.advance_observed(1,day,c).unwrap();check_hiring(&r,&o);
                assert_eq!(plain.advance(1,day,c).unwrap(),r);assert_eq!(plain.save(),s.save());comparisons+=1;
                assert_eq!(s.cash_total(),total);
                let sector=o.firms.iter().find(|f|f.hired).map_or("None".to_string(),|f|format!("{:?}",f.sector));
                daily(&mut days,seed,source,strategy,2,hiring_seed as i64,opening,s.population(),s.adults(),&r,&o.retail,&o.pool.unwrap(),o.aggregate_wages,account,&sector);
                if r.closing_status==Status::Dead {break;}
            }
            fs::write(out.join(format!("{seed}-{source}-{strategy}-{hiring_seed}.ind5")),s.save()).unwrap();cells+=1;
            println!("panel_ordinal {ordinal}/360 seed={seed} source={source} strategy={strategy} hiring={hiring_seed} days={} status={:?}",s.day(),s.status());
        }
    }}}
    days.flush().unwrap();forks.flush().unwrap();firms.flush().unwrap();full.flush().unwrap();
    fs::write(out.join("COUNTS.txt"),format!("cells={cells}\nobserver_byte_comparisons={comparisons}\nsame_state_forks={fork_count}\nfull_firm_allocations={full_allocations}\n")).unwrap();
}
