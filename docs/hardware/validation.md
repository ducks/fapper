# Hardware acceptance script

Completed on official 1.0.1. See the [gate report](../milestones/milestone-2.md). To repeat, follow [deployment](deployment.md) through make launch. Record firmware, API, FAP hash, USB port, power conditions and timestamps. Confirm the initial screen before sending any key.

1. Operator reads FAPPER, HELLO, WORLD., COUNT: 0 and [OK] INCREMENT on the LCD. Record clipping or overlays.
2. Tap physical OK three times, checking 1, 2 and 3. Hold OK through repeat and expect 4. Test directions without a count change.
3. Tap physical Back once and confirm return to the launcher. Launch again and confirm zero. Exit before the automated test. Record explicit operator confirmation separately.
4. Run `make test-hardware` without touching the device. Two cycles must each show exact initial and successive frames, followed by loader unlock. Review every comparison.json. This is software input on a real device only when the USB runner completes.
5. Stop on the first failure. Preserve the error and inspect the device. If firmware access was denied or the trial did not finish, record blocked or incomplete.

After baseline success on official 1.0.1, run `make test-hardware API73_APP=navigation` after `make api73`. To inspect manually, run `make launch API73_APP=navigation`. Check Counter focus, Down, Diagnostics, OK toggling inline status, Up, OK opening Counter, OK increment, Back to menu, Back to exit. Compare captures with `make navigation ARGS="--headless target/menu.pbm"` and `make navigation ARGS="--headless target/detail.pbm OK OK"`. Do not deploy the mixed-SDK scoped probe. See the [original checklist](../milestones/milestone-0.md) for latency, power and repeated launch controls.
