//! Native bounded scenario demonstration, no UI and no economic benefit claim.
use from_zero_sim::individual::{Error, Scenario, HORIZON};
use std::{fs, io::Write, path::PathBuf};
fn main() {
    let out = PathBuf::from(std::env::args().nth(1).expect("usage: individual_start <new output directory>"));
    fs::create_dir(&out).expect("output directory must not already exist");
    let mut csv = fs::File::create(out.join("personal-days.csv")).unwrap();
    writeln!(csv, "seed,day,employer,opening_cash,wage,food_served,food_unaffordable,food_unserved,food_paid,housed,rent_paid,pooled_transfer,closing_cash").unwrap();
    for seed in [42, 7, 1234, 2026, 9001] {
        let mut scenario = Scenario::new(seed, 1000, 100, 0, 1).unwrap();
        let cash = scenario.cash_total();
        for day in 1..=HORIZON {
            let mut replay = Scenario::load(&scenario.save()).unwrap();
            let p = scenario.advance(1, day).unwrap();
            assert_eq!(replay.advance(1, day).unwrap(), p);
            assert_eq!(replay.save(), scenario.save());
            assert_eq!(scenario.cash_total(), cash);
            assert_eq!(scenario.population(), 100000);
            assert_eq!(scenario.adults(), 60000);
            writeln!(csv, "{seed},{},{},{},{},{},{},{},{},{},{},{},{}",
                p.day, p.employer.map(|a| a.to_string()).unwrap_or_default(), p.opening_cash,
                p.wage, p.food_served, p.food_unaffordable, p.food_unserved, p.food_paid,
                u8::from(p.housed), p.rent_paid, p.pooled_transfer, p.closing_cash).unwrap();
        }
        let bytes = scenario.save();
        assert_eq!(scenario.advance(1, 30), Err(Error::HorizonReached));
        assert_eq!(scenario.save(), bytes);
        fs::write(out.join(format!("seed-{seed}.ind1")), bytes).unwrap();
    }
    println!("5 seeds x 29 days; 145 restore/advance byte matches; conserved cash/population/adults; horizon rejections preserved state");
}
