# Personal hiring allocation: isolated opt-in trial

Task33. Source base e1465fd; measured IND4 baseline841379e. This is an author
source-reviewed design, not implemented or measured evidence. No default adoption.

## Question and scope

Can hiring give a singleton the same conditional chance per available adult as
other accounts, instead of reserving long blocks of opportunities for nearby POP
groups? World::labor (src/lib.rs:242) rotates POP and firm vectors by opening day.
In individual modes it resets the POP cursor for each firm and hires up to all
available adults from each visited group. Existing personal-access observations
found accepted-sector budgets exhausted before every unmatched player's turn.
IND4 removes the separate pooled-transfer residual windfall; use IND4 in both
arms so this trial changes only hiring selection.

Preserve firm rotation, demand planning, capacity, wages, shop joint budget,
production, prices, retail order, pooled transfers, mortality, estate and player
choices. No guaranteed job, wage subsidy, preferential player rule, pension,
finance integration or browser work. Changing who earns wages can change future
market demand and therefore future firm budgets; that is an outcome to measure.

## Exact rule: weighted sampling without replacement

For each firm in existing rotated firm order, compute planned and affordable
workers using the existing code at that point in the tick. Let B be that budget.
Collect accounts in ascending stable account-ID order. An account has weight
w_i = adults_i - employed_i if it accepts this sector, otherwise zero. NPC adults
accept every sector; only the controlled singleton has the existing choice filter.
Already retired players act as Rest. No adult may be hired twice in one day.

Set A=sum(w_i), H=min(B,A). Repeat H times:
1. Draw a uniform integer r in [0,A) from the independent hiring stream below.
2. Select the first account whose inclusive cumulative weight is greater than r.
3. Increase that account's hires by one; decrement its weight and A by one.

Settle the accumulated per-account hires at this firm's existing wage, preserving
ledger transfer semantics. Update employed, firm workers, wages and sector need
exactly as the existing loop does. Rebuild eligibility for the next firm; people
who rejected one sector remain eligible for another. For B=0 or A=0, consume no
random values. There is no special shortcut for A=H: consume the H selections,
which is part of this policy's reproducible stream contract.

Use a Fenwick tree or equivalent checked integer prefix-sum structure, O(groups)
working memory and O(H log groups) selection per firm. Do not materialize a vector
of individual adults. This is potentially much slower than batched legacy hiring;
no performance claim or general-scale deployment follows from this experiment.
Budget runs with hard timeouts; retain an incomplete first attempt if it exceeds
its slot. Do not reduce evidence after seeing outcomes.

Conditional on the eligible opening set for one firm, every adult has inclusion
probability H/A under uniform draws, and each group's expected hires is H*w_i/A.
This is a conditional mathematical property, not a guarantee about any fixed
pseudorandom seed, lifetime employment, food access or equal wages. Earlier firms
still choose first, sector restrictions still matter, and wages differ by firm.
Splitting groups preserves the distribution of total hires for equivalent adults,
not necessarily the realized path under the same stream/account ordering.

## Random stream and persistence

Use the existing SplitMix64 next() algorithm (src/lib.rs:92) in a new dedicated
hiring Rng. Do not use its modulo-based rate() function for uniform index draws.
For positive bound A <= u64::MAX, compute threshold=A.wrapping_neg()%A; repeatedly
call next(), rejecting x<threshold, and return x%A for the first accepted x.
Check adult sums with wide integers before conversion. Track raw draw count and
rejection count in transient diagnostics. Uniformity is the ideal-random-draw
property; SplitMix64 is a deterministic simulation generator, not cryptographic.

The API requires an explicit hiring_seed:u64. Initialize hiring state directly
from that seed; it is separate from world and personal mortality RNGs. All u64
states are valid. Failed transactions roll back all three streams. Observation
and serialization never consume draws. Exact algorithm and draw-consumption
order above are versioned policy behavior.

Introduce HiringScenario / IND5, with explicit new(..., hiring_seed) and
from_pool(&PoolScenario, hiring_seed) constructors. Conversion clones validated
state, preserves the last receipt and all balances, and changes future ticks only.
Do not expose mutable inner World or a policy-stripping conversion. Retain one
ledger and reuse the lifecycle transaction with a private hiring-policy parameter.
Old World/IND1/2/3/4 must retain their current future behavior and canonical bytes.

IND5 envelope: ASCII IND5; LE u64 version=1, hiring_policy=1,
current_hiring_rng_state, inner_length; canonical IND4 payload; trailing LE u64
FNV-1a64 of all preceding bytes. Total overhead44bytes. IND4 inner is state plus
its fixed pool policy; IND5 execution uses that same pool policy and new hiring.
Reject unknown versions/policies, malformed or noncanonical inner state, length,
checksum, trailing-byte and total MAX_SAVE_BYTES violations. Validate whole-envelope
size on construction/load/advance. Clone, validate, size-check, then commit; any
error preserves all bytes and receipts. Cross-format loaders reject; explicit
from_pool is the supported upgrade. Unknown policies never silently downgrade.

## Observation contract

