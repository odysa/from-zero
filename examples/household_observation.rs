//! Final-year POP-group food distributions; no policy or engine changes.
use from_zero_sim::{snapshot, World};
use std::{fs::File, io::{BufWriter, Write}};
fn main() -> std::io::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let seed: u64 = args[1].parse().expect("seed");
    let mut out = BufWriter::new(File::create(&args[2])?);
    let mut w = World::new(seed, 1000, 100);
    w.set_shop_budget(true);
    for _ in 0..36135 { w.tick(); }
    let mut plain = w.clone();
    writeln!(out, "seed,day,account,buyer_rank,residents,affordable,served,unaffordable,unserved,food_paid,retail_price,opening_cash,wages,rent_paid,distributions,closing_cash,retail_supply,retail_traded")?;
    for _ in 0..365 {
        // Retail rotates the original POP array by the pre-tick world day.
        let offset = (w.day % w.pops.len() as u64) as usize;
        let (d, o) = w.tick_with_diagnostics();
        plain.tick();
        assert_eq!(snapshot::save(&w), snapshot::save(&plain));
        assert_eq!(o.pops.iter().map(|p| p.food_served).sum::<i64>(), d.retail_food.traded);
        assert_eq!(o.pops.iter().map(|p| p.food_affordable).sum::<i64>(), d.retail_food.demand);
        for (i, p) in o.pops.iter().enumerate() {
            let rank = (i + o.pops.len() - offset) % o.pops.len();
            assert_eq!(p.residents, p.food_served + p.food_unaffordable + p.food_unserved);
            assert_eq!(p.food_paid, p.food_served * o.retail_price);
            assert_eq!(p.closing_cash, p.opening_cash + p.wages - p.food_paid - p.rent_paid + p.distributions);
            writeln!(out, "{seed},{},{},{rank},{}", o.day, p.account,
                [p.residents,p.food_affordable,p.food_served,p.food_unaffordable,p.food_unserved,
                 p.food_paid,o.retail_price,p.opening_cash,p.wages,p.rent_paid,p.distributions,
                 p.closing_cash,d.retail_food.supply,d.retail_food.traded]
                .iter().map(ToString::to_string).collect::<Vec<_>>().join(","))?;
        }
    }
    out.flush()
}
