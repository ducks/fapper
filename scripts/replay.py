"""Local supervisor for reviewed programs. Fixtures only select data and input."""

import argparse
import fcntl
import json
import os
import re
import signal
import subprocess as sp
import sys
import time
from hashlib import sha256
from pathlib import Path

import frames

BASE = Path.cwd().resolve()
CAP = {"launch", "screen", "input", "exit", "bridge"}


def require(condition, message):
    if not condition:
        raise ValueError(message)


def unique(pairs):
    require(len(pairs) == len(dict(pairs)), "duplicate JSON key")
    return dict(pairs)


def fixture(path):
    path = path.resolve()
    require(path.suffix == ".json", "fixture must be a JSON file")
    require(
        path.is_relative_to(BASE) and path.is_file() and path.stat().st_size <= 16384,
        "invalid fixture path or size",
    )
    f = json.loads(path.read_bytes(), object_pairs_hook=unique)
    require(
        type(f) == dict
        and set(f) == {"version", "artifact", "requires", "timeout_ms", "steps"}
        and type(f["version"]) == int
        and f["version"] == 1,
        "expected v1 fixture fields",
    )
    require(
        type(f["timeout_ms"]) == int and 100 <= f["timeout_ms"] <= 5000,
        "timeout_ms outside 100..5000",
    )
    require(isinstance(f["artifact"], str), "artifact path must be a string")
    require(
        re.fullmatch(r"[a-zA-Z0-9_./-]{1,160}\.fap", f["artifact"])
        and not Path(f["artifact"]).is_absolute(),
        "relative FAP path required",
    )
    artifact = (path.parent / f["artifact"]).resolve()
    require(artifact.is_relative_to(BASE / "target"), "package must be under target/")
    steps = f["steps"]
    require(
        type(steps) == list
        and 3 <= len(steps) <= 64
        and steps[0] in ("launch", "launch bridge")
        and steps[-1] == "exited",
        "expected launch, assertions, exited",
    )
    require(all(isinstance(step, str) for step in steps), "steps must be strings")
    need = {"launch", "exit", "screen"}
    if steps[0] == "launch bridge":
        need.add("bridge")
    require(
        any(isinstance(s, str) and s.startswith("screen ") for s in steps),
        "missing frame assertion",
    )
    for i, s in enumerate(steps[1:-1], 1):
        if re.fullmatch(r"(key|short|long) (ok|back|left|right|up|down)", s):
            require(
                steps[i - 1].startswith("screen ")
                or (
                    steps[i - 1].startswith("event ")
                    and steps[i - 2].startswith("screen ")
                ),
                "input requires prior screen",
            )
            need.add("input")
        elif re.fullmatch(r"send 1(?:[DLIT]|R:[ -~]{1,12})|event [OBUDLR]", s):
            require("bridge" in need, "bridge launch required")
        else:
            require(re.fullmatch(r"screen [a-z0-9_-]{1,40}", s), f"invalid step {i}")
            snap = path.parent / (s[7:] + ".pbm")
            require(not snap.is_symlink(), "snapshot symlink")
            if snap.exists():
                require(
                    snap.is_file() and snap.stat().st_size <= 1100, "snapshot size/type"
                )
                frames.read(snap)
    require(
        type(f["requires"]) == list
        and all(type(c) == str for c in f["requires"])
        and need <= set(f["requires"]) <= CAP,
        "capability mismatch",
    )
    return f, artifact


def alarm(*_):
    raise TimeoutError("operation deadline")


