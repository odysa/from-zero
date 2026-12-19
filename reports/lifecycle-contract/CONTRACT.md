# Monthly personal lifecycle and cash estate contract

Task27, 2026-12-15. Source inspected at ownership-core8631567, measured labor-choice implementation c5be508. This is design and source review only. No new simulation, test pass, independent review or default-policy adoption is claimed.

## Next implementation and product boundary

Implement a new opt-in native LifeScenario, proposed IND3 envelope, supporting the same daily labor intentions and automatic food/housing beyond day29. It models one person's age, retirement, mortality and terminal cash estate. It is a limited single-life scenario, not the full household/finance game. Existing IND1/IND2 retain their29day contract and cannot be silently migrated. Ordinary World and its rule0/3 replay must remain unchanged.

The selected initialization is an18year-old adult, with years defined as12model months of30days. Age is6480days at day0. This is a synthetic scenario assumption; the aggregate source POP has no exact-age record to recover. Retirement is at65model years (23400age-days), also provisional. These constants are recorded and validated in the envelope and public scenario description. Do not present them as calibrated demographics, local pension law, or a general claim about retirement behavior.

LifeScenario has one private World ledger and exactly one linked person row, extracted by the existing conserved population/cash rule. Person lifecycle states are WorkingAge, Retired and Dead. Source account and person account are never deleted or reused. A live WorkingAge person is one adult; Retired is one elderly resident; Dead has zero residents. No personal births, spouse, children, successor player, benefits or pension are introduced. Aggregate NPC births still run. Omitting personal parenthood is an explicit limitation and changes fertility accounting relative to treating that person as another aggregate adult.

## Source findings

World::demographics currently performs six rate draws per POP: births, child deaths, adult deaths, old deaths, maturation and retirement. Its RNG uses stochastic rounding, not a binomial population model. Applied directly to the singleton, it can add a child, retire or kill the person without updating identity. Aggregate retirement is probabilistic; it does not represent a known person's age.

After demographics, the existing code trims firm workers in firm order to match surviving aggregate employees. This does not preserve specific employer identity. Diagnostics close before demographics, so their wage/food/rent data describe the day's transactions while the resulting population is post-event. The existing individual validator instead requires one adult, zero births/deaths, and a live employed_at link; merely increasing HORIZON would violate those assumptions.

Read sources: HANDOFF.md; docs/game-design.md, demographics-property.md and finance.md; src/lib.rs demographics/tick/dividends; src/snapshot.rs bounds/validation; src/individual.rs; src/individual/labor_choice.rs; bridge/src/lib.rs bounded stepping. These are implementation findings, not external research.

## Tick order and employment meaning

One authorized command advances one day atomically on a cloned complete state. Reject wrong controller, non-next sequence, dead state or supported numeric-bound violation before committing anything. Choice is for this day only. Day and accepted sequence remain equal.

1. Read the opening person status. WorkingAge offers one worker-day subject to AnyJob/Sector/Rest. Retired offers zero labor regardless of requested choice; record outcome Retired instead of implying a failed job search. Rested remains the outcome for WorkingAge+Rest. Retirement is not a command error: time, food and housing still advance.
2. Settle normal labor, production, markets, consumption, housing and pooled transfers. A live person consumes one food unit if served and demands one housing unit. A WorkingAge person retains one adult pool weight. Retired has zero adult weight under the inherited temporary pool rule; do not invent pension or replace cash with an implicit claim. Economic hardship must be visible.
3. Capture that day's paid-employer identity, wage and pre-estate cash. These historical facts survive a retirement/death later in the same tick. They are not a promise of a job tomorrow.
4. Increment personal age by one day. At every thirtieth closing day, update NPC demographics in the original base group order, skipping the person row entirely. Do not consume the six group draws for the person. Separately perform the personal mortality draw described below, then retire a surviving person whose incremented age reaches65model years.
5. At this monthly boundary clear ALL current participant and firm employment counts in LifeScenario after economic settlement and demographic events. This is an explicit month-end convention that avoids assigning surviving named workers to arbitrary firms through aggregate trimming. Preserve paid employment totals and employer in the daily receipt as historical flows. Nonmonthly ticks retain the ordinary end-of-day employment counts; the next day's hiring always resets them as before. Ordinary World/IND1/IND2 keep their existing convention.
6. Settle an estate if death occurred, finalize the lifecycle event receipt, validate all invariants and commit. No economic market runs after the estate transfer in this tick.

