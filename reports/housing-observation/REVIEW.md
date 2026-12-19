# Author source review before execution

Engine/exporter/analyzer source e9cbd58; frozen contract0ed97f9.
No independent reviewer. No test or execution result at this point.

The only engine additions read phase state and populate transient records.
Settlement arithmetic, housing order, price update, cash transfers, world RNG,
hiring RNG, lifecycle and serialization code are unchanged. IND5 explicitly
forwards the new record; old formats serialize no new fields. The pre-housing
hook runs after the next food quote is established and before housing settlement;
post-housing reads the next rent quote. Closing captures post-pool/pre-estate cash.

Nominal demand comes from opening household counts (before end-of-tick monthly
changes); affordable demand and paid units are summed from actual PopDay records.
Daily independently cross-checks demand/occupancy/receipts. Housing queue rank is
recomputed from its own rotation and earlier actual allocations, not lottery rank.
No second clearing or random draw is performed.

Tests extend existing observer checks across food shortages, monthly survival,
retirement/death and command rollback. Added fixtures cover zero housing supply,
unaffordable housing/food and rent bound/equality integer behavior. The frozen
12-path exporter checks receipt and save parity daily, canonical reload and cash
conservation. Python compares every old column and all final saves, recalculates
rent adjustment with signed truncation and preserves all six original failures.

Bounded driver: sequential commands, builds jobs4, test threads4, total600seconds;
child process groups killed on deadline/interruption, first nonzero stops. Raw
attempt directories are new-only and retain each command output plus a receipt.
A fresh named slot is required before executing; none granted by this document.
