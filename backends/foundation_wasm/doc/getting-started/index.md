# Getting started

[Manual](../index.md)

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

Run this from the repository root to call a second exported function on the same guest.

```sh
node --input-type=module <<'JS'
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { FoundationWasm } from "./backends/foundation_wasm/runtime/foundation-wasm.js";

const bytes = readFileSync("backends/foundation_wasm/integration/fixtures/foundation_wasm_e2e.wasm");
const host = new FoundationWasm();
const { instance } = await WebAssembly.instantiate(bytes, { abi: host.web_abi });
host.init(instance);
const value = instance.exports.roundtrip_i32(21);
assert.equal(value, 42);
console.log(value);
JS
```

The guest registers a host function, calls it with `21`, and returns `42` to Node.js.
The guest target and dependency feature match the table above.
