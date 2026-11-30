# Usage

[Crate manual](../index.md)

## Write a response before starting a server

Install the required services in the native host context. A mounted route uses the same writer as this function.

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

The writer sends one encoded view frame to the output. Read it with the wire crate when you need the decoded view.
In a route, send it through the connection writer.
See the [view request and writer](../../src/response.rs) or run the [view server](../getting-started/index.md#serve-a-view-over-http).

## Serve actions and live updates

Mount `ActionRegistryRouteHandler::new(registry)` for frame actions. Install an `ActionRequestPolicy` in the trusted request context.
The policy can reject the action before the dispatcher chooses its handler. Use the same action name in the path and frame.
When the handler returns a frame, the response starts with its byte length.

Mount `ActionSocketRoute` for binary WebSocket actions. Pass the same dispatcher used by the Hypertext Transfer Protocol (HTTP) action route.
For a separate feed, use the same `EventDelivery` for reading and resuming updates.
Set `DeliveryPrincipal` in trusted authentication middleware for both requests. [Live delivery](../../README.md#share-live-delivery)
