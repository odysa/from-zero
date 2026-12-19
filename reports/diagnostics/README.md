# Economic diagnostics: reproducible baseline and settlement evidence

## Scope

The baseline is `fc12e97` on `rust-prototype`. Its tree is identical to main `88d5171` at inspection. On this macOS arm64 host with rustc 1.95.0, the original seven tests and release wasm32-unknown-unknown library build succeeded. The existing seven century scenarios reproduced the archived `reports/trade-recovery/scenarios.csv` byte for byte. Commands, exit codes and raw stdout/stderr are retained in this directory. These are correctness runs, not performance measurements; no native or browser speed claim follows.

## Measurement contract

`tick_with_diagnostics()` observes the same decisions and settlements as `tick()`. It neither changes policy nor consumes RNG draws. Records are returned separately, not stored in World. Tests compare the complete state across three seeds, including monthly demographic boundaries, and reconcile entity cash flows with market totals.

- Population and household need are measured **before** the end-of-day demographic update; paid workers are the actual workers paid that day.
- For food and housing, need = unaffordable need + affordable-but-unserved demand + served quantity. Affordability is evaluated at the actual market phase and transaction price, before end-of-day distributions.
- Firm hiring records the actual plan, cash-affordable plan and workers hired. Procurement records the nominal order, cash-affordable order and fill. These are measured at the decision, not inferred from closing balances.
- Firm cash operating surplus = sales receipts − procurement payments − wages. This is **not accounting profit or an inventory-adjusted margin**. Historical inventory cost basis, cost of goods sold and double-entry accounting remain unimplemented. A negative cash surplus does not by itself establish an unviable firm.
- Population groups aggregate many people and households. A group food shortfall does not identify who within it missed meals. No individual poverty or household inequality claim is supported.

## Export

`cargo run --release --example diagnostics -- reports/diagnostics/export` runs the 100,000-resident, 300-firm baseline for seeds 42, 7 and 2026. It exports final-year daily demand decomposition and final-day firm/POP records. `runs.csv` includes closing-quote boundary counts over the entire century; these differ in timing from an opening-quote count. `python3 reports/diagnostics/summarize.py` produces `SUMMARY.json` with final-year totals and final-day distributions. The final-day distributions are snapshots, not longitudinal firm-survival evidence.

## Mechanisms visible in source

Rent uses daily cash left after food, not a persistent lease obligation. Demand is the minimum of nominal household count and affordable units; supply is all fixed housing units. A persistent excess of that stock over effective demand pushes the quote down until `adjust_price` reaches one cent. Cash recycling then occurs after rent. This is a stylized spot housing market, not a calibrated housing model.

Retail pricing compares affordable household orders with food that shops' paid staffing allows them to offer. Its next quote is clamped to full-throughput replacement-cost estimates, with a fixed 2× ceiling. Binding at that ceiling is partly a direct rule outcome, not evidence of an unconstrained equilibrium markup. Source inspection explains the feedback structure; only a controlled rule experiment can establish a change's causal effect on outcomes.

## Verified outcomes

Updated instrumentation passes all nine tests and the release WASM library build. Three diagnostic century runs completed with invariants enabled. Raw logs are `updated-tests.*`, `updated-wasm.*`, `export-build.*`, `export.*`; exact commands and statuses are in `updated-receipt.json`.

| Seed | Final-year food served / need | Unaffordable / need | Affordable but unserved / need | Housing unaffordable / need | Final-day shops unable to afford any worker |
|---|---:|---:|---:|---:|---:|
| 42 | 80.859% | 10.621% | 8.521% | 2.324% | 32 / 100 |
| 7 | 81.871% | 11.738% | 6.391% | 2.440% | 29 / 100 |
| 2026 | 80.813% | 11.986% | 7.201% | 3.568% | 33 / 100 |

All affordable housing demand is served throughout each final year. The rent shortfall is therefore affordability at settlement, not exhaustion of housing supply, in these runs. End-of-day cash does not measure same-day purchasing power because distributions come later.

On the final day, every cash-constrained hiring shop in this snapshot has less than the 300-cent daily wage and hires zero workers. Of these, 20/18/28 (seeds 42/7/2026) also have zero closing food. The sector can simultaneously show positive cash surplus while individual firms cannot operate. With no lending, equity injection or firm entry/exit rule, such zero-cash/zero-stock retailers have no recovery mechanism. This is a concrete model limitation, not proof that subsidizing them would improve outcomes. Firms that retain stock cannot sell it without paid shop labor either.

Per-firm planned staffing is computed in sequence: remaining unmet staffing is redistributed to later firms. Summing those plans is not a count of unique aggregate desired jobs. Use the per-firm plan→affordable→paid relation to diagnose constraints.

Closing-price bound counts for seed42 are 36,187 rent-floor and 28,198 retail-ceiling days. The historical report counts opening quotes (one fewer); this is a boundary convention, not a changed trajectory.
