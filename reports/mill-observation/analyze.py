"""Reconcile exported integer totals and apply the pre-execution priority gate."""
import csv, gzip, json, pathlib, sys
from fractions import Fraction
root = pathlib.Path(sys.argv[1])
results = []
for seed in [42, 7, 1234, 2026, 9001]:
    path = root/f"{seed}.csv"
    stream = path.open() if path.exists() else gzip.open(str(path)+".gz", "rt")
    with stream as f:
        rows = [{k:int(v) for k,v in row.items()} for row in csv.DictReader(f)]
    assert [r["day"] for r in rows] == list(range(1, 36501))
    with (root/f"{seed}.stdout").open() as f:
        summaries = list(csv.DictReader(f))
    assert [r["window"] for r in summaries] == ["full", "final365"]
    for summary, selected in zip(summaries, [rows, rows[-365:]]):
        assert int(summary["seed"]) == seed
        assert (int(summary["groups"]), int(summary["firms_per_sector"]), int(summary["days"])) == (1000,100,36500)
        for k in rows[0]:
            if k != "day": assert sum(r[k] for r in selected) == int(summary[k]), (seed,k)
    for row in rows:
        assert row["mill_days"] == 100
        assert row["zero_worker_mill_days"] == sum(row[k] for k in ["zero_worker_no_plan", "zero_worker_wage_cap_zero", "zero_worker_labor_unavailable"])
        assert row["input_order"] == row["input_cash_limited"]+row["input_supply_shortfall"]+row["input_filled"]
        assert row["paid_capacity"] == row["actual_output"]+row["input_limited_output"]+row["storage_limited_output"]
        assert all(v >= 0 for v in row.values())
    fy = summaries[1]
    ratio = Fraction(int(fy["input_cash_limited"]), int(fy["food_need"]))
    results.append({"seed":seed, "final365_cash_gap":int(fy["input_cash_limited"]),
                    "final365_food_need":int(fy["food_need"]), "cash_gap_need_ratio":str(ratio),
                    "gate_met":ratio >= Fraction(1,200), "full":summaries[0], "final365":fy})
print(json.dumps({"gate":"final365 cash gap / need >= 1/200 in at least 3/5 seeds; priority only, not a benefit bound",
                  "gate_met":sum(r["gate_met"] for r in results)>=3,"seeds":results},indent=2))
