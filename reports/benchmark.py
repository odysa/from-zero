"""Run the release validation example sequentially on Linux."""
import csv
import io
import math
from pathlib import Path
import statistics
import subprocess
import sys

REPORTS = Path(__file__).resolve().parent
BINARY = REPORTS.parent / "target/release/examples/validation"


def main():
    output_dir = Path(sys.argv[1]) if len(sys.argv) > 1 else REPORTS
    raw_rows = []
    summaries = []
    for groups in (1_000, 10_000, 100_000):
        result = subprocess.run(
            [BINARY, str(groups)], capture_output=True, text=True, check=True
        )
        rows = [tuple(map(int, row)) for row in csv.reader(io.StringIO(result.stdout))]
        assert [(p, g, f, day) for p, g, f, day, _ in rows] == [
            (groups * 100, groups, groups // 10, day) for day in range(31, 396)
        ]
        raw_rows.extend(rows)
        population, _, firms, _, _ = rows[0]
        durations = sorted(row[-1] for row in rows)
        p99 = durations[math.ceil(0.99 * len(durations)) - 1]
        summaries.append(
            (population, groups, firms, len(rows), statistics.mean(durations) / 1e6,
             p99 / 1e6, int(result.stderr.strip()))
        )

    for name, header, rows in (
        ("benchmark-ticks.csv", "population,groups,firms_per_sector,day,tick_ns", raw_rows),
        ("benchmark.csv", "population,groups,firms_per_sector,samples,mean_tick_ms,p99_tick_ms,peak_rss_kib", summaries),
    ):
        with (output_dir / name).open("w", newline="") as output:
            writer = csv.writer(output, lineterminator="\n")
            writer.writerow(header.split(","))
            writer.writerows(rows)


if __name__ == "__main__":
    main()
