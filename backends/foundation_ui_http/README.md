# Foundation view routes

## Why

Use a server route to return a user interface (UI) view or update.
The server gives the handler the application services it needs.
Use live delivery to send later changes to a client.

[Crate manual](doc/index.md)

This crate serves a Foundation view over the Hypertext Transfer Protocol (HTTP).
The route handler reads the request and selects a response.
A frame is an encoded Foundation view or update.

## Serve Todo's open count

Todo enables the UI HTTP crate's `live-stream` feature for its feed.
The count route itself uses the base view API. This excerpt shows the complete route function and its imports.

```rust,ignore
use crate::TodoStore;
use foundation_ui_http::{Response, ViewRequest};

#[foundation_ui_http::get("/open-count")]
fn count_screen(req: ViewRequest) -> Result<Response, Error> {
    let state = req.require::<TodoStore>()?.snapshot();
    let count = state.items.iter().filter(|item| !item.done).count();
    Ok(Response::frame(screens::starter(count)))
}
```

Here `Error` is Todo's boxed server error and `screens` is its local view module.
The host installs the store in `app_with_context`. Its `register` function calls `router.mount(count_screen)?`.
Run the Todo server, then request `/open-count` to receive one Foundation view frame.

~~~sh
curl --fail --dump-header /dev/stderr http://127.0.0.1:8180/open-count | xxd -l 8
~~~

Look for `application/vnd.ewe.frame` in the headers and `EWF1` in the encoded view.
Use the [first HTTP consumer](doc/getting-started/index.md) to start a smaller server and read its response in a browser.
[Host setup](../foundation_ui_native/examples/ui_todo/README.md#run-the-example), [count handler](../foundation_ui_native/examples/ui_todo/src/server.rs#L47-L52), [mount call](../foundation_ui_native/examples/ui_todo/src/server.rs#L129-L133)

## Read application services in a route

~~~rust
use foundation_ui_http::{get, Response, ViewError, ViewRequest};
use foundation_ui_runtime::html;

struct Settings { title: String }

#[get("/initial")]
fn initial(request: ViewRequest) -> Result<Response, ViewError> {
    let settings = request.require::<Settings>()?;
    Ok(Response::frame(html! { <Text>{settings.title.as_str()}</Text> }))
}
~~~

Register the handler with `router.mount(initial)?`.
The client receives one raw frame and replaces its own view.
Use `request.render_context()` to collect changes for an existing view. Pass that context to `Response::frame`.

Use `Response::html(tree)` for Hypertext Markup Language (HTML).
Use `Response::json(value)` for JavaScript Object Notation (JSON).
A handler can select different formats for different requests.

To write a view to your own byte writer, construct a `ViewRequest` and keep its `session()`.
Call `initial.respond(request).await?` to inspect the selected `Response`.
Read the media type with `response.media_type()`.
Use `session.body(response).write_body(&mut writer)?` to render to any byte writer.

Install the state signer and any shared node identifier allocator in the host context.
Middleware runs before the route. It can verify and store a client's supported controls.
If no middleware stores these details, the route reads the `x-ewe-hello` request header.
If neither source supplies them, the route uses the current web controls.

### Serve a signed view

Use `Response::frame((tree, state))` when a control in the tree contains a state marker.
The writer signs the state to let the server check it on later requests.
This template returns the view and its state together.

~~~rust
use foundation_ui_http::Response;
use foundation_ui_runtime::html;

fn counter(value: u32) -> Response {
    Response::frame(html! { state = value, <Text primal::state>{value}</Text> })
}
~~~

Use `request.signals()` to create reactive values for one request.
The writer keeps those values until it sends the body. It applies their pending changes before writing.

### Mount an action registry

~~~rust
use foundation_ui_http::{ActionRegistryRouteHandler, http::{shared::app::HttpApp, Serve}};
use foundation_ui_runtime::action::ActionRegistry;
use std::sync::Arc;

fn app(registry: ActionRegistry) -> Result<HttpApp<Arc<dyn Serve>>, Box<dyn std::error::Error>> {
    let mut app = HttpApp::new_serve();
    app.router.mount(ActionRegistryRouteHandler::new(registry))?;
    Ok(app)
}
~~~

The handler accepts POST requests at `/action` and `/action/*`.
A named path must agree with the action name inside the frame.
The handler reads one frame and puts its byte length before the reply frame.
Install an `Arc<dyn ActionRequestPolicy>` in the host or middleware context to check requests before dispatch.

### Share live delivery

Mount `ActionSocketRoute::new(dispatcher.clone())` to serve binary WebSocket actions at `/socket`.
Each screen negotiates its own session. An action reply returns to that screen.
Install `SubscriptionReplay` in the request context to select the streams that the caller can read.

Register the same `EventDelivery` instance for GET and POST on the feed path.
The GET opens a connection for server updates. Its hello header tells the server which controls the client supports.
Use the Accept header `text/event-stream` for server-sent events or `application/primal-frame` for length-prefixed frames.
An authenticated POST can resume one subscription on that connection.
Set `DeliveryPrincipal` from trusted authentication middleware on both requests.

## Doc

- [View routes overview](doc/index.md)
- [Serve a view and read the reply](doc/getting-started/index.md)
  - [Serve a view over HTTP](doc/getting-started/index.md#serve-a-view-over-http)
  - [Follow the Todo count route](doc/getting-started/index.md#follow-the-todo-count-route)
- [Write responses and serve actions](doc/usage/index.md)
  - [Write a response before starting a server](doc/usage/index.md#write-a-response-before-starting-a-server)
  - [Serve actions and live updates](doc/usage/index.md#serve-actions-and-live-updates)
