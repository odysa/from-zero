# Bounded individual labor and consumption delivered

Measured source: 46c27d31975acdcf69b03b3b05f1433022cfdfc2, based on ownership-core ddf08c9 and adopted economic base 4f1d346. Opt-in native API/example only. No default World policy change, GitHub push or main merge.

## What works

`individual::Scenario::new` creates a distinct person/controller identity and removes one adult from a source POP. It transfers the source's per-capita opening cash, 5000 cents ($50) in the standard initialization, into a separate personal account. Population, labor capacity, cash and inventory are not duplicated. The provisional $500 in the broader game design is not implemented.

The private World acts as a settlement adapter: residual groups and one singleton person row share the same ledger and rotated labor/retail/housing lists. The person is represented exactly once, has at most one job per day, consumes one food unit if obtained, and forms an independent household. The singleton adapter is explicitly linked to the Person identity; an entire original 100-person POP is not relabeled as a player. Ordinary World gains only an optional diagnostic observation of the actual employer for singleton participants.

Each advance returns employment, wage, food served and affordability/supply shortfalls, rent, housing status, pooled transfers and closing cash. Insufficient funds or supply produce visible shortfalls. Employment and consumption are still automatic; the sole public command is advance, not job selection or manual shopping. Existing pooled transfers are labeled separately from wages and are not shareholder income. The independent OWN1 ownership module is not connected here.

`IND1` saves preserve the complete combined World, person/source/controller binding, command sequence and last personal receipt. The loader validates lengths, checksum, account roles, identity links, population, cash, employment, receipt reconciliation and horizon; canonical serialization rejects alternative encodings. A trusted local host supplies controller identity; this is not network authentication or tamper-proof storage.

Day advances 1–29 are allowed. The next advance fails atomically before monthly demographics, including after save/restore. This deliberately bounded prototype does not model personal aging, death, inheritance or a complete life. An ordinary World save cannot be silently imported as an individual scenario.

## Validation and first failure

68 tests passed on the final source: 53 core (10 new individual/compatibility tests), 9 World snapshot and 6 bridge tests. Coverage includes conserved extraction, even/odd household formation, exact wage/food/rent settlement, insufficient employer funds, food affordability versus supply, housing failure, authorization/repeated commands, complete 29-day replay, horizon rollback, malformed/truncated/semantically altered saves, and original code3 archived replay. The existing code0 archive comparison also passed.

The first run on 9b029b2 failed one new exact-settlement fixture: its shop had 300 cents and only one food unit, so the adopted joint budget correctly declined hiring because it could not cover the remaining five input units. The fixture now starts with six food units; no economic implementation was changed to make the test pass. Original first-run output and receipt remain in `evidence/run-1`. That run stopped before bridge tests or examples, rather than retrying in place.

A fresh named slot a16a2741 ran the corrected source, 08:41:11–08:41:30 UTC on 2026-12-15, all commands exit0. Both runs used lockrun, nice10, four jobs and a 240-second runner deadline; machine releases were reported. Evidence packaging also used lockrun. This is correctness validation, not performance measurement. Author static review is in REVIEW.md; no independent review was performed.

## Native example and observed limitations

The native example generates 29 daily rows and a final IND1 save for each seed 42,7,1234,2026,9001, using 1000 original POPs, 100 firms per sector and source POP0. It checks 145 restore/advance byte comparisons plus cash, population and adult-count conservation and unchanged-state horizon rejection. Files are in `evidence/run-2/scenario`.

All five runs have identical personal cash-flow trajectories: 2 employed days, 29 food-served days, 28 housed days, 600 cents wages, 4826 cents pooled transfers, and 1442 cents closing cash from 5000 opening cash. The reason the seeds do not diversify these paths is that the current engine uses its demographic random draws at month end, outside this scenario's horizon. These five seeds are repeated serialization/correctness checks, not five independent economic outcomes or evidence of robust individual livelihoods.

The low employment and substantial pooled income make clear that the inherited group rotation/payout mechanism is not yet a satisfactory individual labor or ownership model. No claim of improvement, viable saving, or completed gameplay follows from the example. The short horizon also covers only part of the 1001-participant rotation.

## Reproduction and evidence

In an authorized machine window, run:

```text
cargo test --release -j4 -- --test-threads=4
cargo test --release -j4 --manifest-path bridge/Cargo.toml -- --test-threads=4
cargo run --release -j4 --example individual_start -- <new-output-directory>
```

`run_validation.py` captures exact commands, source commit, UTC timestamps, return codes and toolchain versions, preserving the first failure. `evidence/HASHES.json` covers packaged files. Raw receipts remain in local `deliverables/individual-raw-1` and `individual-raw-2`; packaged text replaces absolute checkout/workspace prefixes with placeholders, while CSV and binary save contents are unchanged.

## Next boundary

The next core work should resolve individual labor decisions and lifecycle continuity before lifting the 29-day horizon; joining business ownership additionally requires the single-ledger and rental-ownership integration in the individual contract. Existing default economics and legacy replay remain unchanged. No browser work, performance claims or public release accompanies this tranche.