Implementation must keep the demographic hook inside the private tick before final World validation. Do not run an ordinary month-end that corrupts the singleton and repair it afterward. Reuse helpers where appropriate but do not mutate ordinary-world defaults. Keep the new lifecycle receipt separate from PersonalDay's assumptions rather than weakening legacy IND1 validation.

The interface should call the receipt field paid_employer, with separate closing_status and current employed_at. At a monthly boundary current employed_at is None for everyone including a surviving working-age person; paid_employer can still be Some. For nonmonthly working-age employment, current employed_at equals that day's paid employer. A retired/dead person always has no current employer. Validate historical wage against the paid firm's immutable wage in this model without requiring its closing workers to be positive.

## Personal mortality and deterministic random state

Use a dedicated serializable Rng stream initialized from seed XOR0x4c4946455f524e47. Advance it exactly once per monthly boundary while alive; no personal draws on other days and none after death. Do not use the NPC RNG for this draw. Retain the current model's provisional monthly death probabilities:200per million for opening WorkingAge,5000per million for opening Retired. Use rate(1, ppm); this preserves the existing integer-draw convention and its modulo mapping, not a new calibrated hazard model.

Use the opening status to choose mortality risk. On the boundary when a person reaches retirement age, test mortality as WorkingAge, then retire only if alive. Death takes precedence over retirement. Age increments on the final day even if death follows. Only one person can die and only one death counter increment can result. The rule and stream state must survive restore exactly; tests force a known draw via private fixtures, never by exposing a public force-death command.

NPC demographics use their own stream and unchanged rates on residual groups. Their RNG trajectory will differ from an ordinary world that included a synthetic extra POP. No beyond-day29 economic parity with IND2 or ordinary World is promised. First29day receipts and embedded economic state must match IND2 for the same commands, since no personal monthly event has yet occurred.

## Cash estate and terminal state

The fixed beneficiary is the original source POP account, bound at creation and checked against its retained row. This is a selected game rule for return to the source household pool, not a legal inheritance model. That account remains eligible even if the aggregate group has zero residents; its cash remains accounted for, with no claim that empty groups actively spend it. This limitation must be reported if encountered.

On death, after all that day's spending and pooled transfers, transfer the entire nonnegative personal cash balance to the beneficiary exactly once. Record sender, recipient, amount, event day, paid-employer facts, age and status transition. A zero-balance estate still records the event. The person remains as a zero-population, zero-cash, zero-inventory tombstone with stable identity; no second cash account or deleted ledger slot. Death adds1to World daily/cumulative deaths and reduces population by1. Retirement moves1adult to1elderly without changing population, cash or death counters.

After this command LifeScenario is terminal: save and inspection remain available; further advance returns PersonDead without changing sequence, day, RNG, balances or receipt. No transfer to another person/controller, automatic respawn or continuing world command is offered in this slice. A future succession game requires an explicit separate contract.

Receipt conservation is opening cash + wage + pooled transfer - food paid - rent paid - estate_out = closing personal cash. A death receipt also records cash_before_estate, equal to estate_out, closing cash0and the recipient's matching cash increase. Keep pre-estate daily cash flow distinct from final account state. All inventory is already consumed at this point. Future securities, debts, offers, reservations, leases or liens are out of scope: do not connect OWN1 or permit such assets in this scenario until their estate settlement rules exist. Cash settlement is not full property inheritance.

## Persistence, bounds and loading

IND3 is a distinct versioned complete state containing the World, source/person/controller mapping, initial age/current age, lifecycle status, accepted sequence, personal RNG, constants, last economic/lifecycle receipt and terminal estate event if any. One authoritative ledger only. No ordinary save, IND1, IND2 or OWN1 migration. Keep obsolete World policy codes rejected and0/3archives exact.

