# Resource observations on official 1.5.1

[Idle CLI probes](endurance.md) bound the endurance experiment. Free heap finished within 72 bytes of each starting value. Largest block fell 1192 bytes during the 50-cycle batch and recovered by 1528 during the 100-cycle batch. The global minimum heap was 107168 at both ends of the 100-cycle batch. These readings cannot rule out a small leak, transient pressure or fragmentation. The minimum is cumulative across unrelated firmware work.

The [manual attempt](evidence/m3metrics.log) opened the metrics FAP and measured heap, then reached its 300-second log deadline without observed teardown. After confirming the Fapper foreground name, software Back restored idle. No new human button result is claimed. Five separate trials used the firmware CLI's input send command (three OK, one Back, press/release) and a delayed logger. [Trial 1](evidence/m3auto.log), [2](evidence/m3auto2.log), [3](evidence/m3auto3.log), [4](evidence/m3auto4.log), [5](evidence/m3auto5.log).

| Observation | n | Minimum | Median | Maximum | p95 |
|---|---:|---:|---:|---:|---:|
| Free heap at entry, B | 5 | 120248 | 120272 | 120408 | — |
| Free heap after setup, B | 5 | 120112 | 120136 | 120272 | — |
| Free heap after removal and log delay, B | 5 | 120488 | 120512 | 120632 | — |
| App stack margin, B | 5 | 2644 | 2644 | 2644 | — |
| GUI stack margin, B | 5 | 756 | 756 | 844 | — |
| Setup and teardown ticks, each | 5 | 0 | 0 | 0 | — |
| Render plus XBM ticks | 20 | 37 | 37 | 48 | 37 |
| Input update ticks | 20 | 0 | 0 | 0 | 0 |
| [Idle loader query round trip, µs](evidence/m3rpc.txt) | 30 | 1953 | 2203 | 2821 | 2813 |

One tick is 1 ms on this build. Zero means no tick boundary observed. App setup excludes loading, teardown excludes final unload. Timing the GUI callback excludes panel refresh. Neither input-to-render nor physical display latency was observed. The loader query times a single busy() call, including host scheduling and transport. GUI stack is a shared thread high-water observation. It can reflect previous workloads.

The CLI idle-to-running delta was 14712–14808 B. The 136 B entry-to-ready change occurred after loading. Neither is a per-allocation trace. Immediately after exit, CLI free heap was 400–472 B below the starting sample. Subsequent pre-launch readings recovered near baseline. CLI mode changes and logging allocations complicate attribution. No global heap tracking or failure injection. The automatic build adds 1612 file bytes over baseline, two 16-entry u32 arrays, stack scans and tick reads. A 1200 ms delay after the timed teardown lets the same serial port switch to log mode. Logs and CLI affect heap. No latency or memory gates are justified from five runs. Track trends and artifact size per build first.

```sh
export DEVICE=/dev/ttyACM0
make automatic-log
mkdir -p artifacts/hardware
for n in 1 2 3 4 5; do python3 scripts/measure.py --automatic > "artifacts/hardware/sample-$n.log" || break; done
python3 scripts/summarize.py artifacts/hardware/sample-*.log
timeout 35 target/debug/hil latency
```

After adding the bounded negative control to the device source, the two instrumented builds linked to new hashes. The five trials above refer to trial-automatic, with the manual attempt on trial-metrics. A separate [final-build check](evidence/current-auto.log) on fd2e6a62 produced four draws at 39/37/37/37 ticks, four zero-tick updates, 2644/756 B stack margins and a successful idle recheck. Do not pool these samples across builds.
