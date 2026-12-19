"""Resumable fixed panel, bounded build then <=4 processes; current slot required."""
import datetime,hashlib,itertools,json,os,pathlib,signal,subprocess,sys,time
out=pathlib.Path(sys.argv[1]).resolve();out.mkdir(parents=True,exist_ok=False)
budget=int(sys.argv[3]);assert 0<budget<=2400
start=time.monotonic();source=subprocess.check_output(['git','rev-parse','HEAD'],text=True).strip()
assert not subprocess.check_output(['git','status','--porcelain','--untracked-files=no'],text=True).strip()
receipt={'source':source,'slot':sys.argv[2],'budget':budget,'start':datetime.datetime.now(datetime.timezone.utc).isoformat(),'commands':[]}
active=[]
def stamp():return datetime.datetime.now(datetime.timezone.utc).isoformat()
def remaining():return max(0,budget-(time.monotonic()-start))
def stop():
 for p,_,_,_,_ in active:
  if p.poll() is None:os.killpg(p.pid,signal.SIGKILL)
 for p,_,_,_,_ in active:p.wait()
def sync():
 (out/'RECEIPT.json').write_text(json.dumps(receipt,indent=2)+'\n')
def command(name,argv):
 e={'name':name,'argv':argv,'start':stamp()};receipt['commands'].append(e)
 with (out/(name+'.stdout')).open('w') as a,(out/(name+'.stderr')).open('w') as b:
  p=subprocess.Popen(argv,stdout=a,stderr=b,start_new_session=True)
  try:e['exit']=p.wait(timeout=remaining())
  except BaseException:os.killpg(p.pid,signal.SIGKILL);p.wait();raise
  finally:e['end']=stamp();sync()
 assert e['exit']==0,(name,e['exit']);print(name,0,flush=True)
try:
 command('tests',['cargo','test','--release','-j','4','--','--test-threads=4'])
 command('build',['cargo','build','--release','-j','4','--example','reserve'])
 (out/'housing-regression').mkdir()
 command('housing-regression',['cargo','run','--release','-j','4','--example','housing','--',str(out/'housing-regression/matrix')])
 command('housing-regression-check',['python3','reports/housing-observation/analyze.py',str(out/'housing-regression')])
 binary=pathlib.Path('target/release/examples/reserve').resolve();bh=hashlib.sha256(binary.read_bytes()).hexdigest();receipt['binary_sha256']=bh
 panel=list(itertools.product([42,7,1234,2026,9001],[0,250,500,999],range(3),range(5),[2,3]))
 oldroots=[pathlib.Path(x).resolve() for x in sys.argv[4:]];todo=[];done=0
 for cell in panel:
  name='-'.join(map(str,cell));found=None
  for root in oldroots:
   p=root/name
   if not (p/'COMPLETE.json').exists():continue
   m=json.loads((p/'COMPLETE.json').read_text());assert m['source']==source and m['binary_sha256']==bh and m['cell']==list(cell)
   for f,h in m['sha256'].items():assert hashlib.sha256((p/f).read_bytes()).hexdigest()==h
   found=p;break
  if found:
   (out/name).symlink_to(found,target_is_directory=True);done+=1
  else:todo.append(cell)
 while todo or active:
  assert remaining()>0,'total deadline'
  # Inspect all exits BEFORE launching more work, to stop at first failure.
  for item in list(active):
   p,cell,e,a,b=item;rc=p.poll()
   if rc is None:continue
   a.close();b.close();e['exit']=rc;e['end']=stamp();active.remove(item);sync()
   assert rc==0,('path failed',cell,rc)
   path=out/'-'.join(map(str,cell));files=['days.csv','phases.csv','forks.csv','initial.bin','final.bin','COUNTS.txt']
   m={'source':source,'binary_sha256':bh,'cell':cell,'sha256':{f:hashlib.sha256((path/f).read_bytes()).hexdigest() for f in files}}
   (path/'COMPLETE.json').write_text(json.dumps(m,indent=2)+'\n');done+=1;print('complete',done,'/600',flush=True)
  while todo and len(active)<4:
   cell=todo.pop(0);name='-'.join(map(str,cell));argv=[str(binary),str(out/name),*map(str,cell)]
   a=(out/(name+'.stdout')).open('w');b=(out/(name+'.stderr')).open('w');e={'name':name,'argv':argv,'start':stamp()};receipt['commands'].append(e)
   p=subprocess.Popen(argv,stdout=a,stderr=b,start_new_session=True);active.append((p,cell,e,a,b))
  time.sleep(.1)
 command('analysis',['python3','reports/food-reserve/analyze.py',str(out)])
finally:
 stop();receipt['end']=stamp();sync()
