# Personal daily labor choice contract

Task #25, 2026-12-15. Source inspected: ownership-core deee0dd (measured individual implementation 46c27d3). Design and source review only; no build, test, simulation or independent review is claimed here.

## Selected next slice

An opt-in native personal scenario lets the player select one daily labor intention: AnyJob, Sector(Farm|Mill|Shop), or Rest. Submit the intention with advance(controller, sequence, choice); acceptance advances exactly one day and returns the personal receipt. Choice is for this day only, not a standing employment contract. There is no separate preference-setting command, reservation, application fee, guaranteed hire or unpaid work. Food and housing remain automatic. The 29-day horizon remains mandatory.

This adds a concrete personal decision before lifecycle and ownership integration. It does not claim that restricting job search improves welfare, or that resting has an implemented health benefit. Current wages are uniform, so a sector choice is not presented as wage optimization. Business ownership and manual shopping remain separate future work.

## Findings and implementation boundary

Read HANDOFF.md, docs/game-design.md, reports/individual-contract/CONTRACT.md, src/individual.rs and World::labor in src/lib.rs. The current scenario exposes only advance; it calls tick_with_diagnostics and receives employment from the singleton settlement row. Its accepted sequence equals elapsed days. World labor rotates participants and firms by opening day, resets employment, computes each firm's planned and affordable workers, then moves a shared participant cursor forward across firms. A naive eligibility skip would permanently remove a sector-restricted person from later firms that day.

Keep ordinary World and IND1 behavior on their existing path. Add a private scenario-only labor eligibility input to the tick implementation, bound to the exact person account. Do not export arbitrary account overrides or alter adult/population counts to simulate rest. Rest removes only the person's labor offer; consumption, housing and pooled-transfer adult weight remain unchanged. The source group keeps its existing reduced adult count.

For the choice-enabled path, each firm scans the same rotated participant order from the beginning, ignoring fully employed participants. NPC groups accept all firms. The person's eligibility is true for AnyJob, true only at the chosen sector for Sector, and false for Rest. Skipping the person for one firm does not remove them from another firm's scan. Continue past an ineligible person to later NPCs; the person cannot block their hiring. Allocate available workers as before and stop when the firm's budgeted vacancies are filled. Maintain existing firm order, staffing formulas, site counters and reductions of sector need by actual workers. One person can receive at most one wage per day.

A reference AnyJob path must reproduce current IND1 economic state and personal cash-flow receipts for the same initialization and command days. Envelope bytes will differ. Ordinary code0/code3 archived bytes must remain exact. Re-scanning can cost more than the old cursor; this bounded slice carries no performance or scaling claim. An optimized eligible queue is acceptable only if it gives the same priority and outcomes, including when a rejected person later becomes eligible.

## Command and receipt semantics

Host supplies trusted controller identity as today. Validate controller, next sequence, horizon, choice encoding and current state before applying the tick to a clone. Commit only after all state checks pass; any returned error leaves the complete scenario unchanged. Sequence stays equal to day because every accepted command advances one day; a rejected command consumes neither sequence nor intention. At day29 all choices return HorizonReached with no mutation. There is no queued intention at save time.

Extend the receipt with the submitted labor choice and outcome:

- Rested: choice Rest, no employer and zero wage.
- Employed: an employer account exists, belongs to the permitted sector (or AnyJob), pays its current wage exactly once and has a matching worker count.
- NotMatched: a seeking choice produced no employer and zero wage.

NotMatched means this person was not hired under the day's order, staffing, budgets and intention. It does not prove that the entire market had no vacancies or that employer cash alone caused unemployment. Do not invent a precise causal unemployment reason from aggregate counters. A future public job board requires its own information contract; this slice need not expose private firm cash or plans.

