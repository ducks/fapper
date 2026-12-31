"""Measure failures, including false negatives, against immutable controls."""

import json
import subprocess as sp
import tempfile
import time
from pathlib import Path

import replay
from verdict import detected

root = Path("fixtures/regressions")
duck = Path("examples/gpd-01")
out = Path("artifacts/mutations") / str(time.time_ns())
out.mkdir(parents=True)
cases = json.loads((root / "corpus.json").read_text())
matrix = []
for name, want in [
    ("control", "pass"),
    ("navigation", "pass"),
    ("duck", "pass"),
    *cases.items(),
]:
    t = time.monotonic()
    if name in ("invalid", "api", "import"):
        old, new = {
            "invalid": (b"HDGR", b"BAD!"),
            "api": (b"HDGR\1\0\0\0\2\0X", b"HDGR\1\0\0\0\2\0Y"),
            "import": (b"gui_add_view_port", b"gui_bad_view_port"),
        }[name]
        data = Path("target/fapper.fap").read_bytes()
        if data.count(old) != 1:
            raise RuntimeError("artifact changed, review mutation")
        with tempfile.TemporaryDirectory() as d:
            file = Path(d) / "bad.fap"
            file.write_bytes(data.replace(old, new))
            check = sp.run(
                ["python3", "scripts/check_fap.py", file, "target/api_symbols.csv"],
                timeout=5,
                capture_output=True,
                text=True,
            )
            actual = check.stderr.strip() if check.returncode else "pass"
            evidence = None
            correct = check.returncode == 1 and want in actual
    else:
        backend = (
            "duck"
            if name in ("duck", "truncated")
            else "navigation"
            if name in ("selection", "navigation")
            else "counter"
        )
        path = duck / "bridge.json" if backend == "duck" else root / (backend + ".json")
        record = replay.run(path, backend, mutation=name if name in cases else "none")
        actual = record.get("error", "pass")
        evidence = record["id"]
        correct = detected(name, want, record)
    matrix.append(
        dict(
            name=name,
            expected=want,
            actual=actual,
            correct=correct,
            run=evidence,
            us=int((time.monotonic() - t) * 1e6),
        )
    )
    (out / "matrix.json").write_text(json.dumps(matrix, indent=2))
print(out)
if not all(row["correct"] for row in matrix):
    raise SystemExit("mutation matrix deviation")
