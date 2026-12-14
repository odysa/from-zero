# Mill procurement evidence gate — no adoption

Source3ab2fc8 on isolated experiment/mill-input-screen; baseline32bf918. Named slot5444ae6a; lockrun/nice10/jobs4; raw logs and receipt in run-a/. No performance measurement.

All29 tests passed (15unit,5rule,9snapshot), release build and all5baseline runs exited0. Each seed ran1000POP groups,100firms per sector,36500days.

| Seed | Mill-days | Storage-binding mill-days | Avoidable grain | Avoidable cash (cents) | Grain spending (cents) | Low-cash mill-days |
|---|---:|---:|---:|---:|---:|---:|
| 42 | 3650000 | 0 | 0 | 0 | 104008493169 | 0 |
| 7 | 3650000 | 0 | 0 | 0 | 106181286112 | 0 |
| 1 | 3650000 | 0 | 0 | 0 | 109087170147 | 0 |
| 2 | 3650000 | 0 | 0 | 0 | 103410853443 | 0 |
| 3 | 3650000 | 0 | 0 | 0 | 101959697648 | 0 |

Across18,250,000mill-days, no storage-binding mill-day or avoidable grain purchase was observed. Total grain spending was524,647,500,519cents. The spending share is0%; the low-cash intersection ratio is undefined because its denominator is0. Both predeclared gate conditions fail.

**Decision:** do not run Step B, do not adopt the candidate, do not add its World field or snapshot-rule encoding to main. Preserve experimental source and tests on the isolated branch. This is a negative screen for these seeds/scale/horizon, not a general proof for all initial conditions. The synthetic storage-boundary unit test establishes that the rule can differ in constructed conditions, not that those conditions occur here.

Baseline observations alone do not establish a counterfactual speedup or welfare improvement. Core investigation returns to the already-observed shop cash trap. Reproduce: build the named commit, run the five baseline commands in PLAN.md, then python3 reports/mill-input-rule/summarize.py.
