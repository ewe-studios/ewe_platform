# Learnings

## A retry means "no bytes yet", not the end of the body (#1357, 2026-11-29)

`DataBytesIterator` absorbed `Data::Retry` in a loop. On wasm the retry came
from `WasmByteStream`: the JavaScript event loop had not filled the queue, and
a synchronous loop stops that event loop from running. The loop could never
make progress.

**Rule.** A synchronous collector stops at the first retry and returns a typed
`WouldBlock`. It must not loop and must not sleep. A caller that can wait uses
`AsyncSendSafeBody` and parks on the body wake source. The convenience
collectors that cannot return an error stop at the retry and keep the bytes
read so far.

## The wake source belongs where the response is built

`response_from_web` built every wasm response with `SimpleResponse::new`, which
drops the read wake source. `into_async_parts` then produced an
`AsyncSendSafeBody` with no source, so it self-woke: another busy loop. The fix
attaches `WasmByteStream::read_wake_source()` with
`SimpleResponse::with_read_wake`. Register-then-check covers a chunk, an error
or a promise that arrived before the registration.

## Test both targets

A native test can prove the typed `WouldBlock` result with a data iterator.
Only the wasm suite proves the real `WasmByteStream` and the attached wake
source. The native suite cannot see a JavaScript event loop.
