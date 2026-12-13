# User interface state signers

## Why

I want to define what an application action does in one place.
The registry keeps action declarations. The dispatcher uses them to route the event to a handler. The handler verifies state and updates a named part of the view.
That gives me a path to test the action from the event to the reply.

### Replace Todo's open count

Todo counts incomplete items after it applies a delivery. It then queues a replacement for the named count in the receiving view.

```rust,ignore
use foundation_ui_runtime::action::{ActionResult, Context};
use foundation_ui_runtime::view::{place, template_types::Html, PlacementKind, Target};

fn replace_open_count(ctx: &Context, open_items: usize) -> ActionResult {
    let tree: Html = crate::shared::open_count(open_items);
    place(
        ctx,
        ctx.receiver(),
        PlacementKind::Swap,
        Target::from("#open-count"),
        None,
        Some(tree),
        None::<&()>,
    )
}
```

This specializes Todo's shared `replace` helper to one output. The action context provides the receiver for the current view. The leading `#` selects an element with that identifier. Todo's replacement keeps its `id`, so the next update can find it. The browser enables `action-browser` through Todo's `web` feature. The mobile host enables `action-mobile` through `mobile`.
[Production count update and replacement](../foundation_ui_native/examples/ui_todo/src/shared/mod.rs) · [Todo features](../foundation_ui_native/examples/ui_todo/Cargo.toml)

[Manual](doc/index.md)

A signer authenticates serialized state. The host installs the signer in its context at startup. Components use the context to sign state.
The renderer stores the resulting bytes on the marked control and returns them on submit.
The host verifies the returned bytes before decoding the component state.

| Signer | What the recipient can read |
|---|---|
| `HmacStateSigner` | The original body. A keyed hash (HMAC-SHA256) authenticates the header, time window, binding and body. |
| `ChaChaStateSigner` | A format identifier, key identifier, nonce, ciphertext and authentication tag. The timestamps and body are encrypted. |
| Application implementation of `StateSigner` | The application chooses the format. The wire copies its bytes unchanged. |

## A readable counter

The host supplies a secret 32-byte key. Hosts that verify each other's state need compatible keys.
This runnable example generates a key for a single run. The request handler obtains Alice's identifier from its authenticated session.

```rust
use std::sync::Arc;
use foundation_compact::rng::Rng;
use foundation_context::Ctx;
use foundation_ui_runtime::state::{
    install_state_signer, sign_state, verify_state, with_state_binding, HmacStateSigner, StateConfig,
};

let base = Ctx::try_host()?;
let mut key = [0; 32];
base.rng().lock().unwrap().fill_bytes(&mut key);
install_state_signer(&base, Arc::new(HmacStateSigner::new(key, StateConfig::default())?));

let render = with_state_binding(&base, b"Alice")?;
let signed = sign_state(&render, br#"{"count":4}"#)?;
let submit = with_state_binding(&base, b"Alice")?;
assert_eq!(verify_state(&submit, &signed)?, br#"{"count":4}"#);
assert!(verify_state(&base, &signed).is_err());
# Ok::<(), Box<dyn std::error::Error>>(())
```

A context clone shares its entries. `with_state_binding` makes a separate request context. It shares the signer, clock, and random source.
A persistent host can reuse its main context for every call. Use the base context for public state. An absent binding differs from an empty binding.

## A private counter

This example uses the host context for public access to an encrypted counter. Each issue draws a fresh nonce.

```rust
use std::sync::Arc;
use foundation_compact::rng::Rng;
use foundation_context::Ctx;
use foundation_ui_runtime::state::{
    install_state_signer, sign_state, verify_state, ChaChaStateSigner, StateConfig,
};

let ctx = Ctx::try_host()?;
let mut key = [0; 32];
ctx.rng().lock().unwrap().fill_bytes(&mut key);
install_state_signer(&ctx, Arc::new(ChaChaStateSigner::new(key, StateConfig::default())?));
let body = br#"{"count":4}"#;
let first = sign_state(&ctx, body)?;
let second = sign_state(&ctx, body)?;
assert_ne!(first, second);
assert_eq!(verify_state(&ctx, &second)?, body);
# Ok::<(), Box<dyn std::error::Error>>(())
```

