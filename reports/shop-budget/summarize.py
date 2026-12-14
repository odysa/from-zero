import csv,json
from fractions import Fraction as F
from pathlib import Path
root=Path(__file__).parent
rows={};pairs=[]
for seed in [42,7,1234,2026,9001]:
    for arm in ['off','on']:
        data=list(csv.DictReader((root/'run-1'/f'{arm}-{seed}.stdout').open()))
        assert len(data)==1 and None not in data[0] and None not in data[0].values()
        r={k:(v if k=='arm' else int(v)) for k,v in data[0].items()}
        assert r['seed']==seed and r['days']==36500 and r['fy_days']==365
        assert r['fy_wages']==300*r['fy_paid_worker_days']
        assert r['fy_shop_wages']==300*r['fy_paid_shop_worker_days']
        bands=['fy_zw_below_wage_nostock','fy_zw_below_wage_stock','fy_zw_band_nostock','fy_zw_band_stock','fy_zw_above_joint_nostock','fy_zw_above_joint_stock']
        assert r['fy_zero_worker_shop_days']==sum(r[k] for k in bands)
        assert r['fy_cash_limited_input_units']==r['fy_m1_unsupported_units']
        if arm=='on':assert r['fy_cash_limited_input_units']==0
        rows[f'{arm}-{seed}']=r
    a,b=rows[f'off-{seed}'],rows[f'on-{seed}']
    food=F(b['fy_served'],b['fy_need'])-F(a['fy_served'],a['fy_need'])
    wages=F(b['fy_wages']-a['fy_wages'],a['fy_wages'])
    inactive=b['fy_zero_worker_shop_days']-a['fy_zero_worker_shop_days']
    pairs.append({'seed':seed,'coverage_delta_pp':float(food*100),'wages_delta_pct':float(wages*100),'zero_worker_shop_days_delta':inactive,'food_gain':food>=F(5,1000),'food_harm':food<=F(-5,1000),'wage_harm':wages<F(-2,100),'inactive_harm':inactive>0})
counts={k:sum(p[k] for p in pairs) for k in ['food_gain','food_harm','wage_harm','inactive_harm']}
result={'pairs':pairs,'counts':counts,'adopt':counts['food_gain']>=4 and all(counts[k]<2 for k in ['food_harm','wage_harm','inactive_harm']),'rows':rows}
(root/'SUMMARY.json').write_text(json.dumps(result,indent=2)+'\n')
print(json.dumps({k:v for k,v in result.items() if k!='rows'},indent=2))
