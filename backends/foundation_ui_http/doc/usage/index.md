# Usage

[Crate manual](../index.md)

## Write a response before starting a server

Use a native host context with its required services installed. This function exercises the same writer as a mounted route.

```rust
use foundation_ui_http::{http, Response, ViewRequest};

fn write_view(
    ctx: &http::Ctx,
    incoming: http::SimpleIncomingRequest,
    output: &mut impl std::io::Write,
) -> Result<(), Box<dyn std::error::Error>> {
    let request = ViewRequest::new(ctx, incoming)?;
    let view = foundation_ui_runtime::html! { <Text>{"Buy milk"}</Text> };
    request.session().body(Response::frame(view)).write_body(output)?;
    Ok(())
}
```

The output receives one view frame. Use the response fixture to inspect that frame in memory.
In a route, send it through the connection writer. [Response tests](../../tests/response.rs)

## Serve actions and live updates

Mount `ActionRegistryRouteHandler::new(registry)` for frame actions. Install an `ActionRequestPolicy` in the trusted request context.
The policy can reject the action before the dispatcher runs. The named route and the frame action must agree.
The response contains a length-prefixed frame when the dispatcher returns one. [Action route tests](../../tests/action_route.rs)

Mount `ActionSocketRoute` for binary WebSocket actions. Pass the same dispatcher used by the Hypertext Transfer Protocol (HTTP) action route.
For a separate feed, share the `EventDelivery` instance across its read and resume routes.
Set `DeliveryPrincipal` in trusted authentication middleware for both requests. [Live delivery](../../README.md#share-live-delivery)
