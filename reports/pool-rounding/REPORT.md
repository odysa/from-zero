# Opt-in conserved pooled transfers: implementation and paired evidence

Measured source841379ec0cf98c6f6b058e173c4cb464703a4994, based on contract962ed78.
Author review only. New IND4 mode is opt-in; no existing default or archive is
changed. No external push, independent review or performance claim.

## Outcome

The new allocation removes concentration of pooled-transfer rounding residuals
in the final adult-bearing account. In all corrected allocations, each account
receives its exact adult-weighted quota rounded up or down, with error strictly
less than one cent; all pool cash is distributed exactly. Largest observed
absolute account quota error was0.998965909c in the new trajectories, versus
999.000985584c in the old trajectories. These maxima cover different evolving
states; the strict bound is checked on every corrected allocation, not inferred
from a comparison of trajectory averages.

Removing that windfall exposes the underlying personal-income problem. For an
always-job-seeking player extracted from source999, employment stays at0days in
the first360days. Food access falls from360/360days to182–189/360days across the
five seeds, while pooled transfers fall from213464–223176c to44206–44697c.
That is a material gameplay loss, even though the previous income came from an
unintended rounding artifact. Rounding correction alone is not a hiring or
food-access solution.

Decision: retain this verified rule as an explicit opt-in mode. Preserve old
modes and their future behavior. Use the corrected mode as a clearly declared
baseline for a subsequent, separate hiring-allocation investigation; no default
adoption or hiring-rule change is bundled with this delivery.

## Rule and compatibility

After housing and before demographics, collect the same excess firm cash and
landlord balance as before. Compute each positive-adult account's floor quota;
award remaining cents to the largest fractional remainders, at most one cent
per account. Equal remainders use stable account IDs with daily rotating ties.
No random draw, cash creation, pension, ownership dividend or lending is added.
No-adult states retain the existing early return before collection.

`individual::pool_rounding::PoolScenario` shares the lifecycle transaction and
one ledger. IND4 holds a policy-tagged canonical IND3 state payload. Explicit
from_legacy changes only future allocation, preserving historical cash/receipt.
Old World/IND1/IND2/IND3 entry points remain legacy. Invalid commands, envelopes,
policy tags and bounds reject atomically; observer data is transient. The new
wrapper adds cloning and serialization checks; throughput was not assessed.

This account-level rule is not invariant to splitting or merging households,
does not guarantee equal cumulative per-adult rounding error, and does not remove
hiring-position effects. See CONTRACT.md for exact tie and persistence semantics.

## Validation

The first execution passed without a correction or rerun:

- 98tests:83core (including7new test groups),9snapshot and6bridge.
- 15744 exhaustive small allocations, each checked against a separate reference
  and a permuted-account input, plus explicit zero/single/large-bound fixtures.
- 120120daily observed-versus-restored-plain receipt/save-byte comparisons:
  60old/new pairs,1001days each. All120trajectories ended alive and working-age;
  no death censoring. Controlled fixtures separately test retirement and death,
  including same-day transfer before estate, and atomic rollback.
- Old lifecycle CSV1800rows reproduced byte-for-byte; all60060old matrix rows
  matched the delivered personal-access export on the declared personal fields.
- 360same-state one-day forks compare pre-transfer hiring, retail, total wages,
  pool and weights. Tests additionally compare prices, inventory and both RNG
  states on same-state normal/month/death/retirement forks.
- Python independently verified720selected full-account allocations, including
  floor/remainder arithmetic, tie rank and winner ordering. All-day per-account
  quota bounds and conservation are checked inside the allocator. Persisted
  per-account bonus counts reconcile with daily residual totals.

Five seeds42,7,1234,2026,9001; source indices0,250,500,999; always AnyJob, original
mixed strategy and shifted mixed strategy. These are controlled scenarios, not
independent sampled people. No full-lifetime or general welfare inference.

## Personal outcomes

Always AnyJob; ranges across five seeds. Money is cents, source index zero-based.

| Source | First360 employed days old → new | First360 food days old → new | First360 pooled transfers old → new |
|---|---|---|---|
|0|2 →2|179–187 →182–188|43787–44444 →43860–44920|
|250|252 →252|360 →360|44056–44544 →44425–44767|
|500|360 →360|360 →360|43648–44430 →43777–44728|
|999|0 →0|360 →182–189|213464–223176 →44206–44697|

| Source | Full1001 employed days old → new | Full1001 food days old → new | Full1001 pooled transfers old → new |
|---|---|---|---|
|0|593–599 →591–601|794–804 →799–806|109895–113569 →105428–115159|
|250|625–637 →626–637|1001 →1001|107231–115684 →112055–114202|
|500|656–667 →655–666|1001 →1001|111967–116123 →110357–115617|
|999|587–602 →591–600|1001 →797–807|602961–613944 →109092–116602|

Ranges do not pair their endpoints. Across all60paired cells (all strategies),
new-minus-old personal food days range−178 to+4 in the first360days (14positive,
15negative,31unchanged), and−205 to+13 over1001days (17positive,20negative,
23unchanged). Full-horizon employment-day differences range−10 to+12; the first
360days change by−1 to0 across the full matrix. Subsequent cash-flow changes
can alter economic trajectories even though hiring code itself is unchanged.

Source999's always-AnyJob residual bonus over its floor quota drops from
169440–179933c to174–202c in the first360days. New source0bonuses are176–204c.
Total pooled transfers can differ by more than this direct bonus because later
pool size, adult weights and market outcomes also change.

## Aggregate effects and limits

Coverage is total food units consumed divided by summed opening daily population,
not an unweighted average of daily percentages or a final-year measure. Across
all60paired cells, new-minus-old coverage ranges−0.2372 to+0.4400percentage points
in the first360days and−0.8317 to+0.6787points over1001days. Aggregate wage changes
range−0.2283% to+0.4255% and−0.7830% to+0.6442%, respectively. These descriptive
ranges are not an adoption threshold or evidence of aggregate improvement.

SUMMARY.json contains each seed/source/strategy/mode/horizon's population,
status, personal cash/income/access, aggregate food need and service, wages,
paid-worker days, pool totals, quota-error summaries and residual counts.
The current observation horizon is1001days, not a steady-state or century test.

## Reproduction and evidence

Run reports/pool-rounding/run_validation.py with a NEW output directory and a
fresh approved slot identifier, under the machine's lockrun wrapper and nice10.
The runner serializes Rust tests, bridge tests, old lifecycle example, paired
example and analysis, with jobs4 and480second total deadline; first failure
would stop and preserve the receipt/output.

Actual slot fa0b38ef:08:42–08:53UTC on2026-12-16, following release4a86e0fe;
start notice82749f5e. Validation08:42:55–08:47:52UTC, all command exits0.
Packaging and recipient-count reconciliation also passed under lockrun with a
60second alarm. Release410c51d4; lock absent and no validation processes remained.

Raw evidence: workspace deliverables/pool-rounding-raw-1, never edited.
Packaged evidence: evidence/run-1 (147files,71929239bytes), with raw/packaged SHA256
in evidence/HASHES.json. Only the workspace prefix in textual logs/receipt is
redacted; CSV and IND3/IND4 bytes are unchanged. All120final matrix saves, daily
rows and recipient counts are retained; full recipient rows are retained only
on days1,2,3,30,360,1001 (720trajectory-days). PACKAGE.txt preserves count
reconciliation and compact descriptive summaries. Raw test stdout's trailing
blank lines are retained rather than normalized for Git whitespace checks.
