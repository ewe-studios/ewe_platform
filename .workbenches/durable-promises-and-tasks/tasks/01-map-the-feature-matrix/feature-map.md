# foundation_core feature map

## Sources

Read the crate Cargo manifest and the continuous integration (CI) policy in `ci/packages.toml`.
The runner is now `foundation_ci`. See `backends/foundation_ci/src/config.rs` for feature grouping.

## Inventory

| Feature | Enables |
| --- | --- |
| `alloc` | `futures-core/alloc` |
| `debug_block` | None |
| `debug_trace` | `standard`, `log_debug` |
| `default` | `standard`, `std`, `alloc`, `valtron` |
| `futures-core` | `dep:futures-core` |
| `js-foundation-wasm` | `dep:foundation_wasm`, `foundation_wasm/web`, `foundation_nostd/js-event-loop`, `foundation_compact/host-abi`, `foundation_context/host-abi`, `valtron` |
| `js-wasmbindgen` | `dep:wasm-bindgen`, `dep:web-sys`, `dep:js-sys`, `dep:wasm-bindgen-futures`, `foundation_nostd/js-event-loop`, `foundation_compact/wasm-bindgen`, `foundation_context/wasm-bindgen`, `valtron` |
| `log_debug` | None |
| `log_errors` | None |
| `log_info` | None |
| `log_warnings` | None |
| `multi` | `std`, `alloc`, `valtron` |
| `standard` | `log_info`, `log_errors`, `log_warnings` |
| `std` | `futures-core/std`, `foundation_nostd/std`, `foundation_compact/std`, `dep:futures-lite` |
| `test-clock` | `std`, `valtron` |
| `testing` | `test-clock`, `alloc` |
| `trace_block` | None |
| `valtron` | `std` |
| `vfs-testkit` | `std`, `test-clock`, `valtron` |

| Platform | Feature sets with default features disabled |
| --- | --- |
| Linux | `alloc,debug_block,debug_trace,default,futures-core,js-wasmbindgen,log_debug,log_errors,log_info,log_warnings,standard,std,test-clock,testing,trace_block,valtron,vfs-testkit`, `multi`, `js-foundation-wasm` |
| macOS | `alloc,debug_block,debug_trace,default,futures-core,js-wasmbindgen,log_debug,log_errors,log_info,log_warnings,standard,std,test-clock,testing,trace_block,valtron,vfs-testkit`, `multi`, `js-foundation-wasm` |
| Windows | Known bug on Windows: #522: timing tests fail on the slower runner (waits return early or late). Remove this opt-out when the issue is fixed. |

WebAssembly compiler checks:

- `--no-default-features --features std`
- `--no-default-features --features std,multi`
- `--no-default-features --features std,js-foundation-wasm`
- `--no-default-features --features std,js-wasmbindgen`
- `--no-default-features` must fail with ``foundation_core needs the `std` feature``.

## Test commands

Use configured Cargo storage in the assigned checkout.

| Machine | Command |
| --- | --- |
| Dark Tower Linux | `cargo run --locked --profile uat -p foundation_ci -- run foundation_core` |
| Mac | `cargo run --locked --profile uat -p foundation_ci -- run foundation_core --step test` |
| Dark Tower Windows | The native tests have an existing exclusion. See issue #522. |
| Dark Tower Linux, WebAssembly | `cargo run --locked --profile uat -p foundation_ci -- run foundation_core --step wasm` |

Use `cargo run --locked --profile uat -p foundation_ci -- plan --packages foundation_core` to inspect the job matrix.

The single-thread simulation tests require a run without `multi`.
The two JavaScript backends are mutually exclusive.
A WebAssembly compiler check does not count as a native test.
The default `valtron` feature enables the task engine.
The `std` feature permits use of the runtime-neutral durable core without `valtron`.

## Evidence

This task inspects the configuration and runner source. It does not run builds or platform tests.
