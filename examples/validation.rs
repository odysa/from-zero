//! Collect daily diagnostics or time ticks with the prototype's invariant checks enabled.
use from_zero_sim::World;
use std::time::Instant;

fn daily() {
    let mut world = World::new(42, 1_000, 100);
    println!("day,population,adults,employed,food_need,births,deaths,grain_price,wholesale_food_price,retail_food_price,rent,grain_demand,grain_supply,grain_traded,wholesale_demand,wholesale_supply,wholesale_traded,retail_demand,retail_supply,food_consumed,housing_need,housing_demand,housing_occupied,housing_units,wages_cents,rent_paid_cents,dividends_cents,household_cash_cents,firm_cash_cents,landlord_cash_cents,cash_cents");
    for _ in 0..36_500 {
        let prices = world.prices;
        let food_need = world.population();
        let housing_need: i64 = world.pops.iter().map(|p| p.households()).sum();
        let d = world.tick();
        // The monthly demographic update runs after these markets clear.
        let household_cash: i64 = world.pops.iter().map(|p| world.cash_of(p.account)).sum();
        let firm_cash: i64 = world.firms.iter().map(|f| world.cash_of(f.account)).sum();
        let cash = world.cash_total();
        println!(
            "{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
            world.day, world.population(), world.adults(), world.workers(), food_need,
            d.births, d.deaths, prices.grain, prices.wholesale_food, prices.retail_food,
            prices.daily_rent, d.grain.demand, d.grain.supply, d.grain.traded,
            d.wholesale_food.demand, d.wholesale_food.supply, d.wholesale_food.traded,
            d.retail_food.demand, d.retail_food.supply, d.food_consumed,
            housing_need, d.housing_demand, d.housing_occupied, world.housing_units,
            d.wages, d.rent_paid, d.dividends, household_cash, firm_cash,
            cash - household_cash - firm_cash, cash,
        );
    }
}

fn benchmark(groups: usize) {
    const WARMUP: usize = 30;
    const SAMPLES: usize = 365;
    let firms_per_sector = groups / 10;
    let mut world = World::new(42, groups, firms_per_sector);
    let initial_population = world.population();
    let mut samples = Vec::with_capacity(SAMPLES);
    for _ in 0..WARMUP {
        world.tick();
    }
    for _ in 0..SAMPLES {
        let start = Instant::now();
        world.tick();
        samples.push(start.elapsed());
    }
    let status = std::fs::read_to_string("/proc/self/status").expect("Linux process status");
    let peak_rss = status
        .lines()
        .find_map(|line| line.strip_prefix("VmHWM:"))
        .and_then(|value| value.split_whitespace().next())
        .expect("Linux peak RSS in KiB");
    eprintln!("{peak_rss}");
    for (sample, duration) in samples.iter().enumerate() {
        println!(
            "{initial_population},{groups},{firms_per_sector},{},{}",
            WARMUP + sample + 1,
            duration.as_nanos(),
        );
    }
}

fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("daily") => daily(),
        Some(groups) => benchmark(groups.parse().expect("expected POP group count")),
        None => panic!("expected daily or POP group count"),
    }
}
