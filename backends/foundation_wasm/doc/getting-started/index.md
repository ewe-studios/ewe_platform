# Getting started

[Manual](../index.md)

## Use it in an application

Follow the [Todo browser preparation and server steps](../../../../examples/ui_todo/README.md#run-the-example). Open the served page to load the Rust guest.

Use the [guest setup](../../README.md#initialize-todos-webassembly-host-services) to initialize Rust task services. Configure the browser host with the packaged module address and start export. The host calls the export after it supplies the imports.
Todo selects `web` for `wasm32-unknown-unknown` and starts `init_todo_host`. Open the add dialog to see a host-local action reach Rust.
[Production browser boot](../../../../examples/ui_todo/web/app.js) · [Guest feature selection](../../../../examples/ui_todo/Cargo.toml)

The following smaller exercise checks the boundary and returned value with a standalone guest.

## Call a guest export

Use Node.js to load the existing Rust guest fixture. Start in the repository root.

```sh
node --test backends/foundation_wasm/integration/test/e2e-real-module.test.js
```

The test instantiates Wasm with `{ abi: runtime.web_abi }`, then calls `runtime.init(instance)`.
It registers numeric transport protocol 42 and invokes `instance.exports.emit_sample_message()`.
The host receives the text `host message`. The same test checks that host acknowledgement releases the guest memory slot.
A skip does not verify the guest. Confirm that the suite reports one passing test.

| Input | Where to check it |
| --- | --- |
| Target and flags | `wasm32-unknown-unknown`, profile `uat`, and dependency feature `web`. [Guest manifest](../../integration/module/Cargo.toml) |
| Guest entry | `emit_sample_message` with no return value. The observable result is the host message. [Guest code](../../integration/module/src/lib.rs) |
| Host invocation and result | JavaScript test initializes the runtime and handles protocol 42. [Test](../../integration/test/e2e-real-module.test.js) |

To rebuild the standalone guest, run `cargo build --locked --profile uat --target wasm32-unknown-unknown --manifest-path backends/foundation_wasm/integration/module/Cargo.toml`.
Read `target_directory` from Cargo metadata for that same manifest before locating the Wasm file.
The test reads `integration/fixtures/foundation_wasm_e2e.wasm`. Use the rebuilt file there when updating the fixture.
See [shared build storage](../../../../docs/build-storage.md) for the local target configuration.
## Read a returned number

The same guest can register a host function, call it with a typed argument, and return its result.
Here the function doubles an integer.

```rust
use foundation_wasm::abi::web::{invoke_as_i32, register_function};
use foundation_wasm::Params;

#[unsafe(no_mangle)]
pub extern "C" fn roundtrip_i32(input: i32) -> i32 {
    let function = register_function("function(x){ return x * 2; }");
    invoke_as_i32(function.handler, &[Params::Int32(input)])
}
```

Compile this export for `wasm32-unknown-unknown` with the `web` feature of `foundation_wasm`.
Use the [Node.js loader](../../integration/test/function-registry.test.js) to call the export with `21`. The result is `42`.

```sh
node --test --test-name-pattern 'roundtrip_i32' backends/foundation_wasm/integration/test/function-registry.test.js
```
