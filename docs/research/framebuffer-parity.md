# Framebuffer parity experiment

**Physical counter parity passed.** Two USB trials on official 1.0.1 produced eight exact matches at counts 0 through 3. The [screen protocol](https://github.com/flipperdevices/flipperzero-protobuf/blob/1c84fa48919cbb71d1cc65236fc0ee36740e24c6/gui.proto) carries orientation and bytes. The [firmware callback](https://github.com/flipperdevices/flipperzero-firmware/blob/1.5.1/applications/services/rpc/rpc_gui.c) copies the GUI buffer to an asynchronous worker. Frame delivery can coalesce. The worker and its memory footprint affect benchmarking.

Normalize only horizontal 1,024-byte captures. For x in 0..127 and y in 0..63, get bit y mod 8 of byte 128 × floor(y/8) + x. Store the bit at x mod 8 in row-major byte 16y + floor(x/8). Reverse each byte for binary PBM P4, where the high bit is leftmost, top row comes first and 1 is black. The SDL palette and scaling never enter this comparison. Other orientations or lengths fail closed.

Run `make parity-demo` without hardware. A Linux pseudoterminal pairs two flipper-rpc serial transports. A test peer responds to launch, loader queries, software inputs and streaming messages. It independently packs host pixels into vertical pages and interleaves unsolicited frames with replies. The real runner normalizes the result. This peer does not implement storage or execute ARM code.

| Synthetic input | Result |
|---|---|
| Counter 0, 1, 2 and 3 | 0 differing pixels out of 8,192 each |
| Initial frame with one deliberate flipped bit | Exactly 1 differing pixel and comparison failure |
| Asymmetric page boundary and corner byte pattern | Expected locations verified |

[Count three](../../artifacts/framebuffer/synthetic-pty/count-3/comparison.json) · [One-bit control](../../artifacts/framebuffer/synthetic-one-bit/comparison.json). Each directory has expected.pbm, actual.pbm, difference.pbm and comparison.json. PBM preserves one-bit values directly. Synthetic captures are explicitly labelled.

The USB path starts a stream after launch, clears stale frames before input, checks loader occupancy and awaits exact expected pixels within a bounded polling window. Earlier frames can belong to the preceding transition. Final mismatch retains the last frame and XOR with no masks or tolerance. A complete absence of frames is a timeout, never a match. Keep overlays visible. Inspect page-wide shifts for encoding, whole-row movement for orientation, glyph-only differences for native fonts, isolated status regions for overlays, and stale counts for timing. The shared portable renderer uses identical glyphs. The stream verifies logical pixels. Native firmware fonts and actual LCD contrast need separate evaluation.
