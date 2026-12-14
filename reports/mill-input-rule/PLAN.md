# Mill grain-purchase rule: pre-registered plan

Task #economy-game:#4. Base 190b9ef. Written before any run. No results have been seen,
and none have been produced by the author: code was written without compiling or running.

## 1. What the current rule does (source reading, 190b9ef)

- Both input orders already subtract the buyer's own input stock: mills order
  `max(0, workers*7 - grain_held)` and shops `max(0, workers*6 - food_held)`. Repeated
  re-buying of input already on hand is therefore **not** a defect, and is not changed.
- The narrower candidate (project lead, 556366d2): a mill orders grain for full paid throughput
  (`workers*7`) before considering finished-food storage. Production then applies
  `min(workers*7, grain_held, capacity*35 - food_held)`. If storage space is below
  throughput, the mill buys grain it cannot mill that day.
- How large this can be is bounded: next day's order subtracts the carried grain, so a mill
  never holds more than about one day of throughput in excess grain. The effect is a
  temporary cash lock-up of at most `workers*7*grain_price` per mill, plus the wages already
  paid for workers whose output is blocked (wages and staffing are out of scope here).
- When it can happen: mill staffing follows the aggregate target `T - stock(FOOD)`, so it
  needs aggregate food below the target while an individual mill's storage is nearly full.
  That is plausible because wholesale buyers drain sellers in a rotated order, which leaves
  food stocks uneven across mills. Whether it happens, and how often, is an empirical
  question the evidence step answers.

## 2. The single change (behind a switch)

`World::set_mill_input_rule(MillInputRule::OutputSpace)`:
`order = max(0, min(workers*7, max(0, capacity*35 - food_held)) - grain_held)`.
The default stays `Throughput` (baseline). Settlement and diagnostics share
`procurement::mill_grain_order`. Staffing, wages, prices and price bands, dividends, shop
orders, household budgets and housing are unchanged. The rule is stored in the save header's
former reserved field: baseline saves are byte-identical to before, and unknown codes are
rejected.

## 3. Step A: evidence check (baseline arm only), then a decision gate

Run `mill_input_experiment baseline <seed>` (1000 groups, 100 firms/sector, 36,500 days)
for seeds 42, 7, 1, 2, 3. Per mill-day, from diagnostics:
- `space_binding`: paid_workers > 0 and storage space < paid throughput;
- `avoidable_grain = max(0, input_filled - max(0, min(throughput, space) - opening_grain))`,
  and its cash value at the day's grain price;
- `low_cash_mill_days`: closing cash < one wage (300), and how many of those had
  avoidable purchases that day.

**Gate (fixed now):** proceed to Step B only if, pooled over the five seeds, avoidable grain
cash is at least 1% of mill grain spending, **or** at least 1% of low-cash mill-days had an
avoidable purchase. Otherwise report **"no live defect at reference scale"** with the
numbers, and do not advocate the rule. The thresholds are not changed after seeing data.

## 4. Step B: paired experiment (only if the gate passes)

- Arms: `baseline` vs `output_space`. Same binary, seed, size and horizon. Seeds 42, 7, 1, 2,
  3, 4, 5, 6, 8, 9 (10 pairs). Reference size 1000 groups / 100 firms per sector / 36,500
  days. Robustness: seeds 42 and 7 at 10,000 groups / 1,000 firms, 3,650 days.
- Primary metric: final-year food coverage (food consumed / population need, in ppm).
- Secondary metrics: avoidable grain cash (should be 0 in the candidate by construction:
  this is a sanity check, not a result); final-year mean mill grain and mill cash; low-cash
  mill-days; final-year employment; mean retail price; days without food trade or employment;
  final population.
- Analysis: per-seed paired differences (candidate − baseline), with the median and the
  count of seeds improving, unchanged and worsening. No significance testing claims with 10
  pairs; report all rows.
- **Decision (fixed now):** recommend `OutputSpace` as the default only if (a) primary
  coverage does not get worse in more than 2 of 10 pairs and the median change is ≥ 0, (b) mill
  low-cash days or mean mill cash improve in at least 7 of 10 pairs, and (c) there are no new
  days without trade or employment in any pair. Otherwise keep it as an option and report it
  as a null or negative result. The rule constant (storage = 35 days) is the engine's own
  value, not a tuned parameter.

## 5. Falsification and failure cases

- If `space_binding` is near zero, the mechanism does not occur and the rule is moot.
- If binding occurs but avoidable cash is tiny relative to mill spending, the lock-up is real
  but immaterial.
- If the candidate lowers coverage, the carried grain was acting as a useful buffer (for
  example, storage frees up the next day) and the baseline's over-ordering was not waste.

## 6. Reproduction

```
cargo test
cargo run --release --example mill_input_experiment -- baseline 42 --header > a.csv
for s in 7 1 2 3; do cargo run --release --example mill_input_experiment -- baseline $s >> a.csv; done
# Step B, only if the gate passes:
for arm in baseline output_space; do for s in 42 7 1 2 3 4 5 6 8 9; do
  cargo run --release --example mill_input_experiment -- $arm $s >> b.csv; done; done
```
Runs are scheduled by project lead in a named slot under lockrun; keep the raw CSVs and logs with the
commit hash.

## Integrator clarifications before execution
- The evidence gate and seeds above are unchanged. Failing a nonzero1% gate means insufficient measured materiality under that gate, not proof that no defect exists. Report raw positive counts even below threshold.
- Storage multiplier35 is food units per unit of worker capacity, equivalent to5days at full7-unit throughput; it is not35days.
- The bound on newly ordered excess is today's paid throughput. Existing grain can exceed today's reduced throughput after staffing changes. Grain carried until a later useful sale is working capital, not automatically waste.
- Keep this rule and snapshot change on isolated experiment/mill-input-screen until evidence warrants adoption. Main core default and save format are untouched.

- Lower paired coverage does not identify buffering as the cause: price, supplier revenue, staffing and income also respond. Same-day low-cash intersection is co-occurrence, not proof of distress caused by purchases.
