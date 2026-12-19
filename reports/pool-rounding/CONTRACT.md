# Conserved pooled-transfer rounding contract

Task31; source base ac5d277. Design and source review only: no implementation,
new simulation, test result, independent review or adoption claim.

## Problem and scope

`World::dividends` in src/lib.rs takes excess firm cash into the landlord account,
then distributes that pool by adult headcount. Every recipient except the final
adult-bearing POP receives its floored exact quota; the final recipient gets all
cash left over. Personal-access evidence (reports/personal-access/REPORT.md,
measured239b011) shows the source999 singleton can receive accumulated rounding
remainders. This is pooled domestic cash recycling, not an OWN1 equity dividend.

Replace only allocation of that already-collected pool in a new opt-in lifecycle
scenario. Keep firm buffers, pool collection, adult weights, market order,
hiring, prices, demographics, retirement, estate and RNG calls unchanged.
Ordinary World, IND1, IND2 and IND3 retain their existing behavior and bytes.
No queue reform, pension, bank, securities or browser work belongs here.

## Exact allocation rule

At the existing distribution stage (after housing, before NPC demographics and
personal monthly events), collect each eligible POP's unique account and positive
adult count w_i. Let n be eligible accounts and W their total adult weight.

* If n=0, preserve the existing early return: no excess firm cash is collected,
  the landlord retains cash, and daily distributions remain zero.
* Otherwise collect exactly the legacy firm excess and read landlord pool P.
* Compute q_i=floor(P*w_i/W) and r_i=(P*w_i) mod W in i128.
* Let R=P-sum(q_i). Allocate one additional cent to exactly R accounts, ranked
  by descending r_i. No account receives more than one additional cent.
* Break equal-remainder ties deterministically: sort eligible accounts by
  ascending stable account ID, rotate this list left by (opening world.day mod n),
  and use each account's rank in that list as the secondary key.
* Transfer q_i plus its zero-or-one residual cent from landlord to each account;
  record daily distributions=P. No random draw or persistent rounding debt.

Use opening world.day, not the incremented receipt day: day1 uses offset0.
Sorting account IDs avoids making an unrelated POP-vector permutation alter an
allocation with the same accounts/weights/day. It does not make account creation
order economically irrelevant. The singleton has a high account ID at every
source position; it must not receive a special player tie preference.

## Guarantees and limits

For positive W, sum(P*w_i/W)=P, so R is an integer with 0<=R<n. Selecting R
accounts conserves P exactly and makes each payment its exact quota rounded
up or down; absolute error is strictly less than one cent (zero for an integral
quota). When R>0 there are enough strictly positive remainders, so no integral
quota gets an extra cent. Zero pool and one-recipient cases follow directly.
This eliminates accumulation of everybody else's rounding error in one account.

It is an account-level largest-remainder rule. It is NOT invariant to splitting
or merging households; it does not guarantee equal cumulative error per adult,
monotone payments as P changes, or improved food access. Rotating tie priority
only rotates exact ties. Unequal remainders can repeatedly favor the same group,
and eligibility changes alter the tie cycle. Do not advertise general fairness
or remove all source-position effects: hiring order remains unchanged.

Worked arithmetic checks, not execution results:

* P=1, weights=(60,60,1): legacy gives (0,0,1); new gives (1,0,0) at day0 and
  (0,1,0) at day1. The singleton's smaller remainder does not win a tie.
* P=100, weights=(1,1,1): base=(33,33,33), R=1. Across days0,1,2 the extra cent
  rotates among the three accounts, if membership and weights remain unchanged.
* P=10, weights=(1,2,3): base=(1,3,5), remainders=(4,2,0), R=1; result=(2,3,5).
* P=0 pays zero to everyone. One eligible account receives P. No eligible
  accounts retains the legacy no-collection behavior above.

## API and persistence boundary

Introduce `individual::pool_rounding::PoolScenario` as an opt-in wrapper around
LifeScenario. Its constructors explicitly select this rule. Public LifeScenario
constructors and loaders remain legacy; there is no new default switch.
Implement one private policy parameter through lifecycle tick/advance, with
all existing entry points supplying Legacy and the new wrapper supplying
LargestRemainder. Do not duplicate economic tick or lifecycle logic.

The wrapper offers new, advance, advance_observed, save/load and read-only
personal getters analogous to LifeScenario. A named `from_legacy` constructor
may clone a validated LifeScenario for explicit paired one-day comparisons or
intentional conversion. It does not modify that original scenario, reallocate
past cash, rewrite its last receipt or consume RNG. Only future ticks use the
new rule. There is no implicit conversion, public mutable access to the inner
World, or automatic downgrade on load.

