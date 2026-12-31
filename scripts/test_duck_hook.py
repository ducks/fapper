"""Exercise both configuration formats and verify USB-free state replay."""

import json
import os
import selectors
import shlex
import signal
import socket
import subprocess
import sys
import tempfile
import tomllib
import unittest
from pathlib import Path

import duck_hook as hook


class HookTests(unittest.TestCase):
    def test_config(self):
        codex = json.loads(hook.config("codex"))["hooks"]
        claux = tomllib.loads(hook.config("claux"))["plugins"]
        self.assertEqual(set(codex), set(hook.CODEX))
        self.assertEqual({p["trigger"] for p in claux}, set(hook.CLAUX))
        for event, groups in codex.items():
            argv = shlex.split(groups[0]["hooks"][0]["command"])
            self.assertEqual(argv[-2:], ["emit", hook.CODEX[event]])
        for plugin in claux:
            self.assertEqual(
                plugin["args"][-2:], ["emit", hook.CLAUX[plugin["trigger"]]]
            )
        self.assertNotIn("on_permission_check", hook.CLAUX)

    def test_silent_without_listener_and_invalid_packets(self):
        with tempfile.TemporaryDirectory() as tmp:
            addr = str(Path(tmp) / "test.sock")
            hook.emit("thinking", addr)
            with socket.socket(socket.AF_UNIX, socket.SOCK_DGRAM) as sock:
                sock.bind(addr)
                sock.settimeout(1)
                sock.sendto(b"Tignored", addr)
                self.assertIsNone(hook.receive(sock))
                hook.emit("responding", addr)
                self.assertEqual(sock.recv(16), b"R")

    def test_model(self):
        with tempfile.TemporaryDirectory() as tmp, selectors.DefaultSelector() as poll:
            addr = str(Path(tmp) / "test.sock")
            env = dict(os.environ, PYTHONPATH=str(Path(__file__).resolve().parent))
            with subprocess.Popen(
                [
                    sys.executable,
                    "-c",
                    "import duck_hook,sys\ntry: duck_hook.listen(False,sys.argv[1])\nexcept KeyboardInterrupt: pass",
                    addr,
                ],
                env=env,
                stdout=subprocess.PIPE,
            ) as child:
                poll.register(child.stdout, selectors.EVENT_READ)
                try:
                    for index, state in enumerate(
                        (
                            "idle",
                            "thinking",
                            "listening",
                            "thinking",
                            "responding",
                            "idle",
                        )
                    ):
                        if index:
                            hook.emit(state, addr)
                        self.assertTrue(poll.select(5), state)
                        self.assertEqual(
                            child.stdout.readline().strip(), state.encode()
                        )
                finally:
                    child.send_signal(signal.SIGINT)
                    child.wait(timeout=5)
            self.assertFalse(Path(addr).exists())


if __name__ == "__main__":
    unittest.main()
