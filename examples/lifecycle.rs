//! Mechanical 360-day native example. Synthetic calendar; no welfare claim.
use from_zero_sim::{Sector, individual::{Error, labor_choice::LaborChoice,
    life::{LifeScenario,Status}}};
use std::{fs,io::Write,path::PathBuf};
fn main() {
    let out=PathBuf::from(std::env::args().nth(1).expect("usage: lifecycle <new output directory>"));
    fs::create_dir(&out).expect("output directory must be new");
    let mut csv=fs::File::create(out.join("personal-days.csv")).unwrap();
    writeln!(csv,"seed,day,age_days,opening_status,closing_status,choice,outcome,paid_employer,current_employer,opening_cash,wage,food_served,food_unaffordable,food_unserved,food_paid,housed,rent_paid,pooled_transfer,cash_before_estate,estate_out,beneficiary,final_cash,population").unwrap();
    let mut comparisons=0;
    for seed in [42,7,1234,2026,9001] {
        let mut s=LifeScenario::new(seed,1000,100,0,1).unwrap();
        let total=s.cash_total();
        for day in 1..=360 {
            let choice=[LaborChoice::AnyJob,LaborChoice::Rest,LaborChoice::Sector(Sector::Farm),LaborChoice::Sector(Sector::Mill),LaborChoice::Sector(Sector::Shop)][(day as usize-1)%5];
            let mut replay=LifeScenario::load(&s.save()).unwrap();
            let r=s.advance(1,day,choice).unwrap();
            assert_eq!(r,replay.advance(1,day,choice).unwrap());
            assert_eq!(s.save(),replay.save()); assert_eq!(s.cash_total(),total);
            comparisons+=1;
            let p=&r.paid;
            let (estate,beneficiary)=r.estate.as_ref().map(|e|(e.amount,e.beneficiary.to_string())).unwrap_or((0,String::new()));
            writeln!(csv,"{seed},{day},{},{:?},{:?},{:?},{:?},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
                r.age_days,r.opening_status,r.closing_status,r.choice,r.outcome,
                p.employer.map(|a|a.to_string()).unwrap_or_default(),s.person().employed_at.map(|a|a.to_string()).unwrap_or_default(),
                p.opening_cash,p.wage,p.food_served,p.food_unaffordable,p.food_unserved,p.food_paid,u8::from(p.housed),
                p.rent_paid,p.pooled_transfer,p.closing_cash,estate,beneficiary,r.final_cash,s.population()).unwrap();
            if r.closing_status==Status::Dead {
                let bytes=s.save(); assert_eq!(s.advance(1,day+1,choice),Err(Error::PersonDead)); assert_eq!(s.save(),bytes); break;
            }
        }
        fs::write(out.join(format!("seed-{seed}.ind3")),s.save()).unwrap();
    }
    println!("{comparisons} restore/advance byte comparisons; five seeds, up to360days each; cash conserved; terminal death checked if observed");
}
