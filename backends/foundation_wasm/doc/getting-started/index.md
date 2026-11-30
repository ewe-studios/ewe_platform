# Getting started

[Manual](../index.md)

## Use it in an application

Follow the [Todo browser preparation and server steps](../../../../examples/ui_todo/README.md#run-the-example). Open the served page to load the Rust guest.

Use the [guest setup](../../README.md#initialize-todos-webassembly-host-services) to initialize Rust task services. Configure the browser host with the packaged module address and start export. The host calls the export after it supplies the imports.
Todo selects `web` for `wasm32-unknown-unknown` and starts `init_todo_host`. Open the add dialog to see a host-local action reach Rust.
[Production browser boot](../../../../examples/ui_todo/web/app.js) · [Guest feature selection](../../../../examples/ui_todo/Cargo.toml)

For a standalone guest, start with the [host target matrix](../../docs/wasm-target-matrix.md).
Choose the web target, add `foundation_wasm` with its `web` feature, and expose the Rust function you want the host to call.
Use the [host runtime module](../../runtime/foundation-wasm.js) to provide the imports and load the compiled module.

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
Pass the compiled module to the [WasmLoader](../../runtime/foundation-wasm.js). After `await loader.loadURL(url)`, call `loader.module.instance.exports.roundtrip_i32(21)`. The result is `42`.
