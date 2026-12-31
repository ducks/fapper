# Lifecycle and deployment endurance

One F7 unit, official 1.5.1, API 88.2. Clean baseline aabc3314597d5594a46c16892aa5741d4f592854. The [24,248-byte counter](manifests/fapper.fap.json) rebuilt byte-identically and reproduced two complete cycles (816345 and 953585 µs, local CSV 1798742860156). The following separate batches used that baseline runner and artifact, with a new CLI sampling wrapper.

| Raw batch | Attempts / first-pass | Wall s | Cycle min / median / p95 / max ms | Free bytes before → after | Largest block before → after |
|---|---|---:|---|---|---|
| [10](evidence/1798742902227021996.json) | 10 / 10 | 11.493 | 740.611 / 1019.370 / — / 1052.874 | 135536 → 135536 | 127296 → 127056 |
| [50](evidence/1798742916138744642.json) | 50 / 50 | 52.699 | 781.279 / 1022.035 / 1066.613 / 1087.878 | 135440 → 135512 | 127056 → 125864 |
| [100](evidence/1798742972533792661.json) | 100 / 100 | 103.458 | 749.685 / 1020.578 / 1044.729 / 1090.898 | 135456 → 135496 | 125864 → 127392 |

160 completed, zero retries, failures, timeouts, incomplete cycles or recovery actions. All 640 comparison records exact. Every cycle checks loader availability, launches, confirms occupancy, streams counts 0–3 with three remote OK presses, sends Back, observes unlock and stops the stream. Readiness polls count as part of a cycle. Host time includes USB and writing diagnostics. Batch time also includes discovery, SD verification and idle CLI probes. p95 uses nearest rank for n ≥ 20. No per-cycle heap probe or navigation in these counter loops. Two separate positive navigation jobs each matched seven frames. This does not establish navigation endurance, failure rates on other units or stability over days. A longer batch on this one counter would add less evidence than a second device.

## Repeat on a dedicated, idle and unlocked unit

From nix develop, set DEVICE to the discovered CDC port. Do not run competing clients. Inspect the JSON, loader and heap between batches. Stop on any unexpected failure, lost transport or downward resource trend. Never force-stop an unknown foreground application.

```sh
unset API73_APP
export DEVICE=/dev/ttyACM0
make device-check test-hardware
make endurance CYCLES=10
make endurance CYCLES=50
make endurance CYCLES=100
python3 scripts/deploy_check.py bc8f52abf9dd9e64349bc080efd04920ea89073b72f0544f44049559a9ed6c09
```

A batch stats and verifies the hash-named file once, writing only if absent. The [distinct deployment trial](evidence/deploy-1798743605857411649.json) used the worker's test namespace, with one new upload and two existing-file verifications. Three full readbacks, no launches, 850670 / 708870 / 702780 µs including setup. A subsequent invocation will only verify existing bytes. This exercises idempotence, not flash wear. No artifacts were deleted from the SD card.
