# foundation_ui_wire

## Why

I use one frame contract so the renderer and the application agree on the meaning of their messages.
The generated frame types, writer, and reader define how events and updates cross that boundary.
I can check a frame in isolation and use the same contract in a browser or native host.

### Encode a native view update

Todo's native host passes update messages through the native core. The core writes a frame for the selected renderer and verifies the bytes before it stages delivery.

```rust
use foundation_ui_wire::writer::{write_messages, ClientCaps, FrameHeader, WriterConfig};
use foundation_ui_wire::{read_frame, MessageT};

fn encode_native_update(
    messages: Vec<MessageT>,
    client: &ClientCaps,
    header: FrameHeader,
    writer: &WriterConfig,
) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let (bytes, _) = write_messages(messages, client, header, writer)?;
    let frame = read_frame(&bytes, writer.wire_limits())?;
    assert!(frame.kind_as_frame_message().is_some());
    Ok(bytes)
}
```

This extracts the write and verify steps from `NativeCore`. The core owns the client capabilities, delivery header, and writer limits. The reader borrows the bytes while it checks them. The native bridge passes the owned bytes to the renderer in one frame. Keep the default `std` feature for this example.
[Native core writer and reader](../foundation_ui_native/src/core.rs) · [Todo native entry](../../examples/ui_todo/src/mobile.rs)

[Manual](doc/index.md)

`foundation_ui_wire` is the binary contract for Foundation user interface (UI) requests and updates.
Use it to send an event to application logic, return view changes, or exchange data with a renderer.
The crate provides generated types, Rust readers that verify received bytes, and writers for frames and the optional `EWS1` state envelope.
Rendering, action dispatch, state authentication and network transport belong to their respective runtimes.

For a Rust crate under `backends/`, add the local dependency to its `Cargo.toml`:

```toml
[dependencies]
foundation_ui_wire = { path = "../foundation_ui_wire", version = "0.0.6" }
```

The generated types and read functions are exported directly from `foundation_ui_wire`.
A browser can import the [JavaScript module](../foundation_wasm_ui/runtimes/foundation-ui-wire.js) as an ECMAScript module.

## Read a frame

A **frame** is one complete FlatBuffers message. FlatBuffers stores little-endian values and offsets into the same buffer.
The first four bytes locate the root table. Bytes 4 through 7 hold its four-byte file identifier.
The wire format uses ordinary FlatBuffers buffers without an extra size prefix.
The transport must supply the boundary of each frame. The protocol specifies `application/primal-frame` for transport over HTTP (Hypertext Transfer Protocol).

| Root identifier | Read / write | Contents |
|---|---|---|
| `EWF1` | `read_frame` / `finish_frame` | A request or an ordered reply, with schema version, stream identifier and sequence number. |
| `EWS1` | `read_signed_state` / `finish_signed_state` | An optional state format with key identifier, time range, session binding, body and authentication tag. |

`SCHEMA_VERSION` is 1. The vocabulary version in a hello describes the available elements and properties. It has a separate version number.
A reader borrows the received bytes. Keep the buffer alive while using the view. Rust uses the standard library by default and also supports `no_std` with allocation.
Use typed accessors for individual fields. Call `unpack()` when you need an owned value.

| Direction | Payload | How to use it |
|---|---|---|
| Client to logic | `FrameRequest.hello` | Set the platform, mount surface, vocabulary version and last applied sequence. Stream zero asks for a new stream. |
| Client to logic | `FrameRequest.action` | Send an action reference, node identifier, event input and optional signed state bytes. |
| Logic to client | `FrameMessage.messages` | Apply messages in list order. `ack` identifies the request sequence. Zero indicates an unsolicited update. |

Set one request field per request. Increase the sequence number for each request in a stream.
Each reply message carries an operation, data, or control information. The application enforces those protocol rules after structural verification.

- **Operation.** A shared, web or mobile operation changes the view. A single step can carry both web and mobile forms. Each renderer selects its form.
- **Data.** Send an Arrow interprocess communication payload, a typed data table, or a MessagePack byte block to an application node.
  Table columns support 32-bit integers, 64-bit integers, 64-bit floats, booleans and text.
- **Control.** `ServerCaps` advertises the stream, versions and server actions. `StateExpired` requests a state reload.
  `UpdateRequired` reports incompatible versions. `ActionError` carries an error code, message and row index.

See the [frame schema](schema/frame.fbs), [hello schema](schema/hello.fbs) and [signed state schema](schema/state.fbs) for field types and defaults.

## Actions and operations

