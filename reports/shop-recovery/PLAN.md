# Shop recovery mechanism: baseline witness

Source baseline86c9c71. No default rule change or external transfer API.

Observed final-day cash below one wage:32/29/33shops for seeds42/7/2026 in existing century diagnostics. This is a state count, not firm death-date evidence.

Claim under the present closed model: a shop with cash<its positive wage cannot escape on its own. It pays no workers; its purchase target is zero; all food is withheld from retail when workers=0; dividends transfer only out of firms. No branch transfers income into that shop. Hence cash and food persist, by induction while these rules/firm parameters remain unchanged. A shop with retained inventory still cannot liquidate it. This claim does not apply to farms/mills, whose inventory sales are not capped by current paid labor.

Tests: cash0 or299 cents crossed with food0 or60 units,365days with daily flow/cash/stock assertions; control300cents with60food must hire1worker and sell inventory on its firstday. Initial cash redistributed to a POP within the closed ledger; fixture food is explicit initial stock. This establishes a mechanism, not economic desirability or optimal rescue.

Next policy choices require real transaction counterparties: liquidation via another staffed seller, recapitalization by existing owners with priced ownership, or explicit exit/reentry. Do not add cash, free labor, automatic subsidy or a numerical balance clamp. First separate onset/stock availability in measured traces before choosing a minimal rule.

## Executed result
Dec13 named slot5eb89ca1, lockrun/nice10/jobs4: all11engine and9snapshot tests passed. Both mechanism witnesses passed. Raw cargo-test.log and RECEIPT.json retained. No policy was changed. Read-only independent reviewer found no issue with the proof or control; neither the one-day control nor365-day witness establishes a desirable rescue policy.
