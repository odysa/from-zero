"""Bounded serial validation. Requires a current named lockrun slot."""
import datetime,json,os,pathlib,signal,subprocess,sys,time
out=pathlib.Path(sys.argv[1]).resolve();out.mkdir(parents=True,exist_ok=False)
stage=sys.argv[3];budget=int(sys.argv[4]);assert stage in ("preflight","matrix") and 0<budget<=2400
start=time.monotonic()
receipt={"slot":sys.argv[2],"stage":stage,"start":datetime.datetime.now(datetime.timezone.utc).isoformat(),"source":subprocess.check_output(["git","rev-parse","HEAD"],text=True).strip(),"budget_seconds":budget,"untimed":True,"commands":[]}
commands=([( "rustc",["rustc","--version"]),("cargo",["cargo","--version"]),
("test",["cargo","test","--release","-j","4","--","--test-threads=4"]),
("bridge-test",["cargo","test","--release","-j","4","--manifest-path","bridge/Cargo.toml","--","--test-threads=4"]),
("lifecycle",["cargo","run","--release","-j","4","--example","lifecycle","--",str(out/"legacy")]),
("legacy-check",["python3","-c","from pathlib import Path; import sys; a=Path(sys.argv[1]); b=Path(sys.argv[2]); assert a.read_bytes()==b.read_bytes(); print(\"legacy1800 byte-identical\")",str(out/"legacy/personal-days.csv"),"reports/pool-rounding/evidence/run-1/legacy/personal-days.csv"]) ] if stage=="preflight" else [
("matrix",["cargo","run","--release","-j","4","--example","hiring","--",str(out/"matrix")]),
("analyze",["python3","reports/hiring-allocation/analyze.py",str(out)])])
try:
 for name,argv in commands:
  e={"name":name,"argv":argv,"start":datetime.datetime.now(datetime.timezone.utc).isoformat()};receipt["commands"].append(e)
  with (out/(name+".stdout")).open("w") as stdout,(out/(name+".stderr")).open("w") as stderr:
   remaining=budget-(time.monotonic()-start)
   if remaining<=0:e["not_started_deadline"]=True;raise TimeoutError(name)
   p=subprocess.Popen(argv,stdout=stdout,stderr=stderr,start_new_session=True)
   try:e["exit"]=p.wait(timeout=max(0,budget-(time.monotonic()-start)))
   except BaseException:
    os.killpg(p.pid,signal.SIGKILL);p.wait();e["exit"]=p.returncode;e["interrupted_or_timeout"]=True;raise
   finally:e["end"]=datetime.datetime.now(datetime.timezone.utc).isoformat()
  print(name,e["exit"],flush=True)
  if e["exit"]:raise RuntimeError(name+" failed; no retry")
finally:
 receipt["end"]=datetime.datetime.now(datetime.timezone.utc).isoformat();(out/"RECEIPT.json").write_text(json.dumps(receipt,indent=2)+"\n")
