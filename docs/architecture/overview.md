# Architecture

One package, two entry points and a no_std library. No framework trait has earned a stable contract.

```text
SDL keydown / replay ─┐
                      ├─ Button → Counter::press → count, exited
Furi InputTypePress ──┘                  │
                                  Counter::render
                                         ↓
                                  1,024-byte Frame
                                ↙        ↓         ↘
                          SDL at 6×   PBM P4    canvas_draw_xbm
```

A press updates explicit state immediately. OK saturates at u32::MAX. Back is terminal. Directions are mapped and inert. A frame is cleared before rendering. The portable renderer uses FONT_6X10, an integer line, and a fixed ten-digit decimal field. The binary PBM writer reverses bits per byte. Tests compare committed fixtures, including the frame after three OKs. Headless exit retains the last state for inspection.

## Ownership

The app thread opens the GUI record, allocates a fullscreen viewport and places Context on its stack. It lends a raw pointer until synchronous removal. Firmware serializes input and draw while holding the GUI lock. Only those callbacks access the context during that period. Input sends a redraw or exit flag to the waiting owner after processing the press. A flag is a notification rather than an event count. The owner requests redraw or disables, removes and frees the viewport before returning and dropping the record. The native size probe shares this lifecycle.

Review this unsafe boundary against the pinned [GUI lock and removal code](../research/hardware-constraints.md) whenever firmware changes. Do not extend a Canvas borrow beyond draw, call a blocking service there or start reading the same state from another thread. Moving effects into this design requires a queue, owned messages and explicit backpressure. A worker must finish before unload.

## API exploration

| Question | Current position and reason to revisit |
|---|---|
| Immediate or retained | Retain domain state and redraw immediately from it. No persistent widget tree. Retain selection, scroll or edit state explicitly once required. |
| Dispatch and borrowing | Concrete methods and a concrete Frame keep stack ownership clear. Generic DrawTarget enables reuse but may duplicate monomorphized code. Trait objects would need an object-safe surface for iterator methods. Introduce neither an app trait nor lifetime-heavy scene graph until a second client demonstrates a need. |
| Layout and allocation | Static bounds, no Rust heap. For variable data prefer a borrowed slice and a visible range. Measure before adding owned collections or dynamic text shaping. |
| Event propagation and focus | Single recipient today. For a list, try an explicit focus index, deliver to focused control first, bubble unconsumed Back to navigation, exit at root. Keep long and repeat opt-in. |
| Timing | No clock in render. Add injected monotonic ticks only for animated states. Define missed-frame handling and replay exact tick values. |
| Errors | Infallible pixel writes clip out-of-range points. The decimal conversion produces ASCII by construction. Host I/O returns errors, wait errors trigger cleanup. Firmware panics and allocation failure can crash. Model recoverable transport errors as state. |
| Host boundary | SDL and std stay outside the library and ARM dependency graph. Device-only sys and runtime never need desktop stubs. |

## Future applications as design checks

| Scenario | Shared pressure | Application-specific responsibility |
|---|---|---|
| Duckd / GPD-01 | Tick replay, small animations, paged text, disconnect state | Host debugging protocol and duck expressions |
| Hatchery Mobile | Focus, bounded lists, loading and offline errors | NFC asset lookup, local cache and reconciliation |
| LittleRack Remote | Selection, status updates, confirmation and timeout | Host authentication, authorization, operation policy and audit |
| Freenet Pocket | Asynchronous replies, pagination and reconnect | Companion protocol, decentralized data and trust model |

These scenarios suggest a common event boundary and bounded presentation. They do not yet imply a shared network stack, persistent database or transport. None is implemented.
