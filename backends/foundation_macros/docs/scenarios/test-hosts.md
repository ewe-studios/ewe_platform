# Run tests in native, WebAssembly, and browser hosts

Run these commands from the repository root.

```sh
cargo test --locked --profile uat -p foundation_macros --test foundation_macros_tests
```

```sh
cargo test --locked --profile uat -p foundation_core --features multi --test mod valtron_macro_tests
```

```sh
cargo test --locked --profile uat -p foundation_core --features multi --test mod timeout_guard_unwind
```

```sh
cargo test --locked --profile uat -p foundation_browser --features browser-tests --test smoke macro_drives_a_served_page
```

```sh
MISE_ENV=wasm mise run test:wasm-testbed:deno
```

```sh
MISE_ENV=wasm mise run test:wasm-bindgen:core
```

```sh
cargo test --locked --profile uat -p foundation_wasm --features wasi --test clock_injection
```

The following fixtures give the setup and assertions.

- [Compile a named WebAssembly entry point](../../tests/units/foundation_macros_wasm_entrypoint_tests.rs)
- [Run asynchronous and result-returning Valtron bodies](../../../foundation_core/tests/valtron/valtron_macro_tests.rs)
- [Check the timeout guard during unwinding](../../../foundation_core/tests/valtron/timeout_guard_unwind.rs)
- [Run a browser and test server together](../../../foundation_browser/tests/smoke.rs)
- [Run an injected-clock test with the serial test macro](../../../foundation_wasm/tests/clock_injection.rs)
- [Export and run a WebAssembly test](../../../foundation_core/integration/wasm_tests/src/lib.rs)

The browser scenario needs Chromium. The WebAssembly scenarios use the pinned host tools.

The platform test attribute creates an in-memory session for its remote modes.
[Issue 1289](https://github.com/ewe-studios/ewe_platform/issues/1289) tracks the missing backend connections.


## Check the logging outputs

The two logging writers use different hosts. Test each one in a separate process.
For a package outside the workspace, add a `uat` profile that inherits `dev`.

For the native probe, use a small binary with `foundation_core` and `tracing` dependencies.
Use this entry point.

```rust
#[foundation_core::wasm_logs(stdout, tracing = "info")]
fn main() {
    tracing::info!("feature-12 stdout marker");
}
```

Run `cargo run --profile uat` and check standard output for the marker.

For the Worker probe, make a `cdylib` library with the `js-wasmbindgen` and `std` Core features.
Add `tracing` and `wasm-bindgen` dependencies that match the repository lockfile.
Use this export.

```rust
#[foundation_core::wasm_logs(console, tracing = "info")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn emit_trace() {
    tracing::info!("feature-12 worker console marker");
}
```

Run `cargo build --profile uat --target wasm32-unknown-unknown`.
Run `wasm-bindgen --target web --out-dir generated --out-name probe` on the WebAssembly output.
Use this Worker entry point.

```js
import { initSync, emit_trace } from "./generated/probe.js";
import wasmModule from "./generated/probe_bg.wasm";

export default {
    fetch() {
        initSync({ module: wasmModule });
        emit_trace();
        return new Response("feature-12 worker response");
    },
};
```

Run `wrangler dev worker.mjs --local --ip 127.0.0.1` with a compatibility date.
Send a request to the local Worker.
Check for the response and the console marker in Wrangler output.
