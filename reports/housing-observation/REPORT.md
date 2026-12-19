# Exact food quotes confirm depleted cash at the hunger threshold

Task37; measured source1addc9e (engine e9cbd58), contract0ed97f9.
Author review only. No economic rule, default or public branch changed.

## Result

The previously missing food quotes are now observed. In the worst original
mixed-strategy path (world2026/source500/hiring0), the first food gap on day965
has146c cash against a157c food quote: an11c deficit, with46234food units still
available at the personal turn. The player subsequently pays126c rent, leaving
20c, and receives125c from the pool, closing at145c. Food is settled first.
The control food quote on that day is212c; it must not replace the treatment
quote. The hunger event is therefore not explained by a higher treatment food
quote on that day. Its cash buffer is much smaller.

The same twelve trajectories reproduce exactly, including every original
failure. Observation fills an evidence gap; it does not rehabilitate the failed
hiring policy or prove that rent independently caused the cash loss.

## Every first gap, including passing paths

All amounts are integer cents. Both controls obtain food on all1001days.
The old protection fails for losses greater than5days, not for every hungry day.

| Strategy | Hiring seed | Food days | First gap | Cash before food | Food quote | Rent paid afterward | Pool afterward | Original gate |
|---|---:|---:|---:|---:|---:|---:|---:|---|
|Original mixed|0|984|965|146|157|126|125|fail|
|Original mixed|1|992|974|150|160|118|121|fail|
|Original mixed|2|998|972|149|158|121|121|pass|
|Original mixed|3|995|962|143|161|123|129|fail|
|Original mixed|4|993|969|147|167|122|133|fail|
|Shifted mixed|0|996|957|151|160|148|142|pass|
|Shifted mixed|1|990|957|145|161|136|135|fail|
|Shifted mixed|2|998|990|114|154|103|103|pass|
|Shifted mixed|3|997|973|164|173|123|149|pass|
|Shifted mixed|4|993|966|155|163|121|132|fail|

Each first gap has zero wage, unaffordable food with stock available, and one
housing unit purchased afterward. On these first-gap days, housing is not fully
occupied: affordable demand is below39000units despite nominal need above39000.
This is consistent with depleted purchasing power, not proof of a shortage of
physical units. The complete observations, including every later gap and
paired cash/quote margin, are retained in evidence/run-1/RESULTS.json and
matrix/phases.csv. No gaps were discarded.

## Housing divergence precedes hunger, but is not a causal estimate

All ten paired trials share the following first differences:

| Observed quantity | Day | Treatment | Control |
|---|---:|---:|---:|
|Aggregate affordable housing demand|37|39085|39055|
|Housing units occupied|38|39000|29827|
|Settlement rent quote, cents|39|158|156|
|Settlement food quote, cents|40|181|182|

The rent rule responds to affordable demand after food purchases, including
affordable orders beyond available supply. It does not respond directly to
nominal household need. A quote updated after housing settles applies to the
following day; the exported settlement and next quotes remain distinct.

Individual cash already differs on days1–8 across these paths, before the
housing differences above. Hiring, cash distribution, purchases and later
prices evolve together. The sequence is compatible with an affordability/rent
feedback but cannot isolate wages from pooled transfers or identify rent as the
independent cause. The ten trials share two controls and one world/source pair;
they are not ten independent populations.

The prior exact cash decomposition is reproduced at360days,1001days and each
first-gap prefix. For the worst1001day pair: wages−24600c, transfers+222522c,
food spending−14845c, rent+237495c, closing cash−24728c. At360days this path has
no lost food days but already31752c less closing cash than control. Lower food
spending is not a welfare gain, and total rent does not rank the ten hunger losses.

## Validation and reproducibility

All checks passed on the first execution attempt:

- 109tests:94core,9snapshot,6bridge. Targeted fixtures cover housing shortage,
  unaffordability, integer price bounds/equality, monthly lifecycle and estate
  phase cash; existing rollback checks remain in the suite.
- 12012observed/plain daily receipt and complete save-byte comparisons, including
  RNG states; canonical reload checked daily.12paths,1001days each, no censoring.
- Every original CSV column matches all12012selected old rows; all12final saves
  are byte-identical. The old1800row lifecycle CSV is byte-identical too.
- Daily cash/food/rent identities, housing availability and Daily aggregate
  demand/occupancy/receipts reconcile. Independent Python checks signed integer
  rent adjustment, next-quote continuity and the old six failed protection pairs.

Input old matrix SHA256:
615b01f994b80238fd46ed73034d6e159cd4d4dd93c6ffcb4e78f36fc91f1081.

The bounded runner is reports/housing-observation/run_validation.py; the exporter
is examples/housing.rs; independent checks are analyze.py. Exact commands,
toolchain and timestamps are in evidence/run-1/RECEIPT.json. Machine slot
0ec9ddfc, source binding343d3162, notice2cde4a4f;02:38–02:50UTC Dec17.
Actual validation02:38:16–02:41:09UTC, all commands exit0, lockrun/nice10,
jobs≤4,600second total limit. Packaging had a separate30second alarm under the
same window. Lock absent and no remaining driver/simulation/packaging processes
verified before release a42413fe. No remaining execution right.

Raw evidence remains in workspace deliverables/housing-observation-raw-1.
The package contains39files/5456991bytes plus HASHES.json, preserving raw and
packaged hashes. Only workspace prefixes in textual logs/receipts are redacted;
CSV and save bytes are unchanged. No timings are presented as performance results.

## Decision and next step

Keep the new fields as transient diagnostics. Keep weighted hiring opt-in and
retain the rejected-default decision. A separate frozen counterfactual contract
is warranted before changing automatic housing spending: it must distinguish
protecting a future food budget from merely shifting cash between households,
measure both food and housing access, and preserve aggregate cash conservation.
This report neither selects nor implements that policy. Browser and finance
work remain outside this tranche.
