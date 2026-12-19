# First matrix attempt: incomplete, manually stopped

Source7635027, slotba24fe1c15:24–16:08UTC, noticeeedac86e. Raw receipt:
deliverables/hiring-matrix-raw-1/RECEIPT.json. Started15:24:21; stopped15:29:30.
The wrapper exited130 on SIGINT and killed its example process group (exit-9),
then wrote its receipt and released the lock. Releaseba7a3bc6 confirmed no
remaining runner/example process. This was NOT an elapsed2400-second timeout,
and no accounting/replay assertion had failed. It is an incomplete attempt.

Only28of360paths had completed in about5minutes. At that observed pace the full
panel was unlikely to fit the remaining window. I stopped it early rather than
spend the whole window or reduce the frozen panel. Partial CSVs, logs and28final
saves are preserved unchanged; no economic gate was evaluated or claimed passed.
No re-run took place in the remainder of that released window.

Source inspection found avoidable repeated work: for every firm, it rebuilt
eligibility data, initialized a fresh prefix tree and scanned all accounts
for payments. The optimized version builds the stable account ordering and adult
prefix tree once per day, updates only sampled adults, temporarily masks the
restricted singleton for an ineligible sector, then restores its unspent weight.
It accumulates only touched accounts and settles them in the same sorted order.
Full account rows are materialized only for requested audits. The policy, budgets,
random algorithm, accepted/rejected draw sequence and actual wage transfers must
remain exactly identical, not merely statistically similar.

Before the second matrix, tests compare incremental versus rebuilt allocations,
remaining weights and exact RNG states over multiple firms and restrictions.
The full matrix analyzer additionally matches every complete CSV line emitted by
this first attempt and all28completed final saves byte-for-byte. A torn final
CSV line, if any, is retained but cannot be parsed as a completed observation.
No gate, world seed, hiring seed, source position, strategy or horizon changes.

The prior106-test preflight and1800-row legacy reproduction passed first try.
Those results predate this optimization; new tests and a fresh named slot are
required before claiming the revised implementation validated.