Both built-in signers default to a 24-hour lifetime and a 4096-byte body limit. Configure these with `StateConfig::ttl` and `max_body_bytes`.
The expiry instant is excluded. Both signers verify using the clock in the supplied context.
Use `from_key_ring` to issue with the current key and accept a previous key during rotation.
Use separate keys for separate purposes. `Ctx::try_host()` reports an error when it cannot obtain entropy.
Choose the compact WebAssembly host backend that matches the embedding application. Fixed seeds are for tests.

Use the [request context](src/action/context.rs) for separate page and submit requests.

## Format and verification

The readable format starts with `EWH1`. The private format starts with `EWC1`.
The signer authenticates the binding's presence and length as well as its contents.
Renderers carry these bytes in `AttachState.state` and `ActionRequest.state` without parsing their format.
The older `EWS1` fixtures remain readable through the wire crate’s independent `read_signed_state` function.

A signed row identifier tells the handler which row to load. The application checks current permissions and decides whether stale state is acceptable.
The signer can also protect a complete counter value when the application chooses that policy.

## Register and run an action

An action receives the state attached to the control that triggered it. The registry entry selects the Rust type used to decode that state.
The host authenticates the request and supplies the context. A persistent host can reuse that context for many calls.
Each call has a separate output receiver.

This action saves a new counter value on the triggering node. It sends no view change.

```rust
use foundation_ui_runtime::action;
use foundation_ui_runtime::action::{ActionRegistry, ActionResult, Context, Interaction};

#[action(server)]
async fn increment(ctx: &Context, event: Interaction<u32>) -> ActionResult {
    ctx.receiver().state(event.node_id, &event.state.saturating_add(1))
}

let mut registry = ActionRegistry::new();
registry.register(increment)?;
# Ok::<(), foundation_ui_runtime::action::RegistrationError>(())
```

The attribute turns the function into a value named `increment`. The application registers that value once.
The registry decodes verified state as the type inside `Interaction<T>`. Use `Interaction<()>` for an action without state.

| Attribute | Where the action can run |
|---|---|
| `#[action]` | Prefer the local host. Allow an advertised server implementation as a fallback. |
| `#[action(server)]` | Server |
| `#[action(host)]` | Local host |
| `#[action(host, web)]` | Local host on a web surface |
| `#[action(server, mobile)]` | Server for a mobile surface |

Either explicit origin accepts the optional `web` or `mobile` scope.

The manager takes a reference such as `server:increment`, the triggering node, its input and its signed bytes.
A transport returns `Some(frame)` for an immediate reply or `None` after a socket accepts the message.
A client without the implementation can declare an unqualified action with `registry.declare(None, "add_todo", Scope::All)?`.
The manager can then route it to an advertised server implementation.

The host checks the reference and selects the entry with `registry.get(origin, name, surface)?`.
It passes the context, entry, surface, trusted render target and owned request to `invoke_action`.
The helper verifies the attachment before the registry decodes it. An action with state type `()` accepts an absent attachment.
On success, `encode_updates` signs queued state and writes one frame.

### Read a host service from an action

The host stores a service with `host.store(TitleLimit(80))`. Each action can read it from its call context.

```rust
use foundation_errstacks::ErrorTrace;
use foundation_ui_runtime::{action, action::{ActionError, ActionResult, Context, Interaction}};
use foundation_ui_wire::ErrorCode;

struct TitleLimit(usize);

#[action]
async fn validate_title(ctx: &Context, event: Interaction<()>) -> ActionResult {
    if let Some(limit) = ctx.get::<TitleLimit>() {
        if event.input_value.chars().count() > limit.0 {
            return Err(ErrorTrace::new(ActionError::new(ErrorCode::ActionFailed, "Title exceeds the limit")));
        }
    }
    Ok(())
}
```

A call to `ctx.set(value)` replaces the service for both handles.
Use `ctx.inner()` when a function takes a reference to the host `Ctx`.

### Render the updated list

A shared page function renders the initial list and the result of each action.

```rust
use foundation_ui_runtime::{action, html};
use foundation_ui_runtime::action::{ActionResult, Context, Interaction};
use foundation_ui_runtime::view::template_types::Html;
use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize)]
struct TodoList { items: Vec<String> }

fn todo_row(item: &String) -> Html {
    html! { <Text>{ item.as_str() }</Text> }
}

#[action]
async fn add_todo(ctx: &Context, event: Interaction<TodoList>) -> ActionResult {
    let mut list = event.state;
    list.items.push(event.input_value);
    todo_page(ctx, &list)
}

fn todo_page(ctx: &Context, list: &TodoList) -> ActionResult {
    let out = ctx.receiver();
    html! { ctx, out, Some(list),
        <Stack>
            <TextInput primal::state on:submit={add_todo} />
            <List>{list.items.iter().map(todo_row)}</List>
        </Stack>
    };
    Ok(())
}
```

