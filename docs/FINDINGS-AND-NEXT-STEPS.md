# Recommendation · proceed narrowly

**Go for a Rust testing and simulation toolkit. Defer a standalone framework.** A shared Rust app can produce deterministic host frames and link a native FAP with existing infrastructure. Native execution still requires a device trial.

## What the ecosystem covers

[Existing projects](research/ecosystem-audit.md) supply firmware services, Rust bindings, packaging, device runners, a scoped viewport, visual dialogs and desktop rendering. [FAP Studio and simulators](research/simulator-audit.md) make a generic simulator a weak differentiator. This sample left a smaller opportunity to connect a reproducible ARM package to the exact same Rust state transitions and pixels exercised by CI. The counter demonstrates that combination. Demand for a separate product is unproven.

## What changed the decision

- Reuse flipperzero-sys and flipperzero-rt 0.17.0, the firmware 1.5.1 SDK contract, embedded-graphics and host SDL2. Keep upstream packaging and consider contributing adapter improvements. [Scope decision](architecture/decisions/0001-scope.md)
- Use the [hybrid path](architecture/decisions/0002-frame.md) provisionally. Native Canvas measured 3,472 package bytes against 24,248 for the portable version. The shared version costs 11,032 additional bytes in code and constants. Exact host snapshots have a material cost on a shared heap. [Measurements](research/rendering-experiments.md)
- A 1,024-byte frame is manageable in the design, but peak loader memory, the 2 KiB GUI stack and XBM transfer time are the major unknowns. [Constraints](research/hardware-constraints.md)

## What was delivered

The [counter](../src/lib.rs), [device adapter](../src/bin/device.rs), [desktop runner](../src/bin/sim.rs), native comparison, locked Nix and Cargo environment, Make targets and CI workflow are in place. Six Rust tests, two negative package checks, Clippy, host and Thumb builds passed locally. Clean FAP builds matched. All 28 imports matched SDK exports. No physical launch, measured device performance, graphical desktop session or remote CI run is claimed.

The [next milestone](milestones/roadmap.md) starts with device validation and one navigation fixture. Stop or contribute upstream if that experiment cannot justify a separate integration. [Evidence register](research/evidence.md) · [Hardware checklist](milestones/milestone-0.md) · [Name risks](research/naming-audit.md)
