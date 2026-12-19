"""Reconcile the declared matrix and summarize accounting, not causal estimates."""
import csv, json, pathlib, sys, collections
root=pathlib.Path(sys.argv[1]); groups=collections.defaultdict(list)
with (root/'matrix/days.csv').open() as f:
    for row in csv.DictReader(f):
        for k in row.keys()-{'choice','outcome','status'}:row[k]=int(row[k])
        groups[row['seed'],row['source'],row['strategy']].append(row)
expected={(s,p,c) for s in [42,7,1234,2026,9001] for p in [0,250,500,999] for c in range(3)}
assert groups.keys()==expected
# Reproduce previously delivered CSV bytes using the unchanged example as well
# as matching each original personal field to the matrix's corresponding rows.
old=pathlib.Path('reports/lifecycle/evidence/run-1/scenario/personal-days.csv')
assert (root/'legacy/personal-days.csv').read_bytes()==old.read_bytes()
mapping={'rent_paid':'rent','pooled_transfer':'transfer','estate_out':'estate'}
checked=0
with old.open() as f:
    for r in csv.DictReader(f):
        x=groups[int(r['seed']),0,1][int(r['day'])-1]
        for k in ['opening_cash','wage','food_served','food_unaffordable','food_unserved','food_paid','housed','rent_paid','pooled_transfer','estate_out','final_cash']:
            assert int(r[k])==x[mapping.get(k,k)],(r['seed'],r['day'],k)
        assert r['choice']==x['choice'] and r['outcome']==x['outcome']
        checked+=1

def streak(rows,predicate):
    longest=current=0
    for r in rows:
        current=current+1 if predicate(r) else 0
        longest=max(longest,current)
    return longest

def stats(rows):
    seek=[r for r in rows if r['outcome'] in ('Employed','NotMatched')]
    return dict(days=len(rows),seeking_days=len(seek),employed=sum(r['outcome']=='Employed' for r in rows),
        rest=sum(r['outcome']=='Rested' for r in rows),retired=sum(r['outcome']=='Retired' for r in rows),
        food_served=sum(r['food_served'] for r in rows),food_unaffordable=sum(r['food_unaffordable'] for r in rows),
        food_unserved=sum(r['food_unserved'] for r in rows),wages=sum(r['wage'] for r in rows),
        transfers=sum(r['transfer'] for r in rows),closing_cash=rows[-1]['final_cash'],status=rows[-1]['status'],
        seeking_miss_streak=streak(seek,lambda r:r['outcome']=='NotMatched'),
        calendar_miss_streak=streak(rows,lambda r:r['outcome']=='NotMatched'),
        food_gap=streak(rows,lambda r:r['food_served']==0),
        missed_positive_budget=sum(r['outcome']=='NotMatched' and r['eligible_budget']>0 for r in rows),
        missed_zero_budget=sum(r['outcome']=='NotMatched' and r['eligible_budget']==0 for r in rows),
        missed_positive_at_rank=sum(r['outcome']=='NotMatched' and r['eligible_at_rank']>0 for r in rows),
        missed_positive_residual=sum(r['outcome']=='NotMatched' and r['eligible_residual']>0 for r in rows),
        unaffordable_with_stock=sum(r['food_unaffordable'] and r['food_at_rank']>0 for r in rows),
        unaffordable_without_stock=sum(r['food_unaffordable'] and r['food_at_rank']==0 for r in rows),
        rank_min=min(r['rank'] for r in rows),rank_max=max(r['rank'] for r in rows))
summary=[]
for (seed,source,strategy),rows in sorted(groups.items()):
    assert [r['day'] for r in rows]==list(range(1,len(rows)+1))
    assert len(rows)==1001 or rows[-1]['status']=='Dead'
    for r in rows:
        assert r['rank']==(source+1-(r['day']-1))%1001
        assert r['food_served']+r['food_unaffordable']+r['food_unserved']==1
        assert r['opening_cash']+r['wage']-r['food_paid']-r['rent']+r['transfer']-r['estate']==r['final_cash']
        assert r['food_unserved']==0 or r['food_at_rank']==0
    summary.append(dict(seed=seed,source=source,strategy=strategy,first360=stats(rows[:360]),full=stats(rows)))
fork_groups=collections.defaultdict(list)
with (root/'matrix/forks.csv').open() as f:
    for r in csv.DictReader(f):fork_groups[tuple(int(r[k]) for k in ['seed','source','strategy','day'])].append(r)
rescued=[]
for (seed,source,strategy,day),rows in fork_groups.items():
    assert len(rows)==5
    original=groups[seed,source,strategy][day-1]
    if original['outcome']=='NotMatched' and any(r['outcome']=='Employed' for r in rows):
        rescued.append(dict(seed=seed,source=source,strategy=strategy,day=day,choices=[r['choice'] for r in rows if r['outcome']=='Employed']))
result=dict(cells=len(summary),observer_days=sum(len(r) for r in groups.values()),old_rows_matched=checked,
    selected_fork_states=len(fork_groups),one_day_choice_rescues=rescued,cells_summary=summary)
(root/'SUMMARY.json').write_text(json.dumps(result,indent=2)+'\n')
print(json.dumps({k:v for k,v in result.items() if k!='cells_summary'},indent=2))
for source in [0,250,500,999]:
    for strategy in range(3):
        cells=[r for r in summary if r['source']==source and r['strategy']==strategy]
        print(source,strategy,{window:{key:[min(r[window][key] for r in cells),max(r[window][key] for r in cells)]
            for key in ['days','employed','food_served','food_unaffordable','food_unserved','missed_positive_budget','missed_positive_at_rank','food_gap']}
            for window in ['first360','full']})
