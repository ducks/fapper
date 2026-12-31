# Capability matrix

The physical test used [official 1.0.1](https://github.com/flipperdevices/flipperzero-firmware/tree/fe424061c968c41131448697ea587533402dccae/applications/services/rpc). References below describe official firmware [1.5.1](https://github.com/flipperdevices/flipperzero-firmware/tree/9e810dc399e027e48ce07751df72168abbb19065/applications/services/rpc) and its [protobuf submodule](https://github.com/flipperdevices/flipperzero-protobuf/tree/1c84fa48919cbb71d1cc65236fc0ee36740e24c6). A supported handler in source does not establish support on the tested device.

| Capability | Evidence and command | Status on device |
|---|---|---|
| USB identity | lsusb, CDC sysfs and [ACL](device-discovery.md) | Supported, observed. ACL grant restored access. |
| Firmware and SD | rpc_system.c device_info and rpc_storage.c info on /ext via make device-info | Verified on 1.0.1 |
| File transfer | rpc_storage.c stat, mkdir, multipart write, read via make install | Verified on 1.0.1 |
| Launch | rpc_app.c app_start → loader_start and app_lock_status via make launch | Verified on 1.0.1 |
| Termination | Back via make test-hardware and wait for loader idle. AppExit requires a registered RPC callback in rpc_app.c. | Generic targeted exit unsupported by this app. Physical Back and software Back both observed. |
| Remote input | rpc_gui.c send_input_event marks the sequence as software. Press and Release are sufficient for this counter. | Verified on device and synthetic peer |
| Switches and LCD | [Operator script](validation.md) | Operator confirmed count 4 and Back |
| Screen capture | rpc_gui.c stream worker and gui.proto ScreenFrame via make test-hardware | Verified on physical counter frames |
| Application output | furi_log_print_format at teardown, firmware CLI log with a separate manual launch | Verified via CLI log on exit |
| Resource use | memmgr and thread APIs in make metrics | Instrumented heap, stack and tick samples recorded |
| Recovery | Nonzero error on denied access, RPC timeouts and process deadline. No forced close, reset or retry. | Permission failure and recovery after CLI prompt timeout verified. Live disconnect and app failure recovery unverified. |

No firmware change is proposed. The host uses [flipper-rpc 0.9.5](https://github.com/elijah629/flipper-rpc/tree/fbbee8c82a63b377727c5692c4c694ce4eac7ba6), including its SerialRpcTransport and generated messages. The firmware [runfap.py](https://github.com/flipperdevices/flipperzero-firmware/blob/1.5.1/scripts/runfap.py) uploads via CLI and issues loader close for the current application. Its close behavior conflicts with preserving unrelated applications. The runner instead rejects a busy loader. No new wire protocol or serial driver was written.
