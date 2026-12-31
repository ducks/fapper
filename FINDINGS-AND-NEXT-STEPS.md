# Continue the testing toolkit. Hold release.

On one Flipper Zero, the [M3 trial](docs/milestones/milestone-3.md) completed 160 consecutive batch cycles across three runs, detected ten hardware faults and exercised two upstream examples. The most useful result was a failed diagnostic. Firmware can resend an unchanged frame even when an application skips redraw. Exact comparisons caught the fault. Only comparison with the previous frame explained the missing transition.

The toolkit earns a separate experiment because the [same runner](docs/architecture/hardware-runner.md) reproduced native C scrolling, a timed Rust viewport and a two-way duck prompt. A language-independent test interface is justified. Retain Make and the local supervisor until installation, failure recovery and format semantics stabilize. Send binding alignment and explicit bitmap mode upstream when reviewed. There is no evidence to justify a new UI framework.

## Milestone 4 priorities

1. Test one maintained, non-example application with multiple screens and variable content. Add named region assertions only if a repeatable phase cannot be selected. Keep full-frame evidence.
2. Exercise disconnect, cancellation, stale-frame and application-identity races on a dedicated unit. Make evidence self-contained with immutable source provenance, independent review of package hashes and recovery gates. Broaden package inspection to common SDK outputs.
3. Run comparable resource trials across independent sessions. Establish justified alerts only after measuring noise. Test dynamic transitions, animation liveness and a sequenced GPD-01 message queue before real duckd integration.
4. Package a small language-independent CLI once a developer outside the project can reproduce both a pass and a useful failure. Verify remote CI separately. Keep the device away from untrusted pull requests.

A public release would currently promise too much. Physical evidence is limited to one device, two historical firmware points and a small corpus. No full hardware emulator, service deployment or universal memory budget is implied.
