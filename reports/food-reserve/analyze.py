"""Independent integer replay, legacy reproduction, and frozen economic gates."""
import csv,hashlib,itertools,json,pathlib,statistics,sys
out=pathlib.Path(sys.argv[1]);old=pathlib.Path('reports/hiring-allocation/evidence/continuation/matrix')
assert hashlib.sha256((old/'days.csv').read_bytes()).hexdigest()=='615b01f994b80238fd46ed73034d6e159cd4d4dd93c6ffcb4e78f36fc91f1081'
F=('seed','source','strategy','hiring_seed')
def key(r):return tuple(int(r[k]) for k in F)
def integers(r):return {k:int(v) for k,v in r.items() if k not in ('status','outcome','sector')}
def digest(h,r):h.update(json.dumps(r,sort_keys=True,separators=(',',':')).encode()+b'\n')
def adjust(p,d,s):
 n=p*(d-s);den=20*(d+s);delta=(abs(n)//den)*(1 if n>=0 else -1) if den else 0
 if delta==0 and d!=s:delta=1 if d>s else -1
 return max(1,min(1000000,p+delta))
def empty():return dict(days=0,food=0,housed=0,employment=0,wages=0,transfers=0,food_spend=0,rent=0,aggregate_food=0,food_need=0,occupied=0,housing_need=0,aggregate_wages=0,population=0,longest_food_gap=0,longest_housing_gap=0,food_gap=0,housing_gap=0,underfunded_days=0,withheld=0,censored=False)
def accumulate(s,r,p=None):
 n=integers(r);s['days']+=1
 for a,b in [('food','food_served'),('housed','housed'),('wages','wage'),('transfers','transfer'),('food_spend','food_paid'),('rent','rent'),('aggregate_food','total_food'),('food_need','opening_population'),('aggregate_wages','aggregate_wages'),('population','population')]:s[a]+=n[b]
 s['employment']+=int(r['outcome']=='Employed');s['cash']=n['final_cash'];s['censored']=r['status']=='Dead'
 for name,got in [('food',n['food_served']),('housing',n['housed'])]:
  s[name+'_gap']=0 if got else s[name+'_gap']+1;s['longest_'+name+'_gap']=max(s['longest_'+name+'_gap'],s[name+'_gap'])
 if p:
  s['occupied']+=p['occupied'];s['housing_need']+=p['aggregate_need'];s['underfunded_days']+=p['underfunded'];s['withheld']+=p['withheld']
oldhash={};oldcount={};baseline={};oldsummary={}
with (old/'days.csv').open() as f:
 for r in csv.DictReader(f):
  k=key(r);digest(oldhash.setdefault(k,hashlib.sha256()),r);oldcount[k]=oldcount.get(k,0)+1
  dest=baseline if k[-1]==-1 else oldsummary
  for horizon in (360,1001):
   if int(r['day'])<=horizon:accumulate(dest.setdefault((k,horizon),empty()),r)
oldphase={};phasefields=None
with pathlib.Path('reports/housing-observation/evidence/run-1/matrix/phases.csv').open() as f:
 reader=csv.DictReader(f);phasefields=reader.fieldnames
 for r in reader:digest(oldphase.setdefault(key(r),hashlib.sha256()),r)
summary={};checks={'old_rows':0,'old_final_saves':0,'old_phase_rows':0,'daily_phase_checks':0,'forks':0,'fork_accounts':0};allpairs=[];fail=[]
panel=list(itertools.product([42,7,1234,2026,9001],[0,250,500,999],range(3),range(5),[2,3]))
for seed,source,strategy,hire,mode in panel:
 k=(seed,source,strategy,hire);root=out/'-'.join(map(str,(*k,mode)));assert (root/'COMPLETE.json').exists(),root
 ph=hashlib.sha256();dh=hashlib.sha256();count=0;prev=None
 with (root/'days.csv').open() as f,(root/'phases.csv').open() as g:
  for r,praw in itertools.zip_longest(csv.DictReader(f),csv.DictReader(g)):
   assert r is not None and praw is not None
   n=integers(r);p=integers(praw);count+=1;assert n['day']==p['day']==count;assert key(r)==key(praw)==k
   assert n['mode']==mode
   digest(dh,r)
   if mode==2 and k in oldphase:digest(ph,{a:praw[a] for a in phasefields});checks['old_phase_rows']+=1
   assert p['pre_food']==n['opening_cash']+n['wage']
   assert p['post_food']==p['pre_food']-n['food_paid']
   assert p['post_rent']==p['post_food']-n['rent']
   assert p['post_pool']==p['post_rent']+n['transfer']
   assert n['final_cash']==p['post_pool']-n['estate']
   assert n['food_paid']==n['food_served']*p['food_price']
   assert n['rent']==p['housing_served']*p['rent_price']
   assert p['housing_affordable']==min(p['housing_need'],p['post_food']//p['rent_price'])
   target=p['reserve_population']*p['next_food_price'] if mode==3 else 0
   b=max(0,p['post_food']-target);e=min(p['housing_need'],b//p['rent_price'])
   assert (p['reserve_target'],p['spendable'],p['eligible'])==(target,b,e)
   assert p['underfunded']==int(p['post_food']<target)
   assert p['withheld']==p['housing_affordable']-e
   assert p['housing_served']==min(e,p['available_at_turn'])
   assert p['housing_need']==p['housing_unaffordable']+p['withheld']+p['housing_served']+p['housing_unserved']
   assert p['post_rent']>=min(p['post_food'],target)
   assert p['aggregate_affordable']==p['aggregate_submitted']+p['aggregate_withheld']
   assert p['aggregate_need']>=p['aggregate_affordable']>=p['aggregate_submitted']>=p['occupied']
   assert p['supply']==p['occupied']+p['unused'] and p['unused']>=0
   assert p['landlord_after']-p['landlord_before']==p['receipts']==p['occupied']*p['rent_price']
   assert p['next_rent_price']==adjust(p['rent_price'],p['aggregate_submitted'],p['supply'])
   if prev:assert prev['final_cash']==n['opening_cash'] and prev['next_food_price']==p['food_price'] and prev['next_rent_price']==p['rent_price']
   prev={**n,**p}
   for horizon in (360,1001):
    if count<=horizon:accumulate(summary.setdefault((k,mode,horizon),empty()),r,p)
   checks['daily_phase_checks']+=1
 assert count==1001 or r['status']=='Dead'
 if mode==2:
  assert count==oldcount[k] and dh.digest()==oldhash[k].digest(),('old rows',k)
  checks['old_rows']+=count
  assert (root/'final.bin').read_bytes()==(old/f'{seed}-{source}-{strategy}-{hire}.ind5').read_bytes();checks['old_final_saves']+=1
  if k in oldphase:assert ph.digest()==oldphase[k].digest(),('phase rows',k)
 # Ordered independent housing-stage replay for every frozen fork account.
 with (root/'forks.csv').open() as f:
  groups=itertools.groupby(csv.DictReader(f),lambda r:int(r['day']));found=[]
  for day,rs in groups:
   found.append(day);rows=[integers(r) for r in rs];x=rows[0];a=b=x['supply'];da=db=0
   ids=set()
   for rank,z in enumerate(rows):
    assert z['rank']==rank and z['account'] not in ids;ids.add(z['account'])
    for field in ['day','food_quote','rent','supply','control_demand','reserve_demand','control_rent','reserve_rent']:assert z[field]==x[field]
    ca=min(z['need'],z['cash']//z['rent']);target=z['population']*z['food_quote'];budget=max(0,z['cash']-target);cb=min(z['need'],budget//z['rent'])
    na=min(ca,a);nb=min(cb,b);a-=na;b-=nb;da+=ca;db+=cb
    assert (z['affordable'],z['target'],z['budget'],z['eligible'])==(ca,target,budget,cb)
    assert (z['control_served'],z['reserve_served'])==(na,nb)
    assert z['control_cash']==z['cash']-na*z['rent'] and z['reserve_cash']==z['cash']-nb*z['rent']
    assert z['reserve_cash']>=min(z['cash'],target)
   assert len(rows)==1001
   assert (da,db)==(x['control_demand'],x['reserve_demand'])
   assert x['control_rent']==adjust(x['rent'],da,x['supply']) and x['reserve_rent']==adjust(x['rent'],db,x['supply'])
   if all(z['eligible']==z['affordable'] for z in rows):assert all(z['control_cash']==z['reserve_cash'] for z in rows) and x['control_rent']==x['reserve_rent']
   checks['forks']+=1;checks['fork_accounts']+=len(rows)
  assert found==([d for d in [1,37,38,39,360,957,965,1001] if d<=count] if mode==2 else [])
print('mechanical checks',checks,flush=True)
def coverage(s,num,den):return s[num]/s[den] if s[den] else None
known=[]
for k in itertools.product([42,7,1234,2026,9001],[0,250,500,999],range(3),range(5)):
 for horizon in (360,1001):
  c=summary[(k,2,horizon)];t=summary[(k,3,horizon)];b=baseline[(k[:3]+(-1,),horizon)]
  failures=[]
  if min(c['days'],t['days'],b['days'])<horizon or c['censored'] or t['censored'] or b['censored']:failures.append('incomplete_or_censored')
  if t['food']<c['food']:failures.append('personal_food_vs_IND5')
  if t['housed']<c['housed']-5:failures.append('personal_housing_vs_IND5')
  if t['food']<b['food']-5:failures.append('personal_food_vs_IND4')
  deltas={}
  for label,num,den in [('food','aggregate_food','food_need'),('housing','occupied','housing_need')]:
   tc=coverage(t,num,den);cc=coverage(c,num,den);deltas[label+'_pp']=None if tc is None or cc is None else 100*(tc-cc)
   if tc is None or cc is None:failures.append(label+'_zero_denominator')
   elif (t[num]*c[den]-c[num]*t[den])*200 < -t[den]*c[den]:failures.append('aggregate_'+label)
  if t['aggregate_wages']*100<c['aggregate_wages']*99:failures.append('aggregate_wages')
  deltas['wages_pct']=100*(t['aggregate_wages']/c['aggregate_wages']-1) if c['aggregate_wages'] else None
  loss=b['food']-c['food']
  if horizon==1001 and loss>5:
   needed=max((loss+1)//2,loss-5);recovery=t['food']-c['food'];known.append({'cell':k,'loss':loss,'required':needed,'recovery':recovery})
   if recovery<needed:failures.append('known_failure_recovery')
  z={'cell':k,'horizon':horizon,'control':c,'treatment':t,'IND4':b,'deltas':deltas,'failures':failures};allpairs.append(z)
  if failures:fail.append(z)
assert len(known)==6 and sorted(x['loss'] for x in known)==[6,8,8,9,11,17]
employment=[];range_pass=0
for seed in [42,7,1234,2026,9001]:
 medians=[];oldjobs=[]
 for source in [0,250,500,999]:
  jobs=[summary[((seed,source,0,h),3,360)]['employment'] for h in range(5)];median=statistics.median(jobs);medians.append(median);oldjobs.append(baseline[((seed,source,0,-1),360)]['employment'])
  if median<90:fail.append({'criterion':'employment_median','seed':seed,'source':source,'median':median})
 oldrange=max(oldjobs)-min(oldjobs);newrange=max(medians)-min(medians);passed=(newrange==0 if oldrange==0 else 4*newrange<=oldrange);range_pass+=passed
 employment.append({'seed':seed,'medians':medians,'IND4':oldjobs,'old_range':oldrange,'new_range':newrange,'passed':passed})
if range_pass<4:fail.append({'criterion':'employment_range','passed_worlds':range_pass})
result={'checks':checks,'known_failures':known,'employment':employment,'pairs':allpairs,'failures':fail,'verdict':'REJECT adoption' if fail else 'eligible for separate adoption review'}
(out/'RESULTS.json').write_text(json.dumps(result,indent=2)+'\n')
with (out/'failures.csv').open('w') as f:
 w=csv.writer(f);w.writerow(['cell','horizon','criterion'])
 for z in fail:
  for criterion in z.get('failures',[z.get('criterion')]):w.writerow([z.get('cell',z.get('seed')),z.get('horizon'),criterion])
print(result['verdict'],'failed pair/horizons or employment criteria',len(fail),flush=True)
