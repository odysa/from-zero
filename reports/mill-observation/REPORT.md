# Mill operating-budget observation: do not prioritise a policy experiment

The frozen gate did not pass in any of the five seeds. Across 18,250,000 mill-days,
there were zero paid-mill cash-limited grain purchase events and zero gaps between
the wage-only hiring cap and the candidate joint wage/input cap. No mill budget
policy is implemented or adopted. The existing shop policy remains unchanged.

Measured source: `80cba19`, based on `4bba718`. Five seeds, 1,000 POP groups,
100 firms per sector, 36,500 days, shop budget enabled. The observation gate was
committed before execution: final-365 cash-limited grain / market-boundary food
need >= 0.005 in at least three seeds. This is a priority threshold, not a bound
on dynamic benefits or a claim about all initial conditions.

| Seed | Full-period mill-days | Cash-limited grain | Supply-limited grain | Storage-limited output | Final-year cash / food need |
|---|---:|---:|---:|---:|---:|
| 42 | 3,650,000 | 0 | 61 | 0 | 0 / 31,863,480 |
| 7 | 3,650,000 | 0 | 60 | 0 | 0 / 32,009,950 |
| 1234 | 3,650,000 | 0 | 69 | 0 | 0 / 31,716,190 |
| 2026 | 3,650,000 | 0 | 95 | 0 | 0 / 31,567,620 |
| 9001 | 3,650,000 | 0 | 77 | 0 | 0 / 31,551,690 |

Every mill-day had paid workers in these runs. Supply-limited grain was also zero
in every final year; the small full-period supply shortages are separate from cash
shortages. Storage capacity never prevented production in these trajectories.
Thus neither missing procurement cash nor finished-food storage provides an
observed target for the proposed mill change under these initializations.

## Verification and reproduction

The assigned, bounded validation completed with 43 passing Rust tests (28 core,
9 snapshots, 6 bridge), a release build, and all five simulation runs returning
zero. Tests cover budget boundaries, coexisting cash/supply gaps, storage loss,
observation neutrality with both shop-policy settings, and historical save bytes.
The analyser independently re-sums all 182,500 daily rows against each full-period
and final-year summary and checks input/production identities and zero-worker
partitions. This is correctness evidence, not a performance measurement.

Run `python3 reports/mill-observation/analyze.py reports/mill-observation/run-1`
to reconstruct the gate from the archived daily files. CSVs are losslessly gzip
compressed; the analyser accepts either `.csv` or `.csv.gz`.
`run-1/RECEIPT.json` records the formal run's exact source, commands and exits.
Publication copies replace private workspace prefixes in logs/commands; originals
are retained privately. `PUBLICATION_MANIFEST.json` distinguishes original and
published hashes and identifies every transformation. No measurements or CSV
values were edited. An earlier unreceipted developer compile is excluded from
this validation and from all claims here.

An independent read-only review verified all 23 original files against their
manifest, every one of the 32 daily columns in both windows, and both accounting
identities on every seed-day. It independently reproduced the zero-event result
and 0/5 passing gates. The small supply gaps occurred only in days 1–38; they must
not be described as cash shortages. On these measured paths, even the wage-only
cap did not bind the planned headcount, and the candidate joint cap was identical.
This closes this hypothesis for these initializations, not for other sizes, shocks
or shop-policy settings. No controlled mill-policy comparison was run.
