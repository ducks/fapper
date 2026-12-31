# Physical validation findings

A Rust FAP built from the same counter and renderer as the desktop simulator executed on a Flipper Zero. On official firmware 1.0.1, two complete automated USB replays produced eight exact screen matches. The operator also exercised physical input and Back. See the [gate report](docs/milestones/milestone-2.md) for details and limits.

The first two failures mattered. A development shell cannot grant serial permissions, and the default API 88.2 package was incompatible with the device's 73.0 API. A separate pinned build let us test without flashing. Preserve both checks.

Keep the project focused on reproducible builds, replay, diagnostics and evidence. The [viewport comparison](docs/research/viewport-comparison.md) found mixed binding versions in the scoped alternative. A new UI framework is still unjustified. The [runner design](docs/architecture/hardware-runner.md) remains a proposal.
