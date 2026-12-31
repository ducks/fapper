# LittleRack runner design · not deployed

One trusted local service owns a dedicated Flipper and a serial ACL. A queue accepts reviewed source revisions, approved build recipes and named fixtures. Never give arbitrary CI jobs a serial descriptor, RPC passthrough or an arbitrary binary upload route. A native FAP can access device services. Use a test-only SD card with no user data. Build in isolation, verify provenance, artifact digest, import list, target and reviewed firmware matrix before scheduling.

1. Inventory USB identity, expected board and firmware, SD capacity and capabilities with separate source-supported and physically verified flags. Require a unique stable port. Take an exclusive lease by serial with expiry, heartbeat, owner and generation.
2. Preflight an idle, unlocked launcher and expected resources. Refuse competing clients. Create an isolated run directory. Only trusted jobs may install a content-addressed package after stat and full readback checks.
3. Keep the lease through launch, exact screen readiness, bounded inputs, frame capture, timing, Back and resource recovery. Reset application state by verified exit and relaunch. No reset or reflash policy. Serialize all cycles on the device.
4. Persist per-step outcomes, tool and firmware identifiers, fixture version, timings, raw app frames, differences and minimal redacted logs. Restrict captures to the test app. Do not publish private device identifiers or desktop imagery.
5. On lease loss, unexpected foreground app, disconnect, timeout or resource drift, stop dispatch and quarantine the device. Expiry never authorizes a second writer. An operator confirms the launcher, closes the known test app, checks storage and restores a clean baseline before a new lease.

The M2 binary is a foreground client with a serial handle, fixed operations and an outer deadline. It implements no queue, trusted-build verification, durable lease, automated recovery or remote endpoint.
