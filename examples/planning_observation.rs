use from_zero_sim::{World, Sector, snapshot};
use std::{fs::File, io::{BufWriter, Write}};
fn main()->std::io::Result<()> {
    let args:Vec<String>=std::env::args().collect();
    let seed:u64=args[1].parse().expect("seed");
    let mut daily=BufWriter::new(File::create(&args[2])?);
    let mut shops=BufWriter::new(File::create(&args[3])?);
    writeln!(daily,"seed,day,population,previous_demand,target,food,farm_food,mill_food,shop_food,pop_food,other_food,B,B_budget,N0,N1,delta,wholesale,need,mill_planned,mill_paid,shop_planned,shop_paid,mill_cash_gap,mill_supply_gap,shop_cash_gap,shop_supply_gap,food_produced,retail_supply,retail_demand,retail_traded,trapped_count,budget_count")?;
    writeln!(shops,"seed,day,account,cash,wage,food,trapped,budget_blocked,wholesale")?;
    let mut w=World::new(seed,1000,100);
    let mut plain=None;
    for _ in 0..36500 {
        if w.day==35500 {plain=Some(w.clone());}
        let o=w.planning_opening();
        assert_eq!(o.partitions[3],0);
        let(d,x)=w.tick_with_diagnostics();
        if let Some(p)=plain.as_mut(){p.tick();assert_eq!(snapshot::save(&w),snapshot::save(p));}
        let need=x.pops.iter().map(|p|p.residents).sum::<i64>();
        assert_eq!(need,o.population);
        assert_eq!(x.pops.iter().map(|p|p.food_affordable).sum::<i64>(),d.retail_food.demand);
        let sum=|sector,field:fn(&from_zero_sim::diagnostics::FirmDay)->i64|x.firms.iter().filter(|f|f.sector==sector).map(field).sum::<i64>();
        let trapped=o.shops.iter().filter(|s|s.trapped).count() as i64;
        let blocked=o.shops.iter().filter(|s|s.budget_blocked).count() as i64;
        let mut values=vec![seed as i64,o.day as i64,o.population,o.previous_demand,o.target,o.food];
        values.extend(o.partitions);
        values.extend([o.trapped_food,o.budget_blocked_food,o.original_need,o.shadow_need,o.shadow_need-o.original_need,o.wholesale,need,
            sum(Sector::Mill,|f|f.planned_workers),sum(Sector::Mill,|f|f.paid_workers),sum(Sector::Shop,|f|f.planned_workers),sum(Sector::Shop,|f|f.paid_workers),
            sum(Sector::Mill,|f|f.input_cash_limited),sum(Sector::Mill,|f|f.input_supply_shortfall),
            sum(Sector::Shop,|f|f.input_cash_limited),sum(Sector::Shop,|f|f.input_supply_shortfall),
            d.food_produced,d.retail_food.supply,d.retail_food.demand,d.retail_food.traded,trapped,blocked]);
        writeln!(daily,"{}",values.iter().map(ToString::to_string).collect::<Vec<_>>().join(","))?;
        if o.day>35500 { for s in &o.shops {
            writeln!(shops,"{seed},{},{},{},{},{},{},{},{}",o.day,s.account,s.cash,s.wage,s.food,s.trapped as u8,s.budget_blocked as u8,o.wholesale)?;
        }}
    }
    daily.flush()?;shops.flush()
}