An **action** is an application-defined name that a runtime resolves. For example, the counter fixture calls `server:increment_counter`.
The crate encodes the name as text. The application must register an implementation.
The action protocol uses `server:name` for backend logic and `host:name` for a host handler.
The runtime design permits a missing host handler to fall forward as `server:name` when the server advertises that name.

`BindAction` associates a node event with an action. `UnbindAction` removes the association.
The shared event vocabulary contains tap, change, submit, focus and blur.
An `ActionRequest` names the action and triggering node. Its optional input holds the event name, value, checked state, key code, modifiers and parent node.
The modifier bits are Alt (1), Control (2), Shift (4) and Meta (8).
The host signs its state before the writer builds an `AttachState` operation. The signer chooses the byte format.
The renderer stores those bytes on the target and returns the triggering node’s own bytes in `ActionRequest.state`.
The writer checks that the attachment has a vector within the configured byte limit. The vector can contain any signer output.
The host uses the request signer to verify the returned bytes. Structural frame verification only checks the wire.
The `EWS1` functions serve callers that explicitly choose that envelope.
[Action input](schema/action.fbs) · [Shared vocabulary](schema/common.fbs) · [Runtime routing design](../../specifications/completed/69-foundation-ui-v2/features/10-web-action-manager/feature.md)

An **operation** is a typed instruction in a reply. The schema defines 33 operation forms.

| Group | Forms |
|---|---|
| Shared tree and content | `CreateNode`, `SetText`, `SetProp`, `AppendChild`, `InsertBefore`, `Remove`, `ReplaceSubtree`, `Place` |
| Shared events and lifecycle | `BindAction`, `UnbindAction`, `AttachState`, `LiveMount`, `UiBehaviour` |
| Web nodes and markup | `WebElement`, `WebText`, `WebReplaceNode`, `HtmlMorph`, `WebRegisterNode`, `WebUnregisterNode`, `WebDetachChild`, `ScriptNode` |
| Web attributes and behavior | `WebSetAttribute`, `WebRemoveAttribute`, `WebProperty`, `WebAddListener`, `WebRemoveListener`, `WebStyle`, `WebAddClass`, `WebRemoveClass`, `WebBehaviour` |
| Mobile | `MountWebView`, `NativeCommand`, `MobileBehaviour`. The command identifiers are `HAPTIC`, `OPEN_URL` and `SHARE`. |

Vocabulary version 3 adds `Place` and `WebDetachChild`. A placement carries a selector and its complete render.
Detach removes a child from its parent and keeps its node handle available for reuse.
The writer reports these operations as filtered for older clients.

Vocabulary version 5 adds the shared node kinds `MODAL` (11) and `BOTTOM_SHEET` (12).
The existing `OVERLAY` keeps its identifier (10). Each container owns its children through ordinary child operations.

Vocabulary version 8 adds node kinds 13 to 24. Property number 17 is reserved.
Each control has its own node kind. Each child keeps its identifier and action bindings.

| Control | Browser element |
|---|---|
| `NavigationTitle` | `h1` |
| `ToolbarButton` | `button` |
| `SegmentedControl` | `div` |
| `InsetList` | `ul` |
| `ChecklistRow` | `li` |
| `CheckmarkButton` | `button` |
| `DestructiveButton` | `button` |
| `ListFooter` | `p` |
| `ConfirmationDialog` | `dialog` |
| `SheetTitle` | `h2` |
| `SubmitButton` | `button` |
| `CancelButton` | `button` |

```rust
html! {
    <Modal><BottomSheet>
        <SheetTitle>New todo</SheetTitle>
        <TextInput placeholder="Title" on:submit={add_todo}/>
        <CancelButton on:tap={close_dialog}>Cancel</CancelButton>
        <SubmitButton>Add</SubmitButton>
    </BottomSheet></Modal>
}
```

The input owns the submit action. The keyboard and Add submit its current text.
Cancel calls its own action. An explicit tap binding on Add takes priority.

```rust
html! {
    <ConfirmationDialog>
        <SheetTitle>Delete this todo?</SheetTitle>
        <CancelButton on:tap={close_dialog}>Cancel</CancelButton>
        <DestructiveButton on:tap={confirm_delete}>Delete</DestructiveButton>
    </ConfirmationDialog>
}
```

A `ColumnarBatch` carries multiple shared operations in parallel vectors. Each row uses the numeric tag from `UiOperation`.
The writer aligns numeric columns to eight-byte boundaries in the frame.
Use `create_aligned_vector` when you build these vectors directly with a FlatBuffers builder.
The [operation schema](schema/ops.fbs) gives the exact field layout and union order. The [fixture writer](tests/fixtures_tests.rs) builds a three-row batch.

