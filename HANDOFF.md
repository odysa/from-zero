# From Zero — development handoff

## Product decisions (latest discussion)
Single-player, offline-first, mobile-first economic sandbox inspired by Victoria 3. Player is an ordinary individual, not a state. Start with labor income and progress through savings, trade, stores, companies, investing, primary/secondary capital markets, IPO and acquisitions. No fixed upgrade tree, no multiplayer, no mandatory backend, no LLM per NPC. Prefer Web-first PWA, React/TypeScript, local simulation in a Web Worker via WASM, IndexedDB saves with import/export. Native desktop later, third-party mods PC only. Official content data-driven across platforms. Rust is the active experimental engine; earlier Go/native-mobile documents are historical architecture proposals, not current priorities. Final language choice remains open pending browser measurements.

## Read first
- docs/game-design.md: gameplay.
- docs/economy.md: POP, Needs, production, markets and accounting.
- docs/demographics-property.md: fertility, aging, migration, housing and commercial units.
- docs/finance.md: corporate ownership, banking, securities and funding.
- docs/architecture.md and docs/modding.md: earlier architecture and extensibility principles.
- docs/roadmap.md and docs/references.md: milestones and research leads.
- On rust-prototype: docs/rust-prototype.md, reports/README.md, reports/trade-recovery/README.md, src/lib.rs, src/main.rs, examples/validation.rs (inspect actual tree for current tools).

## Repository and working branch
Use odysa/from-zero, branch rust-prototype for the active implementation. PR #1 was originally opened for validation. Inspect current branch/PR state before writing; do not overwrite others' work, reset history or merge to main without approval. main contains original design material. Prefer the latest branch code and reports over prior conversation or outdated README status.

## Verified repository-reported results
Original 36,500-day seed-42 baseline maintained cash but food trade ceased day 130 and employment ceased day 184. Revised trade-recovery report records seven century scenarios with nonzero food trade and employment throughout. Reference 100K initial population, 1K POPs, 300 firms: final population 87,210; final-year food coverage 80.86%; final employment 31,357. Zero fertility final-year coverage 18.20%. Retail markup ceiling binds on 28,197 days; rent floor binds on 36,186 days. Housing expansion has no measured food/employment effect. Native benchmark reported mean/P99 tick and peak RSS: 100K 0.044/0.110 ms, 1,200 KiB; 1M 0.501/0.962 ms, 2,192 KiB; 10M 6.446/10.939 ms, 13,908 KiB. These are historical reported measurements on a shared native host, not browser measurements. Report records seven tests passing and WASM library build; no callable browser interface verified. Reproduce before claiming current results.

## Immediate next task
1. Inspect current code/reports and run cargo test; build release library for wasm32-unknown-unknown. Reproduce reference and alternate seeds with the existing validation harness. Preserve artifacts.
2. Instrument firm-level working capital, wages, staffing, inventory, actual margins, and household food/rent shortfalls. Separate nominal demand, affordable demand, served demand, unmet need. Track distributions rather than aggregates alone.
3. Explain why rent stays at floor and retail at ceiling. Test individual rule changes with matched seeds: inventory-aware procurement, demand planning, viable pricing, household budget priorities, working-capital constraints, ownership distributions. Avoid arbitrary subsidies or hard clamps as a substitute for real economic feedback. Document assumptions, failure cases, regression results.
4. Retain deterministic replay and quantity/cash/population invariants. Use integer money, explicit rounding, atomic cash/inventory settlement. Current closed-cash ledger is not yet full double-entry or a banking model.
5. Add a minimal WASM API and Worker benchmark only after native results are reproducible. Measure mean/P95/P99 tick, memory, cancellation latency, save size and browser responsiveness; distinguish desktop Chrome from iPhone Safari. Keep UI thin and engine authoritative.

## Longer-term sequence
Household cohorts with age-sex rates and household formation; needs categories and substitution; multiple regional markets, labor matching and migration; land, housing leases, construction and commercial units; independent companies and player actions; banking and accounting; primary financing, cap tables, public exchange and IPO; technology, policy, macro statistics. Add data registry and PC mod hooks without exposing direct ledger mutation. Store deterministic RNG state and versioned snapshots. Historical transaction data must be bounded or aggregated for mobile.

## Acceptance
No fabricated benchmark or pass claims. A century without panic is not proof of a healthy economy. Test food coverage, employment, firm survival, market liquidity, price-bound saturation, housing affordability, demographic dynamics, distributional outcomes and sensitivity to seeds. Keep a reproducible report with exact commit, toolchain, commands, environment, CSVs and charts. Do not silently change product scope or merge. All economic parameters are provisional and not empirical forecasts.

## December13 core-first update
Chengxu e12e5f6c explicitly directs core simulator first. Browser slice is frozen; no further UI/PWA/benchmark work now. Native diagnostics and the paired retail-ceiling experiment are in reports/diagnostics and reports/price-screen. Removing only the retail markup ceiling worsened food coverage and employment across all5seeds; default pricing remains unchanged. Current work: inventory/output-space-aware procurement (implementation owner task4), household spending review (independent reviewer task5), and shop cash lock-up mechanism (project lead task1). Keep each change isolated and measure matched seeds before adoption. Browser evidence and limitations are in reports/integrated-validation-2/README.md.

## Adopted core change: joint shop budget
Task9 met all frozen criteria on seeds42,7,1234,2026,9001: final-year food coverage +0.87 to+5.44pp, wages +6.27 to+10.89%, zero-worker shop-days lower in every pair. New worlds use the inventory-aware joint wage/input budget (code3); old code0 saves preserve their policy. See reports/shop-budget for raw evidence and exact decisions. Rejected procurement and resale remain archived, not combined. Browser work remains frozen under core-first direction.

## Mill observation follow-up
The five-seed observation at 80cba19 found zero paid-mill cash-limited input
events and zero candidate budget-cap differences over 18.25 million mill-days.
No mill budget rule is adopted. Mill diagnostics are now available, with cash,
supply and storage constraints kept separate. See reports/mill-observation.
