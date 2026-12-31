# Upstream candidates

The [compiled example](../../src/bin/scoped.rs) and [comparison](viewport-comparison.md) remain the minimal reproduction for [flipper-platform 0.3.0](https://github.com/opetany93/flipper-platform-rs/tree/2acd50d8cc6377865ef7ae5e01f17606c7a28440). Inspect with the commands below.

```sh
make viewport-comparison
cargo tree --locked --features scoped --target thumbv7em-none-eabihf -d
```

1. **Align bindings.** The tree contains sys 0.16 and 0.17. The outer manifest describes only the newer SDK. Update both upstream flipperzero dependencies together and build its examples plus our scoped example. This may break callers passing sys types across versions. Publish as a reviewed version change upstream. Require one sys version, matching symbols and hardware replays before dropping the private adapter.
2. **Expose bitmap mode.** In src/canvas.rs, draw_xbm checks stride and length, then invokes the raw function. There is no safe way to explicitly set opaque mode as in our private draw. Add a method inside the existing Canvas implementation as shown below. Preserve the existing draw default. Test a zero-filled bitmap over ink with transparency both on and off, an odd width, and a short buffer. This is an additive upstream API. No physical mismatch has been attributed to this yet.

```rust
pub fn set_bitmap_mode(&mut self, transparent: bool) {
    unsafe { sys::canvas_set_bitmap_mode(self.raw, transparent) }
}
```

3. **Document shared state.** Both scoped closures require Fn + Sync. Capturing a mutable counter in both fails borrowing checks. The example uses a nonblocking guard with a serialization assumption. An upstream scoped example could show ownership and teardown without changing bounds. Test contention and shutdown before recommending a particular mutex. Do not weaken Sync without establishing callback thread guarantees.

Prioritize dependency alignment. Keep cross-language snapshots, policy and hardware leases outside the viewport crate. No upstream changes or submissions.
