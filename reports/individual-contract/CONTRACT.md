# Individual identity and World settlement contract

Task #23, 2026-12-15. Design only; source inspected at a8405cc (economic base 4f1d346). No implementation, build, test or simulation is claimed. This contract selects the next bounded implementation and records the remaining full-world requirements. It does not approve a default-policy change.

## Outcome and scope

The next executable slice is a native, opt-in, 29-day individual-start scenario: one actual adult has an independent account, supplies at most one worker-day, buys at most one food unit per day, rents one housing unit if affordable and available, and can retain savings. It must expose employment, wage, food served, rent paid, housing status and cash by day. This provides the missing person/account bridge before business purchases are connected. It is not an infinite-life player mode, economic improvement claim or UI delivery.

The scenario begins at day zero and permits ticks with opening days 0 through 28. A further tick returns HorizonReached without mutation, before any month-end demographic code. Saving does not reset the horizon. An arbitrary older World cannot enter this mode. These limitations are part of the serialized scenario type, not a hidden switch disabling demographics in ordinary World.

## Source findings

- src/lib.rs:37–47: Pop holds counts and a common account; households is ceil((adults+elderly)/2). No individual or household membership exists.
- World::new assigns 22 children, 60 adults, 18 elderly and 500000 cents to each POP. It creates neither a named person nor a 500-dollar personal balance.
- labor rotates groups and firms, transfers wages to POP accounts and can employ many people from one group. A player account merely appended to the ledger would never be hired.
- Retail creates orders from POP population, consumes all food in POP accounts, then housing charges rent. Adding a player order without removing a resident duplicates demand.
- dividends combines firm excess cash and rent, then distributes by current adult counts. It is neither a shareholder registry nor measured accounting profit.
- demographics runs at every thirtieth tick and changes counts without person identities. Existing monthly employment trimming also lacks employer/person identity.
- ownership.rs is an independent ledger. Running it beside World with copied firm balances would count the same money twice and produce inconsistent settlements.

Evidence is the inspected local code and HANDOFF.md, docs/game-design.md, docs/demographics-property.md, docs/finance.md. No external or empirical claim is made.

## Person creation and funding

Use a distinct PersonId, account, source POP ID and employed_at: Option<FirmId>. The host binds one controller to this person. The player cannot choose arbitrary payer accounts. Person is always one adult in this bounded slice; it is not a POP renamed in the interface.

Creation is an atomic scenario-constructor operation before the first tick. Require an eligible source POP with at least one adult, no employment, a valid unused account/identity, and empty household commodity inventory. Decrement that POP's adult count by one; create one adult person. Total population and adult labor capacity remain unchanged, as do firm cash, housing stock and commodity stock.

Chosen cash endowment is floor(source opening cash / source opening population), transferred from the source account to the person, with the remainder staying in the source. It is a stylized split of pooled cash, not proof of that person's pre-existing wealth entitlement. For the standard POP this is 5000 cents ($50): source cash 495000, person cash 5000, population 99+1, adults 59+1. Do not label this $500. The game's $500 figure remains provisional; any future $500 scenario requires an explicit additional 45000-cent donor transfer and a separate initialization policy. There is no automatic top-up, subsidy or loan.

Failed initialization preserves the entire original state. Reject a second extraction, invalid donor, zero population, unavailable adult, negative money or checked-arithmetic overflow. This is initialization of a new scenario, not an authorized migration of a user's existing save.

## Labor and personal consumption

Factor an ordered participant view with entries Group(PopId) and Person(PersonId). Each participant owns exactly one account; no account appears twice. Insert the new person immediately after the source group in the base order, then rotate this same participant list by day for labor, retail and housing. Persist IDs and base order. Grouping affects priority and can change outcomes; the new trajectory is not expected to equal legacy economics.

Reset daily employment for all participants before hiring. The person offers exactly one worker-day when unemployed. A hire debits the hiring firm by its current wage and credits the person, sets employed_at, and increments firm workers once. No wage occurs if no vacancy or insufficient employer funds. Ownership never supplies free labor or an extra wage. The source group has only 59 adults at standard start. Aggregate workers = group employment + person employment = sum of firm workers.

After production and wholesale, retail requests one food unit for the person, subject to the same cash and supply constraints as groups. Purchased food is consumed exactly once and separately reported. Insufficient money or stock produces an explicit shortfall, never a negative balance or emergency grant. One unit is the current model's daily need, not a nutritional calibration.

Housing follows food. The person forms an independent one-person household demanding one unit, charged the current rent only if a unit can actually be allocated and paid for. Otherwise report unhoused, with no rent debit. A group retains the existing household approximation on its remaining residents. Total housing demand can therefore increase: standard source has 78 adults+elderly, originally 39 units; after extraction ceil(77/2)+1 = 40. This is household formation, not creation of a building. With 79 adults+elderly, 40 becomes ceil(78/2)+1 = 40. Record both cases in fixtures.

## Initial payout bridge and later ownership integration

