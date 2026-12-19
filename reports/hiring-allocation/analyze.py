"""Independent exported-row reconciliation and frozen decision gates."""
import collections,csv,hashlib,itertools,json,pathlib,statistics,sys
out=pathlib.Path(sys.argv[1]);matrix=out/"matrix"
old=pathlib.Path("reports/pool-rounding/evidence/run-1/matrix/days.csv")
expected={}
with old.open() as f:
 reader=csv.DictReader(f);oldfields=reader.fieldnames
 for r in reader:
  if r["mode"]=="1":
   key=tuple(int(r[k]) for k in ("seed","source","strategy","day"))
   expected[key]=hashlib.sha256(",".join(r[k] for k in oldfields).encode()).hexdigest()
# The first unoptimized run was stopped early for operational cost. Compare every
# complete emitted CSV line, leaving its potentially torn last line untouched.
prior=pathlib.Path("../../deliverables/hiring-matrix-raw-1/matrix/days.csv")
prior_hashes={}
with prior.open("rb") as f:
 prior_header=f.readline().decode().strip().split(",")
 for raw in f:
  if not raw.endswith(b"\n"):continue
  vals=raw.decode().strip().split(",")
  assert len(vals)==len(prior_header)
  r=dict(zip(prior_header,vals))
  key=tuple(int(r[k]) for k in ("seed","source","strategy","hiring_seed","day"))
  prior_hashes[key]=hashlib.sha256(raw.rstrip(b"\r\n")).hexdigest()
prior_matched=set()
summary={};matched=set();rows=0
for r in csv.DictReader((matrix/"days.csv").open()):
 rows+=1;seed,source,strategy,mode,day,hire=(int(r[k]) for k in ("seed","source","strategy","mode","day","hiring_seed"))
 key=(seed,source,strategy,hire)
 pk=(*key,day)
 if pk in prior_hashes:
  assert hashlib.sha256(",".join(r[k] for k in prior_header).encode()).hexdigest()==prior_hashes[pk],("preoptimization mismatch",pk)
  prior_matched.add(pk)
 if mode==1:
  assert hire==-1;ck=(seed,source,strategy,day)
  assert ck not in matched and hashlib.sha256(",".join(r[k] for k in oldfields).encode()).hexdigest()==expected[ck],("IND4 mismatch",ck)
  matched.add(ck)
 else:assert mode==2 and 0<=hire<5
 n=lambda k:int(r[k])
 assert n("opening_cash")+n("wage")-n("food_paid")-n("rent")+n("transfer")-n("estate")==n("final_cash")
 assert n("food_served")+n("food_unaffordable")+n("food_unserved")==1
 assert 0<=n("max_error_num")<n("weight")
 for horizon in (360,1001):
  if day>horizon:continue
  a=summary.setdefault((*key,horizon),dict(days=0,jobs=0,seeking=0,spell=0,longest_spell=0,wage=0,food=0,unaffordable=0,unserved=0,transfers=0,aggregate_wages=0,paid_workers=0,total_food=0,need=0,closing_cash=0,population=0,adults=0,farm_jobs=0,mill_jobs=0,shop_jobs=0,farm_wages=0,mill_wages=0,shop_wages=0,status="",all_working=True))
  assert day==a["days"]+1
  a["days"]+=1;a["jobs"]+=int(r["outcome"]=="Employed");a["seeking"]+=int(r["outcome"] in ("Employed","NotMatched"))
  a["spell"]=a["spell"]+1 if r["outcome"]=="NotMatched" else 0;a["longest_spell"]=max(a["longest_spell"],a["spell"])
  for dest,src in [("wage","wage"),("food","food_served"),("unaffordable","food_unaffordable"),("unserved","food_unserved"),("transfers","transfer"),("aggregate_wages","aggregate_wages"),("paid_workers","paid_workers"),("total_food","total_food"),("need","opening_population")]:a[dest]+=n(src)
  if r["sector"]!="None":
   sector=r["sector"].lower();a[sector+"_jobs"]+=1;a[sector+"_wages"]+=n("wage")
  a["population"]=n("population");a["adults"]=n("adults")
  a["closing_cash"]=n("final_cash");a["status"]=r["status"];a["all_working"]&=r["status"]=="WorkingAge"
assert len(matched)==len(expected)==60060
assert len(prior_matched)==len(prior_hashes) and len(prior_matched)>0
prior_saves=0
for p in prior.parent.iterdir():
 if p.suffix in (".ind4",".ind5"):
  assert p.read_bytes()==(matrix/p.name).read_bytes(),("preoptimization save mismatch",p.name)
  prior_saves+=1
assert prior_saves==28
assert len(summary)==720 and rows==sum(a["days"] for key,a in summary.items() if key[-1]==1001)
# Reconcile every fork firm and independently replay selected full allocations.
firm_meta={};fork_firms=0
for r in csv.DictReader((matrix/"fork-firms.csv").open()):
 n=lambda k:int(r[k]);fork_firms+=1
 assert n("seats")==min(n("eligible"),n("budget"))==n("total_hires")
 assert n("total_hires")+n("residual")==n("budget")
 assert n("draws")==n("seats")+n("rejections")
 if n("hired"):assert n("player_eligible") and not n("already_employed")
 if (n("seed"),n("source"),n("strategy"),n("hiring_seed"))==(42,999,0,0):firm_meta[(n("day"),n("firm"))]=r
