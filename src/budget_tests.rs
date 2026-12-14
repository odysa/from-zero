//! Tests for the experimental joint shop wage + input budget (task #economy-game:#9).
use super::budget::{shop_budget_workers, shop_cost};
use super::*;

/// One shop with `cash` and `food`, others as created. Cash moves within the
/// closed ledger and is never minted (same pattern as recovery_tests).
fn fixture(groups: usize, firms: usize, cash: Money, food: Quantity, on: bool) -> (World, usize) {
    let mut w = World::new(42, groups, firms);
    w.set_shop_budget(on);
    let fi = w.firms.iter().position(|f| f.sector == Sector::Shop).unwrap();
    let a = w.firms[fi].account;
    let removed = w.cash_of(a) - cash;
    w.ledger.transfer(a, w.pops[0].account, removed);
    w.inventory[a][FOOD] = food;
    w.validate();
    (w, fi)
}

fn ceil_div(n: i64, d: i64) -> i64 { (n.max(0) + d - 1) / d }

/// Independent closed form (review #10): with planned cap P, cash C, stock I,
/// wage w and quote p, n_b = floor((C + I*p) / (w + 6p)); if 6*n_b > I the
/// answer is min(P, n_b), otherwise min(P, floor(C/w), floor(I/6)).
fn closed_form(planned: i64, cash: i64, wage: i64, food: i64, price: i64) -> i64 {
    let nb = (cash + food * price) / (wage + SHOP_OUTPUT * price);
    if SHOP_OUTPUT * nb > food { planned.min(nb) } else { planned.min(cash / wage).min(food / SHOP_OUTPUT) }
}

fn brute(cap: i64, cash: i64, wage: i64, food: i64, price: i64) -> i64 {
    (0..=cap).filter(|&n| shop_cost(n, wage, food, price) <= cash as i128).max().unwrap()
}

#[test]
fn binary_search_matches_brute_force_and_closed_form_on_a_grid() {
    let mut cases = 0;
    for wage in [1, 7, 300] {
        for price in [1, 13, 100, 162] {
            for food in (0..=90).step_by(3) {
                for planned in 0..=14 {
                    for cash in (0..=6_000).step_by(29) {
                        let cap = planned.min(cash / wage); // wage-affordable cap
                        let got = shop_budget_workers(cap, cash, wage, food, price);
                        assert_eq!(got, brute(cap, cash, wage, food, price), "brute w{wage} p{price} I{food} P{planned} C{cash}");
                        assert_eq!(got, closed_form(planned, cash, wage, food, price), "closed w{wage} p{price} I{food} P{planned} C{cash}");
                        assert!(got <= cap);
                        // Ample stock: the joint budget reduces to the wage-only bound.
                        if food >= SHOP_OUTPUT * planned { assert_eq!(got, cap); }
                        cases += 1;
                    }
                }
            }
        }
    }
    assert!(cases > 100_000);
}

#[test]
fn exact_budget_boundary() {
    for (n, food, price) in [(1, 0, 100), (5, 0, 162), (5, 7, 162), (9, 30, 81), (12, 72, 100), (12, 71, 100)] {
        let need = shop_cost(n, WAGE, food, price) as i64;
        assert_eq!(shop_budget_workers(100, need, WAGE, food, price), n, "n fits at exactly its cost");
        // shop_cost rises by at least one wage per worker, so one cent less loses a worker.
        assert_eq!(shop_budget_workers(100, need - 1, WAGE, food, price), n - 1, "n+1 does not fit");
    }
    // The planned cap still binds when cash is plentiful.
    assert_eq!(shop_budget_workers(3, 1_000_000, WAGE, 0, 100), 3);
}

