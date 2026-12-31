# GPD-01 · pocket debugging prompt

![Four desktop simulator frames at 3× integer scale](desktop.png)

The four expressions use the supplied 2026-12-31 11:14:25 screenshot. Each panel is 362 × 181 starting at (4,5), (378,5), (4,198) or (378,198). Sample each native pixel center at the corresponding screenshot coordinate, round down and classify red below 155 as ink. All four 128 × 36 face regions (rows 12 through 47) match this mapping. The header and prompts use a readable 4 × 6 bitmap font in place of antialiased text. The display corners and gutters belong to the mockup. Orange and brown appear only in the desktop simulation.

Run `make duck-sim` for the simulated USB view. Enter cycles expressions, Escape cancels or exits and S saves a one-bit snapshot. For the four native USB snapshots see online.pbm, ask.pbm, wait.pbm and reply.pbm. The device displays LOCAL until the host connects. Expressions remain stable between events. The last received message is available with Left or Up.

```sh
make model hil duck
python3 scripts/replay.py --backend duck examples/gpd-01/local.json examples/gpd-01/bridge.json
export DEVICE=/dev/ttyACM0
python3 scripts/replay.py --backend hardware examples/gpd-01/bridge.json --approve 122906c8c6fd99b3b45a0edaba8b3f00c695107934d65dead48913b8a0b3cc1c
```

After deployment, open test-122906c8c6fd99b3.fap from Apps/Fapper for standalone interaction. Tap OK through Idle, Listening, Thinking, Responding and Idle. Explain the bug out loud to the duck. Listening is a prompt, with no microphone, inference or speech. Back cancels or leaves from Idle. Left/Up recalls the last response, Right/Down returns. Hold currently starts with an ordinary Press. A distinct long action would require deferring acceptance to Short or Long. The official notification service exports sequence_single_vibro (100 ms nominal pulse). Hardware feedback is deferred pending operator preference and an independent way to observe it. No buzzer.

## USB mock host

[bridge.json](bridge.json) drives the mock through the Rust RPC worker. Normal AppStart uses no arguments. Bridge launch requests the firmware's RPC argument and uses [AppDataExchange](https://github.com/flipperdevices/flipperzero-firmware/blob/9e810dc399e027e48ce07751df72168abbb19065/applications/services/rpc/rpc_app.c). The app only registers with the provided session. One ASCII packet per RPC, version byte 1. Send one command and await its reply and expected frame before the next.

| Bytes | Meaning |
|---|---|
| 1I, 1L, 1T | Connect, show Idle, Listening or Thinking respectively |
| 1R: followed by 1–12 printable ASCII bytes | Enter Responding and remember the line for history |
| 1D | Logical disconnect, clear local history and return to LOCAL |
| 1? | Poll and clear the latest button. One asynchronous byte O/B/L/R/U/D if pending, then confirmation |

Maximum packet 15 bytes. Invalid or full inbox returns a command error. The RPC thread copies to a one-slot queue, GUI callbacks own the state and a single atomic key latch coalesces rapid events. Polling after final exit is unavailable. A session-close callback signals shutdown. A new RPC session requires a relaunch. This protocol is a duckd integration experiment. No actual duckd service or production handshake was used.

## Expression validation · 122906c8

On official 1.5.1 (F7, API 88.2), the 25,900-byte package passed full SD readback and two physical replays. Standalone run 1798745561820649263 matched all five screens. USB run 1798745563720906054 matched all ten, including all four expressions, and reported O/B/L/R. Both used software input and returned to idle. Local reports are under artifacts/reports/<run-id>/index.html. These comparisons cover firmware framebuffers, not optical LCD output.

## Historical M3 build · 3a32ebc3

Two standalone replays and two bridge replays on official 1.5.1 matched 30 frames total with software keys. Each bridge returned O/B/L/R, displayed Check bounds, reset on 1D and reconnected on 1I. The negative trial sent a one-byte command, got an RPC error and confirmed loader release after session loss. No cable pull, switch test or reconnect storm. The assertions wait for the matching animation phase. They do not detect a frozen blink, validate all intermediate frames or measure the LCD. The single-event latch, 12-character line, session teardown race potential under concurrent traffic and lack of delivery sequencing limit real use. Use a dedicated trusted session.

## Live Codex and Claux status

On official 1.5.1 (API 88.2), a hardware smoke test invoked the eight generated Codex commands and five generated Claux commands directly. All 13 produced the expected USB framebuffer, including repeated states. After listener shutdown the loader was idle. The local transcript is `artifacts/hardware/duck-hooks-1798747120.log`. This test did not enable hooks in either agent or exercise their automatic dispatch.

Run on Linux as the same user as the agents. Keep the listener in its own terminal. Close any standalone copy on the Flipper first. Only the hardware command opens USB. It acquires Fapper's lease, checks the reviewed 122906c8 package, verifies SD readback and launches it in RPC mode. An app launched from the device menu has no RPC session to attach to.

```sh
make duck-hooks-demo                   # headless model, no USB
# Or, with the correct port and the device at home
DEVICE=/dev/ttyACM0 make duck-hooks
```

In another terminal, test a signal or print configuration snippets. Use Python 3.11+ for the test suite. Generate snippets from a trusted, stable checkout with a persistent Python installation. The commands embed absolute paths and run code from that checkout.

```sh
python3 scripts/duck_hook.py emit thinking
python3 scripts/duck_hook.py emit listening
python3 scripts/duck_hook.py emit responding
python3 scripts/duck_hook.py emit idle
python3 scripts/duck_hook.py config codex
python3 scripts/duck_hook.py config claux
```

* **Codex** — merge the printed event groups into the hooks object in ~/.codex/hooks.json or a trusted project's .codex/hooks.json. Preserve existing groups. Review the commands with /hooks before enabling them. See [Codex hooks](https://developers.openai.com/codex/hooks/).
* **Claux** — add the printed plugins entries to ~/.config/claux/config.toml and restart Claux. Check for existing names before adding. Triggers follow [Claux's command plugins](https://github.com/ducks/claux/blob/4eeb568b41c7eac41fda8bb61ea5d3cc9df946bf/README.md#hooks).

| Expression | Codex | Claux |
|---|---|---|
| Idle | SessionStart, Interrupt, SessionEnd | on_session_start |
| Listening | PermissionRequest | on_permission_request |
| Thinking | UserPromptSubmit, PreToolUse, PostToolUse | on_tool_start, on_tool_complete |
| Responding | Stop | on_turn_end |

Listening means the agent needs attention. A completed turn can include an error. No hook decides permissions. Claux has no prompt-submit trigger in the reviewed source, so a tool-free turn can jump directly to Responding. The latest delivered event wins across sessions. Press OK to dismiss Responding.

The sender ignores stdin, sends a single status byte through a local Unix datagram socket and exits silently if the listener is unavailable. The listener sends only fixed protocol messages, including the literal “Turn ended”. It waits for a matching frame before printing each state. No prompt, reply or tool content is read. Any same-user process with socket access can set the status. Rapid events can be dropped. No persistent queue, network listener or automated restart.

Stop with Ctrl-C. Reconnect from the home screen after USB loss. A hard kill can leave /run/user/UID/fapper-gpd01.sock behind. Confirm no listener remains before removing a stale socket. Run `make model && python3 scripts/test_duck_hook.py` to test without a device.
