# M2.1 · Physical validation gate

**Physical execution confirmed.** On 2026-12-31 a Flipper Zero running official firmware 1.0.1 (fe424061, F7, API 73.0) ran the Rust counter. The operator reported reaching 4 and returning with Back. The first report did not establish which press caused the fourth increment. The launcher became idle again. Keep raw identity and USB transcripts local.

## Reconciliation

M1 was a roadmap with no completion report. The initial M2 attempt failed opening a 0660 serial node without a matching group or ACL. A temporary access grant resolved it. The next check rejected the existing API 88.2 build. Firmware was left unchanged.

The [matching SDK build](../hardware/deployment.md) uses the original state, renderer and device code with the API 73.0 Rust bindings. The original 24,248-byte API 88.2 binary passed static checks and was never sent. The compatible counter was 24,268 bytes with 29 imports and SHA-256 `f095507a9c7647a8b9a84bb45286d6d43d82bd28b3d67919f69ad88b604c40ce`. The runner checked every import, verified the uploaded file by reading it back, launched it and confirmed loader occupancy.

## Physical evidence

The versioned counter fixture passed twice over USB. Each cycle launched at zero, sent three software OK presses, checked every intermediate screen, sent Back and observed loader unlock. All eight horizontal frames matched the shared renderer at every one of 8,192 pixels. Complete host cycles took 1,581,556 and 1,667,607 microseconds including RPC, polling and writing diagnostics. These are not display timings.

## Reproduction

Use a dedicated unlocked test unit with microSD and no competing serial client. Select the port identified by [discovery](../hardware/device-discovery.md). The following commands are for official 1.0.1 only.

```sh
nix develop
make setup check api73 hil
export DEVICE=/dev/ttyACM0
export API73_APP=counter
make device-check
make launch
# Follow the physical input script, returning to the launcher with Back.
make test-hardware
make test-hardware API73_APP=navigation
make install API73_APP=metrics
```

See [validation](../hardware/validation.md), [measurements](../hardware/measurements.md), [trial ledger](../hardware/lifecycle-endurance.md) and [capability matrix](../hardware/capability-matrix.md). Each run writes its local CSV and PBMs under artifacts. The scoped adapter remains compile-only. Delayed response simulation, developer feedback, additional firmware coverage, true switch-to-panel latency and power remain outside this validation gate.

## Gate result

**Passed for the tested firmware and device.** The operator confirmed a final count of 4 on the second run after three taps, one hold and a directional press. Six press events including Back were recorded. The log counts events without naming keys. Back returned to idle. [Measured resource data](../hardware/measurements.md) covers this run.

Two further USB navigation cycles matched seven frames each across menu, directional focus, inline diagnostics, restored focus, detail, increment and return. Back from the menu released the loader. The first navigation invocation had a counter-only host binary and failed before launching. Rebuilding the existing client with navigation enabled resolved it. A subsequent ten-cycle counter batch matched another 40 frames. Across 14 automated cycles all 62 frames matched byte for byte, including direct checks against both committed PBM goldens for counts 0 and 3. The 10-cycle [recovery check](../hardware/lifecycle-endurance.md) required one new CLI connection. No physical replay cycle was retried.

The confirmed result concerns application execution, physical interaction, firmware screen output and controlled exit on one unit. RPC captures do not measure LCD persistence, contrast or switch-to-display latency. No firmware was changed. The larger endurance batches were not part of this gate.
