# Rust prototype validation

This report records the original validation at `fe0d00b`. See the [trade recovery iteration](trade-recovery/README.md) for results from the revised model. Reproduce this baseline from commit `fe0d00b`.

The seed-42 economy conserved all **2,300,000,000 cents** through 36,500 ticks. Retail food consumption stopped permanently on day 130, and employment stayed at zero from day 184 onward. The model still ended with 87,210 residents. This run demonstrates the prototype's cash and quantity invariants under a workload that produces an economically implausible collapse.

## Run and artifacts

The starting branch revision was `70a44918216c377739265e809ac346b6ee7030d5`. Rust stable was `rustc 1.100.1 (20ddd0171 2026-11-25)` on Linux x86-64. All six tests passed. The market test now derives the fixture's inventory width and grain slot from the production constants. The simulation rules are the branch baseline.

```sh
rustup toolchain install stable --profile minimal --target wasm32-unknown-unknown
cargo +stable test
cargo +stable run --release -- 36500 1000 100 42 > reports/economy-100y.csv
cargo +stable build --release --example validation
target/release/examples/validation daily > reports/economy-daily.csv
python reports/benchmark.py
python reports/plot.py
cargo +stable build --release --lib --target wasm32-unknown-unknown
```

- [CLI CSV](economy-100y.csv) contains 1,217 snapshots, every 30 days plus the final day. Prices are the next posted prices after adjustment. The flows describe the final day of each interval.
- [Daily CSV](economy-daily.csv) contains 36,500 rows from an instrumented replay using the same engine and parameters. Prices are those used on the day. Food and housing needs use the population before the day's markets, while population and employment are end-of-day counts. The landlord/distribution pool balance is the residual after subtracting firm and household cash from the ledger total.
- [100-year chart](economy-100y.png) and [first-year collapse chart](collapse-year-1.png) use the daily replay. The plotting script uses pandas and Matplotlib and checks agreement with the CLI at overlapping dates, including the one-day price offset where observable.
- The WASM release library build emitted `target/wasm32-unknown-unknown/release/from_zero_sim.wasm`, which `file` identified as WebAssembly version 1. Browser execution and a callable browser API are outside this compilation check.

The run starts with 1,000 POP groups representing 100,000 people, 100 firms in each of three sectors, 39,000 housing units and a 30-day demographic and dividend cycle. Chart years use 365 ticks.

## Economic outcomes

| Metric | Day 1 | Day 36,500 |
| --- | ---: | ---: |
| Population | 100,000 | 87,210 |
| Adults | 60,000 | 49,389 |
| Employed | 43,453 | 0 |
| Grain, cents per unit | 50 | 1 |
| Wholesale food, cents per unit | 100 | 1 |
| Retail food, cents per unit | 180 | 1,000,000 |
| Daily rent, cents per unit | 120 | 1 |
| Daily food consumed | 100,000 | 0 |
| Occupied units | 39,000 | 34,000 |
| Total cash, cents | 2,300,000,000 | 2,300,000,000 |

