# Mill cash/input observation: phase one plan

Status: code written, not compiled or run. No simulator rule changes.

## Question

Do paid mills spend so much opening cash on wages that they cannot buy the
grain their paid labour needs? Measure first on the unchanged baseline. A mill
budget rule is screened only if this happens.

## What is unchanged

- Mills hire on `min(planned, opening cash / wage)` as before. The shop
  joint budget stays at its new-world default (on).
- No decisions, prices, RNG draws or save bytes change. Diagnostics read
  settlement boundaries only.

## New per-firm fields (`diagnostics::FirmDay`)

Mill-specific production/candidate fields are zero for farms and shops; input_cash_limited also applies to shops.

| field | definition |
|---|---|
| `mill_budget_affordable_workers` | observation-only candidate: largest `n <= wage_affordable_workers` with `n*wage + max(0, 7n - opening_grain) * grain_quote <= opening_cash`. `grain_quote` is the opening `prices.grain`; today's grain market clears at it, and `next_grain` is computed after the purchase. It is never applied to hiring. |
| `input_cash_limited` | `input_order - input_affordable`: grain order units cash after wages could not pay for |
| `input_supply_shortfall` | `input_affordable - input_filled`: affordable units supply did not fill (existing) |
| `paid_capacity` | `7 * paid_workers` |
| `available_grain` | mill grain after today's purchase, before milling |
| `output_space` | `max(0, capacity*35 - food)` before milling |
| `actual_output` | `min(paid_capacity, available_grain, output_space)` |
| `input_limited_output` | `paid_capacity - min(paid_capacity, available_grain)` |
| `storage_limited_output` | `min(paid_capacity, available_grain) - actual_output` |

Identities: `input_order = input_cash_limited + input_supply_shortfall + input_filled`
(the two grain gaps do not overlap), and
`paid_capacity = input_limited_output + storage_limited_output + actual_output`.
Storage loss is in output units. It is not an independently attributed count of
lost workers, and it is not a cash shortage. The summary reports it with the
wages paid by storage-limited mills as context, not as a causal "wasted wage"
figure. The candidate keeps the full `7n` purchase target, not
`min(7n, storage room)`. Cash and supply gaps can both be positive on one day. Mills can also sell old food
wholesale without same-day labour.

The workers for whom wages fit but wages plus missing grain do not are
`wage_affordable_workers - mill_budget_affordable_workers`.

## Tests (`src/mill_observation_tests.rs`)

- Generic budget: binary search equals brute force and an independent closed form on a grid (output 7); ample grain gives the wage-only cap.
- Exact boundary: n fits at exactly its cost; one cent less loses one worker.
- In-world fixtures: zero grain, ample grain, cash below one wage, one wage without grain, 649/650 cents at the day-0 grain quote 50. Mill hiring is unchanged.
- Storage limit: a nearly full store reports storage loss with zero cash-limited units.
- Cash-limited grain is reported apart from supply shortfall.
- 730-day reconciliation, seeds 7/42/2026, shop budget on and off: identities hold, mill `actual_output` sums to `grain_used`, and mill fills sum to grain traded.
- Observation neutrality: `tick` and `tick_with_diagnostics` saves are byte-identical (on and off), and the observed off-path reproduces the archived `integrated-validation-2/native_42_1000_100_3650.fzsave`.

## Phase-one run (in an assigned machine slot only)

Seeds 42, 7, 1234, 2026, 9001; 1000 POP groups, 100 firms per sector, 36,500 days; shop budget on; mill rules unchanged.

    cargo test --release
    for s in 42 7 1234 2026 9001; do
      cargo run --release --example mill_observation -- $s reports/mill-observation/daily_$s.csv > reports/mill-observation/summary_$s.csv
    done

Outputs are one daily mill-aggregate CSV per seed (36,500 rows) and a fixed
two-row summary (full run and final 365 days). No per-firm-day dump.

## Stop rule (fixed before running)

If `paid_cash_limited_mill_days` (mills with paid workers and
`input_cash_limited > 0`) is zero across all seeds and both windows, stop: no
mill budget experiment. Any other threshold is frozen after the independent
review, before any experiment. Observed results are not back-filled into
pre-registered criteria.

## Frozen observation gate (before execution)

Prioritise a controlled comparison only if final-365-day paid-mill cash-limited
input units / food need >= 0.005 in at least three of the five seeds. This is an
experiment-budget priority choice, not an upper bound on multi-day benefit and
not proof of ineffectiveness below the threshold. Supply shortfall is reported,
not used as an extra veto. The zero-event stop above also remains in force.
Food need sums POP residents at the market boundary before demographics, exactly
matching need in the diagnostics. With zero paid workers a mill orders zero grain,
so aggregate input_cash_limited equals its paid-mill-only sum.

The exporter additionally reports food_need; zero-worker days partitioned into
no plan, positive plan with zero wage cap, and positive wage cap but no available
labor; and wages paid by cash-limited mills (descriptive, not causal waste).
Actual production and input accounting identities are checked on every daily
aggregate. Save compatibility and observation neutrality are checked in tests.
No controlled-rule adoption criteria are frozen by this observation-only phase.
