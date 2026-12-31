# Compatibility ledger v1

[Versioned matrix](compatibility.json) uses package keys matching the files under manifests with the .fap.json suffix. [Package manifests](manifests) store target, API, SDK revision, export-table hash, imports, relocation count, stack request, package name/version, length and SHA-256. Join by digest with [hardware jobs](evidence/hardware.json), [endurance](endurance.md), [instrumentation](resource-recovery.md) and [M2 evidence](../milestones/milestone-2.md). The same physical unit was used throughout. Only official builds have physical evidence.

| Firmware / commit / SDK | Build + manifest + imports | Loaded and observed |
|---|---|---|
| 1.0.1 / fe424061 / F7 73.0 | 73-counter, 73-navigation, 73-metrics, bindings 0.12 | Historical USB input, capture, 14 cycles and 62 frames, real button report and instrumented run. No M3 protocol trials. |
| 1.5.1 / 9e810dc3 / F7 88.2 | fapper, nav, duck, negative, automatic, trial-automatic and trial-metrics, bindings 0.17 | Counter and menu, RPC screens and keys, GPD data exchange, deliberate failures, CLI metrics. Manual trial-metrics timed out. Final plain metrics only inspected. |
| Same 1.5.1 | gui (upstream Rust), view (C) | Three checked launches each, plus snapshot acquisition. Native short input only exercised on C. |
| API 87.1 internals under outer 88.2 | scoped adapter, mixed bindings | Compile comparison only. Excluded from the hardware matrix. |

Inspection is deliberately conservative. GNU readelf checks ARM relocatable ELF, hard float via flags or VFP attributes, Thumb entry, V1 manifest, pinned exports and supported ordinary relocation names. The generic profile accepts other names, entry symbols and stacks of 1024–8192 bytes. These are experiment bounds. It rejects some valid fast-relocation packages and cannot establish ABI signatures or safe behavior. The C example emits a local mapping-symbol warning documented in [integration notes](../research/third-party-applications.md). Static eligibility, SD readback, loader occupancy and verified pixels are separate observations. A loader unlock by itself is insufficient to prove clean application logic.

Use `python3 scripts/check_fap.py target/duck.fap target/api_symbols.csv --json` after make duck. Run make device-check separately. Default runner requires official 1.5.1, matching commit, target and API. API73_APP selects the historical path only. The new supervisor does not use that path. The old unit rejected API 88.2 during preflight. Nothing establishes that other releases, forks or SDK minors work. No firmware change was performed in M3.

Rebuilding make api73 reproduced historical counter and navigation hashes. The rebuilt metrics hash changed to c0e31a26 after device source edits. Only the prior dedf88a5 metrics package was tested on 1.0.1. Legacy bindings still emit compiler transmute warnings.