- **Population.** The peak was 100,249 on day 3,300. The run counted 118,846 births and 131,636 deaths, reconciling the 12,790-person decline exactly. Fertility, mortality and aging depend on fixed age-band rates. Food deprivation, lost income and housing shortfalls have no effect on survival or migration. Smaller or differently partitioned POPs can also change rounding behavior and the pool of housing needs.
- **Labor and consumption.** On day 129, 100,032 units were affordable at retail, but the market delivered only 129. Day 130 had the same affordable demand and zero retail supply, despite 99,304 units of wholesale supply. In year one, consumption covered 10,392,644 of 36,512,555 person-days of nominal food need, or 28.46%. Subsequent years had no consumption. Employment briefly returned after first hitting zero on day 132, with the last paid worker on day 183. The model has effectively stopped provisioning the population within five months.
- **Commodity prices and inventories.** Grain peaked at 73 cents on day 24 and reached the 1-cent floor on day 112. Wholesale food peaked at 195 cents on day 118 and reached 1 cent on day 197. Retail peaked at the 1,000,000-cent cap on day 315 and stayed there. At the end, 100,047 grain and 99,311 wholesale food units were offered upstream, with zero trades in either market. Retail still registered 729 affordable units and zero retail supply. The capped quote is a posted signal in a market with no transactions.
- **Housing.** Rent rose to 868 cents on day 1,437 even after employment and food sales had stopped. Occupancy fell as low as 15,058 units on day 5,070, about 39% of household need. Rent reached 1 cent on day 6,011 and stayed there. At the end, all 34,000 modeled households could rent a unit and 5,000 units were vacant. Housing clears before food and leases reset daily. The combination of a fixed stock, household-count rounding per POP, and periodic recycling of rent can produce oscillations disconnected from wages, leases or construction.
- **Money.** The model checked constant total cash, nonnegative per-account cash and stock, population reconciliation, matched firm and worker totals, inventory stock-flow identities, and market quantity bounds on every tick. The saved daily and CLI series also had zero cash drift. Closing cash was 1,191,239,401 cents in household accounts, 1,108,080,599 cents in firm accounts and 680,000 cents in the landlord/payout pool. Cash redistribution and persistent balances can coexist with frozen trade. These results establish the checked closed-cash identities. They leave business profitability, balance sheet valuation and household welfare unmeasured.

## Why the economy can stall

Firms pay a fixed 300-cent daily wage before sales. A firm with low cash loses staffing and throughput. Retail specifically needs paid shop labor to place wholesale orders and to offer stock for sale. Once shops cannot staff, spare upstream inventory cannot reach residents. The abrupt fall in retail throughput while affordable demand remained near 100,000 is consistent with this bottleneck. The aggregate CSV does not isolate each firm's cash, wages or staffing, so it cannot attribute the first failing tick to a particular shop.

The common hiring forecast combines population with last day's affordable retail demand and subtracts systemwide stock for upstream hiring. Stock can suppress hiring even when it is held by an account that downstream buyers cannot transact with. The forecast also lacks firm-specific margins and the fixed wage ignores posted prices. At the 1-cent grain floor, an eight-unit worker can generate at most 8 cents of daily revenue from new output before other costs. Dividend payouts distribute excess over a fixed firm cash buffer and recycle rents to adults; they supply no working capital to stalled firms. The economy has no entry, exit, credit or restructuring to restart the chain.

Market prices react to cash-constrained orders and offered stock, with a minimum one-cent adjustment and hard bounds. This can push the retail quote up in the absence of supply, even as the input goods approach their floors. Sequential rotated allocation and group-level budgets also hide disparities among households. A follow-up experiment should log per-firm staffing, budget constraints and inventories, then vary wage/cost parameters and inventory-aware staffing across seeds before using this run to calibrate market behavior.

## Native benchmark

| Initial virtual population | POP groups | Firms per sector | Mean tick | P99 tick | Peak RSS |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 100,000 | 1,000 | 100 | 0.052 ms | 0.741 ms | 1,148 KiB |
| 1,000,000 | 10,000 | 1,000 | 0.396 ms | 2.718 ms | 2,064 KiB |
| 10,000,000 | 100,000 | 10,000 | 4.058 ms | 8.200 ms | 14,224 KiB |

[Benchmark summary](benchmark.csv) and [raw tick timings](benchmark-ticks.csv) record one fresh native release process per scale on an Intel Xeon Platinum 8573C cloud VM with a four-CPU cgroup quota and a 16 GiB memory limit. The benchmark keeps 100 residents per group initially and holds the firm-to-group ratio constant. Each seed-42 process warms up for 30 ticks and times days 31–395 using Rust's monotonic `Instant` around `World::tick()`. The mean is arithmetic and P99 is the nearest-rank observation, 362nd of 365. The timings include invariant checks and tick-local allocations. World initialization and CSV serialization occur outside the timed loop. Peak RSS is Linux `VmHWM` from the simulation process, read after the last tick and before serializing samples. It includes initialization and warm-up.

This is one run per size on a shared cloud host without CPU pinning. The sample window includes monthly updates, active trade and the later stalled economy. The results measure aggregate POP scaling with firms growing alongside POP groups. They provide no estimate of performance for 10 million individually simulated people, a continuously active economy or a browser runtime.
