# F7 constraints

## Silicon versus a running app

[Device specifications](https://docs.flipper.net/zero/development/hardware/tech-specs) list STM32WB55, 64 MHz Cortex-M4 application core and 32 MHz Cortex-M0+ radio core, shared 1 MiB flash and 256 KiB SRAM. Target Cortex-M4 Thumb hard float. A FAP resides on microSD and competes for live heap when loaded. Flash size is not the external app budget.

The [1.5.1 memory map](https://github.com/flipperdevices/flipperzero-firmware/blob/1.5.1/targets/f7/stm32wb55xx_flash.ld) gives RAM1 length 0x2fff8 and two 10 KiB RAM2 regions to the firmware link. Services, static data, thread stacks and radio use memory before launch. Free bytes and the largest contiguous block can vary independently. There is no established constant FAP allowance. Budget code and constants in RAM, aligned sections, temporary relocation data, possible trampolines, viewport/record allocations, runtime cleanup and stack simultaneously. Measure at load peak and steady state.

In furi/core/memmgr.c malloc routes to pvPortMalloc. memmgr_heap.c checks for ISR misuse and allocation failure and zeroes returned memory. Exhaustion can crash the system. The Rust allocator wrapper cannot promise graceful recovery. Keep application buffers bounded. The counter uses no Rust heap. The firmware viewport and runtime still allocate. Manifest default in Rust is 2,048 bytes. We request 4,096 bytes for the app thread, including a 1,024-byte frame. The separate [GUI service](https://github.com/flipperdevices/flipperzero-firmware/blob/1.5.1/applications/services/gui/application.fam) requests 2,048 bytes. Rendering temporaries consume GUI stack. Enlarging the app stack cannot fix a GUI overflow.

## Display and events

- 128 × 64 monochrome LCD, SPI. [u8g2 glue](https://github.com/flipperdevices/flipperzero-firmware/blob/1.5.1/lib/u8g2/u8g2_glue.c) selects ST756x and vertical top LSB. In normal orientation a native byte at 128 × floor(y/8) + x contains bit y mod 8. [Canvas](https://github.com/flipperdevices/flipperzero-firmware/blob/1.5.1/applications/services/gui/canvas.c) exposes font, primitive, glyph, XBM and raw buffer operations. XBM uses 16 horizontal bytes per row and bit x mod 8. A direct memcpy between these layouts scrambles pixels.
- [GUI](https://github.com/flipperdevices/flipperzero-firmware/blob/1.5.1/applications/services/gui/gui.c) requests drawing via a thread flag. Normal redraw locks, resets Canvas, draws the active layers, commits via u8g2_SendBuffer and unlocks. Multiple updates may coalesce. No fixed application FPS or input latency follows from this. Fullscreen uses the whole canvas. Direct draw acquisition interferes with the regular compositor.
- [Input service](https://github.com/flipperdevices/flipperzero-firmware/blob/1.5.1/applications/services/input/input.c) debounces Up, Down, Left, Right, OK and Back. Press starts the sequence. Long occurs at the second 150-tick timer count and Repeat on subsequent counts. Short can be published on release before Release in this implementation. Use only Press to avoid double counting and keep holds single-shot. Sequence IDs matter for future chord or repeat semantics.
- [ViewPort](https://github.com/flipperdevices/flipperzero-firmware/blob/1.5.1/applications/services/gui/view_port.c) invokes callbacks under a mutex. GUI drawing and input both hold the GUI lock. No blocking I/O, teardown, or reentrant viewport mutation inside callbacks. The app waits on flags. GUI removal takes the lock and clears the ongoing input reference before freeing. ViewDispatcher offers queues and an event loop for more complex apps. Interrupt handlers should signal work, leaving allocation and rendering to threads.

## Loading and API boundary

See [loader sources and packaging evidence](evidence.md). FBT adds .fapmeta and optional assets to ARM ELF. Rust supplies the same V1 packed metadata through manifest! and keeps it via the runtime linker script. Preload validates magic, manifest version, hardware target and API major. Minor comparison is commented out in application_manifest.c. Missing exports still break relocation. The loader maps allocatable sections, handles ordinary .rel or optimized .fast.rel data, resolves imports through the firmware API and starts a thread at the relocated entry. The runtime forwards optional arguments and waits for app threads before returning. The loader joins and releases application resources. App-owned service handles and callbacks need explicit cleanup first.

The [SDK CSV](https://github.com/flipperdevices/flipperzero-firmware/blob/1.5.1/targets/f7/api_symbols.csv) distinguishes public + functions/variables from excluded entries. flipperzero-sys 0.17.0 supplies all imports used here. Bindings alone cannot certify availability or ABI on another release. Check the actual import set on every build.

## Services beyond the slice

These names occur in the pinned SDK and binding sources. They are candidate integration points, untested in this project.

| Capability | Boundary and ownership |
|---|---|
| USB 2.0 full speed and serial | USB CDC callbacks and furi_hal_usb_set_config affect device-wide configuration. Preserve the existing console/RPC session where possible and restore configuration after use. Separate UART/LPUART access via furi_hal_serial_control_acquire, initialize, stop RX and release. Use bounded queues outside callbacks. |
| Bluetooth LE | Open the Bluetooth service. bt_profile_start and bt_profile_restore_default manage profile transitions. Verify pairing, contention with phone connectivity and disconnect behavior. |
| Storage | Open storage record, allocate File, storage_file_open with explicit access mode, check read/write lengths, close, free, drop record. Prefer per-app external data, handle absent SD and partial writes. |
| Vibration, LED and sound | notification_message queues firmware sequences. Prefer short bounded notifications. Direct speaker use needs furi_hal_speaker_acquire, start/stop and release. Restore any outstanding effects on exit. |
