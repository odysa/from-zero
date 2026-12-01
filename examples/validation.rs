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

fn scenarios() {
    const DAYS: u64 = 36_500;
    println!("scenario,seed,groups,firms_per_sector,days,final_population,final_employed,zero_food_days,zero_employment_days,food_consumed,food_need,final_year_food_consumed,final_year_food_need,initial_cash_cents,final_cash_cents");
    for (name, seed, groups, firms) in [
        ("reference", 42, 1_000, 100),
        ("alternate_seed", 7, 1_000, 100),
        ("alternate_seed", 2026, 1_000, 100),
        ("small_market", 42, 100, 10),
        ("dense_market", 42, 1_000, 300),
        ("housing_expansion", 42, 1_000, 100),
        ("zero_fertility", 42, 1_000, 100),
    ] {
        let mut world = World::new(seed, groups, firms);
        let cash = world.cash_total();
        if name == "zero_fertility" {
            world.set_fertility(0);
        }
        let mut zero_food_days = 0;
        let mut zero_employment_days = 0;
        let mut consumed = 0;
        let mut need = 0;
        let mut final_year_consumed = 0;
        let mut final_year_need = 0;
        for day in 1..=DAYS {
            if name == "housing_expansion" && day == 3_651 {
                world.add_housing(10_000);
            }
            let population = world.population();
            let food = world.tick().food_consumed;
            consumed += food;
            need += population;
            zero_food_days += u64::from(food == 0);
            zero_employment_days += u64::from(world.workers() == 0);
            if day > DAYS - 365 {
                final_year_consumed += food;
                final_year_need += population;
            }
        }
        println!(
            "{name},{seed},{groups},{firms},{DAYS},{},{},{zero_food_days},{zero_employment_days},{consumed},{need},{final_year_consumed},{final_year_need},{cash},{}",
            world.population(),
            world.workers(),
            world.cash_total(),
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
        Some("scenarios") => scenarios(),
        Some(groups) => benchmark(groups.parse().expect("expected POP group count")),
        None => panic!("expected daily, scenarios, or POP group count"),
    }
}
