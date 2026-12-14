# Joint shop operating budget — passes the adoption gate

Measured source9d8a4e6 on experiment/shop-budget-screen, baselinec9b8167. Slot033d4e07, lockrun/nice10/jobs4, hard280s;29tests/build/10paired runs passed. No performance claim. All initial seeds,size,horizon and thresholds fixed in PLAN.md before execution.

| Seed | Food coverage gain (pp) | Total wage change (%) | Change in zero-worker shop-days |
|---|---:|---:|---:|
| 42 | 4.304640 | 7.598055 | -3650 |
| 7 | 3.351477 | 6.268278 | -5840 |
| 1234 | 0.870316 | 6.355886 | -7665 |
| 2026 | 0.909714 | 6.843479 | -7665 |
| 9001 | 5.436057 | 10.888655 | -5840 |

**Decision:** the rule meets the declared gain criterion in5/5seeds, with0food,wage or inactive-shop harms. Adopt inventory-aware joint shop budgeting for newly created worlds. Preserve historical savecode0 semantics and an explicit off switch. Do not adopt procurement or resale experiments.

Each run uses1000POP groups,100firms/sector and36500days; outcome comparisons use the final365days. This is evidence for these model initializations, not empirical validation or a guarantee at every size/parameter. The rule only checks quoted affordability; mills can still lack food, shops can still fail, and the rule does not inject capital or revive every existing trapped shop.

The budget credits existing food and reserves wages plus missing input at the same quote used for procurement. It reduces allowed hiring in some states. Multi-day wage increases in these pairs are an outcome of the changed trajectory, not proof that reducing hiring always increases employment.

summarize.py uses exact rational thresholds and validates wage/worker totals, cash-band partitions, M1 cash-shortfall equality, and zero cash-limited input units for the on arm. Actual supply-limited shortages are separate. Raw full-horizon/final-year totals remain in run-1/. Off-arm byte-for-byte historical save parity is tested, independent of the new constructor default.

The conditional risk remains: an empty shop whose fixed cash is below wage+6*current_quote cannot hire that day. A later lower quote can change affordability. No universal absorbing-band claim follows. Final-year idle-cash fields sum cash over shop-days; they are not a single-date stock of money.

Default integration and native/WASM compatibility validation are recorded separately; these paired results were produced with the experimental switch explicitly off/on, not by silently changing the baseline.
