# One-day food reserve before housing — task38

Source470c291. Frozen before implementation or execution; author source review
only. Provisional gameplay rule, not an empirical household model or adoption.

## Question and exact rule

Can retaining one day of food money before housing reduce hunger under weighted
hiring without unacceptable housing losses? Task37 motivates this experiment;
its observations did not establish rent as an independent cause of hunger.

Control: unchanged IND5 weighted hiring with IND4 largest-remainder transfers.
Treatment: apply the following housing budget to EVERY POP, including the player.
At the existing housing stage, after retail and the retail quote update:

- C = post-food account cash; N = population before demographics;
- Q = already computed next retail quote; R = N*Q, checked in i128;
- B = max(0,C-R), safely converted to the money type;
- H = nominal households; P = current settlement rent quote;
- A = min(H,C/P), unreserved cash-affordable housing;
- E = min(H,B/P), housing eligible with the reservation.

Buy min(E,available units) in unchanged rotated order at P. Sum E as submitted
housing demand for the existing rent adjustment. Preserve landlord transfers and
subsequent pooled transfers. R is money retained in the same account, not a tax,
subsidy, escrow, loan or food purchase. It anticipates neither future wages nor
transfers. It does not guarantee food tomorrow: population can change at month
end and retail stock can run out. No preferential player treatment.

Only housing eligibility changes. Preserve food settlement, firm planning,
production, wages, hiring algorithm/streams, retail order, pool allocation,
housing supply, lifecycle and choices. Future prices and allocations can change
endogenously; cross-arm RNG equality is required before the first intervention,
not after evolving economies require different draws.

## API and persistence

Introduce opt-in ReserveScenario/IND6 wrapping validated HiringScenario state.
new requires an explicit hiring seed; from_hiring clones state and changes future
ticks only. No mutable inner World or public policy-stripping conversion.
Pass a private housing policy through existing clone/validate/commit execution.
World and IND1..IND5 retain legacy housing and canonical bytes.

Envelope: ASCII IND6; LE u64 version1, housing_policy1, inner_length; canonical
IND5 payload; trailing LE u64 FNV-1a64 of all preceding bytes. Overhead36bytes,
counted against MAX_SAVE_BYTES on construction/load/advance. Reject unknown tags,
length/checksum/noncanonical inner/trailing-data/size violations and cross-format
loads. No new RNG. Any error leaves complete state, RNGs and receipt byte-identical.
Terminal/unauthorized/out-of-sequence calls retain existing errors.

## Diagnostics and accounting

Keep housing_affordable meaning A, not E. Add reserve quote/population/target,
spendable budget B, eligible E and policy-withheld demand A-E. Physical unserved
is E-served. IND6 nominal need = cash-unaffordable + policy-withheld + served +
physical-unserved. Old modes have E=A and withheld0. Daily.housing_demand denotes
submitted demand (E for IND6); label cash-affordable and submitted separately.

Keep settlement/next quotes, phase cash, housing rank/available, nominal aggregate
need, cash-affordable/submitted demand, occupancy, supply, landlord cash and pool
flows. Report underfunded reserves C<R; this rule cannot create missing cash.
Export settlement-time housing need/occupancy daily in BOTH arms. Preserve old
receipt columns as a projection. No serialized diagnostic fields.

## Correctness before interpreting outcomes

Test C=0,C<R,C=R,C=R+P-1,C=R+P; zero population; zero/one/multiple households;
zero/limited/ample supply; checked large valid products. Independent integer
reference checks B,E,payment and post-rent cash>=min(C,R), exact conservation and
no overdraft. If R=0 or E=A for EVERY account, same-state housing and next rent
must equal control; personal E=A alone does not imply global equality.

Same-state housing-stage forks from original IND5 paths on days
1,37,38,39,360,957,965,1001, where alive: all pre-housing state, receipts-so-far,
inventories and RNG agree. Independent ordered Python replay checks every account
need/A/E/served/payment and next rent. At housing exit only these settlements,
submitted demand and next rent may differ; pooling then responds to changed rent.
Do not assume aggregate occupancy is monotone: later households may buy units
that earlier households now leave available.

Every day: observed/plain receipt and complete IND6 save-byte parity, canonical
reload, cash/quantity/population identities, phase cash and housing partitions.
Exercise rollback including whole-wrapper size, monthly survival, retirement,
death/estate and terminal calls. Preserve existing tests. Reproduce1800legacy
rows, all300300 original IND5 rows and300final saves, plus task37 twelve-path
phase rows. Control housing aggregates reconcile to Daily. First mechanical
failure stops the attempt; retain raw evidence before fixes. No timing claims.

## Fixed panel

World seeds42,7,1234,2026,9001; sources0,250,500,999; unchanged AnyJob, original
mixed and shifted mixed schedules; hiring seeds0..4. Run300 IND5 controls and
300 IND6 treatments,1001days or terminal death each. Old60 IND4 paths remain the
original gameplay reference, not the causal control for this housing change.
Export all600paths, including all failed and passing cells. No post-result tuning
of reserve duration, seed selection or gates.

Report360days and1001days, every pair and actual denominators/censoring.
Aggregate food coverage=sum served/sum population need; housing coverage=sum
occupied/sum nominal household need, using settlement-time need. Shared sources
and controls are dependent; no independence-based confidence intervals or pooled
pass rates. Include personal employment, wages, transfers, food/housed days,
longest gaps, closing cash and aggregate wages/population as well as diagnostics.

## Frozen screening gates (design choices, not facts)

1. Each of the six original failed cells must recover at least half its IND5
   food-day loss versus IND4, rounded upward, AND finish within5food days of IND4
   over1001days. For losses17/9/6/8/11/8, combined required recovery is
   12/5/3/4/6/4days respectively.
2. Every complete IND6/IND5 pair loses ZERO personal food days and no more than
   5personal housed days at BOTH horizons. Also retain the original <=5food-day
   loss versus IND4 in every cell at both horizons. Food gains cannot excuse a
   large housing loss.
3. Each pair at both horizons: aggregate food AND housing coverage losses each
   <=0.5percentage points; aggregate wages loss<=1% versus IND5. Zero baseline
   wages require no reduction and an explicit denominator note.
4. Retain the original hiring gates against IND4: AnyJob median employment>=90
   first360days for every world/source; source-range reduction>=75% in4/5world
   seeds. Keep original zero-range and censoring treatment.

Any missing/censored pair prevents an unconditional pass. Any economic gate
failure rejects adoption even if the six known cells improve; report every failed
criterion. Complete the frozen panel unless execution is infeasible, in which
case report inconclusive rather than drop cells. Passing permits only a separate
adoption review; no default switch or public publication is authorized.

## Implementation and execution boundary

Implement separately. Before requesting fresh named slots, prepare a bounded
resumable driver with source/hash provenance per path. Build first, then at most
4simulation processes, using current lockrun/nice10/jobs limits and hard total
timeouts. Never reuse expired slots. Preserve incomplete attempts and first
failures; combine only complete paths with matching source/initial state. If full
cost is infeasible, report it without selecting favorable partial results.
Deliver source, report, every failed cell, raw logs/hashes and review scope.
No browser, ownership/finance or other policy changes in this trial.
