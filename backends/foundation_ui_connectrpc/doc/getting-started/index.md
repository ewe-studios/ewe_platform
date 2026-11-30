# Getting started

[Crate manual](../index.md)

Use a native Rust host and the default crate features. No network listener is necessary for this exercise.

```sh
cargo test --locked --profile uat -p foundation_ui_connectrpc --test exchange generated_stream_delivers_split_and_combined_messages_before_eof
```

The fixture gives a generated `ActionsClient` an in-memory platform client.
The action adapter sends a hello and checks the reply. The next action includes the original hello.
The same fixture checks that a generated data client receives stream messages before the end of the body.
[Exchange fixture](../../tests/exchange.rs)

In an application, register `ActionService` in the service router and mount its generated procedure.
The Todo server uses its existing dispatcher for this registration. [Todo server registration](../../../../examples/ui_todo/src/server.rs)
