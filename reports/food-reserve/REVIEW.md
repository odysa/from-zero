# Task39 author source review — not an independent review

IND6 wraps a canonical IND5 payload, includes all36 envelope bytes in the size
limit and commits only after the complete candidate passes that limit. Controller,
sequence, terminal/lifecycle validation stays in IND3; RNG lives inside IND5 and
is rolled back together with the candidate. No serialization layout changes below
IND6. No new random source or public policy-stripping accessor.

One private policy travels through the existing hiring run into housing. The
housing budget uses the updated retail quote and settlement-time population.
Cash-affordable housing remains distinct from submitted demand. Stock/rotation,
price adjustment and transfers retain their existing implementation.

Transient stage forks clone the pre-housing World, execute both housing policies,
and compare full state after normalizing only the ledger and next rent; each
fork conserves ledger total. Python ordered replay is still required for the
full panel. New boundary and wrapper tests are prepared; no results yet.

Before economic conclusions, execute the fixed600path driver, independent
replay and all frozen old-output checks. Controlled retirement/death fixtures
and the bounded driver are now implemented.
No adoption, publication or welfare claim.

## First preflight, b3ec402
Compiled successfully.98/99core tests passed; new boundary fixture failed because
signed saturating_sub(1) on zero produces -1, not zero. Corrected fixture to
max(0,R-1). Raw preflight-1 retained; no retry in the released slot. Added controlled
IND6 survival/retirement/death/estate/terminal and monthly-bound rollback fixtures.

## Second preflight, ba261c4
100core+9snapshot+6bridge tests passed;1800legacy rows byte-identical.
First failed fixture and all logs retained. Independent reviewer not used.
The full driver builds first, reproduces all12task37 phase paths separately,
then runs600IND5/IND6paths with at most4processes. Old300IND5rows/final saves
and10corresponding task37 phase paths are also checked within the panel.
Per-path completion manifests contain source/binary/output hashes; resumptions
require all to match. Partial paths are never merged. The deadline kills active
process groups. Every mechanical error stops the attempt. Economic gate failures
are results, never reasons to truncate the panel.
Full panel and independent Python replay are still unexecuted.
