---
feature: "BrowserSqliteDB async wrapper"
status: "draft"
priority: "high"
model: "sonnet"
crates: ["foundation_sqlite"]
---

# Feature 4. `BrowserSqliteDB` async wrapper

_Written in Simplified Technical English (STE)._

**Terms.** A host function is a JavaScript function that the Wasm code calls by handle. A callback pointer is the Wasm address that receives the asynchronous reply.

## User flow

The application runs in a browser with the `foundation_wasm_ui` runtime loaded.
The application creates a `BrowserSqliteDB` for one database name.
It awaits `execute`, `query` and `execute_batch`.
Each call sends one JSON request through the `EweSqlite` ABI.
The adapter replies with one JSON string.
The call returns the decoded result.

```mermaid
sequenceDiagram
    participant App
    participant Db as BrowserSqliteDB
    participant Host as foundation_wasm host function
    participant Adapter as EweSqlite adapter
    App->>Db: execute(sql, params).await
    Db->>Db: encode request JSON
    Db->>Host: invoke_async(pointer, request)
    Host->>Adapter: call(request)
    Adapter-->>Host: Promise of reply JSON
    Host->>Db: invoke_callback(pointer, reply)
    Db-->>App: changes or error
```

One request owns one callback pointer. The reply cannot go to another call.

## Package changes

1. Add the feature `browser = ["dep:foundation_wasm", "dep:serde", "dep:serde_json", "dep:base64"]` to `foundation_sqlite`.
2. Add `foundation_wasm = { workspace = true, features = ["web"] }` as an optional dependency.
3. Gate the module on `all(target_family = "wasm", feature = "browser")`.
4. Keep `browser` out of the default feature set.
5. The static engine and the browser engine can compile into the same module.

## Implementation contract

1. `BrowserSqliteDB` holds one `HostFunction` handle, one database name, and one open flag.
2. `open` registers the shim with `HostFunction::register_function(SHIM_SOURCE)`.
3. `open` sends one `open` request and awaits the reply.
4. `execute` sends one `execute` request and returns the `changes` field.
5. `query` sends one `query` request and returns the column names and rows.
6. `execute_batch` sends one `batch` request.
7. `close` sends one `close` request and consumes the value.
8. Each call creates one `FnCallback`.
9. Each call registers the callback with `register_internal_callback`.
10. Each call invokes `HostFunction::invoke_async` with one `Params::Text8` request.
11. Each call awaits the reply with `core::future::poll_fn`.
12. Each call unregisters the callback after the reply.
13. A reply that is not one text value returns `SqliteError::InvalidReply`.
14. A rejected Promise returns `SqliteError::AbiAbsent`.
15. A reply with `ok: false` returns `SqliteError::Engine` with the reply code and message.
16. The shim source is a constant in the crate.
17. The shim reads only `globalThis.EweSqlite`.
18. The shim returns a rejected Promise when the global is absent.

```rust
const SHIM_SOURCE: &str = r#"function (request) {
  var api = globalThis.EweSqlite;
  if (!api || typeof api.call !== "function") {
    return Promise.reject(new Error("EweSqlite ABI is absent"));
  }
  return api.call(request);
}"#;
```

## Request encoding

Requests use `serde` with a tagged enum.

```rust
#[derive(serde::Serialize)]
#[serde(tag = "op", rename_all = "snake_case")]
enum Request<'a> {
    Open { db: &'a str, vfs: &'a str },
    Execute { db: &'a str, sql: &'a str, params: Vec<WireValue> },
    Query { db: &'a str, sql: &'a str, params: Vec<WireValue> },
    Batch { db: &'a str, sql: &'a str },
    Close { db: &'a str },
}

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(tag = "type", content = "value", rename_all = "snake_case")]
enum WireValue {
    Null,
    Integer(String),
    Real(f64),
    Text(String),
    Blob(String),
}
```

`Value::Integer` becomes decimal text.
`Value::Blob` becomes base64 text.
`Value::Real`, `Value::Text` and `Value::Null` keep their JSON form.
The reverse conversion parses the text and base64.

## Reply decoding

```rust
#[derive(serde::Deserialize)]
struct Reply {
    ok: bool,
    #[serde(default)]
    changes: u64,
    #[serde(default)]
    columns: Vec<String>,
    #[serde(default)]
    rows: Vec<Vec<WireValue>>,
    code: Option<i32>,
    message: Option<String>,
}
```

An absent `ok` field returns `SqliteError::InvalidReply`.

## Tests

Create `backends/foundation_sqlite/integration/module` and `integration/test`.

| Suite | Host | Cases |
|---|---|---|
| `request` | Node, real module | Every operation sends the documented JSON. |
| `reply` | Node, real module | Rows, changes, errors, a rejected Promise, and a malformed reply. |
| `values` | Node, real module | Integer text, real, text, blob, and null in both directions. |
| `concurrency` | Node, real module | Two calls in flight receive their own replies. |
| `real` | Chromium | The real `foundation_wasm_ui` adapter opens, writes and reads. |

The Node tests load a wasm fixture with `FoundationWasm` from the `foundation_wasm` runtime.
The fixture exports one function per case.
The test file sets `globalThis.EweSqlite` to a mock that records requests and replies.

Build the fixture with the `uat` profile, because the `dev` profile uses Cranelift.

## Verification

```sh
cargo build \
  --manifest-path backends/foundation_sqlite/integration/module/Cargo.toml \
  --target wasm32-unknown-unknown --profile uat
node --test backends/foundation_sqlite/integration/test/*.test.js
cargo check -p foundation_sqlite --target wasm32-unknown-unknown --features browser
```

## Done when

- Every Node suite passes with the mock ABI.
- The Chromium test passes with the real runtime from feature 3.
- A missing `EweSqlite` global returns `SqliteError::AbiAbsent`.
- Two overlapping calls each receive their own reply.
