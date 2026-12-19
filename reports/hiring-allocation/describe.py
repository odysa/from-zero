"""Compact descriptive tables from the frozen, reconciled panel (no new gates)."""
import csv,json,pathlib,signal,sys
signal.alarm(120)
out=pathlib.Path(sys.argv[1])
rows=list(csv.DictReader((out/"summary.csv").open()))
comparisons=list(csv.DictReader((out/"comparisons.csv").open()))
def bounds(xs):
 xs=list(xs);return [min(xs),max(xs)]
result={"horizons":{},"anyjob":[]}
for horizon in (360,1001):
 cs=[r for r in comparisons if int(r["horizon"])==horizon]
 rs=[r for r in rows if int(r["horizon"])==horizon]
 result["horizons"][str(horizon)]={
  "paired_comparisons":len(cs),
  "food_delta":bounds(int(r["food_delta"]) for r in cs),
  "coverage_delta_pp":bounds(float(r["coverage_delta_pp"]) for r in cs),
  "wages_delta_pct":bounds(float(r["wages_delta_pct"]) for r in cs),
  "food_losses_over_five":sum(int(r["food_delta"]) < -5 for r in cs),
  "food_improvements":sum(int(r["food_delta"]) > 0 for r in cs),
  "food_worst":sorted(cs,key=lambda r:int(r["food_delta"]))[:5],
  "all_working":all(r["all_working"]=="True" for r in rs),
  "days":bounds(int(r["days"]) for r in rs),
 }
 for source in (0,250,500,999):
  xs=[r for r in rs if int(r["source"])==source and r["strategy"]=="0"]
  old=[r for r in xs if r["hiring_seed"]=="-1"]
  new=[r for r in xs if r["hiring_seed"]!="-1"]
  record={"horizon":horizon,"source":source}
  for arm,ys in (("control",old),("hiring",new)):
   record[arm]={k:bounds(int(r[k]) for r in ys) for k in ("jobs","food","wage","transfers","longest_spell","closing_cash")}
  result["anyjob"].append(record)
(out/"DESCRIPTIVE.json").write_text(json.dumps(result,indent=2)+"\n")
print(json.dumps(result,indent=2))
