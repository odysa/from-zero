# Food distribution with the adopted shop budget

The current rule still leaves substantial food shortfalls, unevenly distributed
across POP groups. Every observed day in every seed sells all offered food while
some affordable orders remain unfilled. A separate allocation experiment is
worth considering, but these observations do not establish its dynamic effect.
No economic rule is changed or adopted here.

Source e2db3eb (base 8d77417), seeds 42, 7, 1234, 2026, 9001; 1000 POP groups,
100 firms per sector, 36500 days, shop budget ON. Each statistic below uses days
36136–36500. These groups are not individual households. All parameters are
provisional; results describe these simulations, not real-world forecasts.

| Seed | Served / need | Mean daily group p10 | Full-year group p10 | Zero-food group-days | Group-days below 80% |
|---|---:|---:|---:|---:|---:|
| 42 | 85.16% | 0.5397 | 0.6641 | 11,748 | 87,465 |
| 7 | 85.22% | 0.5518 | 0.6526 | 5,335 | 100,332 |
| 1234 | 82.71% | 0.5072 | 0.6426 | 26,253 | 85,578 |
| 2026 | 81.72% | 0.5009 | 0.6369 | 23,765 | 90,837 |
| 9001 | 85.22% | 0.5496 | 0.6714 | 12,787 | 88,035 |

Each seed has 365000 live group-days. Daily p10 is the nearest-rank tenth
percentile across groups' served/residents on that day, then averaged across
365 days. Full-year p10 first sums served and need for each group across the
year, then takes the percentile; it is not the mean of daily percentiles.
Coverage uses total quantities, not an unweighted mean of group ratios.

## Affordability and supply are distinct

| Seed | Food need | Served | Unaffordable need | Affordable but unserved |
|---|---:|---:|---:|---:|
| 42 | 31,863,480 | 27,136,018 | 3,684,685 | 1,042,777 |
| 7 | 32,009,950 | 27,279,714 | 4,253,647 | 476,589 |
| 1234 | 31,716,190 | 26,232,493 | 3,188,755 | 2,294,942 |
| 2026 | 31,567,620 | 25,797,891 | 3,719,133 | 2,050,596 |
| 9001 | 31,551,690 | 26,889,800 | 3,562,788 | 1,099,102 |

In all five seeds, affordable orders go unserved on 365 of 365 days; unaffordable
need with leftover *offered* retail supply occurs on zero days. Offered supply
excludes inventory beyond shops' paid sales capacity. Thus this does not say all
physical food inventories are empty. On a fixed day, reallocating the same
sold-out offers cannot increase that day's aggregate traded quantity; it can
change who receives it. Multi-day effects remain untested.

Buyer-position deciles show unequal coverage (see analysis.json), but both
employment and buying use rotated order. Group composition, earnings and cash
therefore confound this association. It is not an estimate of the causal effect
of changing purchase order. Rotation spans 1000 groups, whereas this observation
window is only 365 days; the final-year window does not cover a full rotation.

## Decision and verification

Retain current policy. If proceeding, isolate an affordable-demand allocation
rule and test matched seeds for both distribution and aggregate supply/employment;
do not claim rationing solves insufficient income or adds food. Define the
contract and thresholds before running. No policy trial has been run here.

43 Rust tests pass (28 core, 9 snapshot, 6 bridge), release export builds, and all
five runs return zero. Every observed tick is checked against an unobserved replay
for identical snapshot bytes (1825 comparisons). The exporter checks POP cash
identities and food partitions; the analyser independently re-sums 1825000 rows,
checks rank/account uniqueness per day, and reconciles traded quantity to
min(affordable demand, offered supply). This is correctness evidence, not a
performance measurement or independent human/agent review.

Reproduce summaries with:

    python3 reports/household-observation/analyze.py reports/household-observation/run-1

run-1 includes losslessly gzipped CSVs, full daily/group summaries, execution
receipts and logs. PUBLICATION_MANIFEST.json records original and packaged hashes;
private workspace prefixes in text logs/receipts were replaced. CSV data is
unchanged after decompression. Original files are retained separately.
