# Retail ceiling diagnostic result

**Removing only the retail markup ceiling worsened final-year food coverage and employment in all five paired seeds.** The nominal-only hypothesis failed every predeclared threshold in the same direction in all five seeds. Keep the default rule unchanged; removing the clamp is not a fix for the model's shortages.

Experiment source commit `844d680`, based on diagnostic commit `8a5a46f`. Both release builds and all ten century runs completed with invariants enabled. Same initial settings and demographic random streams; population, nominal food need and total cash match within each pair. Exact commands and UTC start/end are in RECEIPT.json; raw CSV stdout and stderr are retained. These are untimed correctness experiments on the shared Mac, not performance results. An initial lock acquisition failed with exit75 before any command ran; the later named handoff ran successfully.

| Seed | Food coverage, baseline → variant | Coverage Δ pp | Mean paid employment Δ % | Food cash-limited POP-group-days Δ pp | Variant final retail price (cents) |
|---|---:|---:|---:|---:|---:|
| 42 | 80.86% → 73.20% | -7.66 | -7.78 | 49.99 | 5480 |
| 7 | 81.87% → 76.05% | -5.82 | -5.69 | 48.82 | 5123 |
| 1234 | 81.84% → 79.15% | -2.69 | -3.18 | 69.90 | 5060 |
| 2026 | 80.81% → 77.78% | -3.03 | -3.69 | 66.05 | 4721 |
| 9001 | 79.79% → 73.15% | -6.63 | -7.92 | 67.51 | 5404 |

## Interpretation and next decision

Price affects real purchasing power and subsequent hiring in this model. This controlled experiment supports that statement, but does not separately identify every downstream feedback. It does not establish the 2x bound as realistic or optimal. The generic numerical price cap and replacement-cost floor remain in the variant.

The baseline diagnostics independently expose shops with too little cash to hire even one worker and no credit/entry channel. A future change should model ownership-funded recapitalization, borrowing or exit/re-entry explicitly, with counterpart cash conserved and outcomes measured. Do not add free subsidies or tune the price bound to make the totals look better. Inventory-adjusted profit, leases, individual-player actions and credit remain unimplemented.

The experimental feature and harness stay on `experiment/price-screen`; only this evidence is copied into the integration branch. No default economic rule changes are adopted.