## Write an update for a client

Use `writer::write_messages` to validate operations and select the forms for the client's mount.
`ClientCaps` identifies the client platform, mount and vocabulary version.
`StreamSequencer` supplies the stream and sequence numbers. Use `resume` to continue an existing stream.
Pass the request sequence as the acknowledgement for a reply. Pass zero for a push.

For a single text update, put `UiOperationT::SetText` in a message and pass the message to `write_messages`.
For a batch, pass the shared operations to `columnar_batch` and put the result in `OperationT::columnar`.
The writer aligns the numeric columns when it encodes the frame.
A native caller uses `ClientCaps::native_current(Platform::Ios)` or `ClientCaps::native_current(Platform::Android)`.
The same shared `SetText` rows are valid on web and native mounts.
Use `columnar_rows` to read the shared operations back from a verified batch.

Run the [writer example](examples/frame_writer.rs) from the repository root.
It checks the text reply, the batch sequence, the alignment and the decoded rows.

```sh
cargo run --locked -p foundation_ui_wire --profile uat --example frame_writer
cargo test --locked -p foundation_ui_wire --profile uat --test integration fixtures_match_built_values
mise run ui-wire:test-ts
```

## Write a wire message by hand

Run the [standalone Rust consumer](../../examples/wire_text_update/src/main.rs) from the repository root:

```bash
cargo run --locked --manifest-path examples/wire_text_update/Cargo.toml
```

The program exits successfully when the decoded node and text match. This Rust example writes a reply that changes node 42 to the text “Hello”. The generated owned types end in `T`.
Build the inner operation first, then the message list and frame. `finish_frame` writes the root offset and identifier.

```rust
use foundation_ui_wire::{
    finish_frame, read_frame, FrameKindT, FrameMessageT, FrameT, MessageT,
    OperationT, SetTextT, UiOperationT, WireError, WireLimits, SCHEMA_VERSION,
};

fn main() -> Result<(), WireError> {
    let mut text = SetTextT::default();
    text.node_id = 42;
    text.text = Some("Hello".into());

    let mut operation = OperationT::default();
    operation.ui = UiOperationT::SetText(Box::new(text));
    let mut message = MessageT::default();
    message.operation = Some(Box::new(operation));

    let mut reply = FrameMessageT::default();
    reply.ack = 5;
    reply.messages = Some(vec![message]);

    let mut frame = FrameT::default();
    frame.schema_version = SCHEMA_VERSION;
    frame.stream_id = 7;
    frame.sequence_id = 20;
    frame.kind = FrameKindT::FrameMessage(Box::new(reply));

    let bytes = finish_frame(&frame)?;
    let view = read_frame(&bytes, &WireLimits::default())?;
    let reply = view.kind_as_frame_message().expect("built a reply");
    let first = reply.messages().expect("built one message").get(0);
    let text = first.operation().unwrap().ui_as_set_text().unwrap();
    assert_eq!((text.node_id(), text.text()), (42, Some("Hello")));
    Ok(())
}
```

For a hand-authored **request**, the FlatBuffers compiler (`flatc`) also accepts JavaScript Object Notation (JSON).
From the repository root, run the following commands. They create an action request and decode it again for inspection.

```bash
schema=backends/foundation_ui_wire/schema/frame.fbs
work=$(mktemp -d)
cat > "$work/tap.json" <<'JSON'
{
  "schema_version": 1,
  "stream_id": 7,
  "sequence_id": 5,
  "kind_type": "FrameRequest",
  "kind": {
    "action": {
      "action": "server:increment_counter",
      "node_id": 42,
      "input": { "event_name": "tap" }
    }
  }
}
JSON
mkdir "$work/decoded"
mise exec -- flatc --binary --strict-json -o "$work" "$schema" "$work/tap.json"
mise exec -- flatc --json --strict-json -o "$work/decoded" "$schema" -- "$work/tap.bin"
cat "$work/decoded/tap.json"
```

Send the contents of `tap.bin` as the frame. Here `kind_type` selects the table stored in `kind`.
The example omits state. A handler that requires state needs a valid envelope from its state issuer.

## Verification and compatibility

Use `WireLimits::default()` or set limits on its builder before reading external bytes.

| Limit | Default | Setter |
|---|---:|---|
| Frame size | 4 mebibytes | `max_frame_bytes` |
| Action frame or separate signed state | 1 mebibyte | `max_action_request_bytes` |
| Nested table depth | 64 | `max_depth` |
| Verified tables | 1,000,000 | `max_tables` |

