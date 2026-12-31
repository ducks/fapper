# Black-box integrations

![ViewHolder](../hardware/evidence/text.png) ![Rust GUI](../hardware/evidence/hello.png)

Both are upstream examples with deliberately small scope. They use native firmware drawing, no Fapper library or instrumentation. Their initial snapshots were captured on the device, visually reviewed and frozen before separate replays. This establishes repeatability on one firmware. It cannot show that the original pixels were correct by design.

| Application | Reviewed behavior | Integration | Observed |
|---|---|---|---|
| [Example ViewHolder](https://github.com/flipperdevices/flipperzero-firmware/blob/9e810dc399e027e48ce07751df72168abbb19065/applications/examples/example_view_holder/example_view_holder.c), [GPL v3](https://github.com/flipperdevices/flipperzero-firmware/blob/9e810dc399e027e48ce07751df72168abbb19065/LICENSE) | Allocates a text box, waits on an event flag, removes view on Back and frees resources. No data files or radio. | [19-line fixture](../../fixtures/third-party/view.json), two goldens, zero upstream source edits. SDK build adapter for standard relocations. | One candidate then 3/3 passes, six exact checks, Down and Back succeeded each time. Acquisition 0.931 s. |
| [Rust GUI](https://github.com/dcoles/flipperzero-rs/blob/43bad989df686b57e2c0e216a22d51329bd0d906/crates/flipperzero/examples/gui.rs), [MIT](https://github.com/dcoles/flipperzero-rs/blob/43bad989df686b57e2c0e216a22d51329bd0d906/LICENSE) | Native raw viewport writes a greeting then sleeps one second and removes itself. No input callback. | [15-line fixture](../../fixtures/third-party/gui.json), one golden, no upstream source edits. Locked upstream workspace separately. | One candidate then 3/3 passes and three exact checks before automatic exit. Input inapplicable. |

[Raw job records](../hardware/evidence/hardware.json) include timing and assertion hashes. The first capture through the second checked run of each example spanned about 15 seconds for the pair including inspection, with the build complete. No independent authoring stopwatch was recorded. Timed rebuilds with cached dependencies took 2.859 s C and 8.397 s Rust. The hard part was obtaining a reviewable package, not writing the fixture. The original Rust workspace lacked a usable lock and latest uuid required newer Rust. The supplied lock selects uuid 1.26.1. The C app needs Press, Short, Release because [TextBox](https://github.com/flipperdevices/flipperzero-firmware/blob/9e810dc399e027e48ce07751df72168abbb19065/applications/services/gui/modules/text_box.c) consumes Short or Repeat. Sending only the original Press and Release would miss scrolling. The timed Rust app rules out requiring Back in every teardown.

## Rebuild from reviewed source

Use the project shell and git, unzip, GNU Arm Embedded GCC 15.3.0 with newlib and binutils 2.46 on PATH for the optional C integration. These cross tools are separate from the host CI shell. Run once in a fresh target/external directory. Inspect source and package digests before selecting hardware. No upstream binaries are needed.

```sh
make setup hil
mkdir -p target/external
git clone --no-checkout https://github.com/dcoles/flipperzero-rs target/external/rust
git -C target/external/rust checkout --detach 43bad989df686b57e2c0e216a22d51329bd0d906
cp -r target/external/rust/crates target/external/rs
cp fixtures/third-party/gui.lock target/external/rs/Cargo.lock
cargo build --manifest-path target/external/rs/Cargo.toml --locked --release --target thumbv7em-none-eabihf -p flipperzero --example gui
cp target/external/rs/target/thumbv7em-none-eabihf/release/examples/gui target/gui.fap
git clone --no-checkout https://github.com/flipperdevices/flipperzero-firmware target/external/fw
git -C target/external/fw checkout --detach 9e810dc399e027e48ce07751df72168abbb19065
curl -fsSL https://update.flipperzero.one/builds/firmware/1.5.1/flipper-z-f7-sdk-1.5.1.zip -o target/external/sdk.zip
echo 'dfde39df32ba8a9789b26afc1d702579ad8399a1c285770637cfe3287b2e2ffe  target/external/sdk.zip' | sha256sum -c -
unzip -q target/external/sdk.zip -d target/external/sdk
python3 scripts/viewholder.py target/external/sdk target/external/fw
python3 scripts/check_fap.py target/view.fap target/api_symbols.csv --json
python3 scripts/check_fap.py target/gui.fap target/api_symbols.csv --json
export DEVICE=/dev/ttyACM0
python3 scripts/replay.py --backend hardware fixtures/third-party/gui.json fixtures/third-party/view.json --approve c9de59427754e41ffaca608db1cab92722df8456793c5660400debc4ec224afa --approve 01e10558a89b1428574a1c51b9e8b6e8e52f2acb84f0309b0d4a17328b6578a9
```

[ViewHolder build](../../scripts/viewholder.py) reads the pinned SDK compiler flags, links the reviewed entry with the official script and adds a V1 F7 manifest requesting 4096 bytes. This is an example-specific packaging recipe. GNU readelf warns about local mapping symbol $d at 0xd4 beyond the mergeable .rodata size 0x6a. Observed external relocations use ordinary ABS32 entries and both loading and behavior succeeded. Investigate the warning before generalizing this route. Do not redistribute the example binaries under Fapper's license. Third-party snapshots document the respective upstream examples.

Unknown start screens, time-varying menus, nonhorizontal modes, fast relocations, apps touching user data and persistent background services remain poor candidates. Require a separate safety review and a deterministic exit strategy.
