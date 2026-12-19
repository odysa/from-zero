# Supply planning feedback audit — 2026-12-14

## Decision
Prioritize an observation of inaccessible shop inventory in the mill hiring
signal. Do not adopt a rule or reopen proportional allocation. This is a source
review and a proposed measurement contract, not an experiment result.

Source reviewed: faec649bd585f8d397601fc6e0a485bc13d63f05, adopted shop budget
on. The rejected proportional experiment ed0bd67 is not the baseline.

## Current feedback and product gap
`src/lib.rs:239–295` resets jobs daily. The shared target is population on day
zero and floor((population + yesterday affordable retail demand)/2) afterwards.
Farm worker need is ceil(max(0,target-global grain)/8); mill need is
ceil(max(0,target-global food)/7); shop need is ceil(target/6).
The remaining need is distributed across remaining sites, subject to site
capacity, money and available adults; it is decremented by actual hires, so
unfilled hiring can pass to subsequent sites. Site order rotates daily.

This is not a firm sales forecast. There is no EMA, order book, price-dependent
profit expectation or firm-specific investment decision. Capacity and wage are
fixed in this path. `docs/economy.md` proposes firm forecasts and profit-driven
entry/expansion/exit; these are still missing. Those changes need ownership and
accounting design, so they should not be bundled into a shortfall patch.

The current goods signal is also broader than what can reach the market:
`World::stock` sums all accounts (line224). Mill hiring deducts all FOOD,
including retail stock. Mills can sell old food without today's workers
(lines421–427), whereas shops can offer at most workers*6 (lines432–453).

## Narrow mechanism supported by code
A shop with opening cash < its wage cannot hire a single worker. Under current
rules it then offers zero, receives no sale cash, buys no new stock, and has no
other incoming firm transfer. Distributions only remove excess firm cash
(lines314–335). Its inventory can remain indefinitely, while continuing to
reduce the aggregate mill hiring signal. This statement is conditional on the
current rules and unchanged wage; future loans, transfers or reopening actions
would invalidate the absorbing-state argument.

Algebraic witness, not a simulated/reachable-state claim: take target70, total
opening FOOD70, with60 held by such shops and10 elsewhere. Current initial mill
worker need is0. Deducting only the other10 would give ceil(60/7)=9. These9 are
requested workers, not actual hires, output or improved consumption. Cash,
labour, grain, shop capacity and demand may prevent any benefit. Idle but
cash-viable shops are deliberately not counted as permanently inaccessible.

## Proposed observation contract
Keep the baseline transition and snapshot format unchanged. At the exact
opening/labour boundary record:
- day, population, previous retail affordable demand, actual target;
- opening FOOD partitioned by Farm/Mill/Shop/POP/other, checking sum equals
  World::stock(FOOD);
- per-shop account ID, opening cash, wage, FOOD and cash<wage flag;
- B = sum opening FOOD at shops with cash<wage;
- original initial mill need N0=ceil(max(0,target-totalFOOD)/7);
- shadow initial mill need N1=ceil(max(0,target-(totalFOOD-B))/7);
- N1-N0, plus actual mill/shop planned and paid workers, cash-limited and
  supply-limited inputs, actual food production, retail supply/demand/trade,
  and total resident need at settlement.

The shadow number is a signal diagnostic only. Do not substitute it into
hiring, simulate a shadow labour allocator, or call 7*(N1-N0) recoverable output.
Record firm IDs to distinguish repeated trapped firms from changing daily
counts. A daily count multiplied by a window length cannot establish identity.

Five seeds42,7,1234,2026,9001;1000 POP groups;100 firms per sector;36500 days;
shop budget on. Report both final365 and final1000 days, as well as first/last
occurrence over the run. Retain raw integer daily rows and per-shop records for
the two nested windows without double-counting. Ordinary and observed replay
must produce identical snapshots at each observed day; sums must reconcile.
All actual build/test/simulation/analysis runs require a fresh named machine
slot and lockrun. No run has been performed for this audit.

Proposed priority gate, to freeze after review and before measurements:
on the same at least3/5 seeds, in BOTH windows,
sum(7*(N1-N0))/sum(resident need) >= 0.005, and positive B and positive N1-N0
occur on at least half the days. Use integers/rationals, not rounded displays.
This arbitrary engineering screen ranks work; it is neither a welfare target
nor an upper bound. If it fails, close this candidate without a policy trial.

If it passes, separately register a paired trial changing only the inventory
term in the mill need signal: totalFOOD becomes totalFOOD-B. Keep farm/shop
signals, cash budget, prices, wages, actual inventory and trade untouched.
Removing B from a planning signal neither destroys stock nor makes it tradable.
Before that trial, freeze food coverage, wage/employment, cash distress and
food-distribution protections; do not borrow the failed allocation gates as a
post-hoc success definition. A signal mismatch alone does not justify adoption.

## Review requested
Check the cash-absorbing premise against every incoming firm transfer, the
opening timing and integer formula, potential overlap/double counting, and
whether the observation distinguishes requested labour from realizable supply.
Recommend accept/correct/reject the measurement contract. No compilation or
simulation is needed for this review. No research novelty or performance claim.

## Frozen review amendments (before execution)
Accepted review872ffad1 with correction19d2fa11 confirmedd4d1674f.
B_budget is disjoint from B: cash>=wage AND cash < wage +
max(0,6-openingfood)*currentwholesale, only with shop budget on. It tests
intrinsic one-worker affordability, NOT budget_affordable==0 (which is capped
by planned workers). It is secondary and excluded from every gate.
Denominator is same-day sum POP residents at retail settlement, before monthly
demographics. Assert opening POP FOOD zero and inventory partition equality.
Any future policy trial must preregister grain procurement and conversion of
additional mill hiring to food output, not count hiring as output.
Gate unchanged: same>=3/5 seeds pass both nested windows, exact numerator ratio
>=1/200 and positive B AND positive deltaN on>=half days in each window.
Export all36500 daily rows per seed and100000 final1000 shop rows per seed;
the final365 slice is selected from that same raw table. Baseline snapshot
comparison on each final1000 day (5000total), plus deterministic fixture.
No policy trial or adoption is authorized by passing this priority screen alone.