Keep the existing receipt fields and exact cash equation: opening + wage + pooled transfer - food paid - rent paid = closing. Pooled transfers are still legacy adult-weight recycling, not unemployment benefits or share dividends. Rest may still receive them. Any choice can change firm production and later prices; only AnyJob is required to match the legacy individual trajectory. Do not enforce equality between Rest/Sector and AnyJob, or silently compensate a person for foregone wages.

## Persistence

Use a separately tagged IND2 envelope/version for choice-enabled scenarios, preserving full World state, identity/source/controller binding, sequence, horizon, and last receipt including choice/outcome. No pending preference is required. Define canonical numeric tags for all choices and outcomes; reject unknown values, invalid sector tags, inconsistent outcome/employer/wage links, mismatched day/sequence and malformed lengths/checksums before exposing state. As with IND1, checksums and host controller IDs are neither authentication nor tamper-proof storage.

Keep IND1 load/save and advance behavior available unchanged through the existing scenario API/type; use a distinct choice-enabled scenario type or explicitly isolated format mode. Do not silently upgrade IND1, ordinary World or OWN1 saves. New choice-enabled scenarios start from the same conserved extraction constructor. IND2 loader accepts only IND2; legacy loader rejects IND2. The same state with the same accepted choice sequence must restore and replay deterministically, including the horizon rejection. Do not reuse rejected World policy codes1,2,4,5,6,7; eligibility is scenario state, not a new ordinary-world policy.

## Acceptance fixtures before delivery

1. AnyJob compatibility: same seed/dimensions/source/controller, all29days; compare complete embedded World bytes and original receipt fields against legacy IND1 each day. Repeat across participant rotation positions, including person before and after the residual group wraps. Preserve old code0/code3 archived byte fixtures.
2. Rest with an otherwise reachable funded vacancy: person receives no wage, has no employer, keeps one adult/food/housing need and the correct pooled weight. Later NPCs can fill the vacancy. No cash is created and labor totals reconcile.
3. Sector(Shop), with a funded Farm visited before a funded Shop: person is skipped by Farm, later hired once by Shop. Make the person first in the relevant participant order so the fixture actually exercises skipping. Set shop inventory/cash to satisfy the existing joint wage/input budget, not merely the wage.
4. Sector mismatch and exhausted vacancies both yield NotMatched, zero wage and no employer. A later eligible but unfunded firm also yields NotMatched. Separate these fixture arrangements without claiming the runtime receipt identifies their causes.
5. One vacancy with competing NPCs: preserve participant rotation priority; choosing a sector grants no extra priority. Multiple eligible firms cannot double-hire the person. Hiring continues past an ineligible person without dropping other available adults.
6. Changing AnyJob -> Rest -> Sector on consecutive days resets employment correctly and applies only that day's choice. Check exact wage debit/credit, firm/participant worker totals, nonnegative balances, cash conservation and existing production/consumption invariants on each day.
7. Save/restore at day0, after all three outcomes and day29. Compare canonical bytes and full receipts for resumed versus uninterrupted mixed-choice sequences. Unknown tags, contradictory outcome/choice/employer, duplicate command, wrong controller and horizon rejection must fail without mutation. Legacy IND1 remains byte-replayable and cross-format loads are rejected.
8. Bounded example exports choice, outcome, employer, wage, food/rent/pool and closing cash for a declared mixed command sequence. Clearly distinguish mechanical examples from economic evaluation. Seed differences before monthly RNG are not independent outcome evidence.

Record first failures unedited, exact source, commands, toolchain, logs and checksums. Actual validation requires a fresh named shared-machine slot and lockrun/nice10/jobs<=4/hard timeout. This design-only deliverable requires no simulation slot. No economic adoption gate is asserted: it is an opt-in interaction contract, not a proposed repair of aggregate supply.

## Remaining work

Tri owns implementation and validation next under lead task1. Monthly person aging, death/estate, and fixed ownership entitlements still require explicit contracts and tests before lifting the horizon. Browser work stays deferred; no public push, default-world policy change or main merge is part of this contract.