A zero setter value becomes one. The reader checks the frame size, minimum header length and identifier before running the verifier.
It applies the action-specific size cap after identifying a verified action request.
Handle `TooLarge`, `TooShort`, `WrongIdentifier` and `Invalid` as read failures.
A missing root kind gives `NoKind`. Use `expect_kind` on an owned frame to reject the opposite direction with `WrongKind`.

A borrowed operation preserves an unfamiliar numeric tag. Its known typed accessors return no value for that tag.
Unpacking maps it to the empty union member (`NONE`). Other known fields in the same message remain readable.
Append new fields and union members. Preserve released field positions and numeric tags.

## Write and update fixtures

A **fixture** is a checked-in binary with known inputs and expected fields. Rust writes the bytes. TypeScript reads those same files through the bundled browser module.

| Fixture files in [fixtures/](fixtures/) | What they exercise |
|---|---|
| `frame_ops_counter.bin`, `frame_ops_all_forms.bin` | One text change and the 31 original operation forms. |
| `frame_columnar_3rows.bin`, `frame_data_table.bin` | Aligned numeric vectors and typed application data. |
| `frame_error.bin`, `frame_state_expired.bin`, `caps_actions.bin` | Action failure, expired state and advertised server actions. |
| `action_increment.bin`, `hello_web.bin`, `state_counter.bin` | Action with embedded state, stream handshake and the separate state envelope. |
| `state_counter_custom.json`, `frame_state_custom.bin`, `action_increment_custom.bin` | A custom signer’s JSON wrapper, identical attachments on nodes 40 and 42, and the exact bytes returned by node 42. |
| `frame_unknown_op.bin` | An unknown tag alongside a valid operation payload. |

1. Add a deterministic value and filename to [fixtures_tests.rs](tests/fixtures_tests.rs). Use generated types and explicit identifiers.
2. Call `finish_frame` to write a frame. Call `finish_signed_state` for an `EWS1` sample.
   Use the signer for other state formats. Use the aligned builder for columnar data.
3. Add assertions in [fixtures.test.mjs](tests/ts/fixtures.test.mjs) for the decoded fields. Use JavaScript `bigint` for 64-bit integer assertions.
4. Write the fixture files once. Inspect the changed filenames. Run the tests again with updates off.

```bash
UPDATE_FIXTURES=1 cargo test -p foundation_ui_wire --profile uat --test integration fixtures_match_built_values
cargo test -p foundation_ui_wire --profile uat
mise run ui-wire:test-ts
```

Ordinary Rust runs compare the rebuilt bytes with the recorded bytes. Commit the fixtures and both sets of assertions together.

## Generate bindings after a schema change

Edit the six files in [schema/](schema/). The compiler pin comes from the root `mise.toml`.
Run these commands from the repository root.

```bash
pnpm --filter foundation-ui-wire-bindings install --frozen-lockfile
mise run ui-wire:generate
mise run ui-wire:check
```

Rust bindings live in [src/generated/](src/generated/). TypeScript, Swift and Kotlin bindings live in [generated/](generated/).
The browser consumes the [bundled JavaScript module](../foundation_wasm_ui/runtimes/foundation-ui-wire.js).
The Rust verifier checks unknown union table locations before the reader returns a view. The drift check regenerates into a temporary directory and compares outputs.
Change the schema or generator to update generated code. Rust callers can disable the default `std` feature for targets with allocation and no standard library.

## Look up vocabulary and platform forms

The vocabulary gives each property one value type. For example, padding takes a length.
A peer is another host in the exchange. Its version row gives the last property number it accepts.
The operation union identifies the form group. Shared forms apply on both mount surfaces.
Web forms apply on web mounts. The frame writer enforces the mount rule before it sends a frame.

Run [the vocabulary example](examples/vocabulary.rs) from the repository root.

```sh
cargo run -p foundation_ui_wire --profile uat --example vocabulary
```

The example validates a padding value against vocabulary version 1.
It converts a text update to a shared form and an attribute update to a web form.
It then checks each form against the native and web mount surfaces.

Regenerate the JavaScript vocabulary after a change to its Rust tables. Run all vocabulary tests to check the result.

```sh
UPDATE_FIXTURES=1 cargo test -p foundation_ui_wire --profile uat --test integration vocab_js_tests::js_file_matches_tables
cargo test -p foundation_ui_wire --profile uat --test integration vocab_
node --check backends/foundation_wasm_ui/runtimes/foundation-ui-vocab.js
```

