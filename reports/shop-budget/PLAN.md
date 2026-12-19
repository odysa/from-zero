# Joint shop wage + input budget: pre-registered plan

Task #economy-game:#9. Base c9b8167. Written before any run. The author has not compiled or run
the code; project lead schedules execution in a named slot. Contract: project lead 9a9e25b1. Acceptance: review
#economy-game:#10 v3 (independent reviewer 079e8905) as frozen by project lead (af94b5d6, 23399f6f, d6fa6594).
Where they differ, project lead's freeze governs.

## Rule (single arm, switch default off)

`World::set_shop_budget(true)`. Only shop hiring changes; mills and farms are untouched.
- For each shop, inside its existing `planned` cap, hire at most the largest integer n with
  `n*wage + max(0, n*6 - food_on_hand) * q <= opening_cash`, where q is `prices.wholesale_food`
  at labour settlement (the quote today's wholesale market clears at). Food on hand, including
  leftovers withheld from earlier retail, is credited before any input cost.
- n is found by binary search over `0..=min(planned, cash/wage)`. The cost is nondecreasing in n
  and zero at n = 0, so the feasible set is a prefix and the search is exact (`src/budget.rs`,
  i128 arithmetic).
- Unchanged: labour availability, rotation, reallocation of unfilled hiring to later firms
  (`need -= workers`), wholesale purchasing, retail selling, prices, RNG. No cash is added and no
  input supply is guaranteed.
- Saves: header rules field. 0 = off (byte-identical to pre-rule saves), 3 = on. Codes 1
  (mill-input) and 2 (resale) belong to archived experiments and are rejected, as is any other code.

## Known conditional risk (not assumed)

An empty shop with `w <= C < w + 6q_t` gets a joint cap of 0: it pays, buys and sells nothing and
its cash is unchanged that day. Quotes move, so this holds only while the inequality holds; it is
not an unconditional absorbing band like the baseline `C < w` case (it is absorbing for `C = w`,
because q >= 1 always). Measured by M4.

## Diagnostics added

`FirmDay.wage_affordable_workers` (min(planned, cash/wage)), `budget_affordable_workers` (joint
cap, computed for shops in both arms; equals the wage cap for farms and mills),
`affordable_workers` (the cap actually applied), `paid_workers` (existing), and
`input_supply_shortfall` = input_affordable - input_filled (supply-limited, distinct from the
cash-limited part input_order - input_affordable).

## Runs

- Arms off and on. Seeds 42, 7, 1234, 2026, 9001 (5 pairs). 1000 groups, 100 firms per sector,
  36,500 days.
- `cargo run --release --example shop_budget_experiment -- <arm> <seed> [--header]`; one CSV row
  of raw integer totals per arm and seed. Keep stdout/stderr, build log, commit hash and slot
  receipt. Threshold comparisons are made exactly on raw totals.

## Frozen metrics (final 365 days, paired by seed)

- **M2 food coverage:** fy_served / fy_need. Gain: on - off >= +0.5 pp on >= 4 of 5 seeds.
  Regression: <= -0.5 pp on >= 2 of 5.
- **M3 employment:** total wages fy_wages (all sectors; reallocated hiring counts). Harm: falls by
  more than 2% on >= 2 of 5 seeds, regardless of M2.
- **M4 trap composition:** zero-worker shop-days fy_zero_worker_shop_days. Harm: rises on >= 2 of 5
  seeds. Reported by opening-cash band at the day's quote (< w, [w, w+6q), >= w+6q) x stock (0 or
  > 0), idle cash per band, and separately shop-days with planned > 0 but joint cap 0.
- **M1 (diagnostic only), "paid capacity unsupported by affordable inventory":** shop-days and units
  where 6*paid > opening food + cash-affordable input order. Supply-limited shortfall
  (fy_supply_limited_input_units) is reported separately and is not budget shortfall.
- **Also reported, not decision metrics:** joint-cap-binding shop-days and worker gap (both arms;
  in the off arm this is the counterfactual), shop wages, paid worker-days, mill receipts and mill
  worker-days, retail traded, final population.

## Decision (fixed now)

Adopt as default only if M2 gain, no M2 regression, no M3 harm and no M4 harm. Otherwise keep the
rule isolated and off and report the exact outcome. A null or negative result is valid. No
parameter is tuned after results; partial-throughput hiring or a mill budget is a separate,
later hypothesis with its own plan, not another arm.

## Tests (written, not run): `src/budget_tests.rs`

- Binary search = brute force = independent closed form on a > 100k-case grid; ample stock
  (I >= 6*planned) reduces to the wage-only cap.
- Exact boundary: n fits at exactly its cost, and one cent less fits n - 1.
- In the world, day 0: zero stock, ample stock, cash below one wage, cash in [w, w+6q), and
  exactly w + 6q.
- Rule off still hires on wages alone (and the joint cap is observed as 0).
- Empty shop in the band over 365 days: on every day where stock is 0 and C < w + 6q_t, no wages,
  purchases, sales or payout and unchanged cash; with C = w that is every day.
- Unfilled shop hiring is reallocated to the next shop in both arms.
- Off is the default and reproduces the archived pre-rule save
  `reports/integrated-validation-2/native_42_1000_100_3650.fzsave` byte for byte; explicit off =
  default; header 0.
- Rule on: deterministic, cash-conserving, observation-neutral, per-firm cash identity, caps ordered
  paid <= applied cap = joint cap <= wage cap <= planned.
- Save/load keeps the rule (code 3) and continues identically; codes 1, 2, 4 and 65535 are rejected.
- Existing diagnostics test (rule off) additionally checks applied cap = wage cap and
  supply shortfall >= 0.
