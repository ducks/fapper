# Can Fapper detect a regression?

[Host matrix](../hardware/evidence/host.json) · [first device trial](../hardware/evidence/trial.json) · [second device trial](../hardware/evidence/physical.json) · [step records](../hardware/evidence/hardware.json)

The host model injects faulty transitions or pixels in a separate binary. The hardware suite launches the [isolated control](../../fixtures/regressions/control.rs) using a fixed argument and a four-second inactivity limit. It never uploads damaged binaries. The invalid exchange goes to GPD-01. Every device case ends with a new loader health query. Timings below are elapsed milliseconds including setup up to result, rounded, excluding the subsequent recovery query.

| Mutation | Expected and final observation | Host ms | Device ms | Changed pixels on device |
|---|---|---:|---:|---:|
| double | Wrong count after first OK | 2551 | 3727 | 14 |
| stuck | Same count after OK | 2572 | 3840 | 17 |
| shift | Title one pixel right | 2571 | 3761 | 112 |
| glyph | Wrong first letter | 2559 | 3753 | 18 |
| selection | Focus on Diagnostics | 2554 | 3753 | 14 |
| back | Exit deadline | 2569 | 4056 | — |
| early | Loader released before assertion | 65 | 1412 | — |
| initial | Starts at one | 2549 | 3679 | 17 |
| missing | No transition by deadline | 2565 | 3850 | 17 |
| truncated | Parser rejected one-byte command, device returned ERROR_APP_CMD_ERROR | 85 | 1690 | — |
| invalid | Manifest magic rejected | 147 | withheld | — |
| api | API major rejected | 103 | withheld | — |
| import | Unknown GUI export rejected | 138 | withheld | — |

![Shift XOR](../hardware/evidence/shift.png)

All 13 host defects detected with three positive controls passing. All ten applicable final device defects detected, zero known escapes or false positives in those samples. This measures a hand-picked mutation corpus, not line coverage or a sensitivity estimate for other programs. Screen readiness intentionally waits up to 2500 ms to allow transient frames. Seven negative device cases yielded pixel reports. A malformed package yields an inspector error instead.

The first device batch aborted after case nine. Suppressing redraw did not prevent an unchanged firmware frame from arriving. The assertion failed correctly but its diagnostic was a generic mismatch. Both captures were byte-identical, 17 pixels different from the target at x45–49, y34–39. The supervisor now distinguishes an unchanged frame from a missing capture. A stuck model and a stale frame remain observationally ambiguous. All nine first-trial and ten rerun health checks observed idle. The hardware fault FAP times out independently, and GPD-01 exits on session close. A generic failed app can remain active and requires operator inspection. Do not automatically send Back.

```sh
make toolkit
make hil negative duck
export DEVICE=/dev/ttyACM0
python3 scripts/physical_mutations.py 8fce5a1a1d958c243cbcf8bbdabb1758c4d62f85b68027911379774a123b73d0 122906c8c6fd99b3b45a0edaba8b3f00c695107934d65dead48913b8a0b3cc1c
```

Expect individual failure messages. Only the corpus driver succeeding establishes expected detection. Inspect artifacts/mutations and artifacts/reports/RUN/index.html. Host processes are reaped on failure. The physical driver records each recovery separately.
