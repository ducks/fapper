# Measurements

The following static comparison covers the API 88.2 builds. See the [physical gate](../milestones/milestone-2.md) for measurements on API 73.0.

| Local ARM release package | File bytes | .text | .rodata | Stack request |
|---|---:|---:|---:|---:|
| Baseline | 24,248 | 10,306 | 1,771 | 4,096 |
| Instrumented | 25,844 | 10,738 | 2,043 | 4,096 |
| Navigation, private | 24,832 | 10,544 | 1,812 | 4,096 |
| Navigation, scoped | 25,596 | 10,746 | 1,876 | 4,096 |

Run `make fap metrics viewport-comparison`. The metrics package adds 1,596 file bytes, including 704 additional code and constant bytes. Sample arrays alone use 128 bytes on the app stack. Stack scans, tick reads, heap queries, concurrent screen streaming and logs perturb results. Use the same settings for every comparison.

## Collection procedure after initial validation

1. Confirm a baseline pass and record firmware and hash. With qFlipper place target/metrics.fap at an unused path under /ext/apps/Fapper. Close qFlipper. In a serial terminal at 115200 use the official [log command](https://github.com/flipperdevices/flipperzero-firmware/blob/1.5.1/applications/services/cli/cli_main_commands.c). Retain only Fapper-tagged records. CLI and RPC cannot share one CDC session.
2. Launch the metrics variant manually. Tap OK three times and Back. Stop log capture after teardown. Repeat cold and warm trials separately. Store Fapper records as artifacts/hardware/metrics.log. Run `python3 scripts/summarize.py artifacts/hardware/metrics.log`. The same tool accepts a completed runner CSV. It reports count, min, median and max and nearest-rank p95 for at least 20 samples.
3. Compare free heap before launch and after exit from a separate idle diagnostic session using the firmware's free command if available. Check the largest free block as well. The app cannot observe its own complete unload. Use a trace if available for loader peak and allocation failures. Missing data cannot be inferred from a low-water mark since boot.
4. Stop on a crash, stack warning, missing log or progressive resource loss. Save the firmware identity and minimal failure details separately. Never attribute unrelated system logs to Fapper.

## Interpretation

- early, ready and removed are free heap bytes at entry after loader allocation, after viewport registration and after removal/free/record close before runtime cleanup. app_stack and gui_stack are remaining high-water-mark bytes from furi_thread_get_stack_space before final logging and after the last draw respectively. GUI data reflects a shared thread across applications.
- init_ticks covers entry through viewport registration. teardown_ticks covers disable through GUI record close. Up to 16 draw_ticks samples measure render and XBM submission before Canvas commit. Up to 16 input_ticks samples cover the state update alone. Tick granularity can produce zero for quick work. Keep raw ticks unless the actual kernel tick frequency is confirmed.
- host_cycle_us covers multiple RPCs, file diagnostics, readiness polling and teardown. It cannot establish one-way transport latency. Measure round trips with timestamped ping pairs separately. To measure input-to-render, correlate event IDs and draw timestamps in the same clock domain. Measure switch-to-LCD latency independently with high-speed video and report frame uncertainty. None of these latencies has been verified.

## Physical observations · official 1.0.1

The instrumented API 73.0 file was 25,856 bytes. After `make api73`, use `make install API73_APP=metrics`, close the RPC client and open a serial console at 115200. Use `free`, then `loader open /ext/apps/Fapper/metrics-dedf88a5f74d9e0a.fap` for the tested digest, substituting the actual verified path if different. Check `loader info`, run `free`, then `log` at info level. Tap OK three times, hold OK for two seconds and release, tap an arrow, then Back. After the Fapper lines arrive, stop logging with Ctrl+C, verify idle via `loader info` and repeat `free`. The CLI and RPC need exclusive access at different times.

| Bytes | Before | Running | After |
|---|---:|---:|---:|
| CLI free heap | 139,744 | 125,176 | 139,792 |
| Largest block | 128,280 | 120,056 | 135,936 |
| System minimum since boot | 111,896 | 111,896 | 111,896 |

One instrumented session, total heap 186,064 bytes. Firmware samples at entry, viewport registration and removal were 124,936, 124,800 and 123,208 free bytes. The final sample precedes unload and includes the active log session. The CLI during-run difference of 14,568 bytes is a system snapshot delta. No app-specific peak or failure count was measured. The observed minimum stack space remaining was 2,652 bytes on the app thread and 852 on the shared GUI thread.

The [1 kHz tick source](https://github.com/flipperdevices/flipperzero-firmware/blob/fe424061c968c41131448697ea587533402dccae/targets/f7/inc/FreeRTOSConfig.h) gives millisecond resolution. Eight draw samples were 41, 37, 36, 36, 36, 36, 37 and 36 ticks (min 36, median 36, max 41). All six state-update samples and the single initialization and teardown intervals were zero ticks. These intervals were below clock resolution. Draw includes XBM submission, excludes panel commit and may include scheduling. The measured duration warrants caution about doing more work on the GUI thread.
