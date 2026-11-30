# foundation_wasm_ui

## Why

I use this crate to take a Rust web screen from a template to a browser update.
A signal stores a value and tracks who reads it. The renderer applies the resulting operations in frame order.
I can follow the same flow when I add a view or connect it to a service.

### Install a browser action host

The Todo browser calls this Rust export after the WebAssembly guest loads. The export installs the actions that the browser handles locally.

```rust
use foundation_context::Ctx;
use foundation_wasm_ui::actions::LocalApp;

fn install_todo_host(ctx: Ctx, skip_root_migration: u32) -> Result<(), u32> {
    let env = foundation_core::env::wasm(&ctx).map_err(|_| 3u32)?;
    ctx.store(env);
    crate::install_cache(&ctx);
    crate::install_view_services(&ctx, foundation_ui_runtime::action::Origin::Host)
        .map_err(|_| 1u32)?;
    let actions = crate::host_registry().map_err(|_| 2u32)?;
    let app = LocalApp::builder(ctx.clone(), actions);
    if skip_root_migration == 0 {
        app.on_boot(crate::shared::pending::records::migrate(ctx)).install();
    } else {
        app.install();
    }
    Ok(())
}
```

This extracts the body of `init_todo_host`. The export calls `Ctx::try_host()` and passes whether the service has a different origin. This keeps the legacy migration on its original service. Build Todo with `--target wasm32-unknown-unknown --no-default-features --features web`. The browser then routes local events such as opening the add dialog through the installed host.
[Todo Rust browser export](../../examples/ui_todo/src/web.rs) · [Application boot](../../examples/ui_todo/web/app.js) · [Todo features](../../examples/ui_todo/Cargo.toml)

[Manual](doc/index.md)

Build reactive web interfaces in Rust. Templates queue generated operations.
A flush sends queued operations in one frame with the identifier `EWF1`. The browser applies its operations in order.

```rust
use foundation_wasm_ui::{html, App};

let app = App::new();                 // Use the EWF1 frame writer.
let (ctx, receiver) = app.context();

let (count, set_count) = ctx.signal(0i64);
let _ui = html! { ctx, receiver,
    <button primal:onclick={set_count}>"Count: " {count.get()}</button>
};
app.stabilize()?;                     // Send the complete update.
```

Each call to `set_count.set(n)` updates the slot that reads the count. The runtime sends one `SetText` operation.

---

## Start here

Follow the [browser tutorial](./docs/getting-started.md). It starts with a small screen and shows how a native server updates a browser.

## What you can build

- **Reactive client UIs** — signals, fine-grained updates, keyed lists, conditionals.
- **Reusable components** — plain functions returning `Html`, with typed slots.
- **Scoped styles.** Generate styles from design tokens with `theme!{}`. Limit the styles to the component.
- **Server pages.** Render the initial Hypertext Markup Language (HTML) from the same templates.
- **Live server-driven UIs** — a native `App` streams DOM updates to many browsers
  over a server stream. The default broadcaster sends bare EWF1 frames.
- **Ready-made headless components** — see
  **[`foundation_ui_components`](../foundation_ui_components/README.md)** (dialog,
  select, field, menu, …): provides behavior and data attributes. The application supplies the styles.

## Documentation

| Guide | What it covers |
|-------|----------------|
| [Getting started](./docs/getting-started.md) | The zero-to-100 tutorial |
| [The `html!` macro](./docs/html-macro.md) | Template syntax: forms, slots, attribute kinds |
| [Reactivity & events](./docs/reactivity-and-events.md) | Signals, two-way binding, `<Show>`/`<For>` |
| [Composition](./docs/composition.md) | Components, `Slot`/`Render`, `mount_*` |
| [Theming & scoped styles](./docs/theming.md) | `theme!{}`, utility scales, scoped CSS |
| [Server, protocols & fullstack](./docs/server-and-protocols.md) | Wire protocols, `App::server`, and the server broadcaster |
| [Browser runtime](src/runtime.rs) | The Rust types that send browser view updates |
| [Shipping](./docs/shipping.md) | Cargo features, Wasm packaging, and limits |

## Install

```toml
[dependencies]
foundation_wasm_ui = { workspace = true }
```

`#![no_std]` on wasm32. The frame protocol is the default.
`embedded-js` exposes the runtime JS as `&str` consts for bundler-less serving.

---

See the [browser frame specification](../../specifications/completed/69-foundation-ui-v2/features/09-web-frame-applicator/feature.md)
and the [behaviour matrix](../../specifications/completed/69-foundation-ui-v2/features/16-behaviour-matrix/feature.md).