Do not reinterpret legacy queue rank/at_rank/earlier_hires fields as lottery
statistics or fill them with fabricated ranks. Keep legacy AccessDay intact.
Provide a separate HiringAccessDay for IND5: existing retail/pool observations
plus per-firm order/account/sector, plan/wage limit/joint budget, eligible adults
A, seats H, player eligible flag, player already-employed flag, hired flag, paid
wage, total hires, residual budget, raw draws and rejections. Record the conditional
H/A only when the player is eligible at the firm's opening (otherwise null).
Transient full allocation rows support fixtures; don't store them in save files.
Observer/plain paths must produce identical receipts, all RNG states and IND5 bytes.

## Required correctness checks before economic interpretation

- Unit tests compare prefix selection to an independently written linear reference
  across exhaustive small weights and every possible rank. Exhaustively enumerate
  small without-replacement choice trees, with rational probabilities, verifying
  expected group hires and singleton inclusion H/A. This is not a seed-frequency
  test and not proof that a finite seed panel follows its expectation exactly.
- Fix golden SplitMix outputs and rejection-mapping cases using injected words,
  including thresholds, A=1, large valid sums and rejected words. Check zero-budget
  and empty eligibility consume zero; full hiring consumes H accepted selections.
- Zero/one/all eligible, multiple firms/sectors, Rest, single-sector choice,
  already hired, empty source group, retired/dead players and sparse IDs. Checked
  arithmetic, no negative weights, no overhire, exact wage transfers, no overdraft,
  firm capacity/budget and total cash invariants. Permuting vectors with the same
  account IDs leaves allocation unchanged for fixed firm order and RNG state.
- Same-state labor-stage forks under all-AnyJob: equal firm hires, wages and
  end-labor inventories, provided all accounts share eligibility; only recipient
  wages and hiring RNG differ. Do not require full-day retail outcomes identical.
  Restricted choices may alter firm totals; require each firm hires min(B,A).
- Keep old tests/fixtures untouched. Reproduce old lifecycle1800rows byte-for-byte
  and all60060 IND4 baseline daily rows. Every new day checks observer/plain and
  save/load continuation. Exercise rejection rollback (including wrapper size),
  month-end retirement/death/estate and terminal status. Controlled aged fixtures
  are required; 1001days from age18 is not a full-lifetime test.
- Preserve first failures and raw logs; no silent fixture/gate edits or retries.
  Author review must be labelled; independent review is not implied.

## Frozen economic panel and decision gates

Use world seeds42,7,1234,2026,9001; source indices0,250,500,999; existing AnyJob,
original mixed and shifted mixed schedules (exact definitions from personal-access
runner). Horizon1001days or terminal death. Control is IND4, with no lottery RNG.
Treatment uses hiring seeds0,1,2,3,4 for EACH of the60 cells:300 treatment paths,
60 controls. These are pseudorandom sensitivity replicates, not300 independent
world economies. Reuse each control across five hiring seeds; never count that
as five independent controls. Report every replicate and world-seed summaries.
Do not select a favorable hiring seed for release.

Preserve source/toolchain, commands, all daily aggregate/personal rows, final
saves, hash manifests and selected full firm allocations. For each arm check
cash/quantity/lifecycle invariants daily. Fork both policies from identical IND4
states on days1,2,3,30,360,1001 (where alive), with all five hiring seeds, for the
stage diagnostics; these forks are not independent economic trajectories.

Report first360days and full1001days: employed/seeking days, longest consecutive
seeking-but-unmatched spell (Rest breaks it), sector/wages, food days and food
shortfall categories, pooled transfers, closing cash, population, paid workers,
aggregate food coverage and wages. Show deaths/retirements and censoring, with
actual denominators; exclude no failed trajectories. No confidence interval
assuming independence across sources or hiring replicates.

Gameplay screening gates, fixed before implementation (not empirical facts):
1. For each world seed and source, median across five treatment hiring seeds of
   AnyJob employment in first360days must be >=90days. If death/retirement occurs
   before360, report gate not evaluable; do not count it as a pass.
2. For at least4/5 world seeds, range across the four source positions of those
   median employment counts must fall >=75% from that world's IND4 range.
   A zero control range requires zero treatment range; report separately.
3. Every complete paired cell/replicate must keep aggregate food coverage within
   -0.5percentage points and aggregate wages within -1% of its control, at BOTH
   horizons. Compare food=sum served/sum need; wages=sum wages over shared days.
4. Every complete paired cell/replicate must lose no more than5 personal food days
   at either horizon. Include mixed strategies; improvement for AnyJob does not
   excuse harm hidden by averaging. Censored pairs are reported and prevent an
   unconditional panel pass.

Any mechanical failure stops the run and blocks interpretation. Any economic gate
failure rejects default adoption of this candidate; report the failed cells, keep
code opt-in/archiveable, and do not tune in-place. Passing all gates allows a
separate adoption review only: no default switch is authorized by this contract.
If run cost is prohibitive, report feasibility failure rather than drop seeds.

## Delivery and next step

This contract is a bounded design deliverable; it does not claim tests passed,
that random hiring improves the economy, or that the game is complete. Implement
as a separate tranche, then obtain a fresh named execution slot and obey current
lockrun/resource instructions before any build/test/simulation. Public publishing
and default adoption remain separate decisions. Browser task2 remains backlog.
