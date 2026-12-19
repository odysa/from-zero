//! Observation-only mill cash/input measurement. No rule is changed: the shop
//! budget stays at its new-world default (on) and mills hire on wages alone.
//! Plan: reports/mill-observation/PLAN.md.
//!
//! Usage: cargo run --release --example mill_observation -- <seed> <daily.csv> [groups=1000] [firms=100] [days=36500]
//! Writes one row per day of mill aggregates to <daily.csv> and prints a fixed
//! two-row summary (window=full, window=final365) of raw integer totals to stdout.
use from_zero_sim::{Sector, World};
use std::io::Write;

const WAGE: i64 = 300; // lib.rs WAGE (all firms use it in this prototype)

const COLS: [&str; 32] = [
    "mill_days", "zero_worker_mill_days", "low_cash_mill_days",
    "planned_workers", "wage_affordable_workers", "mill_budget_affordable_workers", "paid_workers",
    "budget_binding_mill_days", "budget_worker_gap",
    "paid_mill_days", "paid_cash_limited_mill_days", "paid_supply_limited_mill_days", "paid_storage_limited_mill_days",
    "input_order", "input_cash_limited", "input_supply_shortfall", "input_filled",
    "paid_capacity", "available_grain", "output_space", "actual_output",
    "input_limited_output", "storage_limited_output",
    "wages", "purchases", "sales",
    // Wages paid by mills with storage_limited_output > 0. Context, not a causal
    // "wasted wage" count: storage loss is reported in output units only.
    "storage_limited_mill_wages",
    "food_need", "zero_worker_no_plan", "zero_worker_wage_cap_zero",
    "zero_worker_labor_unavailable", "cash_limited_mill_wages",
];

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() < 2 {
        eprintln!("usage: mill_observation <seed> <daily.csv> [groups] [firms] [days]");
        std::process::exit(2);
    }
    let num = |i: usize, d: u64| args.get(i).map(|s| s.parse::<u64>().expect("unsigned integer")).unwrap_or(d);
    let (seed, groups, firms, days) = (num(0, 42), num(2, 1000), num(3, 100), num(4, 36_500));
    let mut daily = std::io::BufWriter::new(std::fs::File::create(&args[1]).expect("create daily csv"));
    writeln!(daily, "day,{}", COLS.join(",")).unwrap();

    let mut w = World::new(seed, groups as usize, firms as usize);
    assert!(w.shop_budget(), "phase one runs the adopted shop default");
    let fy_start = days.saturating_sub(365);
    let (mut full, mut fy) = ([0i128; 32], [0i128; 32]);

    for _ in 0..days {
        let (_, o) = w.tick_with_diagnostics();
        let mut t = [0i128; 32];
        for f in o.firms.iter().filter(|f| f.sector == Sector::Mill) {
            let paid = f.paid_workers > 0;
            let v: [i64; 32] = [
                1, (!paid) as i64, (f.opening_cash < WAGE) as i64,
                f.planned_workers, f.wage_affordable_workers, f.mill_budget_affordable_workers, f.paid_workers,
                (f.mill_budget_affordable_workers < f.wage_affordable_workers) as i64,
                f.wage_affordable_workers - f.mill_budget_affordable_workers,
                paid as i64, (paid && f.input_cash_limited > 0) as i64,
                (paid && f.input_supply_shortfall > 0) as i64, (paid && f.storage_limited_output > 0) as i64,
                f.input_order, f.input_cash_limited, f.input_supply_shortfall, f.input_filled,
                f.paid_capacity, f.available_grain, f.output_space, f.actual_output,
                f.input_limited_output, f.storage_limited_output,
                f.wages, f.purchases, f.sales,
                if f.storage_limited_output > 0 { f.wages } else { 0 },
                0,
                (!paid && f.planned_workers == 0) as i64,
                (!paid && f.planned_workers > 0 && f.wage_affordable_workers == 0) as i64,
                (!paid && f.planned_workers > 0 && f.wage_affordable_workers > 0) as i64,
                if f.input_cash_limited > 0 { f.wages } else { 0 },
            ];
            for (a, b) in t.iter_mut().zip(v) { *a += b as i128; }
        }
        // POP need at the market boundary, before end-of-day demographics.
        t[27] = o.pops.iter().map(|p| p.residents as i128).sum();
        assert_eq!(t[1], t[28] + t[29] + t[30]);
        assert_eq!(t[13], t[14] + t[15] + t[16]);
        assert_eq!(t[17], t[21] + t[22] + t[20]);
        let row: Vec<String> = t.iter().map(|v| v.to_string()).collect();
        writeln!(daily, "{},{}", o.day, row.join(",")).unwrap();
        for i in 0..32 {
            full[i] += t[i];
            if o.day > fy_start { fy[i] += t[i]; }
        }
    }
    daily.flush().unwrap();
    println!("window,seed,groups,firms_per_sector,days,{}", COLS.join(","));
    for (name, v) in [("full", full), ("final365", fy)] {
        let s: Vec<String> = v.iter().map(|x| x.to_string()).collect();
        println!("{name},{seed},{groups},{firms},{days},{}", s.join(","));
    }
}
