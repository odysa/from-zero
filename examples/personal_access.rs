//! Fixed observational matrix; no change to hiring or retail policy.
use from_zero_sim::{Sector,individual::{labor_choice::LaborChoice as C,life::{LifeScenario,Status,Outcome,access::AccessDay}}};
use std::{fs,io::{Write,BufWriter},path::PathBuf};
fn choices()->[C;5] {[C::AnyJob,C::Rest,C::Sector(Sector::Farm),C::Sector(Sector::Mill),C::Sector(Sector::Shop)]}
fn row(w:&mut impl Write, values:Vec<String>) {writeln!(w,"{}",values.join(",")).unwrap();}
fn firms(w:&mut impl Write,seed:u64,source:usize,strategy:usize,o:&AccessDay) {
    for f in &o.firms {row(w,vec![seed.to_string(),source.to_string(),strategy.to_string(),o.day.to_string(),
        f.firm.to_string(),format!("{:?}",f.sector),f.order.to_string(),o.rank.to_string(),f.planned.to_string(),
        f.wage_affordable.to_string(),f.budget.to_string(),f.accepts_sector.to_string(),f.already_employed.to_string(),
        f.earlier_hires.to_string(),f.at_rank.to_string(),f.visited.to_string(),f.hired.to_string(),f.wage.to_string(),
        f.total_hires.to_string(),f.residual.to_string()]);}
}
fn main() {
    let out=PathBuf::from(std::env::args().nth(1).expect("new output directory"));fs::create_dir(&out).unwrap();
    let mut daily=BufWriter::new(fs::File::create(out.join("days.csv")).unwrap());
    let mut trace=BufWriter::new(fs::File::create(out.join("selected-firms.csv")).unwrap());
    let mut forks=BufWriter::new(fs::File::create(out.join("forks.csv")).unwrap());
    writeln!(daily,"seed,source,strategy,day,rank,choice,outcome,status,opening_cash,wage,food_served,food_unaffordable,food_unserved,food_paid,housed,rent,transfer,estate,final_cash,retail_price,offered,aggregate_affordable,earlier_food,food_at_rank,unsold,paid_workers,eligible_budget,eligible_at_rank,eligible_residual,farm_budget,farm_hires,mill_budget,mill_hires,shop_budget,shop_hires").unwrap();
    writeln!(trace,"seed,source,strategy,day,firm,sector,order,rank,planned,wage_affordable,budget,accepts,already_employed,earlier_hires,at_rank,visited,hired,wage,total_hires,residual").unwrap();
    writeln!(forks,"seed,source,strategy,day,choice,outcome,wage,food_served,food_unaffordable,food_unserved,final_cash").unwrap();
    let mut comparisons=0;let mut fork_count=0;let mut cells=0;
    for seed in [42,7,1234,2026,9001] {for source in [0,250,500,999] {for strategy in 0..3 {
        let mut s=LifeScenario::new(seed,1000,100,source,1).unwrap();let total=s.cash_total();
        let mut first_miss=false;
        for day in 1..=1001 {
            let choice=if strategy==0 {C::AnyJob} else {choices()[((day-1) as usize+usize::from(strategy==2))%5]};
            let before=s.save();let mut plain=LifeScenario::load(&before).unwrap();
            let (r,o)=s.advance_observed(1,day,choice).unwrap();
            assert_eq!(r,plain.advance(1,day,choice).unwrap());assert_eq!(s.save(),plain.save());
            assert_eq!(s.cash_total(),total);comparisons+=1;
            let p=&r.paid;let t=&o.retail;
            assert_eq!(p.food_served+p.food_unaffordable+p.food_unserved,1);
            assert_eq!(t.served,p.food_served);assert_eq!(t.affordable-t.served,p.food_unserved);
            assert_eq!(t.cash,p.opening_cash+p.wage);assert_eq!(t.price*t.served,p.food_paid);
            assert_eq!(t.at_rank,t.offered-t.earlier_served);assert_eq!(t.unsold,t.offered-t.total_served);
            assert_eq!(t.turnover,t.price*t.total_served);assert!(t.at_rank>=t.served && t.unsold>=0);
            assert_eq!(o.firms.iter().map(|f|f.total_hires).sum::<i64>(),r.paid_workers);
            assert_eq!(o.firms.iter().map(|f|f.wage).sum::<i64>(),p.wage);
            for f in &o.firms {
                assert_eq!(f.budget,f.total_hires+f.residual);assert_eq!(f.at_rank,f.budget-f.earlier_hires);
                assert!(f.at_rank>=0 && f.residual>=0);if f.hired {assert!(f.visited && f.accepts_sector && !f.already_employed && f.at_rank>0);}
            }
            let budget:i64=o.firms.iter().filter(|f|f.accepts_sector).map(|f|f.budget).sum();
            let rank_budget:i64=o.firms.iter().filter(|f|f.accepts_sector && !f.already_employed).map(|f|f.at_rank).sum();
            let residual:i64=o.firms.iter().filter(|f|f.accepts_sector).map(|f|f.residual).sum();
            let first=!first_miss && r.outcome==Outcome::NotMatched && budget>0;
            if first {first_miss=true;}
            if [1,2,3,30,360].contains(&day)||first {
                firms(&mut trace,seed,source,strategy,&o);
                for alternative in choices() {
                    let mut fork=LifeScenario::load(&before).unwrap();
                    let f=fork.advance(1,day,alternative).unwrap();fork_count+=1;
                    row(&mut forks,vec![seed.to_string(),source.to_string(),strategy.to_string(),day.to_string(),
                        format!("{alternative:?}"),format!("{:?}",f.outcome),f.paid.wage.to_string(),f.paid.food_served.to_string(),
                        f.paid.food_unaffordable.to_string(),f.paid.food_unserved.to_string(),f.final_cash.to_string()]);
                }
            }
            let estate=r.estate.as_ref().map_or(0,|e|e.amount);
            assert_eq!(p.opening_cash+p.wage-p.food_paid-p.rent_paid+p.pooled_transfer-estate,r.final_cash);
            let mut v=vec![seed.to_string(),source.to_string(),strategy.to_string(),day.to_string(),o.rank.to_string(),
                format!("{choice:?}"),format!("{:?}",r.outcome),format!("{:?}",r.closing_status),p.opening_cash.to_string(),p.wage.to_string(),
                p.food_served.to_string(),p.food_unaffordable.to_string(),p.food_unserved.to_string(),p.food_paid.to_string(),u8::from(p.housed).to_string(),
                p.rent_paid.to_string(),p.pooled_transfer.to_string(),estate.to_string(),r.final_cash.to_string(),t.price.to_string(),t.offered.to_string(),
                t.aggregate_affordable.to_string(),t.earlier_served.to_string(),t.at_rank.to_string(),t.unsold.to_string(),r.paid_workers.to_string(),
                budget.to_string(),rank_budget.to_string(),residual.to_string()];
            for sector in [Sector::Farm,Sector::Mill,Sector::Shop] {
                v.push(o.firms.iter().filter(|f|f.sector==sector).map(|f|f.budget).sum::<i64>().to_string());
                v.push(o.firms.iter().filter(|f|f.sector==sector).map(|f|f.total_hires).sum::<i64>().to_string());
            }
            row(&mut daily,v);
            if r.closing_status==Status::Dead {break;}
        }
        fs::write(out.join(format!("{seed}-{source}-{strategy}.ind3")),s.save()).unwrap();
        cells+=1;println!("cell {cells}/60: seed={seed} source={source} strategy={strategy} days={} status={:?}",s.day(),s.status());
    }}}
    daily.flush().unwrap();trace.flush().unwrap();forks.flush().unwrap();
    fs::write(out.join("COUNTS.txt"),format!("cells={cells}\nobserver_byte_comparisons={comparisons}\none_day_forks={fork_count}\n")).unwrap();
}
