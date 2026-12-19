# Personal hiring and food access: source audit and frozen observation plan

Task #economy-game:#29. Source reviewed: local ownership-core 106103f (lifecycle measured source 208d275). This is a source-only audit and prospective measurement contract. No new simulation, benchmark, test, economic policy, or default change. Author review only.

## What the existing example actually tests

examples/lifecycle.rs creates 1000 original POP groups, 100 firms per sector, and extracts one adult from source_index=0. The person is inserted at POP index 1, so there are 1001 entries. The daily choices repeat AnyJob, Rest, Farm, Mill, Shop. Each of five seeds starts with this same position and choice phase. The existing report records one employed day and 180–184 food-served days per 360-day trajectory. Those numbers describe this exact setup, not every strategy or starting household.

src/lib.rs::rotated moves the queue left by opening World.day modulo entry count. Labor allocates available adults in whole groups before moving to the next entry; it does not rotate one resident at a time. The personal-choice path restarts the same POP queue for every firm, skipping workers already employed and the person when the selected sector is unacceptable. It gives no personal hiring priority.

Consequently the person's zero-based queue rank on receipt day d is (1-(d-1)) mod 1001. On day 1 rank is 1; on day 2 it is 0 but the choice is Rest; on day 3 it is 1000; on day 360 it is 643. The first seven existing CSV rows confirm day-1 employment, day-2 rest, and days 3–7 without employment. The rank formula follows source code, not new measured traces. A 360-day window is shorter than the 1001-entry rotation; five initial seeds do not vary this scheduling geometry. This is a concrete confound to test, not proof that queue position explains every missed job.

Firm hiring budgets depend on current planning, cash, shop stock and wholesale quote. Planned jobs, wage-affordable jobs, joint-budget jobs, actual hires and jobs remaining must stay distinct. A positive job budget consumed by earlier groups is not a vacancy left unfilled. NotMatched alone proves neither zero market demand nor that changing the person's sector would have secured a job.

Retail uses the same rotated POP order. Shops offer only min(stock, paid_workers * SHOP_OUTPUT); storage is not offered supply. The person has one food unit of daily need. diagnostics.rs partitions need into served, unaffordable at the current price before shopping, and affordable but unserved. This is an accounting partition: when unaffordable, it does not establish that stock would have remained if the person had more cash. Food precedes housing and pooled transfers. Today's transfers can fund tomorrow's food; closing cash does not establish affordability earlier that day.

## Current evidence and missing observations

The existing CSV already contains personal opening cash, wages, food categories/payments, housing, transfers, estate, and final cash. A re-tabulation can describe food shortfalls without running another world. It lacks retail quote, personal queue rank, supply remaining at the player's turn, sector-level budgets/hires, and the per-firm candidate boundary. LifeScenario internally collects firm/POP diagnostics but returns only its daily receipt and total paid workers; monthly employment clearing means end-of-month current workers must not substitute for paid workers.

Next implementation: opt-in, transient personal access diagnostics returned alongside the same LifeDay. No observations enter IND3, no extra RNG calls or state decisions, no ledger writes from observers. Plain and observed advance must save identical bytes. Preserve ordinary World and IND1/IND2 behavior.

Labor trace for each firm in actual hiring order:
- opening day, firm/account/sector, firm order; personal account/index/rank, opening status and effective choice;
- planned, wage-affordable and effective-budget workers, hires and residual budget;
- whether player is already employed, is ineligible for this sector, or remains eligible;
- number of hires from earlier queue positions and remaining budget at the player's rank boundary, even when the hiring loop exhausted its budget before visiting the player;
- player hired and paid wage. Distinguish a reconstructed boundary from an actual loop visit.

Personal retail trace:
- pre-food cash, unchanged current retail quote, personal affordable need and buyer rank;
- total actually offered food, aggregate affordable orders, food consumed by earlier buyers, supply remaining at player turn, personal served and paid, final unsold offered food;
- food_unaffordable and food_unserved, plus housing and transfer amounts from existing receipts.

Use observed scalar balances or accumulation in actual order. Do not invoke the market a second time to reconstruct outcomes. Totals must reconcile with TickDiagnostics and Daily, including wage totals and retail turnover. Aggregate supply metrics alone cannot identify player access.

## Fixed bounded comparison matrix

Keep adopted World rule 3 and lifecycle constants. Seeds: 42, 7, 1234, 2026, 9001. Source indices: 0, 250, 500, 999 of 1000 original groups. Firms: 100 per sector. Initial age/cash extraction unchanged. Three strategies: always AnyJob, existing five-day mixed cycle, and the same mixed cycle shifted one day so day 1 is Rest and day 2 is Farm. This separates strategy/phase sensitivity from source position without changing hiring policy.

Run up to 1001 days or personal death, whichever comes first: one complete POP rotation if the person survives, not a full economic steady state or lifetime. Report the first 360 days separately to reproduce the old setup; never replace the earlier evidence with the longer window. The 60 cells are repeated deterministic scenarios, not 60 independent samples. Demographics and strategy feedback change later worlds; across-trajectory differences are total strategy effects, not isolated same-state causes. Keep dead/censored cells visible, with alive-day and eligible-day denominators, no resampling survivors.

For direct sector opportunity diagnosis, fork selected identical pre-day IND3 states and advance each available choice once. Freeze selection to days 1, 2, 3, 30, 360, and the first NotMatched day with positive eligible-sector hiring budget in each cell (deduplicate; skip states after death). This identifies only a one-day choice effect in that state. It does not forecast the alternative long-run path or imply a better policy.

Report per-cell employment / eligible seeking days; rest and retired days separately; sector budget/hires/residuals; queue rank distributions; longest consecutive seeking-day nonemployment (also calendar gaps); food served, unaffordable and affordable-unserved counts; longest consecutive food-shortfall interval; income sources and closing cash. Relate food events to same-day pre-food cash and turn supply. Do not label all shortfalls as either income-caused or supply-caused from an exclusive accounting partition alone.

## Verification before accepting any diagnosis

1. Observation on/off must return identical LifeDay and IND3 bytes on every measured day, without changing RNG state. Existing example's five 360-day traces must reproduce its original CSV fields exactly.
2. Controlled fixtures: earlier groups exhaust a positive budget; no jobs budgeted; restricted sector skipped then later eligible firm hires; resting or already-hired person skipped; unaffordable person while supply remains; affordable person after sellout; served person; month-end historical paid jobs versus cleared current jobs. Verify boundary observations as well as final results.
3. All food categories sum to one on every alive opening day. Cash equation includes wages, food, rent, pooled transfer and estate exactly once. Aggregate hire/offer/turnover reconciliation must pass. Preserve first failures and raw logs.
4. Summarize mechanisms only where trace supports them. If all eligible budgets are consumed before player rank, say ordering excluded this player under this realized run; if a same-state alternative hires, say the observed one-day choice matters. If all effective budgets are zero, say there were zero budgeted jobs, not that latent economic demand is zero.

No policy is selected by this audit. A possible future change to queue scheduling requires a separate explicit contract and matched regression gates; do not silently fix it while adding observation. No subsidies, credit, finance expansion or personal hiring priority in this tranche.

## Execution and handoff

This plan can be implemented source-only next. Actual compilation/tests/re-tabulation/simulation require a fresh named machine slot and current lock/coordination check; old lifecycle slot is expired. Bound runs with lockrun, nice 10, jobs <=4 and a hard timeout, preserving incomplete attempts. If the 60-cell matrix exceeds the allotted slot, report incompleteness and request another bounded slot; do not reduce coverage after viewing outcomes. No install, public push or main merge is part of this work.
