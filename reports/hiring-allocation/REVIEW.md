# Author review before execution

No independent reviewer or execution result. Contract base785fab4.

New selection runs only behind a private optional hiring context; legacy labor
wrapper, cursor and economic formulas remain intact. All pre-existing tick entry
points pass None. New wrapper owns a separate RNG; lifecycle uses one existing
ledger and post-tick validation. The outer wrapper clones before creating Run;
failed inner advance or final envelope-size check drops both mutated clones and
RNG state. Private PoolScenario::advance_hiring is callable only inside individual
modules; no public mutable inner state/downgrade is exposed.

Canonical IND5 includes44bytes of metadata/checksum around unchanged canonical
IND4 encoding. Explicit conversion validates through the old loader. Every
construction/load/advance checks total size. Existing receipts are preserved at
conversion and are not relabelled as lottery results.

Per-firm weights are nonnegative remaining adults from a validated world; sorted
account indices are computed once per tick. Fenwick totals use checked u64 sums;
snapshot bounds keep total adults below1e14 and seats<=firm budget. Each seat
reduces one positive weight. Wages equal hires*wage and cannot exceed the original
affordable payroll. Transfer order cannot affect a firm budget or eligible labor.
All populations and RNG algorithms stay unchanged. State-dependent future effects
are expected; end-of-day retail allocation need not match the old path.

The rejection sampler avoids modulo bias and consumes H accepted draws even when
all eligible adults are hired. No-bound/zero-budget consumes zero. Golden outputs,
rank-by-rank prefix reference and exact small choice-tree enumeration test the
mechanism separately from economic seed panels. Fixed seeds do not prove a
statistical guarantee. Daily observed output omits queue-hiring observations and
exports a separate probability denominator; retail retains its real buyer order.

Existing tests remain unchanged except new tests appended in the lifecycle test
module, which alone can access synthetic late-age fixtures. New tests cover
monthly survival, retirement/death and post-tick bound rollback, envelope size,
commands and save continuation. No claim of a full lifetime or performance gain.

Preflight runner: serial core/snapshot/bridge tests,1800legacy rows and byte check;
first failure stops, raw stdout/stderr and receipt retained. Requires a fresh named
slot, lockrun, nice10, jobs4 and total hard deadline. Matrix execution is separate:
no economic result can be claimed from preflight alone. Matrix runner/analysis
will be reviewed and pinned before its own execution.

Matrix review: examples/hiring.rs creates60IND4 controls and300IND5 treatments,
with hiring seeds0..4 at each world/source/strategy cell. It validates every day
against a restored plain path and exact cash/food/pool invariants. Controls are
compared against all60060 prior IND4 rows by every original column. Selected
control states yield1800forks; all540000firm rows preserve budget and eligibility.
Full allocations are limited to world42/source999/AnyJob/hiring-seed0 at six
selected control states:1800complete firm allocations. Python independently
replays those using linear prefix scans and the defined stream, including raw
and rejected draws. No population-sized person array is allocated.

The analyzer evaluates all gates as frozen, retaining per-replicate and horizon
failures; economic gate failure is a reported result, not a validation exception.
Mechanical reconciliation failure throws and stops. Censored paths do not pass.
World seeds and sources share initial conditions, and five hiring seeds are
sensitivity replicates, not independent economic worlds. Both horizons and every
replicate remain in summaries. Death/retirement counts and actual denominators
are retained. No matrix run has yet occurred.

After the incomplete first matrix (ATTEMPT-1.md), the day-local prefix tree is
reused across firms. Initial weights equal adults because the tick resets employed
to zero. Every draw decrements both the tree and that account weight; settlements
increment employed by the same counts. A disallowed singleton is temporarily zero
in both structures and restored afterward, consuming no draws for the masking
itself. The local tree is discarded after labor; no cache enters a save. Only
positive hired accounts are settled, in ascending canonical index. Audit weights
are copied after masking and before draws. Reference tests retain the original
per-firm sampler; partial prior CSV/final-save equality is a required extra gate.
No algorithmic or economic contract change, and no validated speed claim yet.