mask=(1<<64)-1
class Stream:
 def __init__(self):self.state=0;self.draws=0;self.rejections=0
 def index(self,bound):
  threshold=(1<<64)%bound
  while True:
   self.state=(self.state+0x9e3779b97f4a7c15)&mask;z=self.state
   z=((z^(z>>30))*0xbf58476d1ce4e5b9)&mask;z=((z^(z>>27))*0x94d049bb133111eb)&mask;x=z^(z>>31);self.draws+=1
   if x>=threshold:return x%bound
   self.rejections+=1
streams={};checked=0
reader=csv.DictReader((matrix/"selected-allocations.csv").open())
for key,group in itertools.groupby(reader,lambda r:(int(r["day"]),int(r["firm"]))):
 records=list(group);meta=firm_meta[key];stream=streams.setdefault(key[0],Stream())
 weights=[int(r["available"]) for r in records];expected_hires=[0]*len(weights)
 assert [int(r["account"]) for r in records]==sorted(int(r["account"]) for r in records)
 total=sum(weights);assert total==int(meta["eligible"]);before=(stream.draws,stream.rejections)
 # Independent linear prefix selection; deliberately no Fenwick tree.
 for _ in range(int(meta["seats"])):
  rank=stream.index(total)
  for i,w in enumerate(weights):
   if rank<w:weights[i]-=1;expected_hires[i]+=1;total-=1;break
   rank-=w
  else:raise AssertionError("rank missing")
 assert expected_hires==[int(r["hires"]) for r in records],key
 assert (stream.draws-before[0],stream.rejections-before[1])==(int(meta["draws"]),int(meta["rejections"]))
 checked+=1
assert checked==len(firm_meta)==1800
fork_count=0
for r in csv.DictReader((matrix/"forks.csv").open()):
 fork_count+=1
 if int(r["strategy"])==0:
  assert r["old_jobs"]==r["new_jobs"] and r["old_wages"]==r["new_wages"]
assert fork_count==1800 and fork_firms==540000
# Frozen gates, censoring never counted as success.
gate1=[];gate2=[];gate3=[];gate4=[];censored=[];comparisons=[]
seeds=[42,7,1234,2026,9001];sources=[0,250,500,999]
medians={}
for seed in seeds:
 for source in sources:
  xs=[summary[(seed,source,0,h,360)] for h in range(5)]
  complete=all(x["days"]==360 and x["all_working"] for x in xs)
  median=statistics.median(x["jobs"] for x in xs);medians[(seed,source)]=median
  gate1.append(dict(seed=seed,source=source,median_jobs=median,evaluable=complete,passed=complete and median>=90))
 oldjobs=[summary[(seed,s,0,-1,360)]["jobs"] for s in sources];newjobs=[medians[(seed,s)] for s in sources]
 oldrange=max(oldjobs)-min(oldjobs);newrange=max(newjobs)-min(newjobs)
 complete=all(x["evaluable"] for x in gate1 if x["seed"]==seed)
 gate2.append(dict(seed=seed,old_range=oldrange,new_range=newrange,evaluable=complete,passed=complete and newrange*4<=oldrange))
for key,a in sorted(summary.items()):
 seed,source,strategy,hire,horizon=key
 if hire<0:continue
 b=summary[(seed,source,strategy,-1,horizon)]
 complete=a["days"]==b["days"]==horizon and a["all_working"] and b["all_working"]
 if not complete:censored.append(key)
 food_ok=(a["total_food"]*b["need"]-b["total_food"]*a["need"])*200>=-a["need"]*b["need"]
 wages_ok=a["aggregate_wages"]*100>=b["aggregate_wages"]*99
 if not (complete and food_ok and wages_ok):gate3.append(dict(key=key,evaluable=complete,food_ok=food_ok,wages_ok=wages_ok))
 if not (complete and a["food"]>=b["food"]-5):gate4.append(dict(key=key,evaluable=complete,food_delta=a["food"]-b["food"]))
 comparisons.append(dict(seed=seed,source=source,strategy=strategy,hiring_seed=hire,horizon=horizon,job_delta=a["jobs"]-b["jobs"],food_delta=a["food"]-b["food"],coverage_delta_pp=100*(a["total_food"]/a["need"]-b["total_food"]/b["need"]),wages_delta_pct=100*(a["aggregate_wages"]/b["aggregate_wages"]-1)))
fields=["seed","source","strategy","hiring_seed","horizon"]+list(next(iter(summary.values())).keys())
with (out/"summary.csv").open("w") as f:
 w=csv.writer(f);w.writerow(fields)
 for key,a in sorted(summary.items()):w.writerow([*key,*a.values()])
with (out/"comparisons.csv").open("w") as f:
 w=csv.DictWriter(f,fieldnames=list(comparisons[0]));w.writeheader();w.writerows(comparisons)
gates={"gate1":gate1,"gate2":gate2,"gate3_failures":gate3,"gate4_failures":gate4,"censored":censored}
passed=all(x["passed"] for x in gate1) and sum(x["passed"] for x in gate2)>=4 and not gate3 and not gate4 and not censored
result={"rows":rows,"preoptimization_rows_matched":len(prior_matched),"preoptimization_saves_matched":prior_saves,"control_rows_matched":len(matched),"paths":len(summary)//2,"same_state_forks":fork_count,"fork_firm_rows":fork_firms,"independent_full_allocations":checked,"gate1_passes":sum(x["passed"] for x in gate1),"gate2_passes":sum(x["passed"] for x in gate2),"gate3_failure_count":len(gate3),"gate4_failure_count":len(gate4),"censored_pairs":len(censored),"all_screening_gates_pass":passed,"default_adopted":False}
(out/"GATES.json").write_text(json.dumps(gates,indent=2)+"\n");(out/"RESULTS.json").write_text(json.dumps(result,indent=2)+"\n");print(json.dumps(result,indent=2))