class Pipe:
    def __init__(self, command, record):
        self.proc = sp.Popen(command, stdin=sp.PIPE, stdout=sp.PIPE, text=True)
        self.record = record
        self.events = []

    def request(self, text=None):
        start = time.monotonic_ns()
        if text:
            self.proc.stdin.write(text + "\n")
            self.proc.stdin.flush()
        result = None
        while True:
            line = self.proc.stdout.readline(4096).rstrip()
            if not line:
                raise RuntimeError("worker exited or protocol failure")
            if line in ("READY", "OK"):
                self.record["roundtrips_us"].append(
                    [text, (time.monotonic_ns() - start) // 1000]
                )
                return result
            if line.startswith("FRAME "):
                result = bytes.fromhex(line[6:])
                require(len(result) == 1024, "truncated frame")
            elif line.startswith("EVENT "):
                event = bytes(json.loads(line[6:])).decode("ascii")
                self.events.append(event)
                self.record["events"].append(event)
            elif line == "BUSY":
                result = True
            elif not text:
                self.record["info"].append(line)
            else:
                raise RuntimeError(line)

    def close(self, clean):
        if clean:
            self.proc.stdin.write("done\n")
            self.proc.stdin.flush()
        else:
            self.proc.kill()
        require(self.proc.wait(timeout=3) == 0 or not clean, "worker cleanup failure")


def run(path, backend="counter", approve=None, capture=False, mutation="none"):
    f, artifact = fixture(path)
    if backend == "hardware" and mutation not in ("none", "truncated"):
        artifact = (BASE / "target/negative.fap").resolve()
    snapshots = (
        {}
        if capture
        else {
            step: frames.read(path.parent / (step[7:] + ".pbm"))
            for step in f["steps"]
            if step.startswith("screen ")
        }
    )
    hardware = backend == "hardware"
    require(hardware or backend in ("counter", "navigation", "duck"), "invalid backend")
    require(
        "bridge" not in f["requires"] or backend in ("hardware", "duck"),
        "bridge unavailable",
    )
    start = time.monotonic()
    rid = str(time.time_ns())
    root = Path("artifacts/reports") / rid
    root.mkdir(parents=True)
    rec = dict(
        schema=1,
        id=rid,
        unix_ns=int(rid),
        revision=sp.check_output(["git", "rev-parse", "HEAD"], text=True).strip(),
        fixture=str(path),
        fixture_version=1,
        fixture_sha256=sha256(path.read_bytes()).hexdigest(),
        backend=backend,
        mutation=mutation,
        device=None,
        info=[],
        roundtrips_us=[],
        events=[],
        retries=[],
        resources=None,
        steps=[],
        status="fail",
        cleanup="not started",
        artifact=None,
    )
    worker = None
    last = None
    prior = signal.signal(signal.SIGALRM, alarm)
    try:
        signal.alarm(30)
        if hardware:
            require(
                sha256(Path("target/api_symbols.csv").read_bytes()).hexdigest()
                == "5c9505984a19be218c19400d43ab9c7056996d003e69809945d9db03e95c04bb",
                "SDK checksum",
            )
            require(os.getenv("DEVICE"), "select DEVICE explicitly")
            rec["device"] = Path(os.environ["DEVICE"]).resolve().name
            require(
                artifact.is_file() and artifact.stat().st_size <= 524288,
                "missing or oversized FAP",
            )
            require(
                approve == sha256(artifact.read_bytes()).hexdigest(),
                "review source and supply matching --approve SHA256",
            )
            info = sp.check_output(
                [
                    "python3",
                    "scripts/check_fap.py",
                    artifact,
                    "target/api_symbols.csv",
                    "--json",
                ],
                timeout=5,
            )
            rec["artifact"] = json.loads(info)
            command = ["target/debug/hil", "worker", str(artifact), approve]
        else:
            command = ["target/debug/model", backend, mutation]
        rec["command"] = (
            ["python3", "scripts/replay.py", "--backend", backend, str(path)]
            + (["--approve", approve] if hardware else [])
            + (["--capture"] if capture else [])
        )
        rec["worker_sha256"] = sha256(Path(command[0]).read_bytes()).hexdigest()
        if mutation != "none":
            rec["command"] = (
                [
                    "python3",
                    "scripts/physical_mutations.py",
                    "NEGATIVE_SHA256",
                    "DUCK_SHA256",
                ]
                if hardware
                else ["python3", "scripts/mutations.py"]
            )
        rec["dirty"] = bool(sp.check_output(["git", "status", "--porcelain"]))
        worker = Pipe(command, rec)
        worker.request()
        rec["cleanup"] = "unconfirmed"
        for index, step in enumerate(f["steps"]):
            t = time.monotonic()
            timeout = f["timeout_ms"] / 1000
            signal.setitimer(
                signal.ITIMER_REAL,
                min(timeout + 1, 90 - (t - start)) if t - start < 90 else 0.001,
            )
            row = dict(index=index, step=step, status="fail")
            rec["steps"].append(row)
            try:
                if step.startswith("screen "):
                    expected = snapshots.get(step)
                    actual = None
                    while time.monotonic() - t < timeout:
                        frame = worker.request("frame")
                        if frame is not None:
                            actual = frame
                            if actual == expected or (
                                capture and actual != last and any(actual)
                            ):
                                break
                        time.sleep(0.02)
                    if actual is None:
                        raise TimeoutError("missing screen transition")
                    if capture:
                        require(
                            actual != last and any(actual), "no new nonblank candidate"
                        )
                        frames.write(root / (step[7:] + ".pbm"), actual)
                        last = actual
                    else:
                        row["comparison"] = frames.compare(
                            root / str(index), expected, actual
                        )
                        if actual != expected and actual == last:
                            raise TimeoutError(
                                "missing screen transition: unchanged frame mismatch at readiness deadline"
                            )
                        require(
                            actual == expected, "frame mismatch at readiness deadline"
                        )
                        last = actual
                elif step == "exited":
                    while worker.request("status"):
                        if time.monotonic() - t >= timeout:
                            raise TimeoutError("exit timeout")
                        time.sleep(0.02)
                elif step.startswith("event "):
                    if hardware:
                        worker.request("send 1?")
                    require(
                        worker.events and worker.events.pop(0) == step[6:],
                        "button report mismatch",
                    )
                else:
                    if hardware and step == "launch" and mutation != "none":
                        worker.request("launch " + mutation)
                    elif (
                        hardware
                        and mutation == "truncated"
                        and step.startswith("send ")
                    ):
                        worker.request("send 1")
                    else:
                        worker.request(step)
                require(time.monotonic() - t <= timeout, "step exceeded timeout")
                row["status"] = "pass"
            finally:
                row["us"] = int((time.monotonic() - t) * 1e6)
        signal.alarm(4)
        worker.close(True)
        worker = None
        rec.update(cleanup="idle", status="candidate" if capture else "pass")
    except KeyboardInterrupt:
        rec["error"] = "cancelled"
        raise
    except Exception as e:
        rec["error"] = str(e)
    finally:
        signal.alarm(0)
        signal.signal(signal.SIGALRM, prior)
        if worker:
            worker.close(False)
            if not hardware:
                rec["cleanup"] = "host process reaped"
        rec["duration_us"] = int((time.monotonic() - start) * 1e6)
        frames.report(root, rec)
        print(root, rec["status"], rec.get("error", ""), flush=True)
    return rec


def lease(path="target/hardware.lease"):
    lock = open(path, "a")
    try:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
    except OSError:
        lock.close()
        raise
    return lock


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("fixtures", type=Path, nargs="+")
    parser.add_argument(
        "--backend",
        choices=["counter", "duck", "navigation", "hardware"],
        default="counter",
    )
    parser.add_argument("--approve", action="append")
    parser.add_argument("--capture", action="store_true")
    args = parser.parse_args()
    require(len(args.fixtures) <= 8, "queue capacity 8")
    if args.backend == "hardware":
        _lock = lease()
        require(
            len(args.approve or []) == len(args.fixtures), "one reviewed SHA per job"
        )
    for i, path in enumerate(args.fixtures):
        result = run(
            path, args.backend, args.approve[i] if args.approve else None, args.capture
        )
        if result["status"] == "fail":
            sys.exit(1)


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, RecursionError) as e:
        sys.exit(f"preflight: {e}")
