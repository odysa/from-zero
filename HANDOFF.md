# Final development status — 2026-12-19

Development and experiments are stopped at the owner's request. This snapshot
publishes existing work only; it adds no new validation run.

- The adopted joint shop budget remains the default. Historical saves keep their policy.
- Individual lifecycle, pooled-transfer rounding and weighted hiring are opt-in modes.
- Weighted hiring passed mechanical checks but failed the frozen food-access
  protection in six paired cases; default adoption was rejected.
- The opt-in food-reserve mode (IND6) is implemented. Its corrected preflight
  passed 115 tests and reproduced 1,800 legacy CSV rows. The first failed
  boundary fixture and its correction are both preserved.
- The full 600-path food-reserve panel and its independent economic audit were
  **not run**. Food/housing improvements and adoption are unverified.
- Browser work and finance/ownership integration remain incomplete. This is a
  simulator development snapshot, not a finished game.

Read reports/hiring-allocation/REPORT.md, reports/housing-observation/REPORT.md
and reports/food-reserve/REVIEW.md for measured results and limitations.
Historical “next” instructions below are superseded by this stop status.

## Repository handoff after merge to main

`main` now contains the published simulator snapshot from `rust-prototype`
(13f03e9). Use `main` for any future checkout; historical branch instructions
below describe earlier work. Development remains stopped. This merge does not
restart experiments or authorize new features.

### Code and evidence map

- `src/lib.rs`: aggregate economy and adopted joint shop budget.
- `src/individual.rs` and `src/individual/`: IND1–IND6 personal scenarios,
  labor choices, lifecycle, pooled transfers, hiring and food reserve.
- `src/ownership.rs`: isolated ownership prototype, not integrated into gameplay.
- `examples/`: native drivers; `bridge/` and `web/`: deferred browser prototype.
- `reports/hiring-allocation/REPORT.md`: rejected weighted-hiring adoption,
  all failed cells and interrupted attempts.
- `reports/housing-observation/REPORT.md`: measured price/cash observations;
  these do not establish isolated rent causality.
- `reports/food-reserve/CONTRACT.md`, `REVIEW.md`, `run_panel.py`: frozen IND6
  experiment, preflight evidence and unexecuted full validation entry point.

### If work is explicitly resumed

Start with the frozen IND6 validation contract, not another feature or policy
change. Establish the execution environment and a fresh resource window before
using the existing driver. Preserve the first failure and incomplete paths;
never report a partial panel as a pass. Passing would permit a separate adoption
review, not automatically change defaults. Browser, banking, succession and
ownership integration are separate unfinished work.

The merge reuses recorded validation: Rust source and all evidence bytes match
13f03e9. Only this handoff text was added. No build, test, simulation or benchmark
was rerun for the merge. Earlier logs refer to their original measured versions.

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

## Current next observation: household food distribution
The earlier procurement, resale and mill-budget follow-ups are closed; use their
reports instead of the historical active-task list above. The next prepared
observation is in reports/household-observation/PLAN.md: five adopted-policy
seeds, full POP-group rows for the final year, affordability versus supply
shortfalls and buyer position. Exporter and analyser have been validated: 43 tests and five runs pass, with
1825000 final-year POP rows reconciled. Coverage is81.72–85.22%; mean daily
p10 is0.501–0.552. Offered food sells out daily in every seed. See REPORT.md
for distinct affordability/supply mechanisms and rotation-window caveats.
No rationing policy is implemented or adopted.

## Bounded individual start (task24)
`individual::Scenario` now provides a distinct person/account through a private
singleton settlement adapter, conserved adult/cash extraction, personal daily
receipts, authorization/sequence checks and IND1 save/replay. This is opt-in and
halts after29days before monthly demographics; ordinary World is unchanged.
See reports/individual/REPORT.md for68 passing tests, the preserved first fixture
failure,145 short replay comparisons and important limitations. All five example
seeds share the same pre-demographic cash-flow path, not independent outcomes.
Only advance is player-controlled; jobs/consumption remain automatic and pooled
transfers are not share dividends. Resolve labor decisions/lifecycle before
lifting the horizon; OWN1 remains unconnected. Browser work remains deferred.

## Personal labor choices (task26)
Opt-in `individual::labor_choice::ChoiceScenario` adds per-day AnyJob, selected
sector or Rest with IND2 full-state replay.76tests and145 mixed-choice example
replays passed;116AnyJob day comparisons match the original IND1 state and
receipts. See reports/labor-choice/REPORT.md for evidence and limits. Both
individual modes still stop after29days; consumption is automatic and OWN1 is
not integrated. Next core work is an explicit personal lifecycle/estate contract
before lifting the horizon. No performance or welfare improvement is claimed.

## Monthly single-life scenario (task28)
Opt-in `individual::life::LifeScenario`/IND3 advances across monthly boundaries,
with synthetic age/retirement/mortality and terminal cash estate to the source
POP.86tests and1800example replay comparisons passed; old IND1/IND2still stop
at29days. See reports/lifecycle/REPORT.md for controlled death/retirement fixtures
and360dayexamples. No ownership/pension/succession integration. Example players
worked only1day and obtained food on180–184of360days; correctness is not healthy
gameplay. Next core work: diagnose personal hiring/food access before another
policy or finance expansion. Ordinary economics/public branch remain unchanged.

## Personal access audit (task29)
Source-only audit and the next observation contract are in
reports/personal-access/PLAN.md. The example uses a 1001-entry POP rotation,
starts the person at index1, and rests exactly on day2 when their queue rank is0;
360days do not cover a full rotation. This scheduling confound is not a measured
causal diagnosis. Next implement transient hiring/retail turn diagnostics with
byte-identical observer parity, then compare source positions and fixed strategy
phases over one rotation. No policy change is selected; no new runs in this audit.

