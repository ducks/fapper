# M0 · Foundations and feasibility

## Verified locally

- [Source audit](../research/ecosystem-audit.md), [simulators](../research/simulator-audit.md), [naming](../research/naming-audit.md) and [constraints](../research/hardware-constraints.md) complete for the sampled revisions.
- Rust 1.88.0, x86_64 Linux Nix shell. Formatting, host and device Clippy, Thumb release check, host release build and both FAP links passed. Six Rust tests passed. Snapshot fixtures are binary PBM at counts zero and three. The zero frame was also inspected visually at integer scale.
- 1,000 fresh counter runs check direction no-ops, counts one through three, exit and ignored input after exit. These exercise state lifetime only. Other tests cover saturation, pixel order and clipping, SDL key repeat suppression, replay stdout and saved bytes. The CLI test removes both display variables.
- Static package validation checks ELF32 little-endian ARM hard float ET_REL, Thumb _start, V1 85-byte F7 manifest, name, version, stack request, relocation types and imports. Deliberately corrupting magic and an import triggers rejection. The checker targets these two builds. It does not implement the firmware loader or verify runtime symbol signatures.
- [Binary report](../research/rendering-experiments.md) records measured sizes and digests. The workflow in .github/workflows/check.yml is configured for CI. No remote run was made.

To reproduce the byte comparison in the development shell, keep the first package outside target. The second setup downloads the SDK table again.

```sh
make setup check build fap probe
first=$(mktemp)
cp target/fapper.fap "$first"
make clean setup fap
cmp "$first" target/fapper.fap
sha256sum target/fapper.fap
```

Review snapshot changes visually before replacing fixtures. Generate independent candidates with `make sim ARGS="--headless target/zero.pbm"` and `make sim ARGS="--headless target/three.pbm OK OK OK"`. Compare them using cmp against tests/zero.pbm and tests/three.pbm.

## Hardware validation · all unchecked

Use a Flipper Zero with official 1.5.1, microSD, data cable and qFlipper file manager. Preserve other apps and user data. Record device revision, firmware API, tool versions, FAP hash, SD card, power mode, background services and logs for each run. Stop on crashes or low-stack warnings.

- [ ] Cold boot. Record idle free heap and largest free block. Copy target/fapper.fap to /ext/apps/Tools/fapper.fap on SD, creating Tools if needed. Avoid overwriting an existing app. Open Apps → Tools → Fapper. Record compatibility prompts, missing imports or crashes before testing input.
- [ ] Compare unlocked fullscreen display with tests/zero.pbm. Capture an RPC screen, normalize orientation, convert vertical bits to P4 and compare all 8,192 pixels. Check edge clipping, text, separator, polarity and bit order.
- [ ] Tap OK three times. Compare with tests/three.pbm. Hold OK through repeat and expect one additional count. Try all arrows, rapid alternating keys and a transition from 9 to 10. Back must return to launcher. Relaunch must start at zero.
- [ ] Repeat launch, redraw and Back at least 50 times. Include Back during fast input. Check stale callbacks, stuck keys, loss of launcher redraw, heap drift and thread leaks. Compare with identical idle intervals.
- [ ] Using firmware diagnostics or a separate instrumented build, sample memmgr_get_free_heap, memmgr_heap_get_max_free_block and memmgr_get_minimum_free_heap before launch, during loading if traceable, after first draw, after bursts and after exit. A system-wide minimum since boot cannot by itself identify app peak. Record any unobservable phases.
- [ ] Record furi_thread_get_stack_space for both app and GUI threads under worst exercised rendering. Log outside callbacks. Check runtime cleanup as well as drawing. Distinguish instrumentation overhead and actual release results. Save firmware logs for warnings or memory failures.
- [ ] Compare the native probe by copying target/probe/thumbv7em-none-eabihf/release/counter as a separate .fap after make probe. Run one version at a time. Record 30 tap-to-visible-change intervals per variant with high-speed video, camera rate, median, maximum and frame uncertainty. Separate callback duration from display latency if tracing.
- [ ] For power, use the same measured supply, charge state, backlight and radio settings. Log idle and repeated interaction for equal timed intervals with an external meter. Document charging effects. No power or performance estimate follows from binary size.
- [ ] Remove only test files and confirm normal launcher, USB and storage operation. Retain raw measurements with hashes. Do not claim support for any additional firmware until separately tested.
