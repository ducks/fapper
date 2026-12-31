"""Run one batch with idle firmware CLI samples outside the RPC session."""

import csv
import hashlib
import json
import os
import re
import subprocess
import sys
import time
from pathlib import Path

import replay
import serial


def command(port, text=""):
    if text:
        port.write(text.encode() + b"\r")
    end = time.monotonic() + 5
    data = b""
    while time.monotonic() < end:
        data += port.read_until(b">: ")
        if data.endswith(b">: "):
            return data.decode(errors="replace")
    raise TimeoutError("CLI prompt timeout")


def heap(port):
    return dict(
        re.findall(
            r"(Free heap size|Total heap size|Minimum heap size|Maximum heap block): (\d+)",
            command(port, "free"),
        )
    )


def sample():
    with serial.Serial(
        os.environ["DEVICE"], 115200, timeout=0.3, write_timeout=2, exclusive=True
    ) as port:
        command(port)
        if "No application" not in command(port, "loader info"):
            raise RuntimeError("loader occupied")
        result = heap(port)
        if len(result) != 4:
            raise RuntimeError("incomplete heap response")
        return result


if __name__ == "__main__":
    if not os.getenv("DEVICE"):
        raise SystemExit("select DEVICE explicitly")
    lock = replay.lease()
    n = int(sys.argv[1])
    if n not in (10, 50, 100) or os.getenv("API73_APP"):
        raise SystemExit("select 10/50/100 and API 88")
    path = Path("artifacts/endurance")
    path.mkdir(exist_ok=True, parents=True)
    start = time.monotonic()
    result = dict(
        schema=1,
        requested=n,
        started=time.time(),
        retries=[],
        revision=subprocess.check_output(
            ["git", "rev-parse", "HEAD"], text=True
        ).strip(),
        sha256=hashlib.sha256(Path("target/fapper.fap").read_bytes()).hexdigest(),
    )
    out = path / f"{time.time_ns()}.json"
    log = Path("artifacts/hardware")
    old = set(log.glob("*.csv"))
    try:
        subprocess.run(["target/debug/hil", "device-check"], check=True, timeout=35)
        result["before"] = sample()
        result["status"] = "incomplete"
        out.write_text(json.dumps(result))
        run = subprocess.run(
            ["target/debug/hil", "benchmark-hardware"],
            timeout=600,
            env=dict(os.environ, CYCLES=str(n)),
            stdout=subprocess.PIPE,
            text=True,
        )
        result["info"] = run.stdout.split("starting cycle")[0]
        run.check_returncode()
        result["after"] = sample()
        result["status"] = "complete"
    finally:
        result["seconds"] = time.monotonic() - start
        for file in set(log.glob("*.csv")) - old:
            result["run"] = file.stem
            result["cycles"] = list(csv.DictReader(file.read_text().splitlines()))
        out.write_text(json.dumps(result, indent=2))
        print(out, {k: v for k, v in result.items() if k != "cycles"})
