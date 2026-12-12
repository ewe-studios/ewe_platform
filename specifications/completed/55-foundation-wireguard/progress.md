# Spec 55 progress

_Newest first. One entry per change: date, issue, result._

- 2026-12-12: issue #1961 gates the native tests on `native-mesh`.
  - The clock, dataplane, join and mesh test files carry a file-level gate.
  - The config, relay, tunnel and WebRTC test files gate each native test,
    helper and import. The shared protocol tests stay active.
  - Issue #2094 fixes the completeness gate Clippy lint.
  - Checks on Linux: the feature powerset Clippy run passes all 20
    combinations. The feature powerset test run passes. The tests pass with and
    without `native-mesh`.

## Minimal native dependency profile

The minimal WireGuard build no longer pulls the native mesh dependencies.
Apple Silicon compiles the minimal and WebTransport profile combinations.
Twelve configuration tests, three key tests, and the native data-plane test pass.
[#2095](https://github.com/ewe-studios/ewe_platform/issues/2095) · [#331](https://github.com/ewe-studios/ewe_platform/issues/331)
