"""Summarize exporter CSVs; money in cents, group-level outcomes only."""
import csv
import json
from pathlib import Path

root = Path(__file__).parent / "export"

def read(name):
    with (root / name).open() as f:
        return [{k: (v if k == "sector" else int(v)) for k, v in r.items()} for r in csv.DictReader(f)]

def distribution(values):
    values = sorted(values)
    return {"min": values[0], "p10": values[(len(values)-1)//10],
            "median_lower": values[(len(values)-1)//2], "p90": values[9*(len(values)-1)//10], "max": values[-1]}

days, firms, pops, runs = (read(n) for n in ("daily.csv", "firms.csv", "pops.csv", "runs.csv"))
result = []
for run in runs:
    seed = run["seed"]
    ds = [d for d in days if d["seed"] == seed]
    ps = [p for p in pops if p["seed"] == seed]
    totals = {k: sum(d[k] for d in ds) for k in ("residents", "food_affordable", "food_served", "food_unaffordable", "food_unserved", "housing_need", "housing_affordable", "housing_served", "housing_unaffordable", "housing_unserved")}
    assert totals["residents"] == totals["food_served"] + totals["food_unaffordable"] + totals["food_unserved"]
    assert totals["housing_need"] == totals["housing_served"] + totals["housing_unaffordable"] + totals["housing_unserved"]
    sectors = {}
    for sector in ("farm", "mill", "shop"):
        fs = [f for f in firms if f["seed"] == seed and f["sector"] == sector]
        sectors[sector] = {
            "final_day_totals": {k: sum(f[k] for f in fs) for k in ("planned_workers", "affordable_workers", "paid_workers", "input_order", "input_affordable", "input_filled", "wages", "sales", "purchases", "cash_operating_surplus")},
            "final_day_distributions": {k: distribution([f[k] for f in fs]) for k in ("opening_cash", "after_wages_cash", "closing_cash", "paid_workers", "cash_operating_surplus", "closing_grain", "closing_food")},
            "final_day_negative_cash_surplus_firms": sum(f["cash_operating_surplus"] < 0 for f in fs),
        }
    result.append({"run":run,"final_year_totals":totals,"final_year_food_coverage":totals["food_served"]/totals["residents"],
                   "final_day_pop_cash":distribution([p["closing_cash"] for p in ps]),
                   "final_day_pop_groups_missing_food":sum(p["food_served"]<p["residents"] for p in ps),
                   "sectors":sectors})
(root.parent / "SUMMARY.json").write_text(json.dumps(result, indent=2)+"\n")
print(json.dumps(result, indent=2))
