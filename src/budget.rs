//! Shop operating-budget rule (task #economy-game:#9): shop hiring capped by a joint wage
//! and inventory-aware input budget. New-world default on; save rules code 3.
//!
//! With the rule on, a shop hires at most the largest integer `n` within its
//! planned and wage-affordable cap such that
//!
//!   n * wage + max(0, n * SHOP_OUTPUT - food_on_hand) * wholesale_quote <= opening_cash
//!
//! where `wholesale_quote` is `prices.wholesale_food` at labour settlement (the
//! same quote today's wholesale market clears at). Food already on hand covers
//! part of the sales of `n` workers, so it is credited before any input cost is
//! counted. The rule adds no cash, does not guarantee that inputs can be bought,
//! and does not change wholesale purchasing or retail selling; it only lowers
//! the hiring cap. Labour availability, rotation and the reallocation of unfilled
//! hiring to later firms are unchanged.

use super::{Money, Quantity, SHOP_OUTPUT};

/// Cash needed to pay `n` workers today and buy, at `price`, the input their
/// output `n * output` needs beyond `stock` already on hand. Nondecreasing in
/// `n`: both terms are.
pub(crate) fn input_cost(n: i64, wage: Money, output: Quantity, stock: Quantity, price: Money) -> i128 {
    let n = n as i128;
    let gap = (n * output as i128 - stock as i128).max(0);
    n * wage as i128 + gap * price as i128
}

/// Largest `n` in `0..=cap` with `input_cost(n) <= cash`. Because `input_cost`
/// is nondecreasing and `input_cost(0) == 0 <= cash`, the feasible set is a
/// prefix `0..=n*` and binary search finds its end exactly. i128 keeps every
/// product exact within the validated World bounds (output is 6 or 7).
pub(crate) fn input_budget_workers(
    cap: i64, cash: Money, wage: Money, output: Quantity, stock: Quantity, price: Money,
) -> i64 {
    debug_assert!(cap >= 0 && cash >= 0 && wage > 0 && output > 0 && stock >= 0 && price >= 0);
    let cash = cash as i128;
    let (mut lo, mut hi) = (0_i64, cap.max(0)); // invariant: lo feasible; answer in lo..=hi
    while lo < hi {
        let gap = hi - lo;
        let mid = lo + gap / 2 + gap % 2;
        if input_cost(mid, wage, output, stock, price) <= cash { lo = mid; } else { hi = mid - 1; }
    }
    lo
}

/// Shop form (food input, SHOP_OUTPUT per worker). Unchanged behaviour.
#[cfg(test)]
pub(crate) fn shop_cost(n: i64, wage: Money, food: Quantity, price: Money) -> i128 {
    input_cost(n, wage, SHOP_OUTPUT, food, price)
}

pub(crate) fn shop_budget_workers(cap: i64, cash: Money, wage: Money, food: Quantity, price: Money) -> i64 {
    input_budget_workers(cap, cash, wage, SHOP_OUTPUT, food, price)
}
