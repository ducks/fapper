"""Three install/readback attempts without launching or rewriting an existing file."""

import json
import os
import subprocess
import sys
import time
from pathlib import Path

import replay

lock = replay.lease()
if not os.getenv("DEVICE") or len(sys.argv) != 2:
    raise SystemExit("select DEVICE and provide reviewed counter SHA256")
out = Path("artifacts/endurance")
out.mkdir(parents=True, exist_ok=True)
path = out / f"deploy-{time.time_ns()}.json"
samples = []
for n in range(3):
    start = time.monotonic_ns()
    row = dict(attempt=n + 1, sha256=sys.argv[1], result="incomplete")
    samples.append(row)
    try:
        result = subprocess.run(
            ["target/debug/hil", "worker", "target/fapper.fap", sys.argv[1]],
            input="done\n",
            text=True,
            timeout=30,
            check=True,
            stdout=subprocess.PIPE,
        )
        row.update(result="pass", response=result.stdout)
    finally:
        row["duration_us"] = (time.monotonic_ns() - start) // 1000
        path.write_text(json.dumps(samples, indent=2))
print(path)
