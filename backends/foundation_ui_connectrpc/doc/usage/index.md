# Usage

[Crate manual](../index.md)

## Send a hello on a configured client

Supply a generated client with a host-provided transport. Pass the current context, client capabilities, and frame limits.
The following function sends the first frame for that client.

```rust
use foundation_context::Ctx;
use foundation_ui_connectrpc::{v1, ConnectActionTransport};
use foundation_ui_runtime::{
    action::{ActionTransport, ManagerError},
    network::client_hello,
};
use foundation_ui_wire::{writer::ClientCaps, WireLimits};

async fn start(
    client: v1::ActionsClient,
    ctx: Ctx,
    caps: ClientCaps,
) -> Result<(ConnectActionTransport, Option<Vec<u8>>), ManagerError> {
    let hello = client_hello(&caps);
    let sender = ConnectActionTransport::new(client, ctx, caps, WireLimits::default());
    let reply = sender.send(hello).await?;
    Ok((sender, reply))
}
```

The hello reply contains a capabilities frame. Use `foundation_ui_runtime::network::server_capabilities` to check its status.
The transport retains the original hello when the server accepts it. Send action frames through the same transport after acceptance.
For browser JavaScript, enable `browser` on WebAssembly (Wasm) and construct `BrowserConnectSender` with the base address and Fetch function.
[Wire checks](../../src/lib.rs), [browser adapter](../../src/browser.rs)

## Register an application action service

Use the application dispatcher to handle incoming action frames. On the server, register the service with the Connect router.

```rust
use foundation_connectrpc::Router;
use foundation_ui_connectrpc::{v1, ActionService};
use foundation_ui_runtime::dispatch::Dispatcher;
use std::sync::Arc;

fn register(router: &mut Router, dispatcher: Arc<Dispatcher>) {
    v1::register_actions(router, Arc::new(ActionService::new(dispatcher)));
}
```

Mount the router handler on the generated procedure path. The same router can serve application data procedures.
[Application router](../../../../examples/ui_todo/src/server.rs)

## Call an ordinary data procedure

Use the existing data example to call `Todos.GetTodo` from Kotlin, Swift, or Rust.
Prepare the Todo browser assets before building the fixture because its example requires the `server` feature.
The example returns `Buy milk` for its documented identifier.
[Application procedure](../../README.md#call-an-application-procedure), [build preparation](../../../../examples/ui_todo/README.md#run-the-example), [data-only server](../../../../examples/ui_todo/tests/fixtures/data_server.rs)