Canonical IND4 envelope: ASCII magic IND4; little-endian u64 version=1;
u64 policy=1 (this exact rounding rule); u64 inner byte length; canonical IND3
payload; trailing u64 FNV-1a64 of all preceding envelope bytes. The inner payload
contains the one authoritative World ledger plus existing lifecycle state; it
is a state encoding, not the execution policy. No duplicate cash ledger.
The wrapper's save returns only IND4. An extracted inner payload would have
legacy future semantics; it is not a supported policy-preserving export.

Load rejects wrong magic/version/policy, checksum/length errors, trailing bytes,
noncanonical inner saves, unsupported bounds and oversize envelope. IND3 rejects
IND4 and IND4 rejects bare IND3; deliberate conversion uses from_legacy instead.
Total envelope size must be <= snapshot::MAX_SAVE_BYTES; construction and advance
must preserve a savable state at this bound. Unknown policies must never fall
back to legacy. Existing world policy codes0/3 are unchanged: those encode a
separate procurement rule, not this lifecycle wrapper's allocation policy.

Last receipts continue to describe the tick actually executed, including a
legacy receipt just after explicit conversion. No retrospective claim about
which policy created that receipt is inferred from IND4. Rejected commands and
post-validation failures leave all save bytes, sequence and RNG unchanged.
Use the existing clone/validate/commit transaction, extending it to the wrapper.

## Implementation and mechanical acceptance

1. An isolated allocation helper takes bounded (account, weight), pool and day,
   producing payments before transfers. Validate uniqueness, positive weights,
   nonnegative pool and range/cast bounds. Keep i128 products/sums until checked
   conversion. Existing snapshot headcount/account limits fit i128; no floats.
2. Table tests cover the examples, exact quotas, tied/unequal remainders, sparse
   account IDs, vector permutations, day wrap modulo n, zero pool, one/no eligible
   account, changing weights and largest supported values. Exhaustive small
   cases compare against a separate rational/integer reference: conservation,
   floor/ceiling bound, correct winner ordering and at most one residual cent.
3. Full stage fixtures compare legacy/new from identical pre-distribution state:
   collected firm cash, total pool and aggregate cash unchanged; only recipient
   cash differs. No-adult states must not collect firm excess. Include an empty
   source group and the last singleton; weights are sampled before demographics.
4. Lifecycle tests include working age, retirement and death boundaries. A person
   retiring/dying at month's end still gets its eligible daily transfer first;
   a death's estate includes it exactly once. Already-retired adults=0 gets none.
5. All existing tests and archived format fixtures pass unchanged. Reproduce
   delivered lifecycle1800 rows byte-for-byte on the old path. Old observer/plain
   parity continues; new IND4 observer/plain and save/load continuation agree
   every day. Include malformed policy/envelope and atomic-rejection cases.
6. On same-state one-day forks, pre-distribution wages, goods, housing, prices,
   collected pool and RNG are identical. Only cash allocation and resulting
   receipt/estate cash differ; later multi-day effects are allowed and measured.

## Frozen descriptive comparison before default consideration

Reuse personal-access's five seeds42,7,1234,2026,9001; source indices0,250,500,999;
AnyJob/original mixed/shifted mixed strategies; 1001days or terminal death.
Run paired old/new from identical initial conditions (60 pairs). Preserve
source revision, commands, first failure, all daily aggregate/personal rows,
final saves and hash manifests. RNG equality is required on same-state one-day
forks, not assumed indefinitely if state-dependent draw consumption changes.

Report for both first360days and full horizon: per-account quota error max and
sum, residual recipient counts, personal transfers/wages/food days/closing cash,
aggregate population/food coverage/wages/paid workers, and death/censor counts.
For fixed opening eligibility, verify corrected quota error <1cent for every
recipient/day. Explain definition and denominators when population changes.
Record before-pool P and W plus personal q/r/bonus; keep full recipient fixtures
and selected traces sufficient to audit tie order. Personal receipt delta alone
cannot prove all-account rounding bounds; check them inside every allocation.

This tranche's acceptance is mechanical removal of the residual concentration,
exact accounting/replay and unchanged legacy behavior. The matrix is descriptive:
no welfare threshold or adoption decision is asserted here. A loss of the old
source999 windfall is expected, not evidence of a coding regression; new food
hardship must still be reported plainly. If invariants or legacy reproduction
fail, stop and preserve the first failure. Do not silently redefine gates.
After implementation and evidence review, decide default adoption separately;
only then consider a separate hiring-scheduling trial.

## Review record

Author source review checked src/lib.rs distribution/tick ordering,
src/individual/life.rs clone transaction/IND3 loader and src/snapshot.rs bounds.
No code was changed or executed for this contract. It supplies an explicit,
reviewable implementation target; it does not report successful tests. Any
later build/test/simulation needs a fresh named machine slot and lockrun receipt.
