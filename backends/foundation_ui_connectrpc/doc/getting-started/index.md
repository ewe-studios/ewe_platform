# Getting started

[Crate manual](../index.md)

## Exchange a UI hello over Connect

Use `foundation_ui_connectrpc` for the generated Actions service and its frame transport.
Use Connect, a remote procedure call (RPC) protocol, over native HTTP for this example.
Use the default features. The crate provides the Actions schema.
Install the Protocol Buffers compiler (`protoc`) so the build can read that schema.

Create an empty directory outside the framework checkout. Copy the checkout's `rust-toolchain.toml` into it.
Add this `Cargo.toml`.
Replace `/path/to/ewe_platform` with the absolute path to the framework checkout.

~~~toml
[package]
name = "first-ui-connect"
version = "0.1.0"
edition = "2024"

[profile.uat]
inherits = "dev"

[dependencies]
foundation_connectrpc = { path = "/path/to/ewe_platform/backends/foundation_connectrpc" }
foundation_context = { path = "/path/to/ewe_platform/backends/foundation_context" }
foundation_core = { path = "/path/to/ewe_platform/backends/foundation_core", features = ["multi"] }
foundation_netio = { path = "/path/to/ewe_platform/backends/foundation_netio" }
foundation_ui_connectrpc = { path = "/path/to/ewe_platform/backends/foundation_ui_connectrpc" }
foundation_ui_http = { path = "/path/to/ewe_platform/backends/foundation_ui_http" }
foundation_ui_runtime = { path = "/path/to/ewe_platform/backends/foundation_ui_runtime" }
foundation_ui_wire = { path = "/path/to/ewe_platform/backends/foundation_ui_wire" }
~~~

Add `src/main.rs`. The server and client use separate processes.

~~~rust
use foundation_connectrpc::{ClientOptions, ConnectRpcServe, H1Transport, Router};
use foundation_context::Ctx;
use foundation_netio::HttpClientBuilder;
use foundation_ui_connectrpc::{v1, ActionService, ConnectActionTransport};
use foundation_ui_http::{http, ActionRegistryRouteHandler};
use foundation_ui_runtime::{
    action::{ActionRegistry, ActionTransport},
    network::{client_hello, server_capabilities},
};
use foundation_ui_wire::{writer::ClientCaps, CapsStatus, WireLimits};
use std::{net::TcpListener, sync::Arc};

type Error = Box<dyn std::error::Error + Send + Sync>;

const ADDRESS: &str = "127.0.0.1:8182";

fn serve() -> Result<(), Error> {
    let listener = TcpListener::bind(ADDRESS)?;
    let mut app = http::shared::app::HttpApp::new_serve();
    let mut rpc = Router::new();
    let actions = ActionRegistryRouteHandler::new(ActionRegistry::new());
    v1::register_actions(&mut rpc, Arc::new(ActionService::new(actions.dispatcher())));
    app.router.at(
        v1::procedure::EXCHANGE,
        http::post(ConnectRpcServe::new(rpc.into_handler())),
    )?;
    println!("Listening on {ADDRESS}");
    app.server(ADDRESS)
        .serve_with_listener(&listener, &Arc::new(http::ShutdownSignal::new()));
    Ok(())
}

async fn call() -> Result<(), Error> {
    let network = Arc::new(H1Transport::new(HttpClientBuilder::new().build()));
    let client = v1::ActionsClient::new(
        network,
        &format!("http://{ADDRESS}/"),
        ClientOptions::new(),
    )?;
    let caps = ClientCaps::web_current();
    let limits = WireLimits::default();
    let hello = client_hello(&caps);
    let surface = caps.mount;
    let sender = ConnectActionTransport::new(client, Ctx::host(), caps, WireLimits::default());
    let reply = sender.send(hello).await?.ok_or("Missing capabilities reply")?;
    let negotiated = server_capabilities(&reply, &limits, surface)?;
    if negotiated.status != CapsStatus::Ok {
        return Err("Server requires a client update".into());
    }
    println!("UI capabilities accepted");
    Ok(())
}

#[foundation_core::valtron::valtron(seed = 0)]
async fn main() -> Result<(), Error> {
    let mode = std::env::args().nth(1);
    match mode.as_deref() {
        Some("serve") => serve(),
        Some("call") => call().await,
        _ => Err("Choose serve or call".into()),
    }
}
~~~

Start the server with `cargo run --profile uat -- serve`. Run `cargo run --profile uat -- call` in a second terminal.
Expect `UI capabilities accepted`. Stop the server with Ctrl+C.

The server owns the dispatcher. This dispatcher has an empty action registry, so the example only negotiates capabilities.
The caller owns the HTTP transport. `ConnectActionTransport` remembers the accepted hello and sends it with later actions.
Register application actions before calling them. See [action registration and ordinary data calls](../usage/index.md).

## Follow the Todo server and native client

Todo registers the same Actions service beside its own `Todos.GetTodo` procedure.
The iOS or Android host supplies its network client. Rust wraps it in `PlatformHttpTransport` and calls the generated `TodosClient`.
The procedure returns a record identifier and its title. The client sends this data call directly.
[Todo server registration](../../../foundation_ui_native/examples/ui_todo/src/server.rs#L105-L125), [native get_todo](../../../foundation_ui_native/examples/ui_todo/src/mobile.rs#L142-L183), [Todo schema](../../../foundation_ui_native/examples/ui_todo/proto/todos.proto)