## Browser actions

Install the frame reader before wiring a server or browser action. Serve its JavaScript modules from the same directory.

```js
import * as ui from "./foundation-wasm-ui.js";
import * as behaviours from "./foundation-ui-behaviours.js";
import {installFrameRuntime} from "./foundation-ui-frames.js";
import {FetchActionTransport, JsActionRegistry, installActionRuntime} from "./foundation-ui-actions.js";

const frames = installFrameRuntime(ui);
const registry = new JsActionRegistry();
registry.declare("server", "add_todo");
registry.registerHost("notify", ({node}) => node.focus());
const server = new FetchActionTransport({
  url: "/action",
  hello: () => manager.hello(),
  requestSignal: () => AbortSignal.timeout(5000),
});
const manager = installActionRuntime(ui, {frames, registry, server, behaviours});
```

Bind a control to `server:add_todo` or `host:notify`. On each event, the manager reads that control’s input and signed attachment.
A Hypertext Transfer Protocol (HTTP) action sends one request. A retry requires an explicit policy. A socket action finishes its send when the open socket accepts the message.
Pass later binary replies to `manager.receive(bytes)`.

A compiled host action uses `WasmActionTransport`. Install its completion import before creating the WebAssembly instance.
Forward `env.ewe_ui_action_done(call, slot)` to `transport.complete(call, slot)`. Call `transport.close()` when the instance shuts down.

### Run a Rust action in a browser

The application supplies its request context, registered actions, connection and executor seed.
The context supplies the signer used to verify and issue state.
Call this function from the WebAssembly module's entry point.

```rust
#[cfg(target_family = "wasm")]
fn install_actions(
    ctx: foundation_core::valtron::Ctx,
    seed: u64,
    registry: std::sync::Arc<foundation_ui_runtime::action::ActionRegistry>,
    connection: foundation_ui_runtime::dispatch::Connection,
) {
    use foundation_core::valtron::single;
    use foundation_ui_runtime::action::Origin;
    use foundation_ui_runtime::dispatch::{DispatcherBuilder, LocalDispatcher};
    use foundation_wasm_ui::actions::install_local_dispatcher;

    single::initialize_pool_with_ctx(seed, ctx.clone());
    let dispatcher = DispatcherBuilder::new(Origin::Host, registry).build();
    install_local_dispatcher(LocalDispatcher::new(dispatcher, ctx, connection));
}
```

The JavaScript bridge transfers its request allocation to Rust when it calls `ewe_ui_action`.
Rust releases that allocation before it returns the start status. A zero status means that Valtron accepted the task.
When the action waits, Valtron returns control to the browser. A wake schedules a microtask to poll the action again.
Rust passes the call number and reply allocation to `env.ewe_ui_action_done`. JavaScript copies the reply and releases the allocation.
The missing-reply value is the unsigned 64-bit maximum. The first arena allocation can have number zero.
Call the transport's `close()` when the module stops. It rejects pending promises and drops the corresponding Rust futures.

## Apply a frame in a browser

A frame is one FlatBuffers message with the four-byte identifier `EWF1`.
The identifier starts at byte four. The browser shares one node registry with the existing document renderer.
A registry maps each numeric node identifier to its document node.

Install the reader before registering the mount elements. This page receives binary frames through server-sent events (SSE).
The server sends one base64-encoded frame in each event.

```html
<mount-stream api="/updates" transport="sse" protocol="frame"></mount-stream>
<script type="module">
  import * as ui from "/__primal/foundation-wasm-ui.js";
  import { installFrameRuntime } from "/__primal/foundation-ui-frames.js";

  const frames = installFrameRuntime(ui, {
    document,
    onReport: report => console.error(report.code, report),
    onGap: gap => console.warn("Request a replay after", gap.resumeFrom),
  });
  ui.registerWebComponents();
</script>
```

An HTTP response with content type `application/primal-frame` starts each frame with its four-byte, little-endian byte count.
A WebSocket binary message carries one frame directly. The default frame limit is four mebibytes.
Set `maxFrameBytes` in the installation options to change that limit.
The chunked HTTP transport delivers each complete frame independently. Its `maxDocumentBytes` option bounds a single HTML or JSON document.

Keep the mount element in the document while it owns a connection.
Each frame names its own render target.
A mount reconnects with the last accepted sequence in `resume_from` and the channel identifier in `stream_id`.
Remove the mount to stop the connection.
Set `data-channel-id` and `data-resume-from` to start a new page at a known cursor.
A local mount uses `transport="local"` and opens no network connection.

