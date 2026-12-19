//! Mechanism witnesses, not a proposed recovery policy.
use super::*;

fn fixture(cash: Money, food: Quantity) -> (World, usize) {
    let mut w = World::new(42, 10, 3);
    let fi = w.firms.iter().position(|f| f.sector == Sector::Shop).unwrap();
    let a = w.firms[fi].account;
    // Redistribute initial cash within the closed ledger; do not mint money.
    let removed = w.cash_of(a) - cash;
    w.ledger.transfer(a, w.pops[0].account, removed);
    // Initial-state stock fixture. Per-tick stock identities remain enforced.
    w.inventory[a][FOOD] = food;
    w.validate();
    (w, fi)
}

#[test]
fn sub_wage_shop_is_an_absorbing_state_even_with_inventory() {
    for cash in [0, WAGE - 1] {
        for food in [0, 60] {
            let (mut w, fi) = fixture(cash, food);
            let total = w.cash_total();
            for _ in 0..365 {
                let (_, obs) = w.tick_with_diagnostics();
                let f = &obs.firms[fi];
                assert_eq!(f.paid_workers, 0);
                assert_eq!((f.wages, f.purchases, f.sales, f.owner_payout), (0, 0, 0, 0));
                assert_eq!(f.closing_cash, cash);
                assert_eq!(f.closing_food, food);
                assert_eq!(w.cash_total(), total);
            }
        }
    }
}

#[test]
fn one_wage_and_saleable_inventory_break_the_zero_labor_condition() {
    let (mut w, fi) = fixture(WAGE, 60);
    let (_, obs) = w.tick_with_diagnostics();
    let f = &obs.firms[fi];
    assert_eq!(f.paid_workers, 1);
    assert!(f.sales > 0, "stored food can fund later work once labor is paid");
    assert!(f.closing_food < f.opening_food);
}
