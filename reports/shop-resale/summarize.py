import csv, json
from fractions import Fraction as F
from pathlib import Path
root=Path(__file__).parent
rows={}; comparisons=[]
for seed in [42,7,1234,2026,9001]:
    for arm in ['off','on']:
        name=f'{arm}-{seed}'
        data=list(csv.DictReader((root/'run-1'/f'{name}.stdout').open()))
        assert len(data)==1
        row={k:(v if k=='arm' else None if v=='NA' else int(v)) for k,v in data[0].items()}
        assert row['seed']==seed and row['days']==36500 and row['fy_days']==365
        cohort=list(csv.DictReader((root/'run-1'/f'{name}-cohorts.csv').open()))
        eligible=[c for c in cohort if c['eligible']=='true']
        assert len(cohort)==row['r1_sellers_total'] and len(eligible)==row['r1_denominator']
        assert len(cohort)-len(eligible)==row['r1_censored']
        for c in cohort:
            assert (int(c['first_resale_day'])+31<=36500)==(c['eligible']=='true')
            assert 0<=int(c['active_days_t2_t31'])<=30
        sustained=sum(int(c['active_days_t2_t31'])>=15 for c in eligible)
        expected=sustained*1000000//len(eligible) if eligible else None
        assert row['r1b_sustained_share_ppm']==expected
        row['sustained_sellers']=sustained
        rows[name]=row
    a,b=rows[f'off-{seed}'],rows[f'on-{seed}']
    coverage=F(b['fy_served'],b['fy_need'])-F(a['fy_served'],a['fy_need'])
    receipts=F(b['fy_mill_receipts']-a['fy_mill_receipts'],a['fy_mill_receipts'])
    harms={'coverage':coverage < F(-5,1000),'mill_receipts':receipts < F(-5,100),'mill_workers':b['fy_paid_mill_worker_days']<a['fy_paid_mill_worker_days'],'low_cash_mill_days':b['fy_low_cash_mill_days']>a['fy_low_cash_mill_days'],'floor_days':b['fy_wholesale_floor_days']>a['fy_wholesale_floor_days']}
    r1=F(b['sustained_sellers'],b['r1_denominator']) if b['r1_denominator'] else None
    comparisons.append({'seed':seed,'coverage_delta_pp':float(coverage*100),'mill_receipts_delta_pct':float(receipts*100),'r1_denominator':b['r1_denominator'],'sustained_sellers':b['sustained_sellers'],'r1b':float(r1) if r1 is not None else None,'recovery_support':r1 is not None and r1>=F(1,5),'recovery_failure':r1 is not None and r1<F(1,5),'supply_gain':coverage>=F(5,1000),'harms':harms,'any_harm':any(harms.values())})
counts={k:sum(c[k] for c in comparisons) for k in ['recovery_support','recovery_failure','supply_gain','any_harm']}
result={'comparisons':comparisons,'counts':counts,'recommend_default':counts['recovery_support']>=4 and counts['supply_gain']>=4 and counts['any_harm']<2,'rows':rows}
(root/'SUMMARY.json').write_text(json.dumps(result,indent=2)+'\n')
print(json.dumps({k:v for k,v in result.items() if k!='rows'},indent=2))