The reader applies shared node, property, text, binding, placement, behaviour and signed-state operations.
It sends data tables to application code through the `ewe:data` event.
A placement accepts a numeric node identifier or one unique browser selector.
A child selector for before or after must match one direct child.
Use `frames.registerUnmount(element, dispose)` to release a local reactive scope when its component leaves the document.

### Write a message by hand

The following module builds a complete message with the generated types. The browser body has registry identifier 1.
Use this example with the installed `frames` reader above.

```js
import * as w from "/__primal/foundation-ui-wire.js";

const create = new w.OperationT(w.UiOperation.CreateNode, new w.CreateNodeT(42, w.NodeKind.TEXT));
const text = new w.OperationT(w.UiOperation.SetText, new w.SetTextT(42, "Buy milk"));
const append = new w.OperationT(w.UiOperation.AppendChild, new w.AppendChildT(1, 42));
const messages = [create, text, append].map(op => new w.MessageT(op));
const value = new w.FrameT(1, 1n, 0n, w.FrameKind.FrameMessage, new w.FrameMessageT(0n, messages));
const builder = new w.Builder();
w.Frame.finishFrameBuffer(builder, value.pack(builder));
frames.receive(builder.asUint8Array());
```

Only `AttachState` writes the reserved `primal::state` attribute. It copies the signer's bytes to the specified element.
The browser uses unpadded base64url so the attribute can carry any byte sequence.

