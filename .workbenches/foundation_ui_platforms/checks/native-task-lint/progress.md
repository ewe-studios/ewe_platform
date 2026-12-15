# Native task lint

The combined native lint run reports 15 task diagnostics across four files.
[Issue #2202](https://github.com/ewe-studios/ewe_platform/issues/2202) records the same findings on macOS.
The desktop renderer findings remain in [issue #2192](https://github.com/ewe-studios/ewe_platform/issues/2192).

The task patch covers device cleanup, the simulator staging descriptor, and Rust to Swift framework staging.
It also formats the binding generator name consistently in the fixture documentation.
The strict check keeps its existing options.

## Verification

Strict Clippy passes on macOS with `tasks` and with `test-infrastructure,tasks`.
The native task regression checks pass 19 cases on macOS.
The checks use substituted commands for devices and do not open an application window.
