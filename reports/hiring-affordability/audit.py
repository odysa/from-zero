"""Frozen twelve-path audit of existing evidence; no model execution."""
import csv,datetime,hashlib,json,pathlib,signal,subprocess,sys,traceback
def deadline(signum,frame):raise TimeoutError("120second audit deadline")
signal.signal(signal.SIGALRM,deadline)
signal.alarm(120)
out=pathlib.Path(sys.argv[1]);out.mkdir(parents=True,exist_ok=False)
source=pathlib.Path("reports/hiring-allocation/evidence/continuation/matrix/days.csv")
now=lambda:datetime.datetime.now(datetime.timezone.utc).isoformat()
receipt={"start":now(),"slot":sys.argv[2],"hard_limit_seconds":120,"source_commit":subprocess.check_output(["git","rev-parse","HEAD"],text=True).strip(),"input":str(source)}
try:
 receipt["input_sha256"]=hashlib.sha256(source.read_bytes()).hexdigest()
 groups={};rows=0
 with source.open() as f:
  for r in csv.DictReader(f):
   rows+=1
   if (r["seed"],r["source"])!=("2026","500") or r["strategy"] not in ("1","2"):continue
   n={k:int(v) for k,v in r.items() if k not in ("status","outcome","sector")}
   key=(n["strategy"],n["hiring_seed"]);xs=groups.setdefault(key,[])
   assert n["day"]==len(xs)+1
   assert r["status"]=="WorkingAge"
   assert n["food_served"]+n["food_unaffordable"]+n["food_unserved"]==1
   assert n["opening_cash"]+n["wage"]+n["transfer"]-n["food_paid"]-n["rent"]-n["estate"]==n["final_cash"]
   if xs:assert n["opening_cash"]==xs[-1]["final_cash"]
   n.update(strategy=key[0],hiring_seed=key[1],outcome=r["outcome"],sector=r["sector"])
   n["before_food_cash"]=n["opening_cash"]+n["wage"]
   n["observed_price"]=n["food_paid"] if n["food_served"] else None
   n["price_lower_bound"]=n["before_food_cash"]+1 if n["food_unaffordable"] else None
   if n["food_served"]:assert n["before_food_cash"]>=n["food_paid"]>0
   else:assert n["food_paid"]==0
   xs.append(n)
 assert rows==360360 and set(groups)=={(s,h) for s in (1,2) for h in range(-1,5)}
 assert all(len(xs)==1001 for xs in groups.values())
 fields=["strategy","hiring_seed","day","outcome","sector","opening_cash","wage","before_food_cash","observed_price","price_lower_bound","food_served","food_unaffordable","food_unserved","food_paid","rent","transfer","estate","final_cash"]
 with (out/"selected-days.csv").open("w",newline="") as f:
  w=csv.DictWriter(f,fieldnames=fields,extrasaction="ignore");w.writeheader()
  for key in sorted(groups):w.writerows(groups[key])
 def totals(xs):
  z={k:sum(r[k] for r in xs) for k in ("wage","transfer","food_paid","rent","estate","food_served","food_unaffordable","food_unserved")}
  z.update(days=len(xs),jobs=sum(r["outcome"]=="Employed" for r in xs),opening_cash=xs[0]["opening_cash"],closing_cash=xs[-1]["final_cash"])
  assert z["opening_cash"]+z["wage"]+z["transfer"]-z["food_paid"]-z["rent"]-z["estate"]==z["closing_cash"]
  prices=[r["observed_price"] for r in xs if r["observed_price"] is not None]
  z["observed_price_range"]=[min(prices),max(prices)]
  return z
 def difference(a,b):
  ta,tb=totals(a),totals(b);assert ta["opening_cash"]==tb["opening_cash"]
  d={k:ta[k]-tb[k] for k in ("wage","transfer","food_paid","rent","estate","closing_cash","food_served")}
  assert d["wage"]+d["transfer"]-d["food_paid"]-d["rent"]-d["estate"]==d["closing_cash"]
  return d
 summaries=[]
 for (s,h),xs in sorted(groups.items()):
  base=groups[(s,-1)];gaps=[{k:r[k] for k in fields} for r in xs if not r["food_served"]]
  z={"strategy":s,"hiring_seed":h,"totals":totals(xs),"gaps":gaps}
  if h>=0:
   z["difference"]=difference(xs,base);z["gate_failed"]=z["difference"]["food_served"] < -5
   z["first_cash_difference_day"]=next((a["day"] for a,b in zip(xs,base) if a["final_cash"]!=b["final_cash"]),None)
   z["first_joint_purchase_price_difference"]=next(({"day":a["day"],"treatment_price":a["observed_price"],"control_price":b["observed_price"]} for a,b in zip(xs,base) if a["observed_price"] is not None and b["observed_price"] is not None and a["observed_price"]!=b["observed_price"]),None)
   if gaps:
    day=gaps[0]["day"];z["first_gap_prefix_difference"]=difference(xs[:day],base[:day]);z["control_at_first_gap"]={k:base[day-1][k] for k in fields}
  summaries.append(z)
 result={"input_rows":rows,"selected_paths":len(groups),"selected_days":12012,"failed_pairs":sum(z.get("gate_failed",False) for z in summaries),"paths":summaries,"missing_gap_prices_not_imputed":True}
 assert result["failed_pairs"]==6
 (out/"RESULTS.json").write_text(json.dumps(result,indent=2)+"\n")
 receipt["exit"]=0
 print(json.dumps({k:v for k,v in result.items() if k!="paths"}))
except BaseException:
 receipt["exit"]=1;(out/"FIRST_FAILURE.txt").write_text(traceback.format_exc());raise
finally:
 receipt["end"]=now();(out/"RECEIPT.json").write_text(json.dumps(receipt,indent=2)+"\n")
