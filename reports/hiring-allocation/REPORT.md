# Weighted personal hiring: correct implementation, default adoption rejected

Measured engine7acabb0; initial implementation7635027; continuation/export driver
1785a08b143ece608b33f4008ef4aaeabbc47cd2. Contract785fab4, explicit IND4 control.
Author review only. No independent reviewer, public push or performance claim.

## Decision

Keep HiringScenario/IND5 as an opt-in experimental mode. Do not adopt this rule
as the default. The complete frozen panel passes mechanical checks and the
employment/aggregate protections, but fails the personal-food protection in six
of300 treatment/control comparisons at1001days. Those players lose6–17food days;
the predeclared maximum permitted loss was5. No gate or seed was changed afterward.

The change sharply reduces the old dependence on source position. Under AnyJob,
first360day median employment across five hiring seeds is251–265days in all20
world/source cells, above the90day minimum. Across the four source positions,
that median's range falls from360days to0,0,1,0,9days for world seeds
42,7,1234,2026,9001 respectively. All five meet the75% reduction requirement.
This does not establish equal wages, guaranteed employment or lifetime welfare.

## Personal outcomes

Ranges below cover all five world seeds; treatment ranges additionally cover
all five hiring seeds. These are sensitivity ranges, not confidence intervals.
Every path remained alive and working-age for all1001days. No paths were censored.

| Source index | IND4 jobs, first360 | IND5 jobs, first360 | IND4 food days, first360 | IND5 food days, first360 |
|---|---:|---:|---:|---:|
|0|2|236–273|182–188|360|
|250|252|236–273|360|360|
|500|360|236–273|360|360|
|999|0|236–271|182–189|360|

Across AnyJob treatments, longest seeking-but-unmatched spell is3–6days over the
full1001days. Corresponding controls have longest spells335–410days. All100
AnyJob treatment paths get food on1001/1001days, with695–757employed days. Mixed
strategies retain their original Rest and sector restrictions; they are not
silently replaced by AnyJob in the protection checks.

All six failed comparisons are world seed2026, source500, horizon1001. Both
control strategies get food on1001days. Strategy1 is the original mixed schedule;
strategy2 is the predeclared shifted mixed schedule.

| Strategy | Hiring seed | Control jobs | IND5 jobs | IND5 food days | Food-day delta |
|---|---:|---:|---:|---:|---:|
|Original mixed|0|435|353|984|-17|
|Original mixed|1|435|361|992|-9|
|Original mixed|3|435|351|995|-6|
|Original mixed|4|435|316|993|-8|
|Shifted mixed|1|431|362|990|-11|
|Shifted mixed|4|431|339|993|-8|

Their reported missing food is entirely unaffordable need, with zero affordable
unserved food. This identifies the recorded access category, not a decomposition
of how wages, prices, transfers and purchase timing caused each gap. In the worst
pair, wage income falls130500c→105900c while pool transfers rise115010c→337532c;
closing cash falls24888c→160c. Larger total nominal inflow alone therefore does
not establish affordability. A follow-up must inspect daily prices/expenditures
and timing before choosing another rule. Do not infer a causal mechanism from
these totals alone.

## Aggregate results and frozen gates

Coverage is total food served divided by total population need over the stated
horizon. Wages are accumulated economy-wide wage payments. Differences below
compare each of300 treatments with its own IND4 control, reused across five
hiring seeds. Sources and hiring replicates are not independent world economies.

| Horizon | Coverage change (percentage points) | Aggregate wages change | Personal food-day delta |
|---|---:|---:|---:|
|360days|+20.2705 to+20.8007|+19.5335% to+20.1485%|0 to+179|
|1001days|+17.3960 to+18.3525|+16.3484% to+17.4038%|-17 to+208|

The improved aggregates do not override individual losses. Of300 comparisons,
150 improve personal food days at360days and200 improve at1001days; the remaining
comparisons include ties and, at1001days, losses. Full per-replicate results,
sector jobs/wages, seeking spells, transfers, cash and populations are in
summary.csv and comparisons.csv; no seed is omitted.

| Frozen gate | Result |
|---|---|
|AnyJob median employment≥90/360 at every world/source|20/20pass|
|Source-position median range reduced≥75% in≥4worlds|5/5pass|
|Every pair: coverage≥control−0.5pp and wages≥99%control, both horizons|600/600pass|
|Every pair: personal food≥control−5days, both horizons|594/600pass; six failures above|
|Censored pairs|0|
|Overall screen / default adoption|FAIL / not adopted|

