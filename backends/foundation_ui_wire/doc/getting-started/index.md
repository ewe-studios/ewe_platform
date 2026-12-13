# Getting started

[Manual](../index.md)

## Use it in an application

Start the [Todo service](../../../foundation_ui_native/examples/ui_todo/README.md#run-the-example) with a fresh database. Use its port in this request.

```sh
curl --fail --output open-count.ewf http://127.0.0.1:8180/open-count
```

The file contains the initial view as one `EWF1` frame. With an empty store, the view contains the count `0`.
A Rust receiver supplies these bytes to `read_frame` with its own limits. It reads the message kind before it applies the view operations.
The [native encoder](../../README.md#encode-a-native-view-update) uses the same writer and verification path for local updates.
[Todo initial response and route](../../../foundation_ui_native/examples/ui_todo/README.md#server-setup)

Use the following in-memory example to build and inspect a named update before you connect it to a transport.

## Write and read a named operation

Use the public writer to encode one reply and the reader to verify it.
The transport must supply the complete frame boundary. This small example keeps one frame in memory.

Create a directory for the example. Copy the framework checkout's `rust-toolchain.toml` into it.
Replace `/path/to/ewe_platform` with your checkout location. Save this manifest as `Cargo.toml`.

```toml
[package]
name = "named-wire-update"
version = "0.1.0"
edition = "2024"

[profile.uat]
inherits = "dev"

[dependencies]
foundation_ui_wire = { path = "/path/to/ewe_platform/backends/foundation_ui_wire" }
```

Save the following code as `src/main.rs`.

```rust
use foundation_ui_wire::writer::{write_messages, ClientCaps, StreamSequencer, WriterConfig};
use foundation_ui_wire::{
    read_frame, MessageT, OperationT, PlaceT, PlacementKind, SelectorKind,
    TargetSelectorT, UiOperationT,
};

fn main() {
    let mut selector = TargetSelectorT::default();
    selector.kind = SelectorKind::Id;
    selector.text = Some("entry-count".into());
    let mut placement = PlaceT::default();
    placement.kind = PlacementKind::Remove;
    placement.target = Some(Box::new(selector));

    let mut operation = OperationT::default();
    operation.ui = UiOperationT::Place(Box::new(placement));
    let mut message = MessageT::default();
    message.operation = Some(Box::new(operation));

    let config = WriterConfig::default();
    let mut sequence = StreamSequencer::resume(7, 19);
    let (bytes, report) = write_messages(
        vec![message],
        &ClientCaps::web_current(),
        sequence.header(5),
        &config,
    ).expect("write reply");
    assert!(report.filtered.is_empty());

    let frame = read_frame(&bytes, config.wire_limits()).expect("read reply");
    let reply = frame.kind_as_frame_message().expect("message frame");
    let messages = reply.messages().expect("messages");
    let received = messages.get(0).operation().expect("operation")
        .ui_as_place().expect("named placement");
    let target = received.target().expect("selector");
    assert_eq!((frame.stream_id(), frame.sequence_id(), reply.ack()), (7, 20, 5));
    assert_eq!(received.kind(), PlacementKind::Remove);
    assert_eq!(target.kind(), SelectorKind::Id);
    assert_eq!(target.text(), Some("entry-count"));
    println!("Decoded Remove for entry-count.");
}
```

Run `cargo run --profile uat` in the example directory. It prints `Decoded Remove for entry-count.`

This example defines the operation and checks its decoded name. A renderer applies it to the receiving view.
Run the checked-in [frame writer](../../examples/frame_writer.rs) from the repository root for text and columnar examples.

```sh
cargo run --locked --profile uat -p foundation_ui_wire --example frame_writer
```

It prints `Wrote a text reply and an aligned batch of 3 rows.`
Run the [browser frame example](../../../foundation_wasm_ui/docs/scenarios/apps-and-frame-operations.md) to see how frame operations reach a view.