For the 29-day identity slice ONLY, retain pooled rent/excess-cash recycling, expanding eligible recipients to the actual participant adult weights. Source loses one weight; person gains one. Preserve the existing floor-and-last-remainder algorithm in participant base order (not the day's rotated order). Report the payment as pooled transfer, not share dividend. This isolates person representation from a simultaneous replacement of all ownership economics. It does not grant shares to the person. The person's balance equation is opening + wage + pooled transfer - food paid - rent paid = closing.

Full ownership integration is a separate versioned policy, with these required choices:

1. World has the only live cash ledger. Refactor ownership settlement to validate and mutate that ledger atomically, together with cap tables, reservations, command sequence and receipts. Do not synchronize two authoritative cash copies after each tick.
2. At new-world initialization, allocate each firm's fixed issued units across eligible resident accounts by initial adult count, one unit per adult. A personal extraction transfers one unit from its source for every firm. Ownership thereafter is fixed until an explicit transfer; births, retirement or changes in adult counts do not mint or delete shares. This is a selected equal-endowment scenario, not historical ownership inferred from cash.
3. Rental assets require a separate housing trust/entity and cap table, initially endowed by the same adult weights. Rental receipts enter that entity's account and distributions leave it. Firm distributions go directly to firm shareholders, never through the rental entity. No assertion that a landlord's cash is all profit.
4. Retain the existing firm's operating-cash threshold only as a provisional automatic payout policy: half the positive excess above capacity*30000, rounded down. Use largest remainders for owners, with stable AccountId ties. The rental entity distributes available rental cash by its ownership table. State separately that distribution timing, rounding and fixed ownership change economics. Freeze economic acceptance thresholds before measuring this policy.
5. Player-initiated contribution/distribution is restricted to a sole owner as in OWN1. Distribution requires no unresolved cash obligations. Existing-share purchase requires a seller-authorized offer and pays the seller. Initial endowment does not imply authorization to make an NPC sell. Automatic pricing, NPC offers and buyout decisions need their own contract.
6. Full-life ownership requires death/estate, inheritance, retirement and household formation semantics. Until these are implemented, do not remove the scenario horizon or describe the mode as century-ready. Aggregate stochastic demographic draws cannot silently erase the named person's identity or holdings.

Thus the first slice makes labor/saving concrete without pretending that OWN1 is already connected. The later policy above specifies ownership and landlord initialization, but lifecycle and trade-offer behavior remain separate unimplemented work.

## Persistence and transition safety

Keep existing World rule codes 0 and 3 and their exact archived snapshot/replay fixtures. Do not reuse rejected codes 1,2,4,5,6,7. Introduce a separately tagged individual scenario envelope (proposed IND1, subject to implementation format review) containing the underlying World state plus person, participant order, source, controller binding, bounded horizon, counters and last receipt. Loading validates all cross-references and cash/population invariants before exposing mutable state. Never accept an ordinary World snapshot and silently invent a player.

The underlying World snapshot alone is insufficient: it would omit the person. The new envelope must serialize the complete combined state; if embedding the existing serializer cannot represent the removed adult/account consistently, use a new complete serializer rather than forcing legacy loader invariants to pass. OWN1 remains a standalone fixture format; do not embed a second balance ledger.

Commands run only between ticks with monotonic accepted sequence and exact rollback on failure. Daily advance must either complete or preserve the prior combined state on checked errors. Save/load may not change phase, bypass the day limit, repeat initialization or reissue starting money.

## Required implementation fixtures (not yet run)

1. Standard extraction: 100 residents -> 99+1; 60 adults -> 59+1; cash 500000 -> 495000+5000. Housing demand changes 39 -> 40; supply unchanged. Odd adult+elderly example preserves total household demand.
2. Single available vacancy and 300-cent wage: one eligible person receives exactly 300, firm loses exactly 300, both employment counts rise by one. A second attempted hire gives no second wage. Test no vacancy and insufficient firm cash.
3. Personal cash 500, wage 300, food price 180, rent 120: before end-of-day pool transfer the personal cash is 500. Food consumed is 1, housing occupied is 1. Separately verify food scarcity, food unaffordability, full housing and rent unaffordability.
4. Pooled-transfer weights sum to pre-extraction adults; every cent leaves the pool exactly once. The former group and person cannot both retain the removed adult's weight. Explicitly check the last-recipient remainder case.
5. All account cash sums equal initialization cash; all inventory changes reconcile production, intermediate use and consumption. Population/adults match group totals plus the person; labor totals match firm workers. No second live cash ledger exists.
6. Snapshot/restore at day 0, after an unemployed day and after day 29; uninterrupted and resumed accepted commands yield identical bytes/receipts. Further tick at day 29 fails unchanged. Malformed IDs, duplicate account mappings, inconsistent horizon and truncated save fail unchanged.
7. Existing code0/code3 archived bytes remain exact. Ordinary World tests retain all month-end behavior. New scenario tests do not claim to validate monthly person lifecycle.

Validation must run in a freshly granted named shared-machine slot with lockrun, bounded timeout, nice10 and at most four jobs. Source review and documentation can proceed without an execution slot. No passes or performance numbers are asserted by this contract.

## Delivery boundary

Tri owns the next implementation of the bounded personal labor/consumption slice. The existing default World and public branch remain unchanged. Full ownership-policy adoption still needs separate paired economic evaluation; neither cash conservation nor a successful 29-day fixture proves an improved economy. Browser work remains deferred under the user's core-first directive.
