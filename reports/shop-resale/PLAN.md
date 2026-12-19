# Stalled-shop inventory resale: pre-registered plan

Task #economy-game:#7. Base 196008e. Written before any run. The code has not been compiled or
run by its author; project lead schedules execution in a named slot. Metric definitions follow the
review in #economy-game:#8 (independent reviewer v2) as frozen by project lead in 8254175d and ef5dbbe8. Where
they differ, 8254175d governs.

## Rule (single arm, switch default off)

`World::set_shop_resale(true)`. This runs after labour settles and after mill production, before
the normal mill-to-shop wholesale market.
- **Seller:** a shop with no paid workers today and cash below one wage (`cash < wage`; for a shop
  with no workers this equals its opening cash), holding food.
- **Buyer:** a shop with paid workers today. It orders `max(0, workers*6 - food_held)`, limited by
  cash.
- **Price and matching:** the current wholesale quote, in the existing day rotation, through the
  same atomic cash-and-goods settlement used by every market. Normal wholesale then recomputes
  each shop's gap from post-resale stock.
- **What it does not do:** no new money, free labour, loans or forced resets. Resale does not
  feed price formation. Resale receipts are kept out of retail `sales` and wholesale
  `purchases`. A stalled shop with no stock is out of scope.
- **Saves:** the rule is stored in the save header's former reserved field (0 = off, so
  off-arm saves are byte-identical; 2 = on; other values are rejected).

## Known risk to test (not assumed)

Buyers may take all of a seller's stock. The seller can then hire with its proceeds on the next
day and still stall again with no stock (liquidation rather than recovery). This is conditional:
unspent cash, input purchases and partial sales can each avoid it. Hiring on t+1 is first-day
activation, not lasting recovery.

## Runs

- Arms: `off` and `on`. Seeds 42, 7, 1234, 2026, 9001 (5 pairs). 1000 groups, 100 firms per sector,
  36,500 days (H).
- Command: `cargo run --release --example shop_resale_experiment -- <arm> <seed> [--header]`.
  The script prints one CSV row per arm and seed.
- Keep the raw stdout and stderr, the build log, the commit hash and the slot receipt.

## Frozen definitions

- **Cohort:** first resale per unique seller shop, on day t. Include only t <= H - 31. Report
  `r1_sellers_total`, `r1_censored` and `r1_denominator`.
- **Observation window:** days t+2 to t+31 (30 days). Active = paid_workers > 0 AND household
  retail sales > 0. Resale receipts never count as retail.
- **R1a:** mean of the per-seller active-day fraction (ppm).
- **R1b:** share of sellers with at least 15 active days out of 30 (ppm). No eligible sellers
  gives `NA` (undefined), not 0.
- **Final year:** the last 365 days.
  - Food coverage: consumed / population need, in ppm.
  - Mill receipts: sum of mill wholesale sales.
  - Mean paid mill workers.
  - Low-cash mill-days: closing cash < one wage.
  - Wholesale floor days: quote equals the next grain quote + ceil(300/7).
- **Within-day accounting (each day, exact):** D = staffed shops' affordable gaps before
  resale; S = mill food offered; Q = resale units.
  - Displaced mill units = min(D, S) - min(D - Q, S).
  - Extra units = Q - displaced.
  - The identity actual wholesale sale = min(D - Q, S) is asserted in tests on every day of both
    arms. This is a same-state comparison within one day, not a multi-day causal claim.

## Decision rules (fixed now)

- **Recovery is falsified** if R1b < 20% on at least 4 of 5 seeds. Seeds with R1b undefined
  are reported as such and do not count toward the 4.
- **Supply gain** requires final-year food coverage to rise by at least 0.5 percentage points on
  at least 4 of 5 seeds.
- **Regression (harm)** on at least 2 of 5 seeds is any of the following:
  - final-year coverage falls by more than 0.5 pp;
  - final-year mill receipts fall by more than 5%;
  - low-cash mill-days increase;
  - wholesale floor days increase.
- **Outcome:** the rule stays off by default unless recovery is not falsified and there is no
  regression. Supply gain is reported either way. A null or negative result is a valid outcome.
  No parameter is tuned after results are seen; any variant (for example, the capped-sale idea
  from #8) is a new labelled arm with its own pre-registration.

## Tests (written, not run)

`src/resale_tests.rs`:
- Rule off is the default, and an explicit off matches it over 730 days; the save header stays
  0.
- With the rule off, the absorbing stall is unchanged.
- One resale moves stock and cash atomically and conserves totals; it is not booked as
  wholesale or retail.
- Normal wholesale orders only the post-resale gap.
- Three-day witness: t, t+1, t+2, recording labour, stock, input purchases and retail sales.
- Buyers are limited by cash and by their gap; staffed shops, shops with one wage of cash, and
  shops with no stock do not sell.
- Replay and observed parity hold with the rule on.
- Per-firm cash identities hold, including `resale_cash`.
- The displacement identity holds every day.
- Century conservation holds.
- The rule survives save and load; bad codes are rejected.

## Integrator freeze before any execution
- Code1 remains reserved for the rejected mill-input experiment; resale uses code2, and rejects code1. This avoids silent cross-experiment save reinterpretation.
- The original #8 harm list also includes reduced final-year mean paid mill workers; retain that check (strictly lower in>=2seeds), along with the four listed harm measures.
- Failure to falsify recovery is not sufficient evidence to adopt a new default. Default adoption requires positive support: R1b>=20% in>=4seeds, the declared supply gain, and no declared regression. Otherwise keep this isolated/off and report the exact outcome. No parameter tuning.
