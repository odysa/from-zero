# Inaccessible shop inventory: planning observation passes priority screen

All five seeds pass the frozen priority screen in both final365 and final1000
windows. Inventory held by shops unable to pay one wage reduces the mill's
initial hiring request every day in these windows. This warrants designing a
separate paired policy trial. No policy was changed or adopted here.

Measured source:120cece10517b7fb61732ba7e3e006256f2854b9, basefaec649.
1000 POP groups,100 firms per sector,36500days,shop budget on.
This is a provisional simulation mechanism, not an economic forecast.

## Results

|Seed|Trapped shops present every day, final1000|Mean daily trapped FOOD, final1000|Requested capacity/need, final365|Requested capacity/need, final1000|Positive days,365/1000|
|---|---:|---:|---:|---:|---:|
|42|22|7530|8.626%|8.613%|365/1000|
|7|13|7090|8.084%|8.071%|365/1000|
|1234|11|10659|12.267%|12.243%|365/1000|
|2026|12|10717|12.392%|12.366%|365/1000|
|9001|12|7887|9.124%|9.109%|365/1000|

Requested capacity is sum(7*(N1-N0)); need is same-day sum POP residents at
retail settlement. N0 is the actual initial mill worker requirement from the
existing formula, before hiring constraints. N1 is its shadow value after
excluding only cash<wage shop FOOD from the inventory deduction.
These percentages are neither realized production gains nor causal bounds.
The shadow request is never supplied to hiring or settlement.
In these aggregates requested capacity is approximately B_sum (differences
-134 to+145 units across the ten cells). Thus the8–12% describes mostly the
scale of trapped inventory relative to daily need, not a separate amplification
effect. B_sum counts the same inventory again each day; it is not newly lost
food or a count of distinct units stranded over the whole window.

The frozen screen requires the same at least3/5 seeds to have requested
capacity/need>=0.5% and positive trapped FOOD with positive request difference
on at least half of days, in BOTH windows. Exact Fraction comparisons pass5/5;
the displayed percentages are rounded. All daily/request formulas reconcile.
First positive joint events are days1380,1343,1355,1439,1440 respectively;
the last event is36500 in each seed. These endpoints alone do not imply an
unbroken history between them.

The identity claim above is supported by100 shop IDs per day in the final1000
window, not inferred from a multiple of shop-days. Each seed's union of trapped
IDs equals the count of IDs flagged on every one of those1000days. We report
mean trapped stock, not an untested claim that each firm's stock is identical
on every day.

Secondary B_budget FOOD is zero in both windows of all seeds. Seed9001 has
two distinct shops with at least one budget-blocked day, but they carry no
FOOD on those days. The other seeds have no such IDs in these windows. A zero
inventory contribution must not be read as proof that no shop faces a budget
constraint. B_budget does not enter the primary screen.

## Validation and failure record

47 tests pass:32 core (including4 new fixtures),9 snapshot,6 bridge. The exporter
compares observed and ordinary replay bytes on every final1000day,5000 checks.
182500 daily rows and500000 shop rows were validated by the analyser; per-shop
sums match daily FOOD, B, B_budget and both shop counts. POP opening FOOD is
zero; opening partitions sum to global FOOD. No default, price, wage, trade,
RNG or snapshot schema was changed. No performance measurement is claimed.

The first source411d966 failed to compile with Rust E0282: the diagnostic
closure needed an explicit i64 argument type. No simulation ran in that
attempt. Source120cece adds only this annotation. The failed run and corrected
run are both preserved; the second run completed all tests/build/simulations
and analysis with exit0 in the confirmed machine slot. A prior read-only
review passed the logic but missed the type-inference error; it was not a
successful compilation claim. The reviewer subsequently confirmed the
annotation leaves the logic unchanged.

`evidence/failed-run-1` preserves the first failure; `evidence/run-2` contains
receipts, test logs, analysis.json and losslessly gzipped CSVs. HASHES.json maps
original file hashes to packaged file hashes. Text logs/receipts replace private
workspace paths; numerical analysis and CSV content are unchanged. Original
raw folders are retained separately. The packaging helper was rerun to normalize
relative input paths before redaction; this did not rerun or change simulations.

## Next decision

Prepare a separate preregistered paired trial, with only the mill planning
inventory deduction changed from totalFOOD to totalFOOD-B. Keep the real stock,
farm/shop signals, prices, wages, budget and settlement unchanged. Measure
whether more requested workers become actual mill hires, whether grain can
supply them, and whether additional FOOD reaches consumers. Freeze coverage,
distribution, wages/employment and cash-distress protections before running.
Do not report this observation as an accepted fix or skip that trial.

Independent reviewaf4bd944 checked report arithmetic and gates against the
exact JSON integers/Fractions. It did not independently reconstruct raw CSVs.
Equal window means alone do not establish constant daily stock; any statement
of frozen stock relies on the current-rule absorbing-state argument, not those
means. No liquidation/exit mechanism is bundled into the proposed next trial.