## Native renderer fixtures

The `reference` feature enables a Rust node store for conformance tests.
The Swift and Kotlin renderer tests read the same files from `fixtures/native/`.
Each binary input has an expected node tree, reports, commands and state length in a JSON file.
Compare parsed JSON values so object key order does not affect the result.

The tree fixture renders a stack, a label, and a button with signed state.
Its columnar counterpart uses the same rows. Both must produce the same tree.
Apply the mixed, replacement, and behaviour fixtures after the tree. Apply the unknown-kind fixture to an empty store.

```sh
cargo test -p foundation_ui_wire --features reference --profile uat reference_tests
```

To update the snapshots after an intentional change, set `UPDATE_FIXTURES=1` for this command.
Review the JSON and commit the binary inputs with their snapshots.

### Construct a text update by hand

`ops::set_text(7, "ready")` builds the generated text operation for node 7.
Use `ops::message(operation)` to wrap it for `writer::write_messages`.
The same module provides constructors for creation, insertion, removal, attributes, styles, listeners, registration and markup changes.
The [vocabulary example](examples/vocabulary.rs) writes and reads a complete frame.

## Full-view frames

Vocabulary version 6 adds the `FullView` placement. Its operations build one tree.
The placement gives the tree root identifier and leaves both selectors empty. The receiving client selects the mount.
The renderer keeps the mount, disposes its previous children, and attaches the new root.
A reload uses the same rule. Other mounts keep their contents.

The Swift and Kotlin screen stores use their screen root for initial responses.
A live mount passes its own node identifier when it delivers a frame.
A browser host supplies its mount element when it installs the frame runtime.
It can also pass a mount for one delivery.

```javascript
const frames = installFrameRuntime(ui, { viewMount: document.querySelector("#page") });
frames.receive(frameBytes, { viewMount: document.querySelector("#panel") });
```

The `native_full_view.bin` fixture replaces a loaded tree with one text control.
Its expected snapshot lists the retained screen root and the new control.

### Read a framed stream

A length-prefixed stream starts each frame with its four-byte little-endian length.
Raw mode uses the enclosing message boundary. Use raw mode for a single action request.

~~~rust
use foundation_ui_wire::{FrameReader, WireLimits};

fn inspect(file: std::fs::File) -> Result<(), foundation_ui_wire::FramingError> {
    for result in FrameReader::length_prefixed(file, WireLimits::default()) {
        let frame = result?;
        println!("{}", frame.view().sequence_id());
    }
    Ok(())
}
~~~

Use `AsyncFrameReader::raw(body, limits).next_frame().await?` on a fallible stream of byte chunks.
The Hypertext Transfer Protocol (HTTP) adapter obtains this stream from `request.take_async_body()`.
Use `StreamFrameWriter::length_prefixed(writer).write_frame(&frame)?` for an action reply.
Use `StreamFrameWriter::raw(writer)` for an initial view.

### Text and structured action input

Vocabulary 9 adds an optional `ActionInput.json` byte vector. It carries UTF-8 JavaScript Object Notation (JSON).
Set `value` for text. A quoted text value keeps its quotes. Missing text becomes the empty string for a text handler.
For a structured request, omit `value` and set `json`. The [structured request fixture](fixtures/action_structured.bin) uses this payload.

```json
{"list":{"id":7},"title":"Buy milk"}
```

A receiver reports `InvalidInput` if both fields exist, the encoding conflicts with the handler, or the payload cannot decode.
An empty vector counts as a present field. Send structured input to a remote peer after vocabulary 9 or later is negotiated.

## Resume a live subscription

Vocabulary version 10 adds managed delivery. The client sets `subscription_resume` in its hello.
The server returns the capability and a delivery session in its reply.
A subscription sends `ResumeSubscription` with that session, its subscription identifier, the stream, and the last applied sequence.
The server tags replay frames with the subscription identifier. A `ReplayExpired` control asks that subscriber to request a full view.
WebSocket carries the request on the open socket. Other live transports send an HTTP POST to the delivery endpoint.

Version 11 adds a shared text property named `ID`.
Placement uses `Id` for one name, `TypedId` for a tag and name, and `View` for a registered view.
The `Receiving` selector appends to the receiving view. A `FullView` placement replaces that view's contents.
The captured count frame in `fixtures/native/portable_count.bin` comes from the running Todo Server.
The browser, iOS, and Android tests apply these same bytes. To update the capture, build the example server.
Then run `UPDATE_FIXTURES=1 node --test examples/ui_todo/tests/shared-connections.test.mjs`.
