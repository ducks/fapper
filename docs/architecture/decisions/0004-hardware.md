# 0004 · Keep hardware selection explicit

Provisional for M2. Reuse flipper-rpc and its official-schema messages. Host CI tests the serial protocol on a pseudoterminal. Only selected hardware targets open the real port. Stop on access errors, incompatible API, existing file conflicts, busy loader or mismatches. No automatic unlock, global stop, overwrite, forced recovery or firmware changes.

Retain the private adapter until compatible upstream bindings and a device comparison are available. Keep artifacts in native one-bit PBM. Revisit after the [physical acceptance script](../../hardware/validation.md).