Validate age_days =6480+day, with checked arithmetic. A live person's row exactly matches status; a tombstone has no residents/employment/cash/inventory. WorkingAge requires age below retirement age and Retired requires age at or above it. Dead may have either age; its recorded prior status must be consistent with opening age and death-day ordering. Dead requires a month-end final day, exactly one terminal estate receipt, no current employer, and a valid stable source account. Births/deaths at the world level reconcile population; only NPCs can cause births. Receipt fields must distinguish phase and agree with final balances and statuses.

Use snapshot::MAX_DAY and the existing headcount/counter/inventory bounds as numeric limits, not a claim that every initialization can safely evolve for that many days. Before ticking validate the current state and day/age arithmetic. The existing bridge ticks with numeric headroom, then validates the resulting World and rolls back a step that leaves the supported range; it does not preflight every demographic result. LifeScenario must perform its tick on the clone, prove that current bounds leave arithmetic headroom for the new lifecycle operations, and reject any post-tick out-of-range state before commit. Add explicit prechecks where that headroom is not guaranteed. On reaching a limit return a documented BoundReached error atomically. Do not allow a panic or silently wrap counters. Canonical serialization must reject contradictory identity/event/status/sequence/RNG-length encodings, malformed checksums and unknown versions. As before, checksums and controller bindings do not provide adversarial authentication.

No pending events are serialized halfway through a tick. A failed transition consumes neither command nor RNG. A completed death restores terminal with the same receipt; repeated commands can never reissue the estate. Legacy formats continue to enforce their existing horizons and invariants.

## Required evidence before claiming implementation complete

1. First29days: LifeScenario matches complete IND2 embedded World state and original daily receipt fields for mixed choices, across source positions. New lifecycle metadata may differ. Existing ordinary code0/3archived fixtures and IND1/IND2tests remain green.
2. Day29->30and59->60: known survival draws; person remains exactly one identified resident, source not duplicated, NPC births/deaths/maturation still run, and only one personal draw occurs per boundary. Save on both sides; compare uninterrupted/restored bytes and full receipts.
3. Private age fixture one day before retirement: forced survival retires at the exact threshold; that day's already-paid wage is retained, month-end employment clears, next day cannot hire, food/housing continue and adult pool weight is zero. Public constructor still uses18years; do not add an age-edit cheat API for testing.
4. Forced adult death, forced retired death, death on the retirement boundary and zero-cash death: population/death counters once, exact estate debit/credit, correct prior status, zero tombstone, historical wage preserved when earned, next advance atomic PersonDead. Source cash is not counted as player wealth.
5. Clear-all monthly employment agrees between participants and firms, while stored daily paid-employment and wages remain unchanged. Test a surviving person employed at a firm that the old aggregate trimming order would erase, preventing regression to false employer validation.
6. Malformed snapshots: contradictory status/age/population, missing or duplicate estate, wrong beneficiary, bad pre/post-estate reconciliation, nonterminal death, live tombstone and illegal current employer all reject. Canonical lengths/checksums and cross-format rejection remain covered. Forced errors roll back RNG and all ledger/event data.
7. Bound fixtures near day, population, cumulative births/deaths and inventory limits reject before unsafe arithmetic. Verify day30is allowed in IND3while both old individual modes still reject it unchanged.
8. A declared short multi-month native example (e.g.360days) exports opening/closing status, age, intention/outcome, paid/current employer, food/housing/pool, estate and final cash. Stop at death if it occurs. A separate private forced-event fixture provides retirement/death coverage instead of hoping random examples reach them. No claim that several seeds are independent until differing trajectories are observed and explained.

Execution must use a fresh named slot, lockrun, nice10, jobs<=4and hard timeout. Record exact source, toolchain, all first failures and raw receipts. Cash/population correctness and a360dayexample do not prove a healthy economy, a complete lifespan game, or acceptance of a new public default. Independent review remains desirable and must not be claimed if absent.

## Ownership and next boundary

Tri owns implementation under lead task1. Browser remains deferred. This contract selects the next bounded core increment and requires no machine execution or public publication. After correct multi-month settlement, the remaining product work includes real households/parenthood, viable retirement income through explicit ownership, securities/debt estate rules, and eventual succession choices. None is silently supplied by extending the calendar.