The page handler and action use the same render function. The root and the marked input each receive the same signed snapshot.
The next submit carries the bytes on the input. Ordinary element attributes remain application data.

Use `SearchInput` when a query filters content as the user types.
The change action receives the current query. Clearing the field sends an empty string.
Vocabulary version 13 adds this control. Older clients receive a `TextInput`.

Register a host action named `search_todos` before installing the view.

```rust
use foundation_ui_runtime::html;

let query = "milk";
let _input = html! { <SearchInput id="todo-search" a11y_label="Search todos"
    placeholder="Search todos" value={query.to_owned()} on:change="host:search_todos"/> };
```

If the action queues state and then returns an error, the host receives the error and drops the queued output.
For example, a title check can return `Err(ErrorTrace::new(ActionError::new(ErrorCode::ActionFailed, "Enter a todo title")))`.
The client retains its previous view and attachment. The integration test exercises this case while another caller completes a submit.

### Place a view at a specific target

A pure `html! { <Text>Milk</Text> }` returns an owned template. It writes no output.
The form with a context and receiver writes the complete tree and returns its root identifier in `Html.runtime_id`.
An action render replaces its trusted component root. An initial render creates the nodes.
Use `view::mount` to attach a pure tree below an existing parent.

```rust
use foundation_ui_runtime::{html_add, html_remove};
use foundation_ui_runtime::action::{ActionResult, Context};

fn update_rows(ctx: &Context) -> ActionResult {
    let out = ctx.receiver();
    html_remove! { "#old-row", ctx, out }?;
    html_add! { "#todo-list", ctx, out, <Text id="milk-row">Buy milk</Text> }?;
    Ok(())
}
```

The targeted macros queue one placement each. The receiver writes all placements to the same response frame.
`html_swap!` replaces the target. `html_add_before!` and `html_add_after!` take a parent and an optional child.
A missing child argument selects the first or last position. A missing named target skips its placement.
Node identifiers work across platforms. Web renderers also accept selector strings.

Install `view::ViewIds::new(first_free_id)` on the base context before deriving request contexts for one mounted view.
All writers for that view must allocate distinct identifiers. Install a shared allocator with `ViewIds::with_allocator` when multiple hosts write into the view.
A single context without this entry starts its own sequence at one.
Install a `view::TokenTable` in the context when templates use named color or font tokens.

## Negotiate a connection and dispatch an action

Build one dispatcher at startup. Pass the caller’s context on each request.
The hello reply advertises callable server actions for the client’s surface. Keep the accepted connection for that stream.

This transport adapter sends a hello followed by a stateless action. The renderer supplies the triggering node handle. The action returns the `MessagePack` value `true` to that control.

```rust
use std::sync::Arc;
use foundation_context::Ctx;
use foundation_ui_runtime::action;
use foundation_ui_runtime::action::{ActionRegistry, ActionResult, Context, Interaction, Origin};
use foundation_ui_runtime::dispatch::{DispatcherBuilder, HelloOutcome};
use foundation_ui_wire::{
    finish_frame, read_frame, ActionRequestT, ClientHelloT, FrameKindT, FrameRequestT, FrameT,
    MountSurface, Platform, WireLimits, SCHEMA_VERSION,
};
use foundation_ui_wire::vocab::VOCABULARY_VERSION;

#[action(server)]
async fn confirm(ctx: &Context, event: Interaction<()>) -> ActionResult {
    ctx.receiver().data(event.node_id, vec![0xc3]);
    Ok(())
}

fn encode(request: FrameRequestT, stream: u64, sequence: u64) -> Vec<u8> {
    let mut frame = FrameT::default();
    frame.schema_version = SCHEMA_VERSION;
    frame.stream_id = stream;
    frame.sequence_id = sequence;
    frame.kind = FrameKindT::FrameRequest(Box::new(request));
    finish_frame(&frame).unwrap()
}

async fn dispatch_confirm(trigger: u32) {
    let ctx = Ctx::try_host().unwrap();
    let mut registry = ActionRegistry::new();
    registry.register(confirm).unwrap();
    let dispatcher = DispatcherBuilder::new(Origin::Server, Arc::new(registry)).build();

    let mut hello = ClientHelloT::default();
    hello.platform = Platform::Web;
    hello.mount = MountSurface::Web;
    hello.vocabulary_version = VOCABULARY_VERSION;
    let mut request = FrameRequestT::default();
    request.hello = Some(Box::new(hello));
    let (connection, caps_frame) = match dispatcher.hello(&ctx, &encode(request, 0, 0)).unwrap() {
        HelloOutcome::Accepted { connection, caps_frame } => (connection, caps_frame),
        HelloOutcome::UpdateRequired { .. } => return,
    };
    let caps = read_frame(&caps_frame, &WireLimits::default()).unwrap();
    assert_eq!(caps.sequence_id(), 0);

    let mut action = ActionRequestT::default();
    action.action = Some("server:confirm".into());
    action.node_id = trigger;
    let mut request = FrameRequestT::default();
    request.action = Some(Box::new(action));
    let input = encode(request, connection.stream_id(), 1);
    let reply = dispatcher.dispatch(&ctx, &connection, &input).await;
    let frame = read_frame(&reply, &WireLimits::default()).unwrap();
    let result = frame.kind_as_frame_message().unwrap();
    assert_eq!(result.ack(), 1);
    assert_eq!(result.messages().unwrap().get(0).data().unwrap().target_node(), trigger);
}
```

