//! Export final-year flow decomposition and final-day entity distributions.
use from_zero_sim::{World, Sector};
use std::{fs::{self, File}, io::{BufWriter, Write}, path::Path};

fn main() -> std::io::Result<()> {
    let output = std::env::args().nth(1).expect("output directory required");
    fs::create_dir_all(&output)?;
    let root = Path::new(&output);
    let mut daily = BufWriter::new(File::create(root.join("daily.csv"))?);
    let mut firms = BufWriter::new(File::create(root.join("firms.csv"))?);
    let mut pops = BufWriter::new(File::create(root.join("pops.csv"))?);
    let mut runs = BufWriter::new(File::create(root.join("runs.csv"))?);
    writeln!(daily, "seed,day,residents,food_affordable,food_served,food_unaffordable,food_unserved,housing_need,housing_affordable,housing_served,housing_unaffordable,housing_unserved,pop_groups_missing_food,pop_groups_missing_housing,firms_negative_cash_surplus,retail_price,rent_price")?;
    writeln!(firms, "seed,day,account,sector,capacity,planned_workers,affordable_workers,paid_workers,input_order,input_affordable,input_filled,input_price,opening_cash,after_wages_cash,wages,purchases,sales,cash_operating_surplus,owner_payout,closing_cash,opening_grain,opening_food,closing_grain,closing_food")?;
    writeln!(pops, "seed,day,account,residents,housing_need,opening_cash,wages,food_affordable,food_served,food_unaffordable,food_unserved,housing_affordable,housing_served,housing_unaffordable,housing_unserved,food_paid,rent_paid,distributions,closing_cash")?;
    writeln!(runs, "seed,days,final_population,final_workers,final_cash,rent_floor_days,retail_ceiling_days")?;
    for seed in [42, 7, 2026] {
        let mut w = World::new(seed, 1_000, 100);
        let mut floor = 0;
        let mut ceiling = 0;
        for day in 1..=36_500 {
            if day <= 36_135 { w.tick(); }
            else {
                let (_, o) = w.tick_with_diagnostics();
                let sum = |f: fn(&from_zero_sim::diagnostics::PopDay) -> i64| o.pops.iter().map(f).sum::<i64>();
                let values = [seed as i64, day, sum(|p|p.residents), sum(|p|p.food_affordable), sum(|p|p.food_served), sum(|p|p.food_unaffordable), sum(|p|p.food_unserved), sum(|p|p.housing_need), sum(|p|p.housing_affordable), sum(|p|p.housing_served), sum(|p|p.housing_unaffordable), sum(|p|p.housing_unserved), o.pops.iter().filter(|p|p.food_served<p.residents).count() as i64, o.pops.iter().filter(|p|p.housing_served<p.housing_need).count() as i64, o.firms.iter().filter(|f|f.cash_operating_surplus<0).count() as i64, o.retail_price, o.rent_price];
                writeln!(daily,"{}",values.iter().map(ToString::to_string).collect::<Vec<_>>().join(","))?;
                if day == 36_500 {
                    for f in &o.firms {
                        let sector = match f.sector { Sector::Farm=>"farm",Sector::Mill=>"mill",Sector::Shop=>"shop"};
                        writeln!(firms,"{seed},{day},{},{sector},{}", f.account, [f.capacity,f.planned_workers,f.affordable_workers,f.paid_workers,f.input_order,f.input_affordable,f.input_filled,f.input_price,f.opening_cash,f.after_wages_cash,f.wages,f.purchases,f.sales,f.cash_operating_surplus,f.owner_payout,f.closing_cash,f.opening_grain,f.opening_food,f.closing_grain,f.closing_food].iter().map(ToString::to_string).collect::<Vec<_>>().join(","))?;
                    }
                    for p in &o.pops {
                        writeln!(pops,"{seed},{day},{},{}",p.account,[p.residents,p.housing_need,p.opening_cash,p.wages,p.food_affordable,p.food_served,p.food_unaffordable,p.food_unserved,p.housing_affordable,p.housing_served,p.housing_unaffordable,p.housing_unserved,p.food_paid,p.rent_paid,p.distributions,p.closing_cash].iter().map(ToString::to_string).collect::<Vec<_>>().join(","))?;
                    }
                }
            }
            // Closing quotes; the fixed shop wage cost is ceil(300/6)=50.
            floor += i64::from(w.prices.daily_rent == 1);
            ceiling += i64::from(w.prices.retail_food == 2 * (w.prices.wholesale_food + 50));
        }
        writeln!(runs,"{seed},36500,{},{},{},{floor},{ceiling}",w.population(),w.workers(),w.cash_total())?;
    }
    Ok(())
}
