"""Validate export reconciliation and summarize the predeclared matrix."""
import csv, json, pathlib, sys
from decimal import Decimal, getcontext
getcontext().prec=40
out=pathlib.Path(sys.argv[1]); root=pathlib.Path(__file__).resolve().parents[2]
legacy=root/'reports/lifecycle/evidence/run-1/scenario/personal-days.csv'
# The delivered lifecycle runner writes personal-days.csv in the legacy folder.
assert (out/'legacy/personal-days.csv').read_bytes()==legacy.read_bytes()
old_rows=iter(csv.DictReader((root/'reports/personal-access/evidence/run-1/matrix/days.csv').open()))
summaries={}; n=0; matched=0; all_cells={}
with (out/'matrix/days.csv').open() as f:
    for r in csv.DictReader(f):
        v={k:int(x) for k,x in r.items() if k!='status'}
        key=tuple(v[k] for k in ('seed','source','strategy','mode'))
        all_cells[key]=(v['day'],r['status'])
        assert v['opening_cash']+v['wage']-v['food_paid']-v['rent']+v['transfer']-v['estate']==v['final_cash']
        assert v['food_served']+v['food_unaffordable']+v['food_unserved']==1
        assert v['personal_floor']+v['personal_bonus']==v['transfer']
        if v['mode']==1:
            assert v['weight']==0 or v['max_error_num']<v['weight']
            assert v['residual_cents']==v['residual_recipients']
            assert v['personal_bonus'] in (0,1)
        else:
            old=next(old_rows)
            for k in ['seed','source','strategy','day','opening_cash','wage','food_served','food_unaffordable','food_unserved','food_paid','rent','housed','transfer','estate','final_cash','paid_workers']:
                assert v[k]==int(old[k]),(key,v['day'],k)
            assert r['status']==old['status'];matched+=1
        n+=1
        for horizon in [360,1001]:
            if v['day']>horizon:continue
            s=summaries.setdefault(key+(horizon,),dict(days=0,wages=0,employed_days=0,food_days=0,housed_days=0,transfers=0,food_need=0,total_food=0,aggregate_wages=0,paid_workers=0,pool=0,max_error='0',sum_abs_error='0',residual_cents=0,residual_recipient_days=0,personal_bonus_cents=0))
            s['days']+=1;s['wages']+=v['wage'];s['employed_days']+=int(v['wage']>0);s['food_days']+=v['food_served'];s['housed_days']+=v['housed'];s['transfers']+=v['transfer']
            s['food_need']+=v['opening_population'];s['total_food']+=v['total_food'];s['aggregate_wages']+=v['aggregate_wages'];s['paid_workers']+=v['paid_workers'];s['pool']+=v['pool']
            w=Decimal(v['weight'] or 1)
            s['max_error']=str(max(Decimal(s['max_error']),Decimal(v['max_error_num'])/w))
            s['sum_abs_error']=str(Decimal(s['sum_abs_error'])+Decimal(v['sum_error_num'])/w)
            s['residual_cents']+=v['residual_cents'];s['residual_recipient_days']+=v['residual_recipients'];s['personal_bonus_cents']+=v['personal_bonus']
            s.update(final_cash=v['final_cash'],population=v['population'],status=r['status'])
assert next(old_rows,None) is None
assert len(all_cells)==120
for seed,source,strategy,mode in all_cells:
    assert (seed,source,strategy,1-mode) in all_cells
for day,status in all_cells.values():assert day==1001 or status=='Dead'
# Independently check full selected recipient traces, including tie ordering.
from itertools import groupby
trace_days=0
with (out/'matrix/selected-recipients.csv').open() as f:
    for key,rows in groupby(csv.DictReader(f),lambda r:tuple(int(r[k]) for k in ['seed','source','strategy','mode','day'])):
        rows=[{k:int(v) for k,v in r.items()} for r in rows]
        p,w=rows[0]['pool'],rows[0]['total_weight'];assert sum(r['weight'] for r in rows)==w
        assert sum(r['paid'] for r in rows)==p
        ids=sorted(r['account'] for r in rows);assert len(set(ids))==len(rows)
        ranks={a:i for i,a in enumerate(ids)};off=(key[-1]-1)%len(rows)
        for r in rows:
            q,rem=divmod(p*r['weight'],w)
            assert (q,rem)==(r['floor'],r['remainder']);assert r['tie_rank']==(ranks[r['account']]-off)%len(rows)
        residual=p-sum(r['floor'] for r in rows)
        if key[3]==1:
            winners={r['account'] for r in sorted(rows,key=lambda r:(-r['remainder'],r['tie_rank']))[:residual]}
            for r in rows:assert r['paid']==r['floor']+int(r['account'] in winners)
        else:
            for i,r in enumerate(rows):assert r['paid']==r['floor']+(residual if i==len(rows)-1 else 0)
        trace_days+=1
result=[]
for key,s in sorted(summaries.items()):
    s['coverage']=str(Decimal(s['total_food'])/s['food_need'])
    result.append(dict(zip(['seed','source','strategy','mode','horizon'],key),**s))
(out/'SUMMARY.json').write_text(json.dumps(dict(rows=n,legacy_rows_matched=matched,legacy_csv_byte_equal=True,selected_all_account_days=trace_days,cells=[dict(seed=k[0],source=k[1],strategy=k[2],mode=k[3],days=v[0],status=v[1]) for k,v in all_cells.items()],summaries=result),indent=2)+'\n')
print(f'{n} rows reconciled; {matched} old matrix rows matched; {trace_days} selected full allocations verified; legacy CSV identical')
