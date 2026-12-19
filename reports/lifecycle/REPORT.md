# Monthly personal lifecycle delivered

Measured source208d275a32fc388bb9e44c5ccba84ab91d3e5b17, based on lifecycle contract3110a1e and labor-choice release8631567. Opt-in native LifeScenario/IND3. No ordinary World policy change, public push or main merge.

## Delivered behavior

The personal scenario now advances beyond day29 with separate age/status and a dedicated monthly mortality stream. It starts at18model years, uses30daymonths/360dayyears, and retires at65model years. These are synthetic scenario constants. The person is excluded from aggregate NPC birth/death/retirement draws. Residual NPC groups retain their demographic formulas and RNG stream.

Daily wages, food, housing and pooled transfers settle before monthly personal events. At month end this scenario clears current employment counts while preserving the day's paid employer and wage in its receipt. Retirement moves one adult to elderly status; it stops personal labor and adult-weight pooled transfers but leaves food/housing needs. There is no pension or new subsidy. Personal parenthood is absent.

Mortality uses the contract's provisional monthly risk200per million while working-age and5000per million when retired, with a separate deterministic stream. On the retirement boundary mortality uses opening working-age status and precedes retirement. Death transfers the full remaining personal cash once to the original source POP account, retains a stable zero-resident/zero-cash tombstone and ends the scenario. The final day receipt preserves wages earned before death and distinguishes cash before the estate from final cash. Further advance returns PersonDead unchanged; save/inspection still work. The beneficiary remains the source account even if its population is zero. There are no securities, debt, legal inheritance rules or successor player in this slice.

IND3 stores the full World ledger plus person/source/controller, sequence, age/status, mortality RNG, constants and daily/estate receipt. It rejects inconsistent age/status/account/estate state, invalid encodings, malformed lengths/checksums and other snapshot formats. It uses one authoritative ledger. Host controller IDs and checksums are not authentication or tamper-proof storage. Existing IND1/IND2 keep their29dayhorizon; ordinary rule0/3archives are unchanged.

## Validation

First run passed86tests:71core (including10new lifecycle tests),9snapshot and6bridge. No failed run occurred in this tranche. Author static review is in REVIEW.md; there was no independent review.

- First29days matched IND2 economics/receipts and embedded IND1 state across3source positions,87day comparisons. Both old individual modes still rejected day30, while LifeScenario advanced it.
- Known survival fixtures crossed days30and60, advanced NPC demographics and exactly one personal draw per month, preserved one person and reconciled population. Month-end current employment cleared while paid labor remained in the receipt.
- Synthetic near-retirement fixtures verified the exact age threshold, wages earned on the transition day, zero retirement labor/pool weight next day, continued consumption needs, and death taking precedence at the retirement boundary.
- Adult, retired and zero-cash death fixtures reconciled estate amounts and beneficiary cash, preserved terminal snapshots and rejected further commands unchanged. A paid-employed person dying at the retirement boundary retained their wage/employer record even though current employment was cleared.
- Wrong-controller/sequence/duplicate/day-limit rejection, malformed state/estate, truncation, cross-format loading and headcount/cumulative-counter range rollback passed. Unsupported inventory was rejected before stepping. The day-cap guard fixture checks atomic refusal; it is a synthetic guard fixture, not a billion-day simulation.
- Existing ordinary archived rule0/rule3 byte fixtures, IND1/IND2 replay and all previous tests passed.
- Five native examples,1000groups and100firms per sector, each completed360days with a repeated AnyJob,Rest,Farm,Mill,Shop intention sequence. All1800restore/advance comparisons matched exact bytes/receipts and preserved total cash. A separate author packaging script re-summed every CSV personal cash equation, checked age/day continuity and monthly current-employer clearing.

The forced late-age states are private test fixtures; no full lifetime simulation is claimed. None of the five360dayexamples reached retirement or death, so those transitions are supported by the controlled fixtures, not the example trajectories.

## Observed gameplay limitation

|Seed|Employed days|Rest days|Seeking but unmatched|Food days|Housed days|Wages, cents|Pooled transfers, cents|Closing cash, cents|Closing population|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|42|1|72|287|180|307|300|44407|257|100051|
|7|1|72|287|181|305|300|44459|163|100016|
|1234|1|72|287|183|303|300|43842|246|99987|
|2026|1|72|287|180|304|300|43571|170|100024|
|9001|1|72|287|184|304|300|44696|260|100083|

All persons ended alive at19model years. These are results of one mixed strategy and one initial person position, not an optimized strategy or proof that every player must fare this way. Unlike the pre-monthly29dayexamples, demographic and cash trajectories now differ by seed; that alone does not establish statistically independent welfare evidence. Their very sparse employment and food access require investigation. Successful bookkeeping does not make the survival experience acceptable.

Retirement income remains unresolved because current pooled transfers follow adult counts rather than actual share ownership. The standalone OWN1 module is not integrated. No welfare, economic-improvement, demographic calibration, performance or full-game completion claim is made.

## Evidence and execution

Raw directory deliverables/lifecycle-raw-1. Packaged logs, toolchain, exact commands and receipts are under evidence/run-1; CSV/IND3bytes are unchanged. Packaged text replaces only the local agent workspace prefix with `<workspace>`. HASHES.json records raw and packaged hashes. SUMMARY.json derives the table above from the CSV.

scheduler a0cd20ee authorized20:36–20:43UTC after release7146628a; notice4f86695f. Tests/example ran20:36:42–20:37:13UTC under lockrun,nice10,jobs4 and a240second total subprocess deadline. Packaging/reconciliation ran under lockrun with a30second alarm. Release89eccc86 confirmed no lock or remaining runner/test/example processes. No installs, servers, browser work or performance measurements.

## Next core work

Investigate the individual hiring and food-access failure exposed by the multi-month example, separating chosen search restrictions, rotating group priority, aggregate job demand and affordability. Use diagnostic evidence before selecting a labor-policy change or extending financial gameplay. Cash-only lifecycle is implemented; actual equity/retirement income, household formation and succession remain unfinished product work.
