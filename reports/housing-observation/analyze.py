"""Independent frozen panel checks; invoked inside the bounded driver."""
import csv,hashlib,json,pathlib,sys
out=pathlib.Path(sys.argv[1]);matrix=out/"matrix"
old=pathlib.Path("reports/hiring-allocation/evidence/continuation/matrix")
assert hashlib.sha256((old/"days.csv").read_bytes()).hexdigest()=="615b01f994b80238fd46ed73034d6e159cd4d4dd93c6ffcb4e78f36fc91f1081"
def key(r):return tuple(int(r[k]) for k in ("strategy","hiring_seed","day"))
with (old/"days.csv").open() as f:
 ref={key(r):r for r in csv.DictReader(f) if r["seed"]=="2026" and r["source"]=="500" and r["strategy"] in ("1","2")}
with (matrix/"days.csv").open() as f: rows=list(csv.DictReader(f))
assert len(rows)==len(ref)==12012
assert len({key(r) for r in rows})==12012
for r in rows:assert r==ref[key(r)],key(r)
for p in matrix.glob("*.ind*"):assert p.read_bytes()==(old/p.name).read_bytes(),p.name
assert len(list(matrix.glob("*.ind*")))==12
with (matrix/"phases.csv").open() as f: phases=list(csv.DictReader(f))
assert len(phases)==12012 and len({key(r) for r in phases})==12012
phase={key(r):{k:int(v) for k,v in r.items()} for r in phases}
groups={}
for r in rows:
 n={k:int(v) for k,v in r.items() if k not in ("status","outcome","sector")}
 n.update(phase[key(r)]);groups.setdefault(key(r)[:2],[]).append(n)
 assert r["status"]=="WorkingAge"
 assert n["pre_food"]==n["opening_cash"]+n["wage"]
 assert n["post_food"]==n["pre_food"]-n["food_paid"]
 assert n["post_rent"]==n["post_food"]-n["rent"]
 assert n["post_pool"]==n["post_rent"]+n["transfer"]
 assert n["final_cash"]==n["post_pool"]-n["estate"]
 assert n["food_unaffordable"]==int(n["pre_food"]<n["food_price"])
 assert n["housing_need"]==n["housing_affordable"]+n["housing_unaffordable"]
 assert n["housing_affordable"]==n["housing_served"]+n["housing_unserved"]
 assert n["aggregate_need"]>=n["aggregate_affordable"]>=n["occupied"]
 d,s,p=n["aggregate_affordable"],n["supply"],n["rent_price"]
 num=p*(d-s);den=20*(d+s)
 delta=(abs(num)//den)*(1 if num>=0 else -1) if den else 0
 if delta==0 and d!=s:delta=1 if d>s else -1
 assert n["next_rent_price"]==max(1,min(1000000,p+delta))
for xs in groups.values():
 assert [r["day"] for r in xs]==list(range(1,1002))
 for a,b in zip(xs,xs[1:]):
  assert a["next_rent_price"]==b["rent_price"] and a["next_food_price"]==b["food_price"]
  assert a["final_cash"]==b["opening_cash"]
def difference(xs,base):
 fields=("wage","transfer","food_paid","rent","estate","food_served")
 d={k:sum(a[k]-b[k] for a,b in zip(xs,base)) for k in fields}
 d["cash"]=xs[-1]["final_cash"]-base[-1]["final_cash"]
 assert d["wage"]+d["transfer"]-d["food_paid"]-d["rent"]-d["estate"]==d["cash"]
 return d
summary=[]
for (s,h),xs in sorted(groups.items()):
 base=groups[(s,-1)];gaps=[r for r in xs if r["food_served"]==0]
 z={"strategy":s,"hiring_seed":h,"food_days":sum(r["food_served"] for r in xs),"gaps":gaps}
 z["summary"]={str(n):difference(xs[:n],base[:n]) for n in (360,1001)}
 if h>=0:
  fields=("food_price","rent_price","aggregate_affordable","occupied","pre_food")
  z["first_difference"]={k:next(({"day":a["day"],"treatment":a[k],"control":b[k]} for a,b in zip(xs,base) if a[k]!=b[k]),None) for k in fields}
  if gaps:
   day=gaps[0]["day"];z["first_gap_control"]=base[day-1];z["first_gap_prefix"]=difference(xs[:day],base[:day])
   z["gap_margins"]=[{"day":a["day"],"cash_minus_quote":a["pre_food"]-a["food_price"],"cash_delta":a["pre_food"]-base[a["day"]-1]["pre_food"],"quote_delta":a["food_price"]-base[a["day"]-1]["food_price"]} for a in gaps]
 summary.append(z)
assert sum(z["summary"]["1001"]["food_served"] < -5 for z in summary)==6
(out/"RESULTS.json").write_text(json.dumps({"paths":summary,"old_rows_matched":12012,"final_saves_matched":12,"phase_checks":12012},indent=2)+"\n")
print("12012 old rows and phase checks; 12 final saves; all six original failures retained")