#[test]
fn zero_stock_ample_stock_and_short_cash_in_the_world() {
    // Day-0 wholesale quote is 100, so one worker with no stock needs 300 + 6*100 = 900.
    for (cash, food, expect_budget) in [
        (3 * 900 + 899, 0, Some(3)),  // zero stock: floor(3599 / 900)
        (3 * 900 + 899, 600, None),   // ample stock: budget = wage-affordable cap
        (WAGE - 1, 0, Some(0)),       // cannot even pay one wage
        (WAGE, 0, Some(0)),           // can pay one wage but not its inputs
        (899, 0, Some(0)),
        (900, 0, Some(1)),
    ] {
        let (mut w, fi) = fixture(10, 3, cash, food, true);
        let p = w.prices.wholesale_food;
        assert_eq!(p, 100);
        let (_, o) = w.tick_with_diagnostics();
        let f = &o.firms[fi];
        assert_eq!(f.wage_affordable_workers, f.planned_workers.min(cash / WAGE));
        let want = expect_budget.unwrap_or(f.wage_affordable_workers).min(f.planned_workers);
        assert_eq!(f.budget_affordable_workers, want, "cash {cash} food {food}");
        assert_eq!(f.affordable_workers, want, "rule on: joint cap applies");
        assert_eq!(f.paid_workers, want, "enough adults are available on day 0");
        assert!(shop_cost(f.paid_workers, WAGE, food, p) <= cash as i128);
    }
}

#[test]
fn rule_off_hires_on_wages_alone_even_without_inputs() {
    let (mut w, fi) = fixture(10, 3, WAGE, 0, false);
    let (_, o) = w.tick_with_diagnostics();
    let f = &o.firms[fi];
    assert_eq!((f.paid_workers, f.wages), (1, WAGE));
    assert_eq!(f.budget_affordable_workers, 0, "the joint cap is still observed when off");
}

/// Empty shop with w <= C < w + 6p. While that inequality holds at the day's
/// quote it hires nobody, buys nothing, sells nothing and its cash is unchanged.
/// Quotes move, so this is conditional, not an absorbing band: each day records
/// the threshold and stock and checks the implication only.
#[test]
fn empty_shop_in_the_wage_to_joint_budget_band() {
    for cash in [WAGE, WAGE + 1, 899] {
        let (mut w, fi) = fixture(10, 3, cash, 0, true);
        let a = w.firms[fi].account;
        let mut frozen_days = 0;
        for _ in 0..365 {
            let quote = w.prices.wholesale_food;
            let opening = w.cash_of(a);
            let stock = w.inventory[a][FOOD];
            let threshold = WAGE + SHOP_OUTPUT * quote;
            let (_, o) = w.tick_with_diagnostics();
            let f = &o.firms[fi];
            assert_eq!(f.opening_cash, opening);
            assert_eq!(f.opening_food, stock);
            if stock == 0 && opening < threshold {
                frozen_days += 1;
                assert_eq!(f.budget_affordable_workers, 0);
                assert_eq!(f.paid_workers, 0);
                assert_eq!((f.wages, f.purchases, f.sales, f.owner_payout), (0, 0, 0, 0));
                assert_eq!(f.closing_cash, opening);
                assert_eq!(f.closing_food, 0);
            } else if stock == 0 && f.planned_workers > 0 {
                assert!(f.budget_affordable_workers >= 1, "budget feasible at day quote {quote}, stock {stock}");
            }
        }
        // p >= 1 always (validated), so C = w is below w + 6p on every day.
        if cash == WAGE { assert_eq!(frozen_days, 365); }
        assert!(frozen_days >= 1);
    }
}

#[test]
fn unfilled_shop_hiring_is_reallocated_to_later_shops() {
    // Day 0: jobs are in index order, shops after farms and mills.
    for on in [false, true] {
        let (mut w, s0) = fixture(1000, 10, 5 * WAGE, 0, on);
        let shops: Vec<usize> = (0..w.firms.len()).filter(|&i| w.firms[i].sector == Sector::Shop).collect();
        assert_eq!(shops[0], s0);
        let need = ceil_div(w.population(), SHOP_OUTPUT);
        let cap = w.firms[shops[1]].capacity;
        let (_, o) = w.tick_with_diagnostics();
        let paid0 = o.firms[s0].paid_workers;
        assert_eq!(paid0, if on { 1 } else { 5 }, "1500 covers one worker plus inputs, or five wages");
        assert_eq!(
            o.firms[shops[1]].planned_workers,
            ceil_div(need - paid0, shops.len() as i64 - 1).min(cap),
            "next shop plans for what the first one did not hire",
        );
    }
}

