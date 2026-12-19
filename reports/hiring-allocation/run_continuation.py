"""Four-process deterministic continuation; run only under a fresh named slot."""
import datetime,json,os,pathlib,signal,subprocess,sys,time
out=pathlib.Path(sys.argv[1]).resolve();out.mkdir(parents=True,exist_ok=False)
budget=int(sys.argv[3]);assert 0<budget<=2400
old=pathlib.Path(sys.argv[4]).resolve();start=time.monotonic();live=[]
now=lambda:datetime.datetime.now(datetime.timezone.utc).isoformat()
receipt={"slot":sys.argv[2],"start":now(),"source":subprocess.check_output(["git","rev-parse","HEAD"],text=True).strip(),"budget_seconds":budget,"max_simulation_processes":4,"commands":[]}
def kill_all():
 for p,_,_,_ in live:
  if p.poll() is None:
   try:os.killpg(p.pid,signal.SIGKILL)
   except ProcessLookupError:pass
 for p,e,a,b in live:
  p.wait();e.setdefault("exit",p.returncode);e.setdefault("end",now());a.close();b.close()
def launch(label,argv):
 if time.monotonic()-start>=budget:raise TimeoutError(label)
 e={"name":label,"argv":argv,"start":now()};receipt["commands"].append(e)
 a=(out/(label+".stdout")).open("w");b=(out/(label+".stderr")).open("w")
 p=subprocess.Popen(argv,stdout=a,stderr=b,start_new_session=True);x=(p,e,a,b);live.append(x);return x
def serial(label,argv):
 p,e,a,b=launch(label,argv)
 e["exit"]=p.wait(timeout=max(0,budget-(time.monotonic()-start)));e["end"]=now();a.close();b.close()
 print(label,e["exit"],flush=True)
 if e["exit"]:raise RuntimeError(label+" failed; stopping")
try:
 serial("plan",["python3","reports/hiring-allocation/continuation.py","plan",str(old),str(out/"PLAN.json")])
 first=json.loads((out/"PLAN.json").read_text())["first_ordinal"]
 serial("build",["cargo","build","--release","-j","4","--example","hiring_continue"])
 parts=out/"continuation";parts.mkdir()
 batch=[launch(f"worker-{i}",["target/release/examples/hiring_continue",str(parts/f"worker-{i}"),str(first),str(i),"4"]) for i in range(4)]
 pending=list(batch)
 while pending:
  if time.monotonic()-start>=budget:raise TimeoutError("continuation deadline")
  for item in pending[:]:
   p,e,a,b=item;rc=p.poll()
   if rc is not None:
    e["exit"]=rc;e["end"]=now();a.close();b.close();pending.remove(item);print(e["name"],rc,flush=True)
    if rc:raise RuntimeError(e["name"]+" failed; stopping all workers")
  time.sleep(0.2)
 serial("combine",["python3","reports/hiring-allocation/continuation.py","combine",str(old),str(parts),str(out/"matrix")])
 serial("analyze",["python3","reports/hiring-allocation/analyze.py",str(out)])
finally:
 kill_all();receipt["end"]=now();(out/"RECEIPT.json").write_text(json.dumps(receipt,indent=2)+"\n")
