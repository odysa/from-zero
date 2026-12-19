"""Reconcile final-year POP rows and summarise distributions, without simulations."""
import csv, gzip, json, sys
from collections import defaultdict
from fractions import Fraction
from pathlib import Path

def quantile(xs):
    xs = sorted(xs)
    assert xs
    return xs[(len(xs) + 9) // 10 - 1]

def ratio(n, d):
    return float(Fraction(n, d)) if d else None

def summarize(path):
    opener = gzip.open if path.suffix == ".gz" else open
    daily, groups, ranks = defaultdict(list), defaultdict(lambda: [0, 0, 0]), defaultdict(lambda: [0, 0, 0])
    with opener(path, "rt", newline="") as stream:
        for row in csv.DictReader(stream):
            r = {k: int(v) for k, v in row.items()}
            assert r["residents"] == r["served"] + r["unaffordable"] + r["unserved"]
            assert r["affordable"] == r["served"] + r["unserved"]
            assert min(r[k] for k in ["residents", "served", "unaffordable", "unserved"]) >= 0
            assert r["food_paid"] == r["served"] * r["retail_price"]
            assert r["closing_cash"] == r["opening_cash"] + r["wages"] - r["food_paid"] - r["rent_paid"] + r["distributions"]
            daily[r["day"]].append(r)
            for dest in [groups[r["account"]], ranks[r["buyer_rank"] // 100]]:
                dest[0] += r["residents"]
                dest[1] += r["served"]
                dest[2] += int(r["residents"] > 0 and r["served"] == 0)
    assert set(daily) == set(range(36136, 36501))
    seed_set = {r["seed"] for rows in daily.values() for r in rows}
    assert len(seed_set) == 1
    stats = []
    for day, rows in sorted(daily.items()):
        assert len(rows) == len({r["account"] for r in rows}) == 1000
        assert {r["buyer_rank"] for r in rows} == set(range(1000))
        assert len({(r["retail_supply"], r["retail_traded"], r["retail_price"]) for r in rows}) == 1
        total = lambda key: sum(r[key] for r in rows)
        assert total("served") == rows[0]["retail_traded"]
        assert total("served") == min(total("affordable"), rows[0]["retail_supply"])
        live = [r for r in rows if r["residents"] > 0]
        stats.append(dict(day=day, need=total("residents"), served=total("served"),
            unaffordable=total("unaffordable"), unserved=total("unserved"),
            p10=float(quantile([Fraction(r["served"], r["residents"]) for r in live])),
            zero=sum(r["served"] == 0 for r in live),
            below80=sum(5*r["served"] < 4*r["residents"] for r in live),
            live_groups=len(live),
            leftover=rows[0]["retail_supply"] - rows[0]["retail_traded"]))
    need, served = sum(d["need"] for d in stats), sum(d["served"] for d in stats)
    return dict(seed=seed_set.pop(), rows=sum(map(len, daily.values())), need=need, served=served,
        coverage=ratio(served, need), unaffordable=sum(d["unaffordable"] for d in stats),
        affordable_unserved=sum(d["unserved"] for d in stats),
        daily_p10_min=min(d["p10"] for d in stats), daily_p10_max=max(d["p10"] for d in stats),
        daily_p10_mean=sum(d["p10"] for d in stats)/365,
        window_group_p10=float(quantile([Fraction(s, n) for n, s, _ in groups.values() if n])),
        zero_food_group_days=sum(d["zero"] for d in stats),
        below80_group_days=sum(d["below80"] for d in stats),
        live_group_days=sum(d["live_groups"] for d in stats),
        days_affordable_unserved=sum(d["unserved"] > 0 for d in stats),
        days_unaffordable_with_leftover=sum(d["unaffordable"] > 0 and d["leftover"] > 0 for d in stats),
        rank_deciles=[dict(decile=k, need=n, served=s, coverage=ratio(s,n), zero_food_group_days=z)
                      for k,(n,s,z) in sorted(ranks.items())], daily=stats,
        groups=[dict(account=k, need=n, served=s, coverage=ratio(s,n), zero_food_days=z)
                for k,(n,s,z) in sorted(groups.items())])

if __name__ == "__main__":
    root = Path(sys.argv[1])
    results = []
    for seed in [42, 7, 1234, 2026, 9001]:
        plain = root / f"{seed}.csv"
        result = summarize(plain if plain.exists() else root / f"{seed}.csv.gz")
        assert result["seed"] == seed
        results.append(result)
    print(json.dumps(results, indent=2))
