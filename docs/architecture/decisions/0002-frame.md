# 0002 · Share pixels and borrow the display

Provisional. [Comparison](../../research/rendering-experiments.md)

Use a packed XBM DrawTarget and ordinary Furi ViewPort. State transitions survive coalesced updates. No direct display lock or firmware font replica is required. Accept the measured 11,032 extra section bytes provisionally. Native screens remain attractive when memory is tight. Reopen after measuring loader margin, GUI stack and event-to-display delay.
