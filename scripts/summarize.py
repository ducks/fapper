"""Summarize completed host cycles and optional Fapper firmware log lines."""
import csv
import json
import math
import re
import statistics
import sys
from collections import defaultdict
from pathlib import Path

samples = defaultdict(list)
failures = 0
for filename in sys.argv[1:]:
    path = Path(filename)
    if path.suffix == ".csv":
        with path.open(newline="") as stream:
            for record in csv.DictReader(stream):
                if record["result"] == "pass":
                    samples["host_cycle_us"].append(int(record["host_cycle_us"]))
                else:
                    failures += 1
    else:
        for line in path.read_text().splitlines():
            if "Fapper" in line:
                for key, value in re.findall(r"(\w+)=(\d+)", line):
                    if key in {"early", "ready", "removed", "app_stack", "gui_stack",
                               "init_ticks", "teardown_ticks", "draw_ticks", "input_ticks"}:
                        samples[key].append(int(value))
if not samples:
    raise SystemExit(f"No completed samples. Failed cycles: {failures}")
report = {}
for key, values in samples.items():
    values.sort()
    report[key] = dict(n=len(values), minimum=min(values),
                       median=statistics.median(values), maximum=max(values))
    if len(values) >= 20:
        report[key]["p95_nearest_rank"] = values[math.ceil(len(values) * 0.95) - 1]
print(json.dumps(dict(failed_cycles=failures, samples=report), indent=2))
