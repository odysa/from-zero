//! Paired legacy/new rounding matrix, with daily canonical replay checks.
use from_zero_sim::{Sector,individual::{labor_choice::LaborChoice as C,life::{LifeScenario,LifeDay,Status,access::AccessDay},pool_rounding::PoolScenario}};
use std::{fs,io::{Write,BufWriter},path::PathBuf,collections::BTreeMap};
macro_rules! row {($w:expr,$($x:expr),+ $(,)?)=>{writeln!($w,"{}",vec![$(format!("{}",$x)),+].join(",")).unwrap()};}
#[derive(Clone)]
enum Sim {Old(LifeScenario),New(PoolScenario)}
macro_rules! dispatch {($s:expr,$method:ident $(,$arg:expr)*)=>{match $s {Sim::Old(s)=>s.$method($($arg),*),Sim::New(s)=>s.$method($($arg),*)}};}
impl Sim {
    fn save(&self)->Vec<u8>{dispatch!(self,save)}
    fn restored(&self)->Self {match self{Self::Old(_)=>Self::Old(LifeScenario::load(&self.save()).unwrap()),Self::New(_)=>Self::New(PoolScenario::load(&self.save()).unwrap())}}
    fn observed(&mut self,d:u64,c:C)->(LifeDay,AccessDay){dispatch!(self,advance_observed,1,d,c).unwrap()}
    fn plain(&mut self,d:u64,c:C)->LifeDay{dispatch!(self,advance,1,d,c).unwrap()}
}
fn main(){
    let out=PathBuf::from(std::env::args().nth(1).expect("output directory"));fs::create_dir(&out).unwrap();
    let mut daily=BufWriter::new(fs::File::create(out.join("days.csv")).unwrap());
    let mut trace=BufWriter::new(fs::File::create(out.join("selected-recipients.csv")).unwrap());
    let mut counts=BufWriter::new(fs::File::create(out.join("recipient-counts.csv")).unwrap());
    let mut forks=BufWriter::new(fs::File::create(out.join("forks.csv")).unwrap());
    writeln!(daily,"seed,source,strategy,mode,day,status,opening_population,population,adults,paid_workers,aggregate_wages,total_food,opening_cash,wage,food_served,food_unaffordable,food_unserved,food_paid,rent,housed,transfer,estate,final_cash,pool,weight,max_error_num,sum_error_num,residual_cents,residual_recipients,personal_weight,personal_floor,personal_remainder,personal_bonus").unwrap();
    writeln!(trace,"seed,source,strategy,mode,day,account,weight,pool,total_weight,floor,remainder,tie_rank,paid").unwrap();
    writeln!(counts,"seed,source,strategy,mode,account,days,bonus_days,bonus_cents").unwrap();
    writeln!(forks,"seed,source,strategy,day,old_transfer,new_transfer,old_final_cash,new_final_cash").unwrap();
    let mut comparisons=0;let mut fork_count=0;let mut cells=0;
    for seed in [42,7,1234,2026,9001]{for source in [0,250,500,999]{for strategy in 0..3{
        let initial=LifeScenario::new(seed,1000,100,source,1).unwrap();
        for mode in 0..2 {
            let mut s=if mode==0{Sim::Old(initial.clone())}else{Sim::New(PoolScenario::from_legacy(&initial).unwrap())};
            let total=dispatch!(&s,cash_total);let account=dispatch!(&s,person).account;
            let mut recipient_counts:BTreeMap<usize,(u64,u64,i128)>=BTreeMap::new();
            for day in 1..=1001 {
                let choices=[C::AnyJob,C::Rest,C::Sector(Sector::Farm),C::Sector(Sector::Mill),C::Sector(Sector::Shop)];
                let choice=if strategy==0{C::AnyJob}else{choices[((day-1) as usize+usize::from(strategy==2))%5]};
                let selected=[1,2,3,30,360,1001].contains(&day);
                if mode==0 && selected {
                    if let Sim::Old(old)=&s {
                        let mut a=old.clone();let mut b=PoolScenario::from_legacy(old).unwrap();
                        let (ar,ao)=a.advance_observed(1,day,choice).unwrap();let (br,bo)=b.advance_observed(1,day,choice).unwrap();
                        assert_eq!(ao.firms,bo.firms);assert_eq!(ao.retail,bo.retail);assert_eq!(ao.aggregate_wages,bo.aggregate_wages);
                        let ap=ao.pool.unwrap();let bp=bo.pool.unwrap();assert_eq!((ap.pool,ap.weight),(bp.pool,bp.weight));
                        assert_eq!(ar.paid.wage,br.paid.wage);assert_eq!(ar.paid.food_paid,br.paid.food_paid);assert_eq!(ar.paid.rent_paid,br.paid.rent_paid);
                        assert_eq!(ar.closing_status,br.closing_status);
                        row!(forks,seed,source,strategy,day,ar.paid.pooled_transfer,br.paid.pooled_transfer,ar.final_cash,br.final_cash);fork_count+=1;
                    }
                }
                let opening_population=dispatch!(&s,population);
                let mut plain=s.restored();let (r,o)=s.observed(day,choice);
                assert_eq!(r,plain.plain(day,choice));assert_eq!(s.save(),plain.save());comparisons+=1;
                assert_eq!(dispatch!(&s,cash_total),total);
                let p=&r.paid;let a=o.pool.unwrap();let estate=r.estate.as_ref().map_or(0,|e|e.amount);
                assert_eq!(p.opening_cash+p.wage-p.food_paid-p.rent_paid+p.pooled_transfer-estate,r.final_cash);
                assert_eq!(a.rows.iter().map(|x|x.paid as i128).sum::<i128>(),a.pool as i128);
                if mode==1 && a.weight>0 {assert!(a.max_abs_error<a.weight);assert_eq!(a.residual_recipients as i64,a.residual_cents);}
                let mut personal=(0,0,0,0);
                for x in &a.rows {
                    let entry=recipient_counts.entry(x.account).or_default();entry.0+=1;entry.1+=u64::from(x.paid>x.floor);entry.2+=(x.paid-x.floor) as i128;
                    if x.account==account {personal=(x.weight,x.floor,x.remainder,x.paid-x.floor);assert_eq!(x.paid,p.pooled_transfer);}
                    if selected {row!(trace,seed,source,strategy,mode,day,x.account,x.weight,a.pool,a.weight,x.floor,x.remainder,x.tie_rank,x.paid);}
                }
                row!(daily,seed,source,strategy,mode,day,format!("{:?}",r.closing_status),opening_population,dispatch!(&s,population),dispatch!(&s,adults),r.paid_workers,o.aggregate_wages,o.retail.total_served,
                    p.opening_cash,p.wage,p.food_served,p.food_unaffordable,p.food_unserved,p.food_paid,p.rent_paid,u8::from(p.housed),p.pooled_transfer,estate,r.final_cash,
                    a.pool,a.weight,a.max_abs_error,a.sum_abs_error,a.residual_cents,a.residual_recipients,personal.0,personal.1,personal.2,personal.3);
                if r.closing_status==Status::Dead {break;}
            }
            for (a,(days,bonus_days,bonus_cents)) in recipient_counts {row!(counts,seed,source,strategy,mode,a,days,bonus_days,bonus_cents);}
            let ext=if mode==0{"ind3"}else{"ind4"};fs::write(out.join(format!("{seed}-{source}-{strategy}.{ext}")),s.save()).unwrap();
            cells+=1;println!("cell {cells}/120 seed={seed} source={source} strategy={strategy} mode={mode} days={} status={:?}",dispatch!(&s,day),dispatch!(&s,status));
        }
    }}}
    daily.flush().unwrap();trace.flush().unwrap();counts.flush().unwrap();forks.flush().unwrap();
    fs::write(out.join("COUNTS.txt"),format!("cells={cells}\nobserver_byte_comparisons={comparisons}\nsame_state_forks={fork_count}\n")).unwrap();
}
