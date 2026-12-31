"""One-way GPD-01 agent status hooks. The emitter never opens USB or reads stdin."""

import argparse
import json
import os
import shlex
import socket
import sys
from pathlib import Path

CODEX = {
    "SessionStart": "idle",
    "UserPromptSubmit": "thinking",
    "PreToolUse": "thinking",
    "PostToolUse": "thinking",
    "PermissionRequest": "listening",
    "Stop": "responding",
    "Interrupt": "idle",
    "SessionEnd": "idle",
}
CLAUX = {
    "on_session_start": "idle",
    "on_tool_start": "thinking",
    "on_tool_complete": "thinking",
    "on_permission_request": "listening",
    "on_turn_end": "responding",
}
PACKETS = {
    "idle": (b"I", "1I", "online"),
    "listening": (b"L", "1L", "ask"),
    "thinking": (b"T", "1T", "wait"),
    "responding": (b"R", "1R:Turn ended", "reply"),
}
ADDRESS = f"/run/user/{os.getuid()}/fapper-gpd01.sock"
DIGEST = "122906c8c6fd99b3b45a0edaba8b3f00c695107934d65dead48913b8a0b3cc1c"


def config(agent):
    command = [sys.executable, "-I", str(Path(__file__).resolve()), "emit"]
    if agent == "codex":
        hooks = {}
        for event, state in CODEX.items():
            handler = {
                "type": "command",
                "command": shlex.join(command + [state]),
                "timeout": 2,
            }
            hooks[event] = [{"hooks": [handler]}]
        return json.dumps({"hooks": hooks}, indent=2)
    return "\n\n".join(
        f'[[plugins]]\nname = "gpd01-{event}"\ntrigger = "{event}"\n'
        f"command = {json.dumps(command[0])}\nargs = {json.dumps(command[1:] + [state])}"
        for event, state in CLAUX.items()
    )


def emit(state, address=ADDRESS):
    try:
        with socket.socket(socket.AF_UNIX, socket.SOCK_DGRAM) as client:
            client.setblocking(False)
            client.sendto(PACKETS[state][0], address)
    except OSError:
        # A stopped bridge or full queue must not interfere with an agent turn.
        return


def receive(sock):
    # A second byte makes oversized datagrams distinguishable from valid ones.
    data = sock.recv(2)
    return next((key for key, (code, _, _) in PACKETS.items() if code == data), None)


def listen(hardware, address=ADDRESS):
    import signal
    import time
    from collections import deque
    from contextlib import ExitStack

    import frames
    import replay

    root = Path(__file__).resolve().parent.parent
    os.chdir(root)
    snapshots = {
        state: frames.read(Path("examples/gpd-01") / (name + ".pbm"))
        for state, (_, _, name) in PACKETS.items()
    }
    sock_path = Path(address)
    directory = sock_path.parent.stat()
    if directory.st_uid != os.getuid() or directory.st_mode & 0o077:
        raise RuntimeError("private user runtime directory required")

    def stop(*_):
        raise KeyboardInterrupt

    with ExitStack() as stack:
        stack.callback(
            signal.signal, signal.SIGTERM, signal.signal(signal.SIGTERM, stop)
        )
        if hardware:
            if not os.getenv("DEVICE"):
                raise RuntimeError("select DEVICE explicitly")
            stack.enter_context(replay.lease())
            command = ["target/debug/hil", "worker", "target/duck.fap", DIGEST]
        else:
            command = ["target/debug/model", "duck", "none"]
        sock = stack.enter_context(socket.socket(socket.AF_UNIX, socket.SOCK_DGRAM))
        sock.bind(address)
        stack.callback(sock_path.unlink, missing_ok=True)
        sock.settimeout(1)
        stack.callback(
            signal.signal, signal.SIGALRM, signal.signal(signal.SIGALRM, replay.alarm)
        )
        stack.callback(signal.alarm, 0)
        signal.alarm(30)
        worker = replay.Pipe(
            command, {"info": [], "events": [], "roundtrips_us": deque(maxlen=1)}
        )
        stack.callback(worker.close, False)

        def wait_frame(expected):
            until = time.monotonic() + 3
            while time.monotonic() < until:
                if worker.request("frame") == expected:
                    return
                time.sleep(0.025)
            raise TimeoutError("GPD-01 frame did not match")

        worker.request()
        worker.request("launch bridge")
        wait_frame(frames.read(Path("examples/gpd-01/idle.pbm")))
        state = "idle"
        while True:
            if state:
                signal.alarm(6)
                worker.request("send " + PACKETS[state][1])
                wait_frame(snapshots[state])
                print(state, flush=True)
            signal.alarm(0)
            try:
                state = receive(sock)
            except TimeoutError:
                signal.alarm(5)
                if not worker.request("status"):
                    print("application closed", flush=True)
                    return
                state = None


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="command", required=True)
    commands.add_parser("emit").add_argument("state", choices=PACKETS)
    commands.add_parser("config").add_argument("agent", choices=("codex", "claux"))
    commands.add_parser("listen").add_argument("--hardware", action="store_true")
    args = parser.parse_args()
    if args.command == "emit":
        emit(args.state)
    elif args.command == "config":
        print(config(args.agent))
    else:
        listen(args.hardware)


if __name__ == "__main__":
    try:
        main()
    except KeyboardInterrupt:
        pass
    except (OSError, RuntimeError, ValueError) as error:
        sys.exit(f"GPD-01: {error}")
