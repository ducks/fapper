"""Bounded device controls. Never send a malformed FAP or alter the firmware."""

import json
import os
import subprocess
import sys
import time
from pathlib import Path

import replay
from verdict import detected

if not os.getenv("DEVICE"):
    raise SystemExit("select DEVICE explicitly")
if len(sys.argv) != 3:
    raise SystemExit("provide reviewed negative.fap and duck.fap digests")
lock = replay.lease()
directory = Path("artifacts/mutations") / str(time.time_ns())
directory.mkdir(parents=True)
root = Path("fixtures/regressions")
cases = json.loads((root / "corpus.json").read_text())
matrix = []
for name in (
    "double",
    "stuck",
    "shift",
    "glyph",
    "selection",
    "back",
    "early",
    "initial",
    "missing",
    "truncated",
):
    path = root / ("navigation.json" if name == "selection" else "counter.json")
    expected = cases[name]
    digest = sys.argv[1]
    if name == "truncated":
        path = Path("examples/gpd-01/bridge.json")
        digest = sys.argv[2]
        expected = "ERROR_APP_CMD_ERROR"
    record = replay.run(path, "hardware", digest, mutation=name)
    actual = record.get("error", "pass")
    check = subprocess.run(
        ["target/debug/hil", "health"], timeout=15, capture_output=True, text=True
    )
    row = dict(
        name=name,
        expected=expected,
        actual=actual,
        correct=detected(name, expected, record),
        run=record["id"],
        us=record["duration_us"],
        idle=check.returncode == 0,
    )
    matrix.append(row)
    (directory / "physical.json").write_text(json.dumps(matrix, indent=2))
    print(directory, row, flush=True)
    if not row["correct"] or not row["idle"]:
        raise SystemExit("unexpected outcome, check device before continuing")
