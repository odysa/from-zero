//! Tests for observation-only mill cash/input diagnostics. No rule changes:
//! mills still hire on wages alone, and observing must not change any byte.
use super::budget::{input_budget_workers, input_cost};
use super::diagnostics::FirmDay;
use super::*;

/// One mill with `cash` and `grain`/`food` stock, others as created. Cash moves
/// within the closed ledger and is never minted.
fn mill_fixture(cash: Money, grain: Quantity, food: Quantity) -> (World, usize) {
    let mut w = World::new(42, 10, 3);
    let fi = w.firms.iter().position(|f| f.sector == Sector::Mill).unwrap();
    let a = w.firms[fi].account;
    let removed = w.cash_of(a) - cash;
    w.ledger.transfer(a, w.pops[0].account, removed);
    w.inventory[a][GRAIN] = grain;
    w.inventory[a][FOOD] = food;
    w.validate();
    (w, fi)
}

/// Independent closed form: n_b = floor((C + I*p) / (w + k*p)); if k*n_b > I the
/// answer is min(cap, n_b), otherwise min(cap, floor(I/k)) capped by cash/wage.
fn closed_form(cap: i64, cash: i64, wage: i64, k: i64, stock: i64, price: i64) -> i64 {
    let nb = (cash + stock * price) / (wage + k * price);
    if k * nb > stock { cap.min(nb) } else { cap.min(cash / wage).min(stock / k) }
}

fn mill_split_holds(f: &FirmDay) {
    assert_eq!(f.paid_capacity, f.paid_workers * MILL_OUTPUT);
    assert_eq!(f.paid_capacity, f.input_limited_output + f.storage_limited_output + f.actual_output);
    assert_eq!(f.actual_output, f.paid_capacity.min(f.available_grain).min(f.output_space));
    assert_eq!(f.storage_limited_output, f.paid_capacity.min(f.available_grain) - f.actual_output);
    assert!(f.input_limited_output >= 0 && f.storage_limited_output >= 0 && f.output_space >= 0);
}

#[test]
fn generic_budget_matches_brute_force_and_closed_form_for_mill_output() {
    let mut cases = 0;
    for wage in [1, 7, 300] {
        for price in [1, 13, 50, 76] {
            for stock in (0..=105).step_by(5) {
                for planned in 0..=14 {
                    for cash in (0..=6_000).step_by(31) {
                        let cap = planned.min(cash / wage);
                        let got = input_budget_workers(cap, cash, wage, MILL_OUTPUT, stock, price);
                        let brute = (0..=cap).filter(|&n| input_cost(n, wage, MILL_OUTPUT, stock, price) <= cash as i128).max().unwrap();
                        assert_eq!(got, brute, "brute w{wage} p{price} I{stock} P{planned} C{cash}");
                        assert_eq!(got, closed_form(cap, cash, wage, MILL_OUTPUT, stock, price), "closed w{wage} p{price} I{stock} P{planned} C{cash}");
                        if stock >= MILL_OUTPUT * planned { assert_eq!(got, cap, "ample grain: wage-only bound"); }
                        cases += 1;
                    }
                }
            }
        }
    }
    assert!(cases > 100_000);
}

#[test]
fn exact_mill_budget_boundary() {
    for (n, grain, price) in [(1, 0, 50), (4, 0, 76), (4, 9, 76), (8, 30, 38), (10, 70, 50), (10, 69, 50)] {
        let need = input_cost(n, WAGE, MILL_OUTPUT, grain, price) as i64;
        assert_eq!(input_budget_workers(100, need, WAGE, MILL_OUTPUT, grain, price), n, "n fits at exactly its cost");
        assert_eq!(input_budget_workers(100, need - 1, WAGE, MILL_OUTPUT, grain, price), n - 1, "n+1 does not fit");
    }
    assert_eq!(input_budget_workers(3, 1_000_000, WAGE, MILL_OUTPUT, 0, 50), 3, "planned cap binds");
}

#[test]
fn in_world_candidate_zero_grain_ample_grain_and_short_cash() {
    // Day-0 grain quote is 50, so one mill worker with no grain needs 300 + 7*50 = 650.
    for (cash, grain, unbounded) in [
        (3 * 650 + 649, 0, Some(3)), // zero grain: floor(2599 / 650)
        (3 * 650 + 649, 700, None),  // ample grain: candidate = wage-affordable cap
        (WAGE - 1, 0, Some(0)),      // cannot pay one wage
        (WAGE, 0, Some(0)),          // one wage but not its grain
        (649, 0, Some(0)),
        (650, 0, Some(1)),
    ] {
        let (mut w, fi) = mill_fixture(cash, grain, 0);
        assert_eq!(w.prices.grain, 50);
        let (_, o) = w.tick_with_diagnostics();
        let f = &o.firms[fi];
        assert_eq!(f.wage_affordable_workers, f.planned_workers.min(cash / WAGE));
        let expect = unbounded.map_or(f.wage_affordable_workers, |n| f.wage_affordable_workers.min(n));
        assert_eq!(f.mill_budget_affordable_workers, expect, "C{cash} I{grain}");
        // Observation only: mills still hire on wages alone.
        assert_eq!(f.affordable_workers, f.wage_affordable_workers);
        assert_eq!(f.budget_affordable_workers, f.wage_affordable_workers);
        mill_split_holds(f);
    }
}

