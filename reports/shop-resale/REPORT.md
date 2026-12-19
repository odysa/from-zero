# Shop inventory resale — rejected as the default

Measured source84cd89c on isolated experiment/shop-resale-screen; base196008e. Slot8db235a9, lockrun/nice10/jobs4, serial paired runs with280second hard budget; raw commands/exits in run-1/RECEIPT.json. No speed or cost claim.

All28tests passed (19unit,9snapshot), including exact archived pre-rule off-arm save bytes, per-trade conservation, diagnostics parity and snapshot code collision rejection. Build and10paired century runs passed. Each run:1000POP groups,100firms/sector,36500days.

| Seed | Coverage change (pp) | Mill receipts change (%) | Sustained sellers / eligible | Mean active days (%) | Resale units | Displaced mill units | Extra units |
|---|---:|---:|---:|---:|---:|---:|---:|
| 42 | -3.756263 | -49.079226 | 0/11 | 9.6969 | 12641 | 11696 | 945 |
| 7 | -6.185783 | -51.161462 | 0/13 | 6.4102 | 14332 | 10794 | 3538 |
| 1234 | 0.000397 | 0.000485 | 0/3 | 5.5555 | 3600 | 3600 | 0 |
| 2026 | 0.000874 | 0.001082 | 0/5 | 4.6666 | 6134 | 6134 | 0 |
| 9001 | 0.050736 | -0.544509 | 0/14 | 4.9999 | 19049 | 19049 | 0 |

**Decision:** keep resale off and do not integrate its World field, snapshot code or settlement into main. Recovery fails the frozen criterion in5/5seeds:0of46eligible first-resale sellers have at least15active days in t+2..t+31. None was censored. No seed reaches the +0.5pp supply-gain threshold. Harm flags occur in3/5seeds (coverage/mill receipts/workers/floor days in42,7; floor days in9001).

The3-day synthetic witness is informative: after selling60units it has6299cents; next day it pays6000wages but buys3units and makes543cents retail revenue, then still trades on t+2. Thus the stronger claim “all liquidation inevitably re-stalls in two days” is false even in this fixture. The measured cohort supports the narrower30-day recovery failure, not a universal bankruptcy theorem.

At final observation all remaining stalled shops in the on arm have nofood. This is consistent with liquidation of stranded assets; no rule formally closes firms or reassigns ownership. Same-state displaced/extra units are exact fixed-price accounting comparisons, not an explanation for all multi-day price, employment or food changes.

CohortCSV preserves every seller,first event,eligibility and active-day count. summarize.py cross-checks counts and uses exact rational comparisons for thresholds. Raw totals are retained to avoid conclusions based on rounded display metrics.

Save code2 identifies resale; code1 is the separate rejected procurement experiment and is refused. Baselinecode0 remains byte-identical. No default policy, external publishing or UI changes.
