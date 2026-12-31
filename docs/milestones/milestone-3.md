# M3 · Testing toolkit field trial

2026-12-31. Started from clean aabc3314597d5594a46c16892aa5741d4f592854. Rechecked the [previous milestone](milestone-2.md), decisions, four local CSVs and 70 comparisons. M1 was a roadmap. USB discovery identified one F7 on ttyACM0, official 1.5.1 commit 9e810dc3, API 88.2. No firmware or system changes. The linked counter retained its prior SHA-256. The results below describe the original M3 trial. Subsequent [GPD-01 expression and hook checks](../../examples/gpd-01/README.md) are recorded separately.

## Evidence ledger

* [Endurance](../hardware/endurance.md) covers two fresh baseline cycles, then 10/50/100 without a retry and three separate deployment checks. 648 exact counter frames including baseline.
* [Queues](../hardware/evidence/hardware.json) cover seven and six positive jobs, all passed, 57 exact frames. Total positive replay count for this milestone is 175 with 705 exact checks. This excludes two golden acquisition runs, 19 deliberate negative jobs and instrumentation trials. No historical cycles are included. Device identifiers and SD usage were omitted from the shared evidence. Raw reports remain under artifacts/reports/RUN and artifacts/framebuffer/RUN.
* [Mutations](../research/mutation-testing.md) caught 13/13 on host. The initial hardware batch stopped after nine detections with one wrong diagnostic category. The repeated batch classified 10/10 correctly. A [manual instrumentation timeout](../hardware/resource-recovery.md) required a separate software Back after confirming the known foreground name. Five automatic samples and a separate rebuild check finished. All 19 negative health checks confirmed recovery.
* [External C and Rust](../research/third-party-applications.md) worked without application edits. Native Short input and automatic exit forced real changes. [Firmware eligibility](../hardware/compatibility.md) remains deliberately narrow. [Upstream](../research/viewport-upstream.md) should address mixed SDK dependencies first.
* [GPD-01](../../examples/gpd-01/README.md) ran in standalone and mock RPC modes. Haptics, hold actions, physical duck button presses, cable loss and actual duckd integration are unverified. The final query confirmed idle.
* [Replay v1](../architecture/replay-format.md), [reports](../architecture/report-format.md) and [local queue](../architecture/hardware-runner.md) are prototypes. A concurrent lease unit test collided with a real job and failed closed. An isolated test lock fixed it. Local Nix checks passed on x86_64 Linux. Remote CI and aarch64 were not run. No publication or LittleRack deployment.

## Reproduce

```sh
nix flake check
nix develop -c make setup check build probe metrics viewport-comparison toolkit
nix develop
unset API73_APP
export DEVICE=/dev/ttyACM0
make device-check test-hardware
```

Use the detected port. The linked trial pages include commands, expected reviewed hashes and stop conditions. Host mutations print expected failing steps before the driver's verdict. Keep candidate snapshots separate from assertions. A passing run means timely matching output plus observed loader release, with no general claim of leak freedom, correct physical panel behavior or absence of transient regressions.

**Decision** · Continue as a standalone cross-language testing experiment. Hold a public release and UI framework. See [next steps](../../FINDINGS-AND-NEXT-STEPS.md).
