# Spec 55 learnings

_What an agent learned that the next agent needs. Newest first._

- 2026-12-12 (issue #1961 — native tests need the feature gate):
  - **The feature powerset checks a crate with no features on.** One
    combination has `native-mesh` off, so every test target compiles without
    `foundation_wireguard::native`.
  - **A native test target needs a file-level gate.** Use
    `#![cfg(all(not(target_family = "wasm"), feature = "native-mesh"))]` for a
    test file whose tests all read the native module.
  - **A mixed test file needs a gate on each native test, helper and import.**
    A gate on the test alone leaves the import and the helper unused. Strict
    Clippy then fails with `unused_imports` or `dead_code`.
  - **The shared protocol tests stay active without the feature.** They cover
    relay framing, relay selection, the session ladder, tunnel encoding, the
    WebRTC offerer and signaling codec, and config parsing.
  - **A function item bound to `_name` triggers a Clippy lint.** Bind a type
    assertion to `_` instead of a named underscore variable. See issue #2094.

## Gate native dependencies at the feature boundary

The network interface and executor belong to the native mesh feature.
WebTransport enables Quick UDP Internet Connections (QUIC) on the network dependency when the mesh selects it.
The minimal configuration and key types have no native mesh dependency.
