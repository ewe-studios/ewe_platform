# Progress

## The synchronous body collector does not spin (2026-11-29, #1357)

A synchronous body collector looped at once on `Data::Retry`. On wasm the body
is a `WasmByteStream`, which the JavaScript event loop fills. The loop never
returned, so a Worker burned its central processing unit (CPU) budget. The
first live hit was the optional model metadata lookup (#1350).

What landed:

- `BodyReaderError::WouldBlock` and `StringBodyError::WouldBlock`.
- `collect_data_until_block` and `collect_body_until_block` in
  `shared/client/body_reader.rs`. The strict collectors return `WouldBlock` at
  the first retry. The convenience collectors stop and keep the bytes read so
  far. No loop and no fixed sleep remain.
- `WasmByteStream::read_wake_source()` returns the read loop's wake registry as
  a `ReadWakeSource`. `response_from_web` attaches it with
  `SimpleResponse::with_read_wake`, so `AsyncSendSafeBody` parks on the host
  promise instead of self-waking.

Tests:

- `foundation_netio` native `body_reader_tests`: 86 pass, including six retry
  cases. Each retry case asserts that the inner iterator is polled one time.
- `foundation_netio` wasm suite on the Deno host: 17 pass. The two new cases,
  `sync_collector_does_not_spin_on_an_unfilled_wasm_body` and
  `async_collector_parks_on_the_wasm_body_and_reads_it`, pass.
- `cargo check -p foundation_netio --target wasm32-unknown-unknown
  --no-default-features --features wasm-fetch` passes.

Still open: the optional model metadata lookup stays off on wasm until it uses
the async collector (#1373).
