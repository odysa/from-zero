import csv, json
from pathlib import Path
root = Path(__file__).parent
rows = []
for seed in [42,7,1,2,3]:
    path = root / 'run-a' / f'baseline-{seed}.stdout'
    parsed = list(csv.DictReader(path.open()))
    assert len(parsed) == 1, (seed, len(parsed))
    row = {k: (v if k == 'arm' else int(v)) for k,v in parsed[0].items()}
    assert row['seed'] == seed and row['days'] == 36500 and row['mill_days'] == 3650000
    rows.append(row)
keys = ['mill_days','space_binding_mill_days','avoidable_grain','avoidable_grain_cash','mill_grain_cash','low_cash_mill_days','low_cash_mill_days_after_avoidable']
totals = {k:sum(r[k] for r in rows) for k in keys}
spend, distress = totals['mill_grain_cash'], totals['low_cash_mill_days']
gate_spend = spend > 0 and totals['avoidable_grain_cash'] * 100 >= spend
gate_distress = distress > 0 and totals['low_cash_mill_days_after_avoidable'] * 100 >= distress
result = {'rows':rows,'totals':totals,'avoidable_cash_share':totals['avoidable_grain_cash']/spend if spend else None,'same_day_distress_share':totals['low_cash_mill_days_after_avoidable']/distress if distress else None,'gate_spend':gate_spend,'gate_distress':gate_distress,'proceed_step_b':gate_spend or gate_distress}
(root/'SUMMARY.json').write_text(json.dumps(result,indent=2)+'\n')
print(json.dumps({k:v for k,v in result.items() if k != 'rows'},indent=2))
