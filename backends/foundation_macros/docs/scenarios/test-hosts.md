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

## Register and export test bodies

Use `#[valtron]` for a native entry point. It starts the pool and keeps it active until the function returns.
Use only `#[valtron_test]` for a test that needs a pool. The wrapper registers the test.
The [native tests](../../../foundation_core/tests/valtron/valtron_macro_tests.rs) show context, seed, and thread options.

Use `#[wasm_test]` to register a WebAssembly case. The original function stays callable.
The macro also writes a host entry point named `__fwt_<name>`. The manifest lists its name and flags.
The [testbed module](../../../foundation_testbed/integration/module/src/lib.rs) has runnable passing, failing, and skipped cases.
The testbed calls the export to run each case. Use the Deno command above to run it.

Use `#[valtron_wasm_test]` when the case also needs the Valtron pool.
The [WebAssembly runtime cases](../../../foundation_core/integration/wasm_tests/src/lib.rs) check that the pool is active.
Use `#[valtron_bindgen]` for a test that uses the WebAssembly Bindgen harness.
The [asynchronous cases](../../../foundation_core/tests/valtron/async_first_api.rs) run with the Bindgen command above.

## Select a platform test host

`#[platform_test]` gives the test body an in-memory `session`.
The default case needs no Docker daemon or browser.
The selected host also gives the test body a handle.

| Attribute | Host handle | Test dependency |
| --- | --- | --- |
| `#[platform_test(docker = "name")]` | `docker` runs commands in the exact running container. | `foundation_testbed` with the `docker-tests` feature |
| `#[platform_test(headless)]` | `page` drives a Chromium page. | `foundation_browser` |

Each test crate uses `foundation_platform` and `foundation_core` for the session.
Use `#[platform_test(docker)]` to select a container named `android`.
A host error stops the test before the body and reports the cause.

### Run the platform host fixtures

Run the default fixture without starting a service.

```sh
cargo test --locked --profile uat -p foundation_platform --no-default-features \
  --test session_suite platform_test_defaults_to_an_in_memory_session
```

Start the named Docker fixture. It exposes the service inside the container.
Use a fresh container name from this example. Remove the fixture after both tests.

```sh
docker run --detach --rm --name ewe-platform-test-live-http nginx:alpine \
  sh -c 'printf "platform test from Docker" > /usr/share/nginx/html/host-test
  exec nginx -g "daemon off;"'
cargo test --locked --profile uat -p foundation_platform --no-default-features \
  --test session_suite platform_test_reads_the_named_docker_service -- --ignored --exact
cargo test --locked --profile uat -p foundation_platform --no-default-features \
  --test session_suite platform_test_rejects_a_container_name_prefix_before_the_body -- --ignored --exact
docker stop ewe-platform-test-live-http
```

Run the Chromium fixture with an installed browser.

```sh
cargo test --locked --profile uat -p foundation_platform --no-default-features \
  --test session_suite platform_test_runs_javascript_in_a_headless_page -- --ignored --exact
```

On macOS or Linux, use the `false` executable to check the browser launch error.

```sh
PRIMAL_TEST_CHROMIUM_BIN=/usr/bin/false \
  cargo test --locked --profile uat -p foundation_platform --no-default-features \
    --test session_suite platform_test_rejects_an_unavailable_browser_before_the_body -- --ignored --exact
```

[Platform host fixtures](../../../foundation_platform/tests/session_suite.rs)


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
