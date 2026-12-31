# Deployment candidate

Verified on official F7 1.0.1 with the matching API 73.0 build. Check [access](device-discovery.md) first. Use an unlocked device, mounted SD and idle launcher. Close competing clients. Select the correct port for your machine.

```sh
nix develop
make setup check api73 hil
export DEVICE=/dev/ttyACM0
export API73_APP=counter
make device-info
make device-check
make install
make launch
```

For firmware 1.0.1, API73_APP selects counter, navigation or metrics. The explicit 73.0 gate checks the firmware version, commit, target and API. Without that variable the default target remains F7 API 88.2. Never deploy an 88.2 artifact to 73.0. The build script recompiles the same sources using the 0.12 bindings, adapting C enum names, flags and record pointers. A local copy of the legacy crash macro uses c_char for the ARM pointer. The Cargo registry remains untouched. The SDK CSV is pinned to the [device firmware revision](https://github.com/flipperdevices/flipperzero-firmware/tree/fe424061c968c41131448697ea587533402dccae). The inspector uses its API version and export list. Keep the original manifest and API checks intact.

Run make api73 before deployment when using a 73.0 variant. Installation also builds the default FAP, and the runner inspects the selected image separately. The runner checks desktop lock and loader occupancy. In the reference firmware DesktopIsLocked returns OK when locked and generic ERROR when unlocked. It never requests unlock. It stats /ext/apps/Fapper and creates the directory if absent. The file name is the variant name, a dash and 16 hex digits of the package SHA-256 and .fap. Only an absent file is uploaded. Existing files must match the expected size and full bytes before launch. A different package gets a different path. A partial upload stops subsequent launches at that path. Review only that exact file manually. No files are deleted automatically.

StorageWrite opens with CREATE_ALWAYS and has no exclusive create flag. A concurrent writer could race the stat. Dedicated access is essential. Launch rechecks occupancy, starts the verified absolute path and checks the loader lock. That lock by itself cannot identify the foreground application. Stay hands-off during automated replay. A standalone stop command could close another app and is intentionally omitted. Use physical Back when the Fapper screen is visible.

The underlying serial timeout is 10 seconds. Response collection checks elapsed time between reads. GNU timeout bounds the runner after compilation at 35 seconds for info/check or 600 seconds for deployment and trials, with a two-second kill grace. A missing device, denied port, timeout, incompatible firmware or mismatch fails the target. On loss, stop, inspect the LCD, exit Fapper manually if still running, reconnect and repeat discovery. Never treat a missing completion row as success.
