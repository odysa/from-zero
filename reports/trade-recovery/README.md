# Food trade recovery

The original [seed-42 run](../README.md) stopped feeding households on day 130 and ran out of employment on day 184. This iteration sustained food trade and employment on every day of all seven 36,500-day scenarios. The reference economy covered 80.86% of food need in its final year. When fertility was set to zero, final-year coverage fell to 18.20%.

## Model changes

- Commodity quotes still respond to the imbalance at each market. The revised model bounds them between estimated full-throughput replacement cost and twice that cost. This uses the standard wage and each sector's output per worker. Mill and shop estimates include the next upstream quote. Actual per-unit costs can be higher when workers are underused or stock was purchased at a different price.
- Households buy food before paying daily rent. Firms still keep their existing cash buffers. Rent and eligible excess firm cash are distributed to domestic owners after each day's markets, so they can fund purchases the next day. Demographics still update every 30 days.
- A regression test exercises a 10,000-person economy after ten simulated years and checks that every tick in the next year has employment and covers at least half of nominal food need. It also checks total cash.

The three rules were tested together. The run with replacement-cost floors but no markup ceilings still reached a closing wholesale quote of 5,701 cents. The chosen ceiling is a modeling assumption. The combined experiment does not estimate the separate effects of payment order and payout frequency.

## Century runs

Coverage divides food consumed by nominal food need summed over resident-days. All scenarios started with 100 residents per group. The housing expansion added 10,000 units at the start of day 3,651. The zero-fertility run set fertility to zero from initialization.

| Scenario | Seed | Initial population | Firms per sector | Century coverage | Final-year coverage | Final employed |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Reference | 42 | 100,000 | 100 | 79.15% | 80.86% | 31,357 |
| Alternate seed | 7 | 100,000 | 100 | 80.49% | 81.87% | 32,026 |
| Alternate seed | 2026 | 100,000 | 100 | 78.51% | 80.81% | 30,509 |
| Small market | 42 | 10,000 | 10 | 89.02% | 85.86% | 3,401 |
| Dense market | 42 | 100,000 | 300 | 83.78% | 86.47% | 33,912 |
| Housing expansion | 42 | 100,000 | 100 | 79.15% | 80.86% | 31,357 |
| Zero fertility | 42 | 100,000 | 100 | 69.11% | 18.20% | 2,598 |

- Reference population ended at 87,210. It has the same demographic trajectory as the original run because economic conditions still do not feed back into birth or death rates. Daily food coverage never dropped below 63.96% in this reference scenario. The model aggregates household budgets and does not track which residents miss meals.
- Reference prices closed at 38 cents for grain, 162 cents for wholesale food, and 424 cents for retail food. Retail prices were at their markup ceiling on 28,197 days. Persistent time at the ceiling limits what the result says about freely clearing prices.
- Reference daily rent ranged from 1 to 127 cents. It spent 36,186 days at the 1-cent floor. On the final day, 33,173 units were occupied against 34,000 units of nominal household need. The late housing expansion had no measured effect on aggregate food or employment. Food-first budgeting, fixed stock, and a binding rent floor limit the housing response in this test.
- Each run conserved its own starting cash on every tick and passed the quantity and employment checks. At the end of the reference run, firms held 1,628,375,006 cents and households held 671,624,994 cents. Systemwide cash conservation does not establish that individual firms can fund wages or inventory, or that each household can cover essentials.
- Final population in the zero-fertility scenario fell to 13,808. The stress test exposes a large gap in provisioning when the labor force shrinks. It does not model agricultural adaptation, substitution, migration, or mortality from underconsumption. The dense market also starts with a slightly different cash stock because capacity is rounded down per firm.

The most informative follow-up is to measure firm-level working capital, staffing and inventories alongside the distribution of household shortfalls. Those measurements can distinguish capacity shortages from a failure to hire, buy stock, or afford food and rent, and support testing one rule change at a time.

## Native benchmark

| Initial virtual population | Mean tick | P99 tick | Peak RSS |
| ---: | ---: | ---: | ---: |
| 100K | 0.044 ms | 0.110 ms | 1,200 KiB |
| 1M | 0.501 ms | 0.962 ms | 2,192 KiB |
| 10M | 6.446 ms | 10.939 ms | 13,908 KiB |

These are fresh measurements using the [original benchmark method](../README.md#native-benchmark). Each scale uses a single release process, 30 warm-up ticks and 365 measured ticks with invariants enabled. The simulated economy is more active across the sample window than the baseline. The shared host and workload difference limit performance comparisons.

## Reproduce

Rust stable 1.100.1 passed all seven tests and built the release library for `wasm32-unknown-unknown`.

```sh
cargo test
cargo build --release --lib --target wasm32-unknown-unknown
cargo run --release -- 36500 1000 100 42 > reports/trade-recovery/economy-100y.csv
cargo build --release --example validation
target/release/examples/validation daily > reports/trade-recovery/economy-daily.csv
target/release/examples/validation scenarios > reports/trade-recovery/scenarios.csv
python reports/benchmark.py reports/trade-recovery
python reports/plot.py reports/trade-recovery
```

The [CLI snapshots](economy-100y.csv), [daily replay](economy-daily.csv), [scenario results](scenarios.csv), [benchmark summary](benchmark.csv), and [tick samples](benchmark-ticks.csv) are saved here. The [century chart](economy-100y.png) and [first-year chart](markets-year-1.png) use daily data.
