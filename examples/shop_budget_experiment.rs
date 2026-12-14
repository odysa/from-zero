//! Paired experiment for the joint shop wage + input budget (task #economy-game:#9).
//! Definitions frozen in reports/shop-budget/PLAN.md (review #10 v3, project lead d6fa6594).
//!
//! Usage: cargo run --release --example shop_budget_experiment -- <off|on> <seed> [groups=1000] [firms=100] [days=36500] [--header]
//! Prints one CSV row of raw integer totals. Uses tick_with_diagnostics, which is
//! trajectory-identical to tick(). Ratios are left to the summary so threshold
//! comparisons can be made exactly on the raw totals.
use from_zero_sim::{Sector, World};

const SHOP_OUTPUT: i64 = 6; // lib.rs SHOP_OUTPUT
const WAGE: i64 = 300; // lib.rs WAGE (all firms use it in this prototype)

const HEADER: &str = "arm,seed,groups,firms_per_sector,days,fy_days,\
fy_need,fy_served,fy_wages,fy_shop_wages,fy_paid_worker_days,fy_paid_shop_worker_days,\
fy_zero_worker_shop_days,\
fy_zw_below_wage_nostock,fy_zw_below_wage_stock,fy_zw_band_nostock,fy_zw_band_stock,fy_zw_above_joint_nostock,fy_zw_above_joint_stock,\
fy_idle_cash_below_wage,fy_idle_cash_band,fy_idle_cash_above_joint,\
fy_planned_pos_joint_zero_days,fy_joint_binding_shop_days,fy_joint_binding_worker_gap,\
fy_m1_unsupported_shop_days,fy_m1_unsupported_units,fy_cash_limited_input_units,fy_supply_limited_input_units,\
fy_mill_receipts,fy_paid_mill_worker_days,fy_retail_traded,\
run_zero_worker_shop_days,run_joint_binding_shop_days,final_zero_worker_shops,final_population";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--header") { println!("{HEADER}"); }
    let pos: Vec<&String> = args.iter().filter(|a| !a.starts_with("--")).collect();
    if pos.len() < 2 {
        eprintln!("usage: shop_budget_experiment <off|on> <seed> [groups] [firms] [days] [--header]");
        std::process::exit(2);
    }
    let on = match pos[0].as_str() { "off" => false, "on" => true, a => { eprintln!("unknown arm {a}"); std::process::exit(2) } };
    let num = |i: usize, d: u64| pos.get(i).map(|s| s.parse::<u64>().expect("unsigned integer")).unwrap_or(d);
    let (seed, groups, firms, days) = (num(1, 42), num(2, 1000), num(3, 100), num(4, 36_500));

    let mut w = World::new(seed, groups as usize, firms as usize);
    w.set_shop_budget(on);
    let fy_start = days.saturating_sub(365); // final year = days fy_start+1 ..= days

    let mut t = [0i128; 26]; // final-year accumulators, in HEADER order after fy_days
    let (mut run_zw, mut run_bind) = (0i128, 0i128);
    let mut fy_days = 0i128;
    let mut last = None;

    for _ in 0..days {
        let need_today = w.population() as i128;
        let quote = w.prices.wholesale_food; // today's labour-settlement quote
        let (d, o) = w.tick_with_diagnostics();
        let fy = o.day > fy_start;
        if fy {
            fy_days += 1;
            t[0] += need_today;
            t[1] += d.food_consumed as i128;
            t[2] += d.wages as i128;
            t[25] += d.retail_food.traded as i128;
        }
        for f in &o.firms {
            if fy { t[4] += f.paid_workers as i128; }
            match f.sector {
                Sector::Mill if fy => { t[23] += f.sales as i128; t[24] += f.paid_workers as i128; }
                Sector::Shop => {
                    let binding = f.budget_affordable_workers < f.wage_affordable_workers;
                    if f.paid_workers == 0 { run_zw += 1; }
                    if binding { run_bind += 1; }
                    if !fy { continue; }
                    t[3] += f.wages as i128;
                    t[5] += f.paid_workers as i128;
                    if f.paid_workers == 0 {
                        t[6] += 1;
                        let c = f.opening_cash;
                        let band = if c < WAGE { 0 } // below one wage
                            else if c < WAGE + SHOP_OUTPUT * quote { 1 } // [w, w + 6p)
                            else { 2 }; // >= w + 6p
                        let stock = (f.opening_food > 0) as usize;
                        t[7 + band * 2 + stock] += 1;
                        t[13 + band] += c as i128;
                    }
                    if f.planned_workers > 0 && f.budget_affordable_workers == 0 { t[16] += 1; }
                    if binding {
                        t[17] += 1;
                        t[18] += (f.wage_affordable_workers - f.budget_affordable_workers) as i128;
                    }
                    // M1: paid selling capacity not covered by stock on hand plus the
                    // input order cash allowed. Supply-limited shortfall is separate.
                    let unsupported = (SHOP_OUTPUT * f.paid_workers - f.opening_food - f.input_affordable).max(0);
                    if unsupported > 0 { t[19] += 1; t[20] += unsupported as i128; }
                    t[21] += (f.input_order - f.input_affordable) as i128;
                    t[22] += f.input_supply_shortfall as i128;
                }
                _ => {}
            }
        }
        last = Some(o);
    }
    let last = last.expect("days >= 1");
    let final_zw = last.firms.iter().filter(|f| f.sector == Sector::Shop && f.paid_workers == 0).count();
    let fyv: Vec<String> = t.iter().map(|v| v.to_string()).collect();
    println!(
        "{},{seed},{groups},{firms},{days},{fy_days},{},{run_zw},{run_bind},{final_zw},{}",
        pos[0], fyv.join(","), w.population(),
    );
}
