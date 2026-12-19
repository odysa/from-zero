# Minimal business ownership contract

Status: implementation contract, not implemented or validated. Prepared 2026-12-15 for task #21. Source inspected: adopted local base 4f1d346, not rejected planning-trial 96f69d8. No build, simulation, economic result, or external publication accompanies this document.

## Product outcome and present gap

HANDOFF.md and docs/game-design.md describe an ordinary individual who earns wages, saves and operates businesses. A POP currently represents 100 initial residents, not one playable person. Its 500000-cent opening cash cannot be presented as the player's proposed $500. A genuine individual start requires separate labor, consumption and demographic representation; this contract does not silently relabel a POP.

Current source evidence:
- src/lib.rs:36–55: Pop and Firm have accounts; Firm has no ownership or identity distinct from its account.
- src/lib.rs:107–117: Ledger transfers closed-system integer cash; there is no liability ledger or inventory cost basis.
- src/lib.rs:315–336: each firm pays half of cash exceeding capacity*30000 into the landlord account. This pool also contains housing receipts. All is distributed by current adult counts, with the last eligible POP receiving the remainder. Daily.dividends therefore includes rental receipts and is not corporate profit.
- src/diagnostics.rs: FirmDay already reconciles sales, purchases, wages, owner_payout and closing cash. PopDay already reconciles pooled distributions. Rebuilding those same diagnostics would not add ownership.
- docs/finance.md distinguishes new capital entering a firm from a sale payment entering the seller's account. Both must remain distinct.

## Chosen next implementation

Implement a small, isolated ownership module with its own fixture ledger and deterministic command/replay tests. Do not initially wire it into World::tick or change existing saves. This supplies the exact cash/ownership semantics needed before a player can buy or capitalize a business; it is not a playable individual or an economic improvement claim.

Identifiers are opaque integer AccountId and FirmId. Each firm has a fixed positive issued-share count and a sorted set of (owner account, positive units), whose sum equals issued units. Firm cash and owner cash are separate accounts. Reject duplicate accounts, invalid IDs, self-ownership and ownership by firms in this first module; no circular ownership, leverage, debt, share issuance or valuation model. A controller authorizes actions for its account; a command cannot choose an arbitrary payer. Use an explicit controller-to-account map in fixtures, not a freely supplied actor identity.

Commands apply between ticks in an explicit monotonically increasing sequence. A repeated or out-of-order sequence is rejected without mutation; accepted sequence state is serialized. Validate all IDs, permissions, quantities, amounts and checked arithmetic before changing any cash or holdings. Every failed command leaves serialized state unchanged. Integer cents and units only.

### 1. Cash sale of existing shares

The seller creates a fixed offer: firm, units, total price, permitted buyer and expiry day. Both accounts must be eligible owners. Reserve the offered shares so multiple offers cannot oversell. Buyer acceptance requires its authority, sufficient cash and a live unconsumed offer. Debit buyer cash, credit seller cash, transfer reserved shares and consume the offer atomically. Firm cash and issued shares do not change. Cancellation is seller-authorized; cancellation or expiry releases the reservation. No automatic quote or assumed fair value. Zero-price gifts are out of scope; positive price and units required. A failed acceptance must not consume the offer or its reservation.

### 2. Owner cash contribution

For the first version, only the sole owner can contribute positive existing cash to its wholly owned firm. Debit owner and credit firm atomically; do not create money, debt or shares. Record as contributed capital cash flow, not sales, earnings or profit. Multi-owner financing waits for an issuance/dilution contract, avoiding a silent transfer of value to other owners.

### 3. Cash distribution to owners

An explicit distribution in the fixture requires the sole owner's authority and sufficient firm cash. Multi-owner distributions may be exercised only by a trusted scenario command until governance is specified; they are not a public player action. Allocate floor(amount*units/issued) per owner using checked wide arithmetic, then assign leftover cents by largest fractional remainder, ties by AccountId. The allocations sum exactly to amount and do not depend on insertion order. No landlord pooling. Label this a cash distribution, not profit-based dividend; there is no claim of legal distributable earnings or solvency beyond cash.

Reserve cash for no pending orders in this isolated module; a later market integration must subtract every active obligation before authorizing a distribution. Never reuse the current capacity*30000 heuristic as an accounting proof.

## Accounting and concrete fixtures

For every operation, cash sum before equals cash sum after; all balances and holdings remain nonnegative. Issued shares remain fixed, and reserved units never exceed holdings. Per-account closing cash equals opening cash plus incoming minus outgoing by reason. Reasons are SharePurchase, ShareSale, CapitalContribution, CapitalReceipt, DistributionPaid and DistributionReceived. They are transfer categories, not a full double-entry accrual accounting system. A bounded last-command receipt plus caller-owned export avoids unbounded transaction history in the simulation.

Concrete hand-checkable examples, all in cents:
1. A owns 100 shares; B has 700 cash; firm has 300. A offers 25 shares for 200 to B. Acceptance leaves B cash 500, A cash +200, holdings A75/B25, firm cash 300. Repeated acceptance changes nothing and returns an error.
2. Sole owner contributes 100 from 500: owner 400, firm cash +100, shares unchanged. After a sale creates two owners, the same contribution command is rejected by this restricted API.
3. Holdings A2/B1, distribution 5: allocations A3/B2. Holdings A1/B1, distribution 1: lower AccountId gets 1. Total paid always exactly equals authorized amount.
4. Oversold reservation, expired offer, wrong buyer, unauthorized payer, insufficient cash, zero/negative input, arithmetic overflow and unknown firm all fail without state changes.
5. Saving with a reserved offer and restoring preserves reservations, sequence and balances. Replaying the same accepted command sequence from identical state produces identical receipts and serialized bytes.

## Integration gate, separate from module acceptance

Module acceptance requires the examples plus adversarial rejection and replay tests above to pass in a named machine slot. No century simulation is necessary for a module not connected to World. Code review must cover mutation ordering and integer overflow; no pass claim before execution.

World integration is a subsequent task with a new explicit rules/version contract. Legacy codes 0 and 3 must retain the exact pooled payout path and snapshot replay. Rejected experiment codes 1/2/4/5/6/7 must not be reassigned. New-mode firm ownership must be frozen at initialization and stored, rather than silently recalculated from adult counts each day. Landlord rental ownership needs a separate rule; assigning all existing assets to a new player is not acceptable. Player cash must have an explicit funding source and may not duplicate a POP's money or labor. Until those rules exist, expose no player purchase UI and make no claim that existing worlds have migrated.

A new distribution model will change income allocation even when cash is conserved. Its paired evaluation must separately report food coverage, wages/employment, low-cash shops, zero-food groups and daily/window p10 across the existing five seeds and both observation windows, with preregistered thresholds before measurement. Module correctness alone cannot justify adopting an economic policy.

## Scope and next owner

Tri owns implementation of the isolated module and fixtures next. Existing adopted economics remains unchanged. Browser work remains backlog. No stock exchange, bank, IPO, automatic acquisition price, failure recovery subsidy or combined revival of rejected experiments is included.