For an authenticated action, pass the context that holds the verified user and bound signer.
If the action renders a component, the host stores `RenderTarget(component_root)` in that request context.
The action reads it through `ctx.state_root()`. The submitting control supplies its own signed attachment.
A persistent host can keep one context and use its own table of component roots for each call.

```rust
# use std::sync::Arc;
# use foundation_ui_runtime::{action::{ActionRegistry, Origin}, dispatch::DispatcherBuilder};
# fn build(
#     registry: Arc<ActionRegistry>,
#     bindings: Vec<(&'static str, u32, u32)>,
# ) -> foundation_ui_runtime::dispatch::Dispatcher {
DispatcherBuilder::new(Origin::Server, registry)
    .render_target(move |_, action, trigger| {
        bindings.iter().find(|&&(name, node, _)| name == action && node == trigger)
            .map(|&(_, _, root)| root)
    })
    .build()
# }
```

The renderer provides each triggering handle and root handle. The transport adapter associates them with the action name.

For independent requests, use `Connection::stateless(caps, surface, stream_id)`. A negotiated connection also checks request order.
A local host can give its dispatcher and context to `LocalDispatcher` and install that transport on the action manager.
The replica test sends a signed counter between two independently configured hosts.

### Select one branch

Use `Either` inside `html!` to select children at render time.
The condition accepts a Rust boolean expression. False selects `Left`. True selects `Right`.

```rust,ignore
html! {
    <Stack>
        <Either condition={local}>
            <Left><Button on:tap={toggle_todo}>Toggle</Button></Left>
            <Right><Button on:tap={toggle_local_todo}>Toggle</Button></Right>
        </Either>
    </Stack>
}
```

Supply each branch once. A branch can contain multiple children or use an empty tag such as `<Left/>`.
Rust checks both branches at compile time. Each render evaluates the condition once and builds only the selected children.
The wire frame contains those children in source order. Each child keeps its action and state bindings.
When a frame renders `Either` as its root, the selected branch must supply one root element.
Place `Either` inside a container when a branch supplies several siblings or no children.

### Defer a signed render

A pure template can carry its tree and state to a response writer.

~~~rust
use foundation_ui_runtime::html;
let (tree, state) = html! { state = 3_u32, <Text primal::state>Counter</Text> };
assert_eq!(state, 3);
assert!(tree.tag.is_some());
~~~

A full view uses the receiving mount. Set an `id` such as `id="todo-list"` on a region that later actions update.
Use `Target::from("#todo-list")` to select it.

## Connect a Rust application to a server

The application supplies its local context, registry and server sender.

```rust,ignore
use foundation_ui_runtime::network::NetworkApp;

let app = NetworkApp::builder(ctx, actions, caps, surface)
    .with_server_transport(sender)
    .build();
app.connect().await?;
let reply = app.trigger("server:save", event).await?;
```

An immediate hello reply supplies the server action names. For a deferred reply, call `app.receive_capabilities(&bytes)?` when it arrives.
A local action uses the supplied context and runs without a network request.