#[test]
fn storage_limit_is_reported_apart_from_cash_and_input() {
    // Plenty of cash and grain; finished-food store one unit short of full.
    // Capacity 2 keeps the store (70) small next to the food target, so the
    // mill is still planned to staff fully while its store is nearly full.
    let (mut w, fi) = mill_fixture(1_000_000, 10_000, 0);
    w.firms[fi].capacity = 2;
    w.inventory[w.firms[fi].account][FOOD] = 2 * 35 - 1;
    w.validate();
    let (_, o) = w.tick_with_diagnostics();
    let f = &o.firms[fi];
    assert!(f.paid_workers > 0, "fixture must staff the mill");
    assert_eq!(f.output_space, 1);
    assert_eq!(f.actual_output, 1);
    assert_eq!(f.input_limited_output, 0);
    assert_eq!(f.storage_limited_output, f.paid_capacity - 1);
    assert_eq!(f.input_cash_limited, 0, "storage loss is not a cash shortage");
    mill_split_holds(f);
}

#[test]
fn cash_limited_grain_is_reported_apart_from_supply() {
    // Enough cash for exactly one wage and no grain: any order is fully cash-limited.
    let (mut w, fi) = mill_fixture(WAGE, 0, 0);
    let (_, o) = w.tick_with_diagnostics();
    let f = &o.firms[fi];
    assert_eq!(f.paid_workers, 1, "fixture must exercise the cash gap");
    {
        assert_eq!(f.input_order, f.paid_capacity);
        assert_eq!(f.input_affordable, 0);
        assert_eq!(f.input_cash_limited, f.input_order);
        assert_eq!(f.input_supply_shortfall, 0);
        assert_eq!(f.input_limited_output, f.paid_capacity);
    }
    assert_eq!(f.mill_budget_affordable_workers, 0);
    mill_split_holds(f);
}

#[test]
fn long_run_reconciles_in_both_shop_arms() {
    for on in [true, false] {
        for seed in [7, 42, 2026] {
            let mut w = World::new(seed, 40, 4);
            w.set_shop_budget(on);
            for _ in 0..730 {
                let (d, o) = w.tick_with_diagnostics();
                let mills = || o.firms.iter().filter(|f| f.sector == Sector::Mill);
                assert_eq!(mills().map(|f| f.actual_output).sum::<i64>(), d.grain_used);
                assert_eq!(mills().map(|f| f.input_filled).sum::<i64>(), d.grain.traded);
                for f in &o.firms {
                    assert_eq!(f.input_order, f.input_cash_limited + f.input_supply_shortfall + f.input_filled);
                    assert!(f.input_cash_limited >= 0 && f.input_supply_shortfall >= 0);
                    if f.sector == Sector::Mill {
                        mill_split_holds(f);
                        assert!(f.mill_budget_affordable_workers <= f.wage_affordable_workers);
                        assert_eq!(f.affordable_workers, f.wage_affordable_workers, "mill hiring unchanged");
                        assert_eq!(f.available_grain, f.opening_grain + f.input_filled);
                    } else {
                        assert_eq!(
                            (f.mill_budget_affordable_workers, f.paid_capacity, f.available_grain, f.output_space,
                             f.actual_output, f.input_limited_output, f.storage_limited_output),
                            (0, 0, 0, 0, 0, 0, 0),
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn observing_leaves_save_bytes_identical() {
    for on in [true, false] {
        for seed in [7, 42, 2026] {
            let mut plain = World::new(seed, 40, 4);
            plain.set_shop_budget(on);
            let mut observed = plain.clone();
            for day in 1..=730 {
                plain.tick();
                observed.tick_with_diagnostics();
                if day % 73 == 0 { assert_eq!(snapshot::save(&plain), snapshot::save(&observed), "seed {seed} on {on} day {day}"); }
            }
        }
    }
    // The observed path reproduces the archived wage-only history byte for byte.
    let mut w = World::new(42, 1000, 100);
    w.set_shop_budget(false);
    for _ in 0..3650 { w.tick_with_diagnostics(); }
    let expected = include_bytes!("../reports/integrated-validation-2/native_42_1000_100_3650.fzsave");
    assert_eq!(snapshot::save(&w).as_slice(), expected.as_slice());
}

#[test]
fn cash_and_supply_gaps_can_coexist() {
    let (mut w, fi) = mill_fixture(400, 0, 0);
    for firm in &mut w.firms {
        if firm.sector == Sector::Farm { firm.capacity = 0; }
    }
    let (_, o) = w.tick_with_diagnostics();
    let f = &o.firms[fi];
    assert_eq!(f.paid_workers, 1);
    assert_eq!(f.input_order, 7);
    assert_eq!(f.input_affordable, 2);
    assert_eq!(f.input_cash_limited, 5);
    assert_eq!(f.input_supply_shortfall, 2);
    assert_eq!(f.input_filled, 0);
}
