# 0003 · Use the upstream Rust FAP contract

Accepted for firmware 1.5.1. [Source trail](../../research/evidence.md)

The runtime supplies entry, linker script and metadata. Stable Rust's bundled linker can emit the relocatable package directly. Follow the upstream template flags and verify the output against a checksum-pinned SDK export table before assigning its deployment filename. Standard relocations are accepted by this loader. Optional fast relocations would add host dependencies and require another inspection path. Revisit if loading proves costly. No C SDK checkout, custom firmware, SDK regeneration, nightly filename feature or device connection required.
