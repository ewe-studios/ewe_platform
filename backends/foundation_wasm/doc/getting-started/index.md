# Getting started

[Manual](../index.md)

## Use it in an application

Follow the [Todo browser preparation and server steps](../../../foundation_ui_native/examples/ui_todo/README.md#run-the-example). Open the served page to load the Rust guest.

Use the [guest setup](../../README.md#initialize-todos-webassembly-host-services) to initialize Rust task services. Configure the browser host with the packaged module address and start export. The host calls the export after it supplies the imports.
Todo selects `web` for `wasm32-unknown-unknown` and starts `init_todo_host`. Open the add dialog to see a host-local action reach Rust.
[Production browser boot](../../../foundation_ui_native/examples/ui_todo/web/app.js) · [Guest feature selection](../../../foundation_ui_native/examples/ui_todo/Cargo.toml)

For a standalone guest, start with the [host target matrix](../../docs/wasm-target-matrix.md).
Choose the web target, add `foundation_wasm` with its `web` feature, and expose the Rust function you want the host to call.
Use the [host runtime module](../../runtime/foundation-wasm.js) to provide the imports and load the compiled module.

## Read a returned number

The same guest can register a host function, call it with a typed argument, and return its result.
Here the function doubles an integer.

Create a directory for the guest. Copy the framework checkout's `rust-toolchain.toml` into it.
Replace `/path/to/ewe_platform` with your checkout location. Save this manifest as `Cargo.toml`.

```toml
[package]
name = "first-wasm-guest"
version = "0.1.0"
edition = "2024"

[lib]
crate-type = ["cdylib"]

[profile.uat]
inherits = "release"

[dependencies]
foundation_wasm = { path = "/path/to/ewe_platform/backends/foundation_wasm", features = ["web"] }
```

Save the following export as `src/lib.rs`.

```rust
use foundation_wasm::abi::web::{invoke_as_i32, register_function};
use foundation_wasm::Params;

#[unsafe(no_mangle)]
pub extern "C" fn roundtrip_i32(input: i32) -> i32 {
    let function = register_function("function(x){ return x * 2; }");
    invoke_as_i32(function.handler, &[Params::Int32(input)])
}
```

Build the guest and copy its output from Cargo's configured target directory.

```sh
rustup target add wasm32-unknown-unknown
cargo build --profile uat --target wasm32-unknown-unknown
target="$(cargo metadata --no-deps --format-version 1 | python3 -c 'import json,sys; print(json.load(sys.stdin)["target_directory"])')"
cp "$target/wasm32-unknown-unknown/uat/first_wasm_guest.wasm" .
cp /path/to/ewe_platform/backends/foundation_wasm/runtime/foundation-wasm.js foundation-wasm.mjs
```

Save this Node.js host as `host.mjs`.

```js
import { readFileSync } from "node:fs";
import { FoundationWasm } from "./foundation-wasm.mjs";

const host = new FoundationWasm();
const bytes = readFileSync(new URL("./first_wasm_guest.wasm", import.meta.url));
const { instance } = await WebAssembly.instantiate(bytes, { abi: host.web_abi });
host.init(instance);
console.log(instance.exports.roundtrip_i32(21));
```

Run `node host.mjs`. The guest calls the registered host function and prints `42`.
See the [host runtime](../../runtime/foundation-wasm.js) for memory ownership and imports.
