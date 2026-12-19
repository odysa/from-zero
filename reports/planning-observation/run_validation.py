"""Serial, bounded validation; invoke only in an assigned lockrun slot."""
import datetime, json, os, pathlib, signal, subprocess, sys, time
out = pathlib.Path(sys.argv[1]).resolve()
out.mkdir(parents=True, exist_ok=False)
start = time.monotonic()
receipt = {"slot": sys.argv[2], "start": datetime.datetime.now(datetime.timezone.utc).isoformat(),
           "source": subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip(),
           "untimed": True, "budget_seconds": 280, "commands": []}
commands = [("test", ["cargo", "test", "--release", "-j", "4", "--", "--test-threads=4"]),
            ("bridge-test", ["cargo", "test", "--release", "-j", "4", "--manifest-path", "bridge/Cargo.toml", "--", "--test-threads=4"]),
            ("build", ["cargo", "build", "--release", "-j", "4", "--example", "planning_observation"])]
for seed in [42, 7, 1234, 2026, 9001]:
    commands.append((str(seed), ["target/release/examples/planning_observation", str(seed), str(out / (str(seed)+"_daily.csv")), str(out / (str(seed)+"_shops.csv"))]))
commands.append(("analysis", [sys.executable, "reports/planning-observation/analyze.py", str(out)]))
try:
    for name, command in commands:
        entry = {"name": name, "argv": command, "start": datetime.datetime.now(datetime.timezone.utc).isoformat()}
        receipt["commands"].append(entry)
        with (out/(name+".stdout")).open("w") as stdout, (out/(name+".stderr")).open("w") as stderr:
            process = subprocess.Popen(command, stdout=stdout, stderr=stderr, start_new_session=True)
            try:
                entry["exit"] = process.wait(timeout=max(0.01, 280-(time.monotonic()-start)))
            except BaseException:
                os.killpg(process.pid, signal.SIGKILL)
                process.wait()
                entry["exit"] = process.returncode
                entry["interrupted_or_timeout"] = True
                raise
            finally:
                entry["end"] = datetime.datetime.now(datetime.timezone.utc).isoformat()
        print(name, entry["exit"], flush=True)
        if entry["exit"]:
            raise RuntimeError(name + " failed; stopping without retry")
finally:
    receipt["end"] = datetime.datetime.now(datetime.timezone.utc).isoformat()
    (out/"RECEIPT.json").write_text(json.dumps(receipt, indent=2)+"\n")