## Personal access observations delivered (task30)
Measured239b011adds transient advance_observed/AccessDay without changing IND3
or policy.91tests and60060daily byte comparisons passed; old1800CSVrows reproduce.
See reports/personal-access/REPORT.md: all missed seeking days had accepted-sector
budgets consumed before player rank; all3522personal food gaps were unaffordable
with stock at turn. First360AnyJob employment spans0–360days across sourcepositions.
Source999also receives accumulated pooled-transfer rounding residuals as last
recipient. Next isolate a conserved fairer rounding contract before a separate
queue scheduling trial; do not conflate the two position effects. No policyadopted.

## Pooled-transfer rounding contract (task31)
Source-only contract: reports/pool-rounding/CONTRACT.md. Proposed opt-in IND4
PoolScenario uses per-adult largest remainders with deterministic rotating
account-ID ties: exact pool conservation, each account within one cent of quota.
Legacy World/IND1/IND2/IND3 retain existing behavior. No implementation or new
execution yet. Freeze mechanical checks and60paired1001day descriptive scenarios
before adoption; do not combine with hiring changes. Household split-invariance,
long-term fairness and improved welfare are not promised by this rounding rule.

## Opt-in pooled-transfer rounding delivered (task32)
Measured841379e implements PoolScenario/IND4 with the contracted largest-remainder
rule and legacy formats unchanged.98tests,120120daily replay checks,360same-state
forks and720full-account independent checks passed; old1800CSVrows byte-identical
and60060old matrix rows matched. See reports/pool-rounding/REPORT.md for scope.
Source999always-AnyJob first360food access falls360→182–189days after losing the
rounding windfall, still0employed days. Thus allocation correctness is not a
healthy-gameplay claim. Keep new mode opt-in; use it as a declared baseline for
separate hiring-allocation investigation. No default adoption/public push.

## Hiring allocation contract (task33)
Source-only design in reports/hiring-allocation/CONTRACT.md: explicit IND4 control,
opt-in IND5 weighted sampling of remaining adults without replacement, separate
serialized hiring RNG and unchanged old formats. No player priority. Requires
legacy reproduction, exact allocation checks,300 treatment/60 control paths and
frozen gameplay/regression gates before any adoption review. No implementation
or new run yet; next implement the isolated trial. Default remains unchanged.

## Weighted hiring trial delivered (task34)
Opt-in HiringScenario/IND5 on fixed IND4 is implemented and validated. Engine
7acabb0; continuation driver1785a08.107tests,360360unique daily replay checks,
60060old control rows,1800forks and1800independently replayed full allocations
pass. Default adoption is rejected: six mixed-strategy pairs lose6–17food days
over1001days, violating the fixed5day protection, despite improved employment
position balance and aggregate coverage. See reports/hiring-allocation/REPORT.md
for every failed cell and preserved interrupted-run evidence. Old modes/defaults
remain unchanged. Next audit daily affordability in failed and matched passing
pairs before another policy; no browser/finance expansion or public push.

## Hiring affordability audit (task35)
Read-only d8cfb26 audit reconciles all12fixed paths/12012days, including6failed
and4passing treatment pairs. Large extra rent outflows accompany depleted cash
buffers; worstpair rent18435→255930c. Foodstillcomesbeforerent, and exact food
quotes on gap days were omitted from the old exporter. No causal rent claim or
new policy follows. See reports/hiring-affordability/REPORT.md. Next specify
byte-preserving housing/price/cash observations for the same12paths before any
counterfactual or rule change.

## Food and housing observation contract (task36)
Source-only contract in reports/housing-observation/CONTRACT.md freezes the same
12paths/12012days, exact settlement versus next quotes, phase cash, nominal versus
affordable housing demand, occupancy and pool cash. Require daily receipt/save/RNG
parity, original row/final-save reproduction and independent price/accounting
checks. No implementation, execution, policy change or adoption in this tranche.
Next implement transient observations and a bounded runner in a separate task.

## Food and housing observation delivered (task37)
Measured1addc9e adds transient phase cash and housing records.109tests,
12012daily receipt/save/RNG comparisons,12012old rows,12old final saves and
1800legacy rows pass first attempt. Worstday965 cash146c versus food157c,
thenrent126c andpool125c; foodstillfirst. Alltenpairs first affordablehousing
difference37,occupancy38,rentquote39,foodquote40; priorcashdiffersdays1–8.
See reports/housing-observation/REPORT.md for all failed/passing paths and
causal limits. No rule/default adoption. Next freeze a separate counterfactual
contract before changing housing spending, measuring both food and housing.

## One-day food reserve contract (task38)
Source-only reports/food-reserve/CONTRACT.md freezes opt-in ReserveScenario/IND6:
every household retains current population times the already-known next food
quote before housing. Separate cash-affordable, policy-withheld and physical
housing shortfalls. Fixed300 IND5/300 IND6 paths, original IND4 reference, six
failed-cell recovery plus universal food/housing/wage protections. No code or
runs yet; no default adoption. Implement separately with old-byte reproduction,
whole-wrapper rollback, independent settlement replay and fresh named slots.

## Reserve implementation and preflight (task39, ongoing)
Opt-in ReserveScenario/IND6 and housing policy/observations are implemented.
115tests and1800legacy rows pass at ba261c4. First preflight failed because a
new test generated negative cash at R=0; raw evidence retained, fixture corrected.
See reports/food-reserve/REVIEW.md. Full600path panel remains unexecuted;
run_panel.py must use a fresh named slot, never a released preflight slot.
No welfare, adoption or default-policy claim. scheduler queues the full window
after current qualification/binding work; do not treat this as execution permission.
