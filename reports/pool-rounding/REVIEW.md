# Author review before execution

Base962ed78; no independent reviewer. All previous modes pass Legacy through a
private tick parameter; default/serialized World codes remain unchanged. The
legacy unobserved transfer loop is retained exactly. Observed legacy calls use
the mathematically identical floor-plus-final-residual allocator; daily old
observer/plain replay and matching all60060 delivered matrix rows check this.

Largest-remainder allocation validates unique bounded accounts, positive bounded
weights, pool/day/count bounds, computes in i128 and validates conservation and
strict quota error on every allocation before transfers. With supported counts,
total adult weight <=10^14 and P<=i64::MAX; products and accumulated absolute
errors fit i128. Each payment <=pool, recipient balances plus pool <=conserved
initial cash, so transfers remain inside ledger money bounds. Sorting ties by
stable account IDs is deterministic and consumes no RNG. No-adult path exits
before collecting firm excess in both modes.

IND4 contains canonical IND3 state and one explicit future-policy tag. Inner
state is private; the new wrapper does not expose a mutable ledger. Legacy
constructors/loaders cannot accidentally activate the new rule. Explicit
from_legacy preserves existing cash and receipt; it changes future ticks only.
The wrapper executes on a clone, including a full envelope-size check before
commit. This adds serialization/clone overhead; no performance claim is made.
Tests use a private reduced-size cap to exercise rollback without allocating
64MB. All production constructors/loads/advances enforce the real size bound.

Tests cover small exhaustive allocation, boundary amounts, sparse/permuted IDs,
malformed input and envelopes, source singleton/empty group, no-adult collection,
monthly survival/retirement/death, same-state economics and both RNG states,
terminal and numeric-limit rollback. Controlled late-age fixtures are not full
lifetimes. Full paired matrix checks daily observer/plain canonical bytes in
both modes, cash-flow reconciliation and every-account quota bounds. Selected
full recipient rows are independently checked in Python, including tie ranks.
All-day totals and recipient bonus counts plus120final saves are preserved;
only selected days retain every account row. Future deterministic regeneration
uses the pinned source/inputs. No policy default or welfare gate is introduced.

Validation runner: serial commands, jobs4,480second total hard deadline, child
process groups killed on timeout, first nonzero stops without retry. Run only in
fresh named slot under lockrun/nice10. Reproduce old1800CSVrows byte-for-byte,
match all60060 prior personal-access rows, then describe both360/1001 horizons.
No execution result is asserted in this pre-run review.

Execution result: first run passed98tests,120120daily byte comparisons,
360same-state forks,720independent full-allocation checks and60060old-row matches;
legacy1800CSVrows byte-identical. No failed execution or rerun. Controlled late-age
cases are fixture tests only. All120trajectories reached1001days alive. Report
keeps lost source999 food access and mixed aggregate changes visible. Default
adoption remains separate; retain explicit opt-in for the next isolated trial.
