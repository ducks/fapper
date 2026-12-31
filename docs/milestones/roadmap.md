# Roadmap

## M1 · Validate the tradeoff

1. Run the [device checklist](milestone-0.md). Require successful loading, pixel parity, repeatable teardown and measured headroom on both stacks. Resolve any callback lock warnings or unexpected heap drift before expanding the app.
2. Add one small, bounded two-screen list/detail fixture with scroll, focus, Back, a delayed response and a disconnected state. Replay explicit ticks and input on the host. Keep transports fake. Compare packed and native costs again.
3. Try the same fixture with the scoped viewport wrapper. Decide whether to propose an upstream example, extend an existing adapter or retain a private integration. Seek feedback from Rust FAP developers on whether the replay and package checks solve repeated work.
4. Validate a supported manual upload and screen capture round trip. Automate only after verifying failure recovery. Compare clean builds on a second machine and keep the SDK version matrix explicit.

Advance to a reusable UI surface only if a second app shares the same needs and the device has measured margin. If the portable renderer is too costly, keep replay and artifact checks and pivot to native rendering. If a maintained project covers the workflow, contribute there and retire the duplicate layer.

## Later

Consider a project template, library extraction and cargo subcommands individually after stable usage patterns emerge. No designer, firmware fork, broad hardware support or package publication is scheduled.
