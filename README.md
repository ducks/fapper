# Fapper

**Write once. FAP anywhere.**
Small screen. Big ideas.

Moist · ducks/fapper · MIT OR Apache-2.0

An independent Rust UI and testing experiment for Flipper Zero. Unaffiliated with Flipper Devices. Milestone 0 shares a counter, six-button input model and one-bit renderer between a desktop simulator and a native Flipper Application Package.

[Current findings](FINDINGS-AND-NEXT-STEPS.md) · [Milestone 0 findings](docs/FINDINGS-AND-NEXT-STEPS.md) · [Architecture](docs/architecture/overview.md) · [Hardware checklist](docs/milestones/milestone-0.md) · [Sources](docs/research/evidence.md)

## Hardware validation status

On official firmware 1.0.1, 14 automated USB cycles matched all 62 expected counter and navigation frames. After updating to 1.5.1, two counter cycles matched all eight expected frames. See [Milestone 2.1](docs/milestones/milestone-2.md) for measurements and the exact commands. Host CI needs no device.

For official 1.0.1 enter the Nix shell, run `make api73` and set `export API73_APP=counter` before hardware commands for the tested firmware. For official 1.5.1, run `unset API73_APP` to use the default API 88.2 counter.

| Command | Purpose |
|---|---|
| `make hil` | Compile the Linux hardware client without opening a device. |
| `make device-info`, `make device-check` | Read firmware, loader and storage information. Check requires F7 and the selected API. Set DEVICE to the desired tty or by-id link if multiple devices are present. |
| `make install`, `make launch` | Build, inspect and transfer the hash-named baseline with readback. Launch also starts it. Read the [deployment procedure](docs/hardware/deployment.md) first. |
| `make test-hardware` | Request two cycles of the selected app with software input and exact comparisons after manual acceptance. |
| `make benchmark-hardware CYCLES=10` | Time complete host-orchestrated cycles. Follow the [endurance gates](docs/hardware/lifecycle-endurance.md). |
| `make parity-demo` | Write synthetic PBM comparisons using the serial pseudoterminal test and a one-bit fault. |
| `make metrics` | Build target/metrics.fap for [manual log collection](docs/hardware/measurements.md). |
| `make navigation` | Launch the two-screen simulator. Accepts the same ARGS as make sim. |
| `make viewport-comparison` | Cross-build and inspect two navigation adapters. The scoped variant is compile-only. |

## Start on Linux

Use Nix with flakes enabled. The shell has been tested on x86_64 Linux. The aarch64 Linux definition is untested. The initial fetch requires network access to Nix inputs, caches, crates.io and raw.githubusercontent.com. In a Git checkout, make sure the flake and toolchain files are tracked.

```sh
nix develop
make setup
make check
make sim ARGS="--headless target/three.pbm OK OK OK BACK"
make sim
```

If flakes are disabled, enter with `nix --extra-experimental-features 'nix-command flakes' develop`. Outside Nix, use rustup with rust-toolchain.toml, a native C linker, SDL2 development libraries, GNU Make, GNU binutils, coreutils, Python 3.10+, curl and CA certificates. The pinned Rust runtime and bindings provide the SDK interface and linker script. The Makefile fetches the matching export table. No uFBT or firmware tree is needed.

The headless example prints `count=3 exited=true` and writes a binary PBM viewable with a Netpbm reader. The interactive window needs a graphical session. Enter or Space increments, Escape or Backspace exits, arrows map to directions and S writes snapshot.pbm. Direction presses have no counter action. Key repeats are ignored. The logical display is 128 × 64, scaled 6× in the window.

```text
FAPPER
----------------
HELLO, WORLD.

COUNT: 0

[OK] INCREMENT
```

## Commands

Run at the workspace root inside the shell. Commands use Cargo.lock. After setup, builds use cached inputs unless cleaned.

| Command | Effect |
|---|---|
| `make setup` | Fetch locked Rust dependencies and verify firmware 1.5.1 SDK symbols with SHA-256. |
| `make fmt` | Rewrite Rust formatting with rustfmt. |
| `make lint` | Check formatting and run host and ARM Clippy with warnings denied. |
| `make test` | Run state, replay, SDL dummy window, clipping and pixel tests. SDL2 library required, no display or device. |
| `make check` | Lint, test, package, reject damaged fixtures and run release ARM cargo check. |
| `make build` | Build the optimized host program at target/release/sim. |
| `make sim` | Run the desktop app. For CI pass `ARGS="--headless FILE.pbm [keys...]"` using zero or more uppercase UP DOWN LEFT RIGHT OK BACK arguments and an existing destination directory. |
| `make sdk` | Fetch if absent and check target/api_symbols.csv. |
| `make fap` | Link Thumb firmware package, verify manifest, entry, imports and relocations, print sizes and hash, then copy to target/fapper.fap. |
| `make probe` | Measure an alternate native Canvas callback under target/probe without replacing the shared build. |
| `make clean` | Remove target including SDK table, generated PBMs there and FAP. Fixtures under tests remain. |

The [packaging decision](docs/architecture/decisions/0003-packaging.md) explains why the ARM linker output already contains a FAP. See [physical validation](docs/hardware/validation.md) before installing. No cargo-fap command or public framework API exists here.
