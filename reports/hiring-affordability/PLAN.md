# Read-only affordability audit, task35

Fixed input: c6f2b74 hiring-allocation/evidence/continuation/matrix/days.csv.
No simulation, policy modification, seed selection or gate revision.

Retain all12 paths for world2026/source500, strategies1 and2, hiring seeds
-1(control),0,1,2,3,4, all1001days. This includes all six failed treatments,
all four same-cell passing treatments and both controls. Passing means the
original food-loss gate, not absence of food gaps. Do not omit near-failures.

Check daily ledger closure, opening cash continuity, food categories and
complete sequential days. Reconstruct cash before food as opening_cash+wage,
because source tick pays wages before retail and rent/pool transfers afterward.
For served singleton days, food_paid is the realized one-unit purchase price.
For missing-food days, price was NOT exported; leave it unknown. Do not infer it
from adjacent days, another source position or another hiring seed. Lower bound
on an unaffordable day's integer price is cash_before_food+1, not an exact price.

Export selected daily rows and first-gap snapshots. For every treatment/control
pair report total and first-gap-prefix differences in wages, transfers, food
spending, rent, estate and closing cash; verify their exact accounting identity.
Report first observed price difference only where both paths bought food.
These are evolving-path accounting differences, not isolated causal effects.
Keep all first gaps, not just the worst result. Aggregate purchase price means
are conditional on actually buying; they are not a cost-of-living index.

The existing Retail observation has cash/price fields, but hiring.rs daily CSV
omitted them. If unknown gap prices prevent an affordability decomposition,
report the limitation and specify the minimal additional observation needed;
do not run counterfactuals or silently fill missing values. Source references:
src/lib.rs retail→housing→dividends ordering, src/individual/life/access.rs Retail,
examples/hiring.rs daily columns.

One Python process,120second alarm covering read/analysis/write, lockrun/nice10,
fresh named three-minute slot with at least two minutes remaining at entry.
First exception stops and is preserved. Author review only. No new performance,
welfare or adoption conclusion follows from this accounting audit.
