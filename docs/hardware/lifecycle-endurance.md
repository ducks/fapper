# Lifecycle endurance

| Trial | Completed | Result |
|---|---:|---|
| Initial serial open | Blocked | Operator ACL grant resolved the denial |
| Counter acceptance | 2 / 2 | Passed |
| Navigation acceptance | 2 / 2 | Passed |
| Counter endurance | 10 / 10 | Passed |
| Larger batches | 0 / 50, 0 / 100 | Not run in the physical gate |

The ten host cycle times in microseconds were 1609729, 1672883, 1681755, 1678143, 1661060, 1673922, 1674892, 1655850, 1674675 and 1673989. Min 1.610 s, median 1.674 s, max 1.682 s. All 40 frames matched. Immediately after RPC closed, the first independent CLI prompt timed out after four seconds. One reconnect succeeded without resetting the device. The launcher was idle. Before and after free heap was 139,768 bytes, with the largest block changing from 128,712 to 127,976 bytes. Neither a leak nor its absence follows from this short trial. Investigate RPC-to-CLI readiness before increasing the batch size.

After [operator acceptance](validation.md), run `make test-hardware`. Review both complete sequences and check post-exit idle memory. Only if stable, run `make benchmark-hardware CYCLES=10`, then separately 50 and 100 after reviewing each batch. This benchmark covers the counter. Use make test-hardware API73_APP=navigation for the separate two-screen replay. No automatic escalation of trial count.

Every cycle requires loader start, count 0, software OK through counts 1, 2 and 3 with exact screen checks, Back, loader idle and stream stop. The next cycle must again display zero. A failed command stops the batch. The runner writes host durations and status to artifacts/hardware/RUN.csv, the first cycle error to RUN-failure.txt and matching or final mismatched frames under artifacts/framebuffer/RUN. Preserve stderr for preflight failures or an outer timeout. A killed trial may have no final row. No automatic retry occurs. Capture external heap readings between runs and check stack diagnostics before longer batches. Loader availability alone cannot demonstrate resource recovery.
