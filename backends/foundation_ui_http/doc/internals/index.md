# Internals

[Crate manual](../index.md)

## Write a view response

`serve_view` wraps a request in `ViewRequest`, calls the handler, then writes through its retained `ViewSession`.
The session keeps the values that the view needs until the writer encodes the response.
The delivery layer sends the headers. It sends the body in parts with a size limit.

```mermaid
flowchart LR
    Request --> ViewRequest --> Handler --> Response --> ViewSession --> Writer
```

The route keeps the session until the writer completes.

## Extend the crate

| Change | Owner | Contract |
| --- | --- | --- |
| Add a response format | [Response](../../src/response.rs), [delivery](../../src/delivery.rs), and [HTML writer](../../src/html.rs) | Keep the format in the content type. Write the body in parts. Check incomplete writes and write errors. |
| Add action authorization | [Action route](../../src/action_route.rs) | Check the policy before you run the action. Check the action name and frame. |
| Add a live route | [Socket](../../src/socket.rs), [events](../../src/events.rs), and [live stream](../../src/live_stream.rs) | Keep the client session. Apply limits to stored updates and queued messages. Check the Todo route. [Server routes](../../../../examples/ui_todo/src/server.rs) |
