# Getting started

[Crate manual](../index.md)

## Serve a view over HTTP

Use the native `foundation_ui_http` crate for Hypertext Transfer Protocol (HTTP) routes.
Use `foundation_ui_runtime` for the view template.
The example uses Hypertext Markup Language (HTML). It returns one heading to an ordinary browser.
Use the default package features. The route generates the entire page from its template.

Create an empty directory outside the framework checkout. Copy the checkout's `rust-toolchain.toml` into it.
Add this `Cargo.toml`.
Replace `/path/to/ewe_platform` with the absolute path to the framework checkout.

~~~toml
[package]
name = "first-ui-http"
version = "0.1.0"
edition = "2024"

[profile.uat]
inherits = "dev"

[dependencies]
foundation_core = { path = "/path/to/ewe_platform/backends/foundation_core", features = ["multi"] }
foundation_ui_http = { path = "/path/to/ewe_platform/backends/foundation_ui_http" }
foundation_ui_runtime = { path = "/path/to/ewe_platform/backends/foundation_ui_runtime" }
~~~

Add `src/main.rs`.

~~~rust
use foundation_ui_http::{get, http, Response, ViewError, ViewRequest};
use foundation_ui_runtime::html;
use std::{net::TcpListener, sync::Arc};

struct Greeting(&'static str);

#[get("/hello")]
fn hello(request: ViewRequest) -> Result<Response, ViewError> {
    let greeting = request.require::<Greeting>()?;
    Ok(Response::html(html! { <h1>{greeting.0}</h1> }))
}

#[foundation_core::valtron::valtron(seed = 0)]
fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let address = "127.0.0.1:8181";
    let listener = TcpListener::bind(address)?;
    let mut app = http::shared::app::HttpApp::new_serve();
    app.context().store(Greeting("Hello from Ewe"));
    app.router.mount(hello)?;
    println!("Open http://{address}/hello");
    app.server(address)
        .serve_with_listener(&listener, &Arc::new(http::ShutdownSignal::new()));
    Ok(())
}
~~~

Run `cargo run --profile uat` from the new directory. From a second terminal, send one request.

~~~sh
curl --fail --include http://127.0.0.1:8181/hello
~~~

Expect status 200 and the `text/html` content type. The body contains a heading with the text “Hello from Ewe”.
Stop the server with Ctrl+C.

The application owns the listener and greeting. It stores the greeting in the host context before serving requests.
The route reads that value from its request context. The response writer converts the view tree to HTML.
A Foundation client can use `Response::frame(view)` instead. It receives an encoded view it can mount in its renderer.
See [response formats and actions](../usage/index.md) for the next step.

## Follow the Todo count route

Todo creates its application with `HttpApp::with_context(ctx)`.
It installs a shared `TodoStore` and mounts `count_screen` in [the route registration](../../../foundation_ui_native/examples/ui_todo/src/server.rs#L129-L133).
The route reads the store, counts open records, and passes the view from `screens::starter(count)` to `Response::frame`.
The Todo response goes to a Foundation renderer.
[Todo server and count handler](../../../foundation_ui_native/examples/ui_todo/src/server.rs#L47-L52)
