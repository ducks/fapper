"""Collect only the instrumented application's serial messages."""

import hashlib
import os
import re
import subprocess
import sys
import time
from pathlib import Path

import replay
import serial
from endurance import command, heap

if not os.getenv("DEVICE"):
    raise SystemExit("select DEVICE explicitly")
lock = replay.lease()
auto = sys.argv[1:] == ["--automatic"]
file = Path("target/automatic.fap" if auto else "target/metrics.fap")
digest = hashlib.sha256(file.read_bytes()).hexdigest()
upload = subprocess.run(
    ["target/debug/hil", "worker", file, digest],
    input="done\n",
    timeout=35,
    text=True,
    check=True,
    capture_output=True,
)
path = f"/ext/apps/Fapper/test-{digest[:16]}.fap"
if "verified " + path not in upload.stdout:
    raise RuntimeError("missing readback")
with serial.Serial(
    os.environ["DEVICE"], 115200, timeout=0.3, write_timeout=2, exclusive=True
) as p:
    command(p)
    if "No application" not in command(p, "loader info"):
        raise RuntimeError("loader busy")
    print(upload.stdout, digest, "idle", heap(p))
    command(p, "loader open " + path)
    if "Fapper" not in command(p, "loader info"):
        raise RuntimeError("instrumented app not running")
    print("running", heap(p), flush=True)
    if auto:
        for button in ("ok", "ok", "ok", "back"):
            if "Fapper" not in command(p, "loader info"):
                raise RuntimeError("app no longer active")
            for event in ("press", "release"):
                response = command(p, f"input send {button} {event}")
                if "Invalid" in response or "not found" in response:
                    raise RuntimeError("CLI input unavailable")
    p.write(b"log\r")
    end = time.monotonic() + (6 if auto else 300)
    seen = False
    try:
        while time.monotonic() < end:
            line = p.readline().decode(errors="replace")
            if "[Fapper]" in line and ("ticks=" in line or "early=" in line):
                print(re.sub(r"\x1b\[[0-9;]*m", "", line).strip(), flush=True)
                seen = True
            if seen and not line:
                break
    finally:
        p.write(b"\x03")
        command(p)
    if not seen or "No application" not in command(p, "loader info"):
        raise RuntimeError("missing logs or still active")
    print("after", heap(p))
