use from_zero_sim::World;
use std::time::Instant;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let arg = |i: usize, default: u64| -> u64 {
        args.get(i).map(|s| s.parse().expect("expected unsigned integer")).unwrap_or(default)
    };
    if args.iter().any(|s| s == "--help" || s == "-h") {
        println!("Usage: from-zero-sim [days=3650] [pop_groups=1000] [firms_per_sector=100] [seed=42]");
        return;
    }
    let days = arg(1, 3650);
    let groups = arg(2, 1000) as usize;
    let firms = arg(3, 100) as usize;
    let seed = arg(4, 42);
    let mut world = World::new(seed, groups, firms);
    let start = Instant::now();
    println!("day,population,adults,employed,grain_price,wholesale_food_price,retail_food_price,rent,food_consumed,food_demand,food_supply,housing_occupied,housing_demand,cash_cents");
    for _ in 0..days {
        world.tick();
        if world.day % 30 == 0 || world.day == days {
            let d = world.last;
            println!("{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
                world.day, world.population(), world.adults(), world.workers(),
                world.prices.grain, world.prices.wholesale_food, world.prices.retail_food,
                world.prices.daily_rent, d.food_consumed, d.retail_food.demand,
                d.retail_food.supply, d.housing_occupied, d.housing_demand, world.cash_total());
        }
    }
    let elapsed = start.elapsed().as_secs_f64();
    eprintln!("days={days} groups={groups} firms={} elapsed={elapsed:.3}s mean_tick_ms={:.4}",
        world.firms.len(), elapsed * 1000.0 / days.max(1) as f64);
}
