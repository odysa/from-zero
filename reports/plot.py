"""Check the saved series and generate the validation charts."""
from pathlib import Path
import sys

import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt
from matplotlib.ticker import PercentFormatter
import pandas as pd

REPORTS = Path(__file__).resolve().parent
INITIAL_CASH = 2_300_000_000
INITIAL_POPULATION = 100_000


def main():
    output_dir = Path(sys.argv[1]) if len(sys.argv) > 1 else REPORTS
    daily = pd.read_csv(output_dir / "economy-daily.csv").set_index("day")
    cli = pd.read_csv(output_dir / "economy-100y.csv").set_index("day")
    assert daily.index.equals(pd.RangeIndex(1, 36_501))
    assert cli.index.equals(pd.Index([*range(30, 36_501, 30), 36_500]))
    for column in ["population", "adults", "employed", "food_consumed",
                   "housing_occupied", "housing_demand", "cash_cents"]:
        assert cli[column].eq(daily.loc[cli.index, column]).all(), column
    for column in ["grain_price", "wholesale_food_price", "retail_food_price", "rent"]:
        # The CLI reports the next posted price after adjustment.
        assert cli[column].iloc[:-1].eq(daily[column].shift(-1).loc[cli.index[:-1]]).all(), column
    for signal in ("demand", "supply"):
        assert cli[f"food_{signal}"].eq(daily.loc[cli.index, f"retail_{signal}"]).all()
    assert daily.cash_cents.eq(INITIAL_CASH).all()
    assert daily.population.eq(INITIAL_POPULATION + (daily.births - daily.deaths).cumsum()).all()
    assert daily.rent_paid_cents.eq(daily.housing_occupied * daily.rent).all()
    assert daily.food_consumed.le(daily[["retail_supply", "retail_demand"]].min(axis=1)).all()

    years = daily.index / 365
    fig, axes = plt.subplots(3, 2, figsize=(12, 9), sharex=True, layout="constrained")
    ax = axes[0, 0]
    for column, label in [("population", "Residents"), ("adults", "Adults"), ("employed", "Employed")]:
        ax.plot(years, daily[column], label=label)
    ax.set(title="Population and employment", ylabel="People", ylim=(0, 105_000))
    ax.legend()

    ax = axes[0, 1]
    for column, label in [("grain_price", "Grain"), ("wholesale_food_price", "Wholesale food"),
                          ("retail_food_price", "Retail food")]:
        ax.plot(years, daily[column], label=label)
    ax.set(title="Commodity prices", ylabel="Cents per unit", yscale="log")
    ax.legend()

    ax = axes[1, 0]
    ax.plot(years, daily.food_consumed / daily.food_need, color="#226d62")
    ax.set(title="Food consumed relative to need", ylim=(-.03, 1.03))
    ax.yaxis.set_major_formatter(PercentFormatter(1))

    ax = axes[1, 1]
    ax.plot(years, daily.rent, color="#9a4c22")
    ax.set(title="Posted daily rent", ylabel="Cents per unit")

    ax = axes[2, 0]
    for column, label in [("housing_units", "Stock"), ("housing_need", "Household proxy"),
                          ("housing_occupied", "Occupied")]:
        ax.plot(years, daily[column], label=label)
    ax.set(title="Housing stock and use", ylabel="Units", xlabel="Simulated years")
    ax.legend()

    ax = axes[2, 1]
    sectors = [daily[f"{sector}_cash_cents"] / 1e8 for sector in ("household", "firm", "landlord")]
    ax.stackplot(years, *sectors, labels=["Households", "Firms", "Landlord / pool"], alpha=.85)
    ax.set(title="Cash by account category", ylabel="Millions of currency units", xlabel="Simulated years")
    ax.legend(loc="lower right")
    fig.suptitle("100-year simulation · seed 42", fontsize=16)
    fig.savefig(output_dir / "economy-100y.png", dpi=160)
    plt.close(fig)

    first_year = daily.iloc[:365]
    fig, axes = plt.subplots(2, 1, figsize=(10, 6), sharex=True, layout="constrained")
    for signal in ("demand", "supply"):
        axes[0].plot(first_year.index, first_year[f"retail_{signal}"], label=f"Retail {signal}")
    axes[0].plot(first_year.index, first_year.food_consumed, linestyle="--", label="Consumed")
    axes[0].set(title="Retail food supply, demand and consumption", ylabel="Food units per day")
    axes[0].legend()
    axes[1].plot(first_year.index, first_year.employed, label="Employed")
    axes[1].set(title="Employment", xlabel="Simulated day", ylabel="People")
    fig.savefig(output_dir / "markets-year-1.png", dpi=160)
    plt.close(fig)


if __name__ == "__main__":
    main()