The browser test applies the shared operations as individual rows and as one column batch.
It compares the resulting nodes, properties and registry entries.
The suite also checks all message forms and the receiving view.
See the [legacy parity record](../../specifications/completed/69-foundation-ui-v2/features/12-legacy-wire-retirement/feature.md#verification-record).

[Wire format and Rust writer](../foundation_ui_wire/README.md) · [frame application guide](docs/server-and-protocols.md)

### Dispose a local Rust scope when a frame removes its node

A reactive scope owns the effects that watch local signals. The WebAssembly app installs its event bridge at startup.
`<Show>` and `<For>` register their local scopes automatically. An app can register its own component in the same receiver.

```rust
use foundation_signals::Context;
use foundation_wasm_ui::{html, install_app_bridge, App};

fn mount_clock(app: &App) -> Context {
    install_app_bridge(app);
    let scope = app.ctx().child();
    let receiver = app.receiver();
    let view = html! { scope, receiver, <span>Clock</span> };
    let root = app.mount(view);
    receiver.register_scope(&[root], &scope);
    scope
}
```

Keep the returned context while the component is mounted.
After loading the WebAssembly instance, call `FoundationUiBootstrap.registerFrameApp(runtime, { document })` in the browser.
The generated application loader calls this function. It installs the frame reader and connects the local allocation bridge.
The local renderer registers the instance's disposer on each node it creates.
When a remote frame replaces that node, the reader calls `ewe_ui_dispose_mount` on the same instance.
The receiver stops its effects and runs scope cleanup once. A fragment with several roots stays active until its last root leaves.
A keyed node that survives a morph keeps its scope. A host-owned JavaScript component can supply its own cleanup.

```js
const observer = new ResizeObserver(updateLayout);
observer.observe(componentRoot);
frames.registerUnmount(componentRoot, () => observer.disconnect());
```

## Publish a live update

A live channel assigns each complete update a sequence number. It uses the same sequence for web and native clients.
Each client receives the operations that its surface supports.

```rust
use foundation_ui_wire::{ops, writer::WriterConfig};
use foundation_wasm_ui::server::{BacklogConfig, LiveChannel, LiveError};

fn publish_count(channel: &LiveChannel) -> Result<u64, LiveError> {
    let text = ops::set_text(42, "5");
    channel.sender().push_messages(vec![ops::message(text)])
}

let channel = LiveChannel::new(7, BacklogConfig::default(), WriterConfig::default());
assert_eq!(publish_count(&channel).unwrap(), 1);
```

An application can also supply `FrameBroadcastSink::new(channel.sender())` to `App::with_protocol`.
A signal change then reaches clients when the application calls `app.stabilize()?`.

The default backlog retains every update. Use `BacklogConfig::default().max_frames(256)` to retain only the last 256 frames.
On reconnect, the client sends the sequence number of the last update it applied.
The server replays each later frame before sending new updates.
If the oldest retained frame leaves a gap, the client needs a fresh render from the application.

## Migrate a Rust protocol to EWF1

A template still uses `html! { ctx, receiver, <button>…</button> }`.
The receiver queues generated `OperationT` values. Both local delivery and server broadcast use the same frame writer.

To write a text update by hand, call `receiver.queue(ops::set_text(7, "ready"))`.
Call `app.stabilize()?` to flush it. The browser reads the same operation as a template text update.

A custom transport implements `ProtocolMethods<Vec<OperationT>>`. Its write method returns `WrittenBatch`, which can carry a validation or allocation error.
The receive method takes a borrowed byte slice and returns `HandleResult`. Inspect `operation.ui` or `operation.web` to match a generated variant.
The host releases the memory slot after it consumes the frame. Server callbacks receive owned bytes.

Run the [custom transport example](examples/protocol_migration.rs) to build both interfaces and read the generated text update.
Use the [template reference](docs/html-macro.md) for the pure and reactive forms.

```sh
cargo run -p foundation_wasm_ui --example protocol_migration
cargo check --manifest-path backends/foundation_wasm_ui/tests/fixtures/renamed_reactive/Cargo.toml
```

The local application, collected server frames and live channel use the EWF1 writer.
A generated loader installs the frame reader before the application entry point runs.
To serve a page yourself, import `foundation-ui-frames.js` and install its reader before registering mount elements.
For a binary mount, set `protocol="frame"`. The same page can also use HTML mounts and JSON signal patches.

## Shared containers

An overlay layers its children over the screen. Input outside those children reaches the content below.
A modal opens a browser dialog. The browser contains focus and blocks background interaction.
A bottom sheet renders its children inside a bottom-aligned section. The platform measures its contents.

```rust
html! { <Overlay><BottomSheet><Text>Map legend</Text></BottomSheet></Overlay> }
html! { <Modal><BottomSheet><Text>New todo</Text></BottomSheet></Modal> }
```

The second tree opens one modal. A button with the cancel action handles the dialog's Escape request.
A text input can bind a submit action inside a sheet. A submit button or the Enter key sends its value once.

## Start a browser action host

Prepare the context with application services and register the local actions. Then install the browser bridge.

```rust,ignore
use foundation_wasm_ui::actions::LocalApp;
LocalApp::builder(ctx, actions).build().install();
```

The bridge retains the dispatcher and context. Closing the bridge ends each pending call once.

### Send structured input from a browser form

Use `manager.trigger("server:save", field, event)` to send the ordinary text value.
Use the explicit method to send the fields that the form author selects.

```js
await manager.triggerStructured("server:save", field, {
  title: field.value, list_id: 7
}, event, "submit");
```

The manager uses the signed state on the triggering field. Structured submission requires vocabulary 9 or later on a remote peer.

## Select a receiving view

Call `const close = frames.registerView("editor", root)` to register an existing root.
Pass `{viewMount: root}` as the second argument to `frames.receive` for a reply to that view.
An append without a target adds content to the root. Use `view#editor` to select it explicitly.
Use `sheet#details` for a type-checked bottom sheet named `details`.
A custom renderer can call `frames.registerElement("details", "InvoiceEditor", node)`.
Call `close()` when the host releases the view.

## Recover a live view

Register the loader on the receiving root. Each call obtains current credentials for the same account.

```javascript
const recovery = frames.registerLoader(root, async signal => {
  const response = await fetch("/initial", {signal, headers: currentHeaders()});
  return readViewResponse(response, frames.maxFrameBytes);
}, {maxAttempts: 3, onError: showError});
await recovery.open();
retryButton.onclick = () => recovery.retry().catch(showError);
```

The loader returns one full view. Each replayable stream in that view declares its committed position.
The renderer checks the new content and its stream positions before replacing the visible view.
A failed load leaves the current content visible. Disposing the view cancels its loader.
Close the old view when the signed-in account changes.

## Doc

- [Browser UI overview](doc/index.md)
  - [Targets and features](doc/index.md#targets-and-features)
  - [Topics](doc/index.md#topics)
- [Mount a Rust web counter](doc/getting-started/index.md)
  - [Use it in an application](doc/getting-started/index.md#use-it-in-an-application)
  - [Mount a local counter](doc/getting-started/index.md#mount-a-local-counter)
- [Scope state and package browser files](doc/usage/index.md)
  - [Scope state to the view](doc/usage/index.md#scope-state-to-the-view)
  - [Package the browser runtime](doc/usage/index.md#package-the-browser-runtime)
