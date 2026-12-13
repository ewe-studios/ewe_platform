# Usage

[Crate manual](../index.md)

## Send a hello on a configured client

Give the generated client a transport that uses your host network session.
Pass the context, the controls that the client supports, and the frame limits.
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
The transport keeps the original hello if the server accepts it. Then send action frames on that transport.
For browser JavaScript, enable `browser` on WebAssembly (Wasm).
Pass the server base address and Fetch function to `BrowserConnectSender`.
[Wire checks](../../src/lib.rs), [browser adapter](../../src/browser.rs)

## Register an application action service

Give the action dispatcher to the service. The dispatcher selects the handler for each incoming action.
Register the service on the server router.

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
[Application router](../../../foundation_ui_native/examples/ui_todo/src/server.rs)

## Call an ordinary data procedure

Start the [Todo server](../../../foundation_ui_native/examples/ui_todo/README.md#run-the-example).
Pass a stored item’s version 4 universally unique identifier to the native `get_todo` function.
It calls the generated `TodosClient` and returns the item’s identifier and title.
For a malformed identifier, the native function returns `TodoServiceError::Failed` before it sends a request.
For a valid identifier with no stored item, the server returns `NotFound`. The native function reports `TodoServiceError::NotFound`.
[Native Rust caller](../../../foundation_ui_native/examples/ui_todo/src/mobile.rs#L142-L183), [server handler](../../../foundation_ui_native/examples/ui_todo/src/server/services.rs)
