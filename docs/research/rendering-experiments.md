# Rendering experiments

## Results on x86_64 Linux

Run `nix develop -c make setup check build fap probe`. Release ARM, Rust 1.88.0, opt-level z, abort, one codegen unit, LTO. Both use the same viewport, state transitions, entry point, stack request and API. The probe replaces the draw callback with firmware font, snprintf, text and line operations and omits the packed frame. It isolates the native primitive path. It does not measure the cost of the full retained Widget module.

| Measured bytes unless noted | Shared XBM | Native Canvas probe |
|---|---:|---:|
| Complete relocatable package | 24,248 | 3,472 |
| .text | 10,306 | 906 |
| .rodata | 1,771 | 139 |
| .data and .bss | absent | absent |
| .fapmeta | 85 | 85 |
| API imports, count | 28 | 27 |
| Relocations, count | 273 | 49 |
| Extra app pixel storage | 1,024 | 0 |
| Manifest stack request | 4,096 | 4,096 |

The 11,032-byte difference in allocatable section payload includes rasterizer, font, formatting and all optimizer effects. The portable image needs 12,077 bytes for those sections before padding and 4,096 bytes requested for the app stack, with the frame inside that stack. This 16,173-byte subtotal excludes GUI stack, loader allocations, thread overhead, alignment, services and any runtime heap. File size includes relocations, symbol names and other data. Neither total measures peak RAM.

The shipped SHA-256 is `bc8f52abf9dd9e64349bc080efd04920ea89073b72f0544f44049559a9ed6c09`. An earlier build and a clean Nix rebuild matched byte for byte in this workspace. Probe SHA-256 is `4cd59ab4d270982feb6eeded0d13aca1ff8e80fe72b7047248ad8ade7d4a620c`. Cross-machine identity is untested.

## Alternatives

| Question | A. Native widgets | B. Owned framebuffer and direct display access | C. Portable pixels inside native ViewPort |
|---|---|---|---|
| Binary and RAM | Small native primitive baseline above. Real Widget stores an element array and models. String elements own FuriString objects. Total unknown. | Rasterizer and font costs likely similar to C, plus 1 KiB if staging. Borrowing the firmware buffer instead saves staging with a different ownership contract. No separate binary measured. | Measured above. No app heap required for rendering. Firmware allocates viewport resources. |
| Drawing and layout | Firmware handles fonts and common controls. Adapt layout and mutable text to its APIs. | Free positioning. Must implement page addressing, rotation and bounds and respect direct draw lifetime. | Fixed coordinates now. DrawTarget permits arbitrary primitives and later static layout. One XBM call still iterates pixels inside firmware. |
| Fidelity and ergonomics | Natural dialogs, tricky callback lifetimes. Host needs font and widget replicas for parity. | Exact simulated logical pixels. Exclusive screen access complicates input and overlays. | Shared state and rasterizer. Test all bits without copying firmware UI code. Panel and compositor remain outside simulation. |
| Compatibility and upkeep | Many firmware types and lifecycle contracts but native behavior. | Strongest dependence on native buffer layout, orientation and exclusive access. | Small exported API surface, regular redraw semantics. Track bindings and callback locking on firmware upgrades. |

**Choice.** C incorporates the packed drawing experiment from B. Owning a logical frame is practical. Owning the physical display is unnecessary. canvas_get_buffer is exported but returns borrowed storage. The normal compositor owns commits. Avoid writing into it outside a callback or copying incompatible horizontal bytes. If redraw cost or GUI stack is excessive, first try preparing the frame on the app thread with explicit synchronization, then compare native drawing. No timing or stack results yet.
