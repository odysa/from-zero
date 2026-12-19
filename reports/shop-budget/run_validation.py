import subprocess,pathlib,time,datetime,json,sys
out=pathlib.Path(__file__).parent/'run-1';out.mkdir(exist_ok=True)
start=time.monotonic();rows=[]
receipt={'slot':sys.argv[1],'start':datetime.datetime.now(datetime.timezone.utc).isoformat(),'commit':subprocess.check_output(['git','rev-parse','HEAD'],text=True).strip(),'untimed':True,'commands':rows}
commands=[('test',['cargo','test','-j','4','--','--nocapture']),('build',['cargo','build','--release','-j','4','--example','shop_budget_experiment'])]
for seed in [42,7,1234,2026,9001]:
 for arm in ['off','on']:
  commands.append((f'{arm}-{seed}',['target/release/examples/shop_budget_experiment',arm,str(seed),'--header']))
try:
 for name,cmd in commands:
  with (out/(name+'.stdout')).open('w') as stdout,(out/(name+'.stderr')).open('w') as stderr:
   r=subprocess.run(cmd,stdout=stdout,stderr=stderr,timeout=max(1,280-(time.monotonic()-start)))
  rows.append({'name':name,'argv':cmd,'exit':r.returncode});print(name,r.returncode,flush=True)
  if r.returncode:raise RuntimeError(name+' failed; stopping')
finally:
 receipt['end']=datetime.datetime.now(datetime.timezone.utc).isoformat();(out/'RECEIPT.json').write_text(json.dumps(receipt,indent=2))
