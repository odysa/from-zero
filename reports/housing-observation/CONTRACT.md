# Food and housing observation contract — task36

Frozen against source21514f7, before implementation or new simulation.
Source inspection and author review only. This is an observation contract, not
an economic intervention, causal experiment or default-adoption decision.

## Question and fixed population

Where do daily food affordability and housing payments diverge between the
IND4 control and IND5 weighted-hiring paths? Does the observed sequence support
further investigation of transfers, affordable housing demand, rent and cash
buffers? The paths change jointly; temporal order alone cannot establish that
rent independently causes hunger.

Retain exactly world2026/source500, strategies1 and2, controls and hiring seeds
0..4, days1..1001:12paths/12012rows. Use the unchanged task34 setup, phase and
choices in examples/hiring.rs. Include all six failing and four passing trials;
passing the original five-day protection does not mean no hunger. No new seeds,
longer horizon, choice changes, policy changes or revised acceptance gates.
Reference old matrix SHA256:
615b01f994b80238fd46ed73034d6e159cd4d4dd93c6ffcb4e78f36fc91f1081.

## Source facts and implementation boundary

src/lib.rs settles wages, retail, housing, then pooled transfers. Retail and
rent quotes are updated after their respective settlements. Housing demand in
Daily is SUM(min(households, post-food-cash / current-rent)); it is affordable
demand, not nominal need. The rotated housing queue allocates available units;
price adjustment uses total affordable demand, even for accounts reached after
stock runs out. Record both old and next quotes, never substitute one for the
other. adjust_price uses integer truncation, a one-cent directional step when
needed, and bounds1..1000000.

src/diagnostics.rs already retains before-food, after-food, after-rent and
post-transfer cash, settlement quotes and household housing quantities.
src/individual/life/access.rs Retail already exposes the exact food quote.
Extend transient observation records and forwarding into HiringAccessDay;
reuse these captured values rather than reconstruct quotes from expenditure.
Add a read-only housing summary at the real phase boundaries. No additional
market clearing, transfers, RNG draws, persistent state or snapshot fields.
Neither observability nor CSV writing may influence economic decisions.

## Required daily fields (integer cents and units)

Keys: world seed, source, strategy, mode, hiring seed, day, account, lifecycle
status. Keep existing receipt fields as an unchanged projection.

- Cash: opening, wage, pre-food, post-food/pre-housing, post-rent, post-pool,
  estate transfer, final. Post-pool is before lifecycle/estate; never silently
  identify it with final cash on death days.
- Food: settlement quote, next quote, need, affordable, served, unaffordable,
  affordable-but-unserved, paid, offered stock, stock at personal turn.
- Personal housing: settlement rent quote, next quote, nominal household need,
  affordable demand, units available at personal turn, served units, unaffordable
  need, affordable-but-unserved demand, rent paid, rotated queue rank.
- Aggregate housing: nominal need, affordable demand, occupied units, total
  units supplied, unused units, rent receipts. Label each quantity explicitly.
- Transfers: existing pool total and personal allocation, landlord cash before
  housing, after housing and after pooling. Do not call pooled transfers equity
  dividends or assume the pool contains only today's rent.

Unavailable observations on terminal calls are absent with an explicit status,
not zero. All fixed12paths previously remained alive; unexpected censoring is
an observation failure requiring investigation, not permission to drop a path.

## Mechanical checks, frozen before execution

For each successful day assert prefood=opening+wage,
postfood=prefood-foodpaid, postrent=postfood-rentpaid,
postpool=postrent+transfer, final=postpool-estate. Cross-check receipt fields.
Check foodpaid=foodserved*settlementfoodquote and
rentpaid=housingserved*settlementrentquote; need=unaffordable+served+unserved.
Check affordable housing=min(need,postfood/settlementrent).

Aggregate affordable demand and occupancy must equal Daily's corresponding
values; nominal need must be independently summed from that day's households.
Occupied<=supply, unused=supply-occupied, receipts=occupied*settlementrent.
Landlord afterhousing-beforehousing=receipts; preserve other pooling flows.
Validate next rent against an independent integer implementation of adjust_price
and next day's settlement quote continuity. Validate personal queue availability
from actual preceding allocations; do not reuse hiring rank for housing.

For all12012days compare observed versus plain advances from identical state:
exact receipt equality and complete save-byte equality, including both world
and hiring RNG state. Reload the observed save and require canonical equality.
Compare every existing CSV column with the selected12012old rows and compare
final saves with the original12path saves. Reproduce the old1800row lifecycle
fixture byte-for-byte. Run the existing complete test suite, plus targeted
fixtures for unaffordable food, housing shortage, rent floor/ceiling/equal demand,
monthly boundary and terminal estate phase accounting. Retain rollback/error
checks for observation paths. First failure stops; retain raw output before fixes.
No performance claim is requested.

## Analysis and reporting

Export all12012rows, not just gap days. For all ten pairs report first difference
in food quote, rent quote, affordable housing demand, occupancy and pre-food
cash, plus each first food gap with phase cash and exact quotes. Give both360day
and1001day summaries and every gap day. Reproduce all original food counts.
For contemporaneous food affordability, compute signed cash-minus-quote for the
singleton and paired differences in cash and quote. This explains the accounting
threshold only; changing either quantity experimentally is out of scope.
Preserve the task35 daily/prefix/full-horizon cash identities. Compare passing
and failing paths without claiming total rent ranks hunger or fitting a causal
model to ten dependent trajectories. Report shared control/dependent paths.

If phase checks, old-row comparison, save parity or unexpected terminal status
fail, report failure and do not interpret economic results until resolved with
all attempts retained. If all checks pass, report descriptive observations and
whether a separately frozen counterfactual is warranted. No automatic adoption.

## Execution and delivery

This contract grants no machine slot. Implementation is a separate task.
Before builds/tests/simulation request a fresh named window from the machine
scheduler and read the live directive and lock. Use lockrun, nice10, jobs<=4,
hard total timeout with sufficient remaining window; never remove another lock.
Finalize a bounded driver and runtime budget before requesting that window.
No installation, public push, browser work or financial-system expansion.
Record source commits, exact commands, raw first failures, process/slot release,
input/output hashes and an author-review limitation with the resulting report.
