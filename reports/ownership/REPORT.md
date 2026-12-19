# Isolated business ownership settlement delivered

Measured source: 740fe38e9840b8626915e864ceeedc4f4333a3d5, based on adopted local 4f1d346. No World policy changed. No GitHub push or main merge.

## Implemented

The new ownership module stores separate company and owner cash, fixed issued shares, controller/account authorization maps, reserved share-sale offers, an explicit clock and accepted command sequence. Existing-share purchases pay the seller; sole-owner contributions pay the company; cash distributions pay owners. Each command operates on a temporary copy and commits only after successful validation. Failed commands preserve balances, reservations and sequence.

Offers reserve shares, designate a permitted buyer, expire after an inclusive expiry day, and support seller cancellation. Repeated acceptance cannot charge again. Distributions use exact integer largest remainders with account-ID tie breaking. Multi-owner distributions are scenario-only; player-facing distribution and contribution commands require sole ownership.

OWN1 snapshots preserve the entire isolated state and outstanding offers. Loading validates identities, ownership totals, reservation limits, nonnegative cash, closed cash total, duplicate keys, canonical order and input length. This is a distinct format, not a reassignment of any World rules code.

## Validation

58 tests passed: 43 core tests (including 11 new ownership tests), 9 World snapshot tests and 6 bridge tests. The ownership tests include sale/contribution/distribution reconciliation, unauthorized and duplicate commands, over-reservation, cancellation/expiry, insufficient funds, rollback when a later distribution recipient overflows, maximum cash/share arithmetic, save/restore/continue equality, malformed/truncated saves, and 1519 small allocation cases checking conservation and floor/ceiling quota.

Both release test commands exited 0 on the first run, 2026-12-15 02:38:25–02:38:50 UTC, in the named 74a2daf6 slot under lockrun, nice 10, four jobs and a 160-second runner deadline. This is correctness validation, not a performance measurement. Original receipts remain in the local ownership-raw-1 evidence directory; packaged evidence replaces only the absolute checkout prefix in compiler output with <checkout>. The hash manifest describes packaged files. rustc/cargo versions are recorded in evidence/TOOLCHAIN.txt.

No paired policy trial was run because this module is not called by World. Existing tests include legacy policy and snapshot replay checks. Author static review is in REVIEW.md; no independent review was performed.

## Practical boundaries and next step

This is a core building block, not playable individual ownership. It has a separate fixture ledger and cannot yet spend an economic-world account. The trusted host supplies controller identity and invokes scenario operations; this is not a network authentication system. Snapshots are validated data, not authenticated documents. No banking, liabilities, inventory cost basis or profit-based dividend calculation is implemented. Copying state per command prioritizes atomicity; scalability has not been measured.

Before integration, specify separate individual identity/labor/consumption, initialization funding, landlord ownership, immutable starting firm holdings, command timing, and compatibility for legacy codes 0/3. Adding shares alone does not justify replacing the old pooled distribution rule. Any new allocation policy needs its own preregistered paired evaluation. Browser work remains frozen.
