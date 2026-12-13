# Rust economic simulation prototype

Experimental alternative to the Go design. No language migration is finalized.

## Run

Requires a Rust stable toolchain. No external crates.

```sh
cargo test
cargo run --release -- 3650 1000 100 42 > economy.csv
cargo run --release -- 365 10000 1000 42 > /dev/null
cargo build --lib --release --target wasm32-unknown-unknown
```

For WASM first install the target with `rustup target add wasm32-unknown-unknown`. Compilation alone does not expose a browser API; the Worker/wasm-bindgen bridge and React UI are not implemented.

Arguments: simulated days, POP groups (100 residents per group initially), firms per sector (3 sectors), seed. Each simulated month is 30 days. CSV prices are in cents; each row reports the last day's flows, not monthly totals. Timing on stderr includes CSV output and invariant checks; it is not a pure microbenchmark.

## Mechanisms
- Aggregated children, adults, elderly; monthly births, deaths and aging with reproducible stochastic rounding.
- Cash-constrained labor, real wages, household food demand.
- Farm grain → mill food → retail shop → consumers. Actual inventory and cash transfer, posted-price market adjustment, unmet demand and unused stock.
- Fixed housing stock, approximate household demand, budget-constrained rental occupancy and rent adjustment.
- Daily distribution of excess corporate cash and landlord cash to aggregate domestic owners. Households buy food before allocating their remaining cash to rent. Fixed cash supply; no banks or money issuance.
- Daily checks of cash, population, inventory, labor, market and housing constraints.

## Scope and limitations
Not a calibrated macroeconomic model or a playable game yet. One city; simplified age bands and household proxy; no age-sex fertility rates, migration, detailed consumption substitution, explicit property ownership/leases, construction, property sale prices, individual store locations, credit, stock exchange, equity ledger, full double-entry bookkeeping, player commands, or save/load. Firms have fixed capacity and wages; staffing adjusts to a shared demand forecast, inventory, cash and available labor. No autonomous expansion or bankruptcy yet. Prices use posted-price adjustment. Each commodity price stays between full-throughput replacement cost and twice that cost. Replacement cost uses the standard wage and the next upstream quote. Rent responds to occupancy demand against fixed supply. Fixed supply and cash buffers may lead to unrealistic stagnation; invariants do not demonstrate economic stability. See the [trade recovery validation](../reports/trade-recovery/README.md) for multiseed and long-horizon results.

Next, measure per-firm working capital and household food and rent shortfalls, then improve production and budgeting before adding spatial regions or capital markets.