#[test]
fn new_default_is_on_and_explicit_off_matches_archived_save() {
    let mut w = World::new(42, 1000, 100);
    assert!(w.shop_budget());
    w.set_shop_budget(false);
    for _ in 0..3650 { w.tick(); }
    let expected = include_bytes!("../reports/integrated-validation-2/native_42_1000_100_3650.fzsave");
    assert_eq!(snapshot::save(&w).as_slice(), expected.as_slice());

    let mut default = World::new(7, 50, 5);
    let mut explicit = default.clone();
    explicit.set_shop_budget(true);
    for _ in 0..730 { default.tick(); explicit.tick(); }
    assert_eq!(snapshot::save(&default), snapshot::save(&explicit));
    assert_eq!(&snapshot::save(&default)[6..8], &3u16.to_le_bytes());
    let legacy = snapshot::load(expected).unwrap();
    assert!(!legacy.shop_budget(), "historical save retains wage-only policy");
}

#[test]
fn rule_on_is_deterministic_conserving_and_observation_neutral() {
    for seed in [7, 42, 2026] {
        let mut a = World::new(seed, 40, 4);
        a.set_shop_budget(true);
        let mut b = a.clone();
        let mut observed = a.clone();
        let total = a.cash_total();
        for _ in 0..730 {
            a.tick();
            b.tick();
            let (d, o) = observed.tick_with_diagnostics();
            assert_eq!(format!("{a:?}"), format!("{observed:?}"));
            assert_eq!(a.cash_total(), total);
            assert_eq!(o.firms.iter().filter(|f| f.sector == Sector::Shop).map(|f| f.input_filled).sum::<i64>(), d.wholesale_food.traded);
            for f in &o.firms {
                assert!(f.paid_workers <= f.affordable_workers);
                assert!(f.budget_affordable_workers <= f.wage_affordable_workers);
                assert!(f.wage_affordable_workers <= f.planned_workers);
                assert!(f.input_supply_shortfall >= 0);
                if f.sector == Sector::Shop {
                    assert_eq!(f.affordable_workers, f.budget_affordable_workers);
                } else {
                    assert_eq!(f.affordable_workers, f.wage_affordable_workers);
                    assert_eq!(f.budget_affordable_workers, f.wage_affordable_workers);
                }
                assert_eq!(f.closing_cash, f.opening_cash + f.cash_operating_surplus - f.owner_payout);
            }
        }
        assert_eq!(format!("{a:?}"), format!("{b:?}"));
    }
}

#[test]
fn rule_survives_save_and_load_and_foreign_codes_are_rejected() {
    let mut w = World::new(42, 40, 4);
    w.set_shop_budget(true);
    for _ in 0..200 { w.tick(); }
    let bytes = snapshot::save(&w);
    assert_eq!(u16::from_le_bytes([bytes[6], bytes[7]]), snapshot::RULES_SHOP_BUDGET);
    let mut loaded = snapshot::load(&bytes).expect("on-arm save loads");
    assert!(loaded.shop_budget());
    for _ in 0..200 { w.tick(); loaded.tick(); }
    assert_eq!(snapshot::save(&w), snapshot::save(&loaded));

    for code in [1u16, 2, 4, u16::MAX] {
        let mut b = bytes.clone();
        b[6..8].copy_from_slice(&code.to_le_bytes());
        let n = b.len() - 8;
        let sum = snapshot::fnv1a64(&b[..n]);
        b[n..].copy_from_slice(&sum.to_le_bytes());
        assert!(matches!(snapshot::load(&b), Err(snapshot::LoadError::Invalid(_))), "code {code}");
    }
}
