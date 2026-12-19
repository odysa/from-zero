# Affordability audit: large rent outflows accompany depleted cash buffers

Task35. Read-only audit source d8cfb26d43599ef7597ca0c83670f6f63dd616d9.
Input: task34's unchanged complete matrix, SHA256
615b01f994b80238fd46ed73034d6e159cd4d4dd93c6ffcb4e78f36fc91f1081.
Author review only; no new simulation, policy change or default adoption.

## Finding and boundary

The larger pooled transfers in the failed hiring trial do not translate into a
larger cash buffer: rent payments increase greatly, while wage income falls.
This is an exact accounting finding. It is not an isolated causal estimate of
the effect of rent, and it does not justify changing the housing rule yet.

For the worst pair (world2026/source500/original mixed/hiring seed0), over1001days:

| Flow, cents | IND4 control | IND5 treatment | Difference |
|---|---:|---:|---:|
|Wages|130500|105900|-24600|
|Pooled transfers|115010|337532|+222522|
|Food spending|207187|192342|-14845|
|Rent spending|18435|255930|+237495|
|Closing cash|24888|160|-24728|
|Food days|1001|984|-17|

Both start with5000c and have no estate flow. The cash difference reconciles
exactly: −24600+222522−(−14845)−237495=−24728c. Lower food expenditure does not
mean improved welfare: the treatment also buys food on17fewer days.

The first missing-food day is965. The treatment opens with146c, earns no wage,
and cannot afford food. It subsequently pays126c rent and receives125c pooled
transfer, closing at145c. The control has23967c before food, pays212c for food,
1c rent and receives116c, closing at23870c. The treatment's exact food quote on
that day was not exported and remains unknown; all we can bound is price≥147c.
The control's212c quote must not be substituted for it.

## Complete fixed comparison set

The audit retains both mixed strategies, all five hiring seeds and both controls
for world2026/source500:12paths and12012days. All daily cash identities, cash
continuity, food categories and complete day sequences pass. All six failed pairs
and four passing pairs are included. A pass means loss≤5food days under the
original screening rule; it does not mean no hunger.

| Strategy | Hiring seed | Food days | First gap day | Total rent, cents | Original food gate |
|---|---:|---:|---:|---:|---|
|Original mixed|control|1001|none|18435|reference|
|Original mixed|0|984|965|255930|fail|
|Original mixed|1|992|974|257367|fail|
|Original mixed|2|998|972|249076|pass|
|Original mixed|3|995|962|251323|fail|
|Original mixed|4|993|969|243697|fail|
|Shifted mixed|control|1001|none|18423|reference|
|Shifted mixed|0|996|957|260386|pass|
|Shifted mixed|1|990|957|258268|fail|
|Shifted mixed|2|998|990|268205|pass|
|Shifted mixed|3|997|973|254415|pass|
|Shifted mixed|4|993|966|249162|fail|

All ten treatments have some unaffordable food days, including the four passing
ones. No selected path records affordable-but-unserved food. First gaps occur
on days957–990. Larger total rent does not by itself rank the losses: shifted
seed2 pays268205c rent yet loses only3food days, while original seed0 pays255930c
and loses17. Wages, transfers, prices and their timing also differ.

For original mixed, realized purchase-price ranges are180–212c in the control
and150–222c across treatment purchases. For shifted mixed they are173–212c and
146–222c. These ranges cover bought units only, not missing-food quotes or a
cost-of-living index. In every treatment, the first day when both arms buy at
different prices is40:181c treatment versus182c control. Thus a uniform claim
that treatment food prices are always higher is unsupported.

## What the code establishes

In src/lib.rs the tick pays wages before retail; it then purchases food, updates
commodity prices, charges housing and distributes pooled transfers. Therefore
cash before the food purchase is opening cash plus current wages. Today's rent
is charged after today's food attempt, and today's transfer arrives after both;
previous days' spending and transfers are already reflected in opening cash.
The missing food is not caused by rent being charged before food on the same day.

Housing demand is limited by households and post-food cash divided by rent;
occupancy is further limited by available units. The next rent is adjusted from
aggregate affordable housing demand relative to housing units. A plausible
follow-up is that redistribution changes affordable housing demand and rent,
which in turn changes later cash buffers. This audit observes rent outflows but
does not export enough housing quantities/quotes to establish that feedback.

Retail observations already contain cash and price, but examples/hiring.rs
omitted them from its daily export. Missing-day food prices are deliberately
null in selected-days.csv; the price_lower_bound column contains only the
integer lower bound cash_before_food+1. No neighboring date or alternate path
was used to fill the gap. Paired cumulative differences, including each first-gap
prefix, are in RESULTS.json and are accounting comparisons of evolving paths.

## Validation and evidence

The first audit run passed without a retry. It read360360input rows, selected the
frozen12012rows and reproduced the six original failures. No model was rebuilt
or advanced. The120second alarm covers the audit; named slote8dc31a8 allowed
20:35–20:40UTC with lockrun/nice10 and a single analysis process. Notice971e3439
was delivered after unread shared-machine messages were reviewed. Audit ran
20:35:32–20:35:33Z, exit0;30second-bounded packaging also passed. Release47f1bc55
verified no lock or audit/package processes at20:35:47Z.

Raw files remain in deliverables/hiring-affordability-raw-1. Packaged copies in
evidence/run-1 contain RECEIPT.json,RESULTS.json,selected-days.csv and HASHES.json.
All three raw/packaged hashes match; no redaction was needed. The receipt records
the exact input hash. The plan and script were committed before execution.
This is an author-written independent accounting pass, not independent review.

## Next observation, before another rule

Keep the rejected hiring candidate opt-in and retain the six failures. A separate
observation contract should export exact pre-food cash and quote on every day,
post-food/pre-housing cash, rent quote and actual housing units, aggregate
housing demand/occupancy/supply, and post-rent/post-transfer cash. Preserve daily
receipts, all RNG streams and canonical saves byte-for-byte. Replay the same
12paths and compare with these frozen rows before interpreting new diagnostics.

That would distinguish quote changes, housing access and cash timing without
changing policy. Only after observing those quantities should a new hypothesis
or counterfactual be specified. This audit selects no subsidy, reserve, rent cap
or altered spending priority, and it does not reopen browser or finance work.
