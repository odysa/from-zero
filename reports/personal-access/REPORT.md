# Personal hiring and food access: observed mechanisms

Measured source 239b011fbc03f84432a6c32a6dbba9751ae17eed, based on audit e22e0d2. Opt-in transient observations; no economic policy or IND3 format change. Author review only.

## Outcome

The earlier one-employed-day example was strongly dependent on the source household and the observation window. In the declared matrix, every NotMatched day had a positive hiring budget in an accepted sector, but all such budgets had been consumed by earlier groups before the person's queue rank. No such day retained positive accepted-sector budget at the person's boundary or unfilled accepted-sector budget after hiring. This describes realized allocation under the current queue, not zero economy-wide demand or an estimate of a policy improvement.

All 3522 personal food-shortfall days across the 60 trajectories were unaffordable at that day's retail quote, with offered food still remaining at the person's turn. There were zero affordable-but-unserved personal food days in this matrix. This is evidence for personal cash constraints in these scenarios, not evidence that aggregate food supply is adequate for every household.

The matrix also exposes a separate source-position effect in pooled transfers: the final adult-bearing account receives the entire sum of integer rounding remainders. A singleton inserted after original source999 becomes that final account. It can receive much more than other singleton positions. This is legacy aggregate distribution behavior, not ownership income or an intended player bonus. No correction was silently applied.

## Declared comparisons

Five seeds (42,7,1234,2026,9001), four source indices (0,250,500,999), and three strategies: always AnyJob; original AnyJob/Rest/Farm/Mill/Shop cycle; the same cycle shifted to start with Rest. All 60 cells reached 1001 days alive and working-age. There was no death censoring, retirement, or full-lifetime claim. Source index is zero-based; the extracted singleton sits immediately after that group.

First 360 days, always AnyJob; ranges across five seeds:

| Source index | Employed days | Food-served days | Wages (cents) | Pooled transfers (cents) |
|---|---:|---:|---:|---:|
| 0 | 2 | 179–187 | 600 | 43787–44444 |
| 250 | 252 | 360 | 75600 | 44056–44544 |
| 500 | 360 | 360 | 108000 | 43648–44430 |
| 999 | 0 | 360 | 0 | 213464–223176 |

For the original mixed strategy at source0, the first360days exactly reproduce one employed day and180–184food-served days. Switching that position to AnyJob adds only one employed day in the first360days; the day-2 Rest coincidence alone does not explain the entire poor early outcome.

Over the full1001days, source0 AnyJob reaches593–599employed days and794–804food-served days; source0 original mixed reaches393–399employed days and796–805food-served days. These are whole-path outcomes with feedback, not paired isolated causal effects. Source250 mixed trajectories have food shortfalls later despite none in their first360days. Extending the window changes the picture substantially; it does not erase the long initial gap or make the experience acceptable.

A fixed325pre-day states were forked into all five choices (1625one-day advances). Ten sampled NotMatched states became employed under another choice: source500, each of five seeds, original mixed day4 and shifted mixed day3. Their actual Mill choice missed while AnyJob/Farm/Shop could hire. These early states share initialization; they are not ten independent economic findings. A missed accepted-sector job can coexist with another sector hiring. The fork design identifies only that day's choice effect in that exact state.

## Why position matters

Labor rotates POP-group order by one entry per day and allocates a group's available adults before moving to the next entry. There are1001entries after extraction. Every firm uses the same rotated candidate order; the personal-choice path skips already employed adults and unacceptable sectors, then rescans for the next firm. This generates long contiguous windows of access and exclusion for an individual. The per-firm observations distinguish a positive budget consumed earlier from a genuinely zero budget and from a budget left unfilled.

Retail uses the same group rotation. Its observations cap offered food by paid shop service capacity and reconstruct stock at the person's turn from actual preceding purchases. In this matrix, personal shortfalls occurred with stock available and insufficient cash. Housing occurs after food, and pooled transfers after housing, so later closing balances do not establish earlier purchasing power.

In src/lib.rs::dividends, all recipients except the last get floor(pool * adult_weight / total_weight); the last receives the remaining balance. The remainder combines fractional losses from many groups. Source999's singleton therefore absorbs accumulated rounding residuals. The table shows the associated realized transfer difference, but the full cross-position cash difference also includes economic feedback. A future comparison must isolate this rule before treating position sensitivity purely as a hiring effect.

## Delivered interface and validation

LifeScenario::advance_observed returns the ordinary LifeDay plus AccessDay. The observation includes personal index/rank, effective choice, per-firm planned/wage-affordable/effective budgets, actual earlier hires, reconstructed budget at rank, actual visit, eligibility/already-employed flags, personal wage, total hires and residual budget. Retail contains pre-food cash, original quote, affordable demand, offered supply, preceding actual purchases, supply at rank, personal trade, aggregate trades/turnover and unsold offer.

Observations are never serialized, never alter decisions or RNG draws, and are returned only after the same clone validation and commit used by ordinary advance. A reconstructed boundary is explicitly distinct from an actual loop visit. Monthly clearing does not erase the historical paid-worker observations.

First attempt passed91tests:76core (including five new access test groups),9snapshot and6bridge. Fixtures cover zero versus exhausted budgets, rejected sector then later hiring, Rest, already-employed applicants, served/unaffordable/stock-exhausted food, month-end employment, retirement, terminal death, rejected commands and rotation parity. No failed build/test occurred in this tranche.

All60060matrix days matched ordinary restored advance in LifeDay and full IND3 bytes. Cash, food partitions, wages, per-firm budgets and hire totals reconciled. The unchanged lifecycle example completed1800restore comparisons; its exported CSV is byte-identical to previously delivered evidence, and the corresponding matrix fields match all1800rows. Full IND3 parity includes demographic RNG and receipt state; it does not itself validate economic realism.

## Evidence and limits

- evidence/run-1/RECEIPT.json: source, commands, slot32d03d1f and UTC run boundaries02:38:25–02:40:21, all exits0,360second total limit.
- evidence/run-1/SUMMARY.json and analyze.stdout: all60cell summaries, first360andfull windows, streaks, shortfall classes and same-state choice changes.
- evidence/run-1/matrix/days.csv: all60060daily aggregate/sector observations; selected-firms.csv: full per-firm rows only at325predeclared fork states; forks.csv: all1625fork outcomes; finalIND3files retained.
- evidence/run-1/legacy/personal-days.csv: byte-identical legacy example. All logs retained. HASHES.json records raw and packaged hashes; only workspace prefixes in textual logs/receipts are redacted. CSV andIND3bytes are unchanged.

All daily per-firm observations were constructed and reconciled in memory; only selected full firm traces were persisted to avoid an18million-row export. Regeneration requires the preserved source and declared initial conditions. Seeds, positions and strategy phases are deterministic sensitivity checks, not independent sampled humans; no welfare, lifespan or performance claim follows. This run did not establish stable long-run aggregate equilibrium.

## Next core decision

Specify and test a deterministic, conserved pooled-transfer rounding rule that does not award every group's residual to the last account. Isolate it from hiring changes and retain legacy save behavior. Then evaluate a separate scheduling change against individual gap lengths and aggregate economic protections, using the same position/strategy controls. Do not combine both changes in one attribution trial, and do not add finance to conceal the personal access issue. Browser work remains deferred; no public push or main merge.