## Implementation and compatibility

For each firm in existing order, select from remaining eligible adults with
probability proportional to each account's remaining adults, without replacement.
Use a checked prefix-sum tree and a separate explicitly seeded SplitMix64 stream
with rejection sampling. No player priority, subsidy or extra random consumption
in old formats. The tree is maintained within one day; it is not serialized.
The optimization preserves the original allocation and draw stream exactly.

IND5 wraps canonical IND4 state plus a policy tag and hiring RNG. The wrapper
clones, validates and checks total envelope size before committing; invalid
commands, bounds, envelopes and terminal advances preserve all state. Old
World/IND1/IND2/IND3/IND4 future behavior remains unchanged. Conversion is explicit;
there is no mutable-inner or policy-stripping public API. Lottery observations
use their own eligibility/budget fields, not fabricated legacy queue ranks.

## Validation evidence

- Initial preflight:106tests passed on the first attempt. Optimized preflight:
  107tests (92core,9snapshot,6bridge), also first-attempt pass. Both reproduce the
  original1800 lifecycle CSV rows byte-for-byte. No failed test was discarded.
- The final fixed panel contains60IND4 controls and300IND5 treatments, each1001days:
  360360unique daily observer/plain receipt and canonical-save comparisons, with
  daily cash, food and pooled-transfer checks. All60060historical IND4 daily rows
  match every original column.
- Same-state checks cover1800policy forks and540000firm rows. Each firm hires
  min(budget,eligible adults); AnyJob labor-stage totals preserve hires and wages.
  An independently coded Python linear-prefix sampler reproduces1800selected
  complete firm allocations, including random draws/rejections. This is separate
  code by the same author, not independent human review.
- All28980complete emitted daily rows and28final saves from the first unoptimized
  attempt match exactly. The continuation also reproduces all previously complete
  control rows and saves before merging. Exact small allocation/rational choice
  tests, golden RNG, sparse IDs, rollback and controlled late-age fixtures cover
  edge cases. These young1001day paths are not full-lifetime validation.

## Execution history and reproducibility

Two serial runs were stopped deliberately for execution cost, with all partial
evidence retained. Neither reached its hard deadline or reported an assertion
failure. Attempt1 stopped after28complete paths at15:29:30Z; attempt2 stopped
after143complete paths at16:03:00Z. See ATTEMPT-1.md and ATTEMPT-2.md. Do not
present either as a completed matrix or a failed economic screen.

Continuation authorization8872a2db supplied16:04–16:28UTC,1200seconds total,
lockrun/nice10, build jobs4 then at most four simulations. It ran16:05:03–16:14:15Z,
exit0. It retained119complete treatment paths, regenerated all60controls/audits,
and ran181remaining treatments. Merge requires360unique ordered paths and final
saves; PROVENANCE.json records each source and save hash. Repeated controls are
validation work, not extra observations. Bounded description and packaging also
passed; release068b26ea verified no lock/processes at16:14:35Z.

Evidence is under evidence/: preflight-1,preflight-2,matrix-1,matrix-2,continuation.
The final matrix, summary.csv, comparisons.csv, GATES.json, RESULTS.json and
DESCRIPTIVE.json are in continuation/. Raw worker outputs and both interrupted
attempts remain included. HASHES.json covers873files,440038537packaged bytes;
16text files redact only the workspace prefix. CSVs and binary saves are unchanged.
Raw/packaged hashes are both preserved. Toolchain outputs and command receipts
are included. The package is local, not publicly pushed.

To regenerate from scratch, use the pinned optimized source and serial
run_validation.py preflight/matrix modes under a newly authorized resource
window. To reproduce this continuation, use1785a08 and run_continuation.py with
the preserved terminated matrix-2 input; paths in receipts identify the original
layout. The analyzer also expects preserved matrix-1 and the delivered IND4
reference. See CONTINUATION.md for partitioning and provenance rules. Runtime
cost was operationally significant; no throughput comparison was measured.

## Next core step

Keep the candidate opt-in and preserve the failed gate. Next prepare a separate,
read-only audit of the six failing pairs and matched passing mixed-strategy
pairs: reconcile daily wage/transfer inflows, food prices, expenditure and cash
before purchase; locate the first divergence and unaffordable day. Freeze those
questions before proposing a new policy. Do not tune seed, food-loss threshold
or current candidate to rescue this screen. Browser, ownership integration,
banking and capital markets remain outside this tranche.
