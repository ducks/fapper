# Two-screen viewport comparison

Run `make viewport-comparison` and `make navigation`. [Navigation](../../src/navigation.rs) holds screen, selection and inline status explicitly. Directions toggle Counter and Diagnostics. Diagnostics displays static display information inline so the experiment stays at two screens. OK opens or increments the counter. Back returns with count retained, then exits. Host traversal checks focus movement, restored pixels and state persistence. SDL dummy video also exercises navigation.

| Question | Private adapter | Scoped adapter |
|---|---|---|
| Lifecycle | [device.rs](../../src/bin/device.rs) manually opens, registers, waits, removes and frees. | [scoped.rs](../../src/bin/scoped.rs) uses scoped closure lifetimes and Drop. |
| State sharing | Exclusive callback context depends on GUI serialization. | Sync closure bounds require shared state. A nonblocking try_lock guards state and the frame, with contention treated as an invariant failure. |
| Fidelity | Explicit opaque bitmap mode then XBM. | Same pixels via checked draw_xbm. Inherits firmware bitmap state. The separate API 73.0 private build passed physical parity. The scoped build remains untested on hardware. |
| File / code plus constants | 24,832 / 12,356 bytes | 25,596 / 12,622 bytes |
| Imports / relocations | 28 / 289 | 27 / 305 |
| Testing | Same host model. Lifetime and thread assumptions require hardware. | Same model. Scoped cleanup reduces app-owned unsafe code but adds dependencies. |

[flipper-platform 0.3.0](https://github.com/opetany93/flipper-platform-rs/tree/2acd50d8cc6377865ef7ae5e01f17606c7a28440) supplies XBM already. Its Cargo.toml depends on flipperzero and sys 0.16 (API 87.1). The outer runtime is 0.17 (88.2). A passing export-name check cannot guarantee ABI equivalence across those versions. Keep this comparison compile-only. Prefer helping align the upstream dependency before considering a maintained wrapper. No device RAM or lifecycle comparison is available.