### Typed action input

Use `Interaction<S>` for text. Its `input_value` is a String. An empty field gives an empty string.
Use `Interaction<S, E>` when the caller supplies a value of type `E`. The host verifies `state` separately.

```rust
use foundation_ui_runtime::action;
use foundation_ui_runtime::action::{
    ActionManager, ActionRegistry, ActionResult, Context, Interaction, ManagerError,
    RegistrationError, TriggerEvent,
};

#[derive(serde::Serialize, serde::Deserialize)]
struct AddItem { title: String, list_id: u64 }

#[action(server)]
async fn add_item(ctx: &Context, event: Interaction<(), AddItem>) -> ActionResult {
    ctx.store((event.input_value.list_id, event.input_value.title));
    Ok(())
}

fn register(registry: &mut ActionRegistry) -> Result<(), RegistrationError> {
    registry.register(add_item)
}

async fn submit(manager: &ActionManager, trigger: TriggerEvent) -> Result<Option<Vec<u8>>, ManagerError> {
    let value = AddItem { title: "Buy milk".into(), list_id: 7 };
    manager.trigger_structured("server:add_item", trigger, &value).await
}
```

Here `trigger` contains the event name, source node and its signed state.
The manager checks the negotiated vocabulary before sending structured input to a remote peer.
The dispatcher returns `InvalidInput` when decoding fails. The handler runs only after a successful decode.

## Select a view or an element

Vocabulary version 11 shares element names across the browser, Swift, and Kotlin.
Use `id` on any shared element. The name starts with an ASCII letter or underscore.
The other characters can include letters, digits, hyphens, and underscores.
Portable names use literal characters. Use `Target::Css` when a browser selector needs CSS escaping.

```rust
use foundation_ui_runtime::action::{ActionResult, Context};
use foundation_ui_runtime::{html_add, html_remove, html_swap};

fn update(ctx: &Context) -> ActionResult {
    let out = ctx.receiver();
    html_add! { ctx, out, <Text id="status">Ready</Text> }?;
    html_swap! { "#status", ctx, out, <Text id="status">Saved</Text> }?;
    html_add! { "view#editor", ctx, out, <Text>Draft</Text> }?;
    html_remove! { "sheet#details", ctx, out }?;
    Ok(())
}
```

The first call appends to the receiving view. A full initial response replaces the content of that view.
The second call replaces one named element. A replacement may reuse names inside the outgoing subtree.
The third call selects a registered view. The fourth checks that the selected element is a bottom sheet.
`BottomSheet` is the markup tag. Its portable selectors accept `sheet` or `bottom-sheet`.
An independent update with several registered views needs an explicit destination.
A missing target, duplicate name, or wrong type leaves the existing content in place.

## Publish a recoverable snapshot

Use one transaction or lock for a state change and its stream publication.
When the initial handler runs, read the owned state and its committed cursor under the same lock.
Release the lock before rendering the state. Set `data-resume-from` on the corresponding replayable `mount-stream`.
A client can then install this snapshot and request only the updates that follow its cursor.

### Build roles for actions

The runtime selects action bodies for each output. Each output keeps every declaration for shared markup and registration.
The browser and mobile roles compile their own host handlers. The server role compiles server handlers for all allowed callers.
The registry checks the caller surface before it dispatches a request.

Select roles with the runtime Cargo features `action-browser`, `action-mobile`, and `action-server`.
Explicit features combine and override automatic target selection.
With no explicit role, WebAssembly selects browser. Android and iOS select mobile.
Other native targets select all roles for local development.
Desktop binding generation uses the mobile role. A production server build uses the server role.

Place platform imports inside the annotated function. Enable platform libraries with the same Cargo features that select the artifact.
Use one registration list on every output. Both `register` and `register_for` accept declarations whose implementations belong to another role.

## Doc

- [Action runtime overview](doc/index.md)
  - [Targets and features](doc/index.md#targets-and-features)
  - [Topics](doc/index.md#topics)
- [Replace a named count](doc/getting-started/index.md)
  - [Use it in an application](doc/getting-started/index.md#use-it-in-an-application)
  - [Replace one named count](doc/getting-started/index.md#replace-one-named-count)
- [Register actions and place updates](doc/usage/index.md)
  - [Register and dispatch an action](doc/usage/index.md#register-and-dispatch-an-action)
  - [Apply a named update](doc/usage/index.md#apply-a-named-update)
