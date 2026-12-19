"""Validate integer rows and apply the frozen planning priority screen."""
import csv, json, sys
from pathlib import Path
from fractions import Fraction
root=Path(sys.argv[1])
results={"seeds":{},"gate":"same >=3/5 seeds, both windows: ratio>=1/200 and positive days>=half"}
for seed in [42,7,1234,2026,9001]:
    with (root/f"{seed}_daily.csv").open() as f:
        rows=[{k:int(v) for k,v in r.items()} for r in csv.DictReader(f)]
    assert len(rows)==36500
    for day,r in enumerate(rows,1):
        assert r['seed']==seed and r['day']==day and all(v>=0 for v in r.values())
        assert r['target']==(r['population'] if day==1 else (r['population']+r['previous_demand'])//2)
        if day>1: assert r['previous_demand']==rows[day-2]['retail_demand']
        assert r['food']==sum(r[k] for k in ['farm_food','mill_food','shop_food','pop_food','other_food'])
        assert r['pop_food']==0 and r['B']+r['B_budget']<=r['shop_food']
        assert r['N0']==(max(0,r['target']-r['food'])+6)//7
        assert r['N1']==(max(0,r['target']-r['food']+r['B'])+6)//7
        assert r['delta']==r['N1']-r['N0'] and r['need']==r['population']
        assert r['retail_traded']<=min(r['retail_supply'],r['retail_demand'])
        assert r['mill_paid']<=r['mill_planned'] and r['shop_paid']<=r['shop_planned']
    byday={}; seen=set(); trapped_history={}; budget_history={}; total_shop_rows=0
    with (root/f"{seed}_shops.csv").open() as f:
        for raw in csv.DictReader(f):
            s={k:int(v) for k,v in raw.items()}; d=s['day']; a=s['account']
            assert s['seed']==seed and 35501<=d<=36500 and 1200<=a<1300
            assert (d,a) not in seen; seen.add((d,a));total_shop_rows+=1
            assert s['trapped']==int(s['cash']<s['wage'])
            assert s['budget_blocked']==int(s['cash']>=s['wage'] and s['cash']<s['wage']+max(0,6-s['food'])*s['wholesale'])
            assert not(s['trapped'] and s['budget_blocked'])
            if s['budget_blocked']: assert s['food']<=5
            assert s['wholesale']==rows[d-1]['wholesale']
            z=byday.setdefault(d,[0,0,0,0,0])
            z[0]+=s['food']; z[1]+=s['food']*s['trapped'];z[2]+=s['food']*s['budget_blocked'];z[3]+=s['trapped'];z[4]+=s['budget_blocked']
            if s['trapped']: trapped_history.setdefault(a,[]).append(d)
            if s['budget_blocked']: budget_history.setdefault(a,[]).append(d)
    assert total_shop_rows==100000 and len(seen)==100000
    for day,z in byday.items():
        r=rows[day-1];assert z==[r[k] for k in ['shop_food','B','B_budget','trapped_count','budget_count']]
    windows={}
    for n in [365,1000]:
        w=rows[-n:]; numerator=sum(7*r['delta'] for r in w);denominator=sum(r['need'] for r in w)
        positive=sum(r['B']>0 and r['delta']>0 for r in w)
        ratio=Fraction(numerator,denominator)
        windows[str(n)]={'requested_capacity':numerator,'resident_need':denominator,
          'ratio':str(ratio),'ratio_display':float(ratio),'positive_days':positive,
          'pass':ratio>=Fraction(1,200) and 2*positive>=n,
          'B_sum':sum(r['B'] for r in w),'B_budget_sum':sum(r['B_budget'] for r in w),
          'food_produced':sum(r['food_produced'] for r in w),'food_traded':sum(r['retail_traded'] for r in w),
          'trapped_unique':sum(any(d>36500-n for d in ds) for ds in trapped_history.values()),
          'trapped_all_days':sum(sum(d>36500-n for d in ds)==n for ds in trapped_history.values()),
          'budget_unique':sum(any(d>36500-n for d in ds) for ds in budget_history.values())}
    positive=[r['day'] for r in rows if r['B']>0 and r['delta']>0]
    results['seeds'][str(seed)]={'windows':windows,'passes_both':all(w['pass'] for w in windows.values()),
      'first_positive_day':min(positive) if positive else None,'last_positive_day':max(positive) if positive else None,
      'daily_rows':len(rows),'shop_rows':total_shop_rows,'snapshot_checks':1000}
results['pass_count']=sum(s['passes_both'] for s in results['seeds'].values())
results['priority_pass']=results['pass_count']>=3
(root/'analysis.json').write_text(json.dumps(results,indent=2)+'\n')
print(json.dumps({'pass_count':results['pass_count'],'priority_pass':results['priority_pass']}))
