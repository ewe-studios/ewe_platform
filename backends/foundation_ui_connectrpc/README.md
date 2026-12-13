# Foundation UI over Connect

## Why

Use the Connect adapter to carry application data and user interface (UI) actions.
The application selects and owns its network session.
The service definition gives each request and reply a type.

[Crate manual](doc/index.md)

Connect is a remote procedure call (RPC) protocol. An application defines its messages and procedures in Protocol Buffers (Protobuf).
Swift, Kotlin and browser clients can use their own network sessions. Rust encodes and decodes each application message.

## Follow Todo's native client and server

Todo uses `foundation_ui_connectrpc` on the native host with its default features.
Todo enables its own `mobile` feature to include the native entry point.
The application also imports `foundation_connectrpc::{ClientOptions, Request, RpcCtx}`.
In `mobile::get_todo`, the Swift or Kotlin caller supplies the native HTTP client and base address.

~~~rust
let transport = Arc::new(foundation_ui_connectrpc::PlatformHttpTransport::new(client));
let todos = crate::todo_rpc::TodosClient::new(transport, &base_url, ClientOptions::new())
    .map_err(failed)?;
let reply = todos
    .get_todo(
        RpcCtx::client(Ctx::host()),
        Request::new(crate::todo_rpc::GetTodoRequest {
            id: id.to_string(),
            ..Default::default()
        }),
    )
    .await
    .map_err(failed)?
    .msg;
~~~

`Arc` shares the native transport. `Ctx` is the Foundation context type.
The application maps a failed request with `failed` and returns the reply title to the host.
The production server registers the generated Todo procedure and the UI action service on the same Connect router.

~~~rust
let actions = ActionRegistryRouteHandler::new(crate::server_registry()?);
let mut rpc = foundation_connectrpc::Router::new();
foundation_ui_connectrpc::v1::register_actions(
    &mut rpc,
    Arc::new(foundation_ui_connectrpc::ActionService::new(
        actions.dispatcher(),
    )),
);
crate::todo_rpc::register_todos(&mut rpc, Arc::new(services::Todos));
~~~

The application mounts each procedure path on its HTTP server.
Start the Todo server and pass the identifier of a stored item to read its title.
Use the [first Connect consumer](doc/getting-started/index.md) for a complete native client and server that negotiate UI capabilities.
[Native client](../foundation_ui_native/examples/ui_todo/src/mobile.rs#L142-L183), [server registration](../foundation_ui_native/examples/ui_todo/src/server.rs#L105-L125)

## Call an application procedure

The todo example defines `Todos.GetTodo`. Its request contains an identifier. Its reply contains an identifier and a title.
The native call exposes a typed error when the server cannot find the item.

Start the [Todo server](../foundation_ui_native/examples/ui_todo/README.md#run-the-example).
Pass a stored item's identifier to the Rust `get_todo` entry point above.
The server returns the same identifier and its title. It returns the `NotFound` status for a missing record.
[Native client type](../foundation_ui_native/src/rpc.rs), [Swift binding](../foundation_ui_native/examples/ui_todo/ios/Bridge/EweTodoCore.swift), [server procedure](../foundation_ui_native/examples/ui_todo/src/server/services.rs)

## Stream and cancel

Make one request to receive a stream of replies.
Call `receive` to wait for the next decoded message. Drop the stream to cancel the call.
A platform client holds one independent request handle per call.

The [Rust streaming example](../foundation_connectrpc/examples/server_streaming/main.rs) shows the server, generated client, and receive loop.

A custom host implements `PlatformHttpClient::exchange` and `PlatformExchange`.
Use `start` to send an upload within the size limit and receive the reply headers.
Use `read` to receive one part of the body or an end marker.
Use `close` to cancel pending work and release the request handle. Close each handle once.
The default upload limit is four megabytes. The default read size is 16 kibibytes.
Use `PlatformHttpTransport::with_config` for platform limits. Use `ClientOptions` for message limits and deadlines.
The platform exposes the response headers available through its network library. Browsers restrict some headers by origin.

## Exchange UI frames

The optional `Actions.Exchange` service reads one complete Foundation request frame.
Send a hello first. The hello tells the server which versions and controls the client supports.
Send the accepted hello again with each action. The server checks both frames.
The dispatcher selects the action handler and gives it the current request context.
The server must reply to the hello. It can omit the reply frame for an action.

The UI procedure schema is [actions.proto](proto/actions.proto). The ordinary todo schema is [todos.proto](../foundation_ui_native/examples/ui_todo/proto/todos.proto).
Use the generated `ActionsClient` with `ConnectActionTransport` to attach it to a Rust `NetworkApp`.
In the Todo browser host, open the page with `?rpc` to use Fetch.
On iOS, set `EWE_TODO_RPC=1`. On Android, set the intent extra `rpc=true`.
[Todo browser entry point](../foundation_ui_native/examples/ui_todo/web/app.js), [run Todo](../foundation_ui_native/examples/ui_todo/README.md#run-the-example)

## Doc

- [Connect overview](doc/index.md)
- [Call an action service](doc/getting-started/index.md)
  - [Exchange a UI hello over Connect](doc/getting-started/index.md#exchange-a-ui-hello-over-connect)
  - [Follow the Todo server and native client](doc/getting-started/index.md#follow-the-todo-server-and-native-client)
- [Send actions and request application data](doc/usage/index.md)
  - [Send a hello on a configured client](doc/usage/index.md#send-a-hello-on-a-configured-client)
  - [Register an application action service](doc/usage/index.md#register-an-application-action-service)
  - [Call an ordinary data procedure](doc/usage/index.md#call-an-ordinary-data-procedure)
