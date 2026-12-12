# Getting started

Build a Rust view and apply its updates in the browser.
The local example runs Rust in WebAssembly (Wasm). The server example sends view operations over Hypertext Transfer Protocol (HTTP).
The browser runtime applies each operation to the document.
Use the local project in Mode 1 to run the Rust snippets in this guide.

## 1. Hello world

Create an `App` for one view. Call `app.context()` for the signal context and the instruction receiver.
Pass both to the template. Call `stabilize()` to send the pending instructions.

```rust
use foundation_wasm_ui::{html, App};

let app = App::new();
let (ctx, receiver) = app.context();

let view = html! { ctx, receiver,
    <div class="greeting"><h1>"Hello, world"</h1></div>
};
app.mount(view);
app.stabilize().expect("mount the greeting");
```

The runtime sends the queued operations as one frame.

## 2. Reactivity

State lives in a **signal** — a `(getter, setter)` pair from `ctx.signal(..)`. Read
it in a `{expr}` slot with `.get()`; that read subscribes the slot, so when the
setter writes, **only that slot** re-renders (one `SetText`, no diffing).

```rust
let (count, set_count) = ctx.signal(0i64);

let view = html! { ctx, receiver,
    <p class="count">"Count: " {count.get()}</p>
};
app.mount(view);
app.stabilize().expect("mount count 0");

set_count.set(1);
app.stabilize().expect("show count 1");
```

Writes coalesce: several `set()`s before a `stabilize()` flush once, glitch-free.

## 3. Static vs reactive attributes

Three attribute kinds, distinguished by the brackets:

- **`attr="lit"`** — a literal, set once at build.
- **`attr=[expr]`** — **static-once**: evaluated a single time at mount, no effect,
  no clone — for owned config values.
- **`attr={expr}`** — **reactive**: wrapped in an effect, re-runs on signal change.

Plus the **presence** form for the data-attribute styling contract:
`{cond.then_some("")}` yields `Some` (sets the attribute) when on and `None`
(removes it) when off, so `[data-active]` in CSS matches *only* when active.

```rust
let (active, _set_active) = ctx.signal(false);

let _ui = html! { ctx, receiver,
    <section
        class="panel"                              // static literal
        data-count={count.get()}                    // reactive: re-runs on change
        data-active={active.get().then_some("")}    // presence: Some("") on, None off
    />
};
```

Full rules: **[html! macro](./html-macro.md)**.

## 4. Events

Two ways a browser event reaches Rust, both resolved by `MaybeCallback` at
compile time:

**(a) Two-way binding** — pass a `SignalSetter` to a value-carrying event; for
`String`/`bool`/numeric signals the setter pulls `value`/`checked` off the event:

```rust
let (name, set_name) = ctx.signal(String::new());
let _ui = html! { ctx, receiver,
    <input value={name.get()} primal:onchange={set_name} />
};
```

Use `ctx.callback` for events such as a click. It registers a closure and returns a `Callback`.

```rust
let (count, set_count) = ctx.signal(0i64);
let click_count = count.clone();
let inc = ctx.callback(move |_event| set_count.set(click_count.get() + 1));
let _ui = html! { ctx, receiver, <button primal:onclick={inc}>"+1"</button> };
```

Deep dive: **[reactivity & events](./reactivity-and-events.md)**.

## 5. Lists & conditionals

Structural reactivity — mount/unmount on a condition, or reconcile a keyed list.
**Reactive form only.**

```rust
use foundation_signals::Context;
use foundation_wasm_ui::{Slot, SharedInstructionReceiver};

let (open, _set_open)   = ctx.signal(false);
let (items, _set_items) = ctx.signal(vec![1i64, 2, 3]);

let _ui = html! { ctx, receiver,
    <div>
        <Show when={open.get()}>
            { Slot::lazy(|ctx, rcv| html! { ctx, rcv, <p>"now visible"</p> }) }
        </Show>
        <ul>
            <For
                each={items.get()}
                key={|n: &i64| *n}
                render={|ctx: &Context, rcv: &SharedInstructionReceiver, n: &i64|
                    html! { ctx, rcv, <li>{*n}</li> }}
            />
        </ul>
    </div>
};
```

Keys identify *instances*, not data. Deep dive: **[reactivity & events](./reactivity-and-events.md)**.

## 6. Theming

Hand a `theme!{}` to `App::new().theme(..)` and its CSS (custom properties, a dark
`@media` block, utility classes) is injected into `<head>` before the first batch.

```rust
use foundation_wasm_ui::{theme, App};

let app = App::new().theme(theme! {
    colors  { primary: { light: "#3b82f6", dark: "#60a5fa" }, accent: "#10b981" }
    spacing { sm: 8px, md: 16px }
    radius  { card: 8px }
});
// elements can now use --color-primary, .bg-primary, .p-md, .rounded-card, …
```

Full grammar + utility scales: **[theming](./theming.md)**.

## 7. Composing components

A "component" is just a function returning `Html` that takes the
`(Context, receiver)` pair — there is **no `Component` trait**.

```rust
use foundation_signals::Context;
use foundation_ui_traits::Html;
use foundation_wasm_ui::{html, SharedInstructionReceiver};

fn counter(ctx: &Context, rcv: &SharedInstructionReceiver) -> Html {
    let (count, set_count) = ctx.signal(0i64);
    let click_count = count.clone();
    let inc = ctx.callback(move |_| set_count.set(click_count.get() + 1));
    html! { ctx, rcv, <button primal:onclick={inc}>"Count: " {count.get()}</button> }
}

let view = html! { ctx, receiver,
    <div><Fragment>{counter(&ctx, &receiver)}</Fragment></div>
};
app.mount(view);
app.stabilize().expect("mount the counter");
```

For ready-made headless primitives (button, dialog, select, field, …), use
**[`foundation_ui_components`](../../foundation_ui_components/README.md)**. To accept
*content* into your own components, see **[composition](./composition.md)**.

---

## 8. How the page renders — two modes, no guesswork

There are **two ways** a `foundation_wasm_ui` app reaches a browser. The Rust code
above is the same for both; only the delivery path changes.

### Mode 1: WASM in the browser (client-side)

The browser loads your compiled Rust module. The Rust application mounts one counter.
The runtime sends each update to the browser's frame reader.

#### Create the local project

Run these commands from the framework checkout. Use the new directory that the commands print.

```sh
framework="$PWD"
project="$(mktemp -d)" && cd "$project" && mkdir src site && {
  cp "$framework/rust-toolchain.toml" .
  cp "$framework"/backends/foundation_wasm_jsruntime/runtimes/*.js site/
  cp "$framework/backends/foundation_wasm/runtime/foundation-wasm.js" site/
  cat > Cargo.toml <<EOF
[package]
name = "myapp"
version = "0.1.0"
edition = "2024"

[lib]
crate-type = ["cdylib"]

[profile.uat]
inherits = "release"

[dependencies]
foundation_signals = { path = "$framework/backends/foundation_signals" }
foundation_ui_traits = { path = "$framework/backends/foundation_ui_traits" }
foundation_wasm = { path = "$framework/backends/foundation_wasm", features = ["web"] }
foundation_wasm_ui = { path = "$framework/backends/foundation_wasm_ui" }
EOF
  printf 'Project directory %s\n' "$project"
}
```

#### Mount the counter from Rust

Save this as `src/lib.rs`. The host calls the exported function `myapp` once.

```rust
use std::cell::RefCell;

use foundation_wasm_ui::{html, install_app_bridge, App};

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
}

#[unsafe(no_mangle)]
pub extern "C" fn myapp() {
    let app = App::new();
    install_app_bridge(&app);
    let (ctx, receiver) = app.context();

    let (count, set_count) = ctx.signal(0i64);
    let click_count = count.clone();
    let inc = ctx.callback(move |_| set_count.set(click_count.get() + 1));
    app.mount(html! { ctx, receiver,
        <button id="local-count" primal:onclick={inc}>"Count: " {count.get()}</button>
    });
    app.stabilize().expect("mount the local counter");
    APP.replace(Some(app));
}
```

The count slot reads the original getter. The callback owns the cloned getter.
The event bridge connects browser clicks to the Rust callback. The thread-local variable keeps the application alive after `myapp` returns.

#### Load the module in the page

Save this as `site/index.html`. The page installs the frame reader before it calls the Rust export.

```html
<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <title>Local counter</title>
</head>
<body>
  <script type="module">
    import { FoundationWasm } from "./foundation-wasm.js";
    import * as ui from "./foundation-wasm-ui.js";
    import { installFrameRuntime } from "./foundation-ui-frames.js";

    const host = new FoundationWasm();
    const dom = new ui.DomHeap({ window, document });
    const abi = { ...host.web_abi, ...ui.domAbi(host, dom) };
    const response = await fetch("./myapp.wasm");
    if (!response.ok) throw new Error("Cannot load myapp.wasm: " + response.status);
    const { instance } = await WebAssembly.instantiateStreaming(response, { abi });
    host.init(instance);
    installFrameRuntime(ui);
    ui.registerWasmApp(host);
    instance.exports.myapp();
  </script>
</body>
</html>
```

Build and serve the example from its project directory.

```sh
rustup target add wasm32-unknown-unknown
cargo build --profile uat --target wasm32-unknown-unknown
target="$(cargo metadata --no-deps --format-version 1 | python3 -c 'import json,sys; print(json.load(sys.stdin)["target_directory"])')"
cp "$target/wasm32-unknown-unknown/uat/myapp.wasm" site/
python3 -m http.server 8182 --bind 127.0.0.1 --directory site
```

Open [the local counter](http://127.0.0.1:8182/). The button shows **Count: 0**.
Click the button once. It shows **Count: 1**.

### Mode 2: Native server streams to the browser (fullstack)

Serve the page and the endpoints from your Rust application.
The browser elements use the URLs that you set. Registration supplies no server routes.
The following example gives one item a plain summary, a formatted snapshot, and a separate live feed.

#### Create the project

Run these commands from the framework checkout. Choose a new directory for the example.

```sh
framework="$PWD"
project="$(mktemp -d)" && cd "$project" && mkdir src site && {
  cp "$framework/rust-toolchain.toml" .
  cp "$framework"/backends/foundation_wasm_jsruntime/runtimes/*.js site/
  cat > Cargo.toml <<EOF
[package]
name = "tea-mounts"
version = "0.1.0"
edition = "2024"

[profile.uat]
inherits = "dev"

[dependencies]
foundation_core = { path = "$framework/backends/foundation_core", features = ["multi"] }
foundation_ui_http = { path = "$framework/backends/foundation_ui_http", features = ["live-stream"] }
foundation_ui_runtime = { path = "$framework/backends/foundation_ui_runtime" }
foundation_ui_traits = { path = "$framework/backends/foundation_ui_traits" }
foundation_wasm_ui = { path = "$framework/backends/foundation_wasm_ui" }
EOF
  printf 'Project directory %s\n' "$project"
}
```

#### Add the page

Save this as `site/index.html`. The three URLs identify your application routes.

```html
<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <title>Tea order</title>
  <script type="module">
    import * as ui from "./foundation-wasm-ui.js";
    import { installFrameRuntime } from "./foundation-ui-frames.js";

    installFrameRuntime(ui);
    ui.registerWebComponents();
  </script>
</head>
<body>
  <h1>Tea order</h1>

  <h2>Plain summary</h2>
  <div id="tea-summary">Loading summary</div>
  <mount-data api="/items/tea/summary" method="GET" target="#tea-summary"></mount-data>

  <h2>Item snapshot</h2>
  <mount-data api="/items/tea/snapshot" method="GET" protocol="frame"></mount-data>

  <h2>Optional live status</h2>
  <section id="tea-live"></section>
  <mount-stream api="/items/tea/live" transport="sse" target="#tea-live"
                protocol="frame" data-channel-id="1"></mount-stream>

  <primal-island id="tea-overview">
    <style primal:style>.badge { font-weight: bold; }</style>
    <p class="badge">Local label</p>
    <script type="text/plain" primal:script>
      scope.querySelector(".badge").textContent = "Island ready";
    </script>
  </primal-island>
</body>
</html>
```

#### Add the routes

Save this as `src/main.rs`. The route names are part of this example. The live mount names its receiving panel with `target="#tea-live"`. The first frame appends to that panel. The next frame replaces its named status.

```rust
use foundation_ui_http::{get, http, Response, ViewError, ViewRequest};
use foundation_ui_http::live_stream::StreamHandler;
use foundation_ui_runtime::{
    action::{prepare_messages, Context},
    html,
    view::{place, PlacementKind, Target},
};
use foundation_wasm_ui::server::LiveChannel;
use http::native::handlers::static_file::StaticFileHandler;
use http::native::serve::ServeFactory;
use std::{net::TcpListener, sync::Arc};

#[get("/items/tea/summary")]
fn tea_summary(_request: ViewRequest) -> Result<Response, ViewError> {
    Ok(Response::html(html! { <p>"Tea is in stock"</p> }))
}

#[get("/items/tea/snapshot")]
fn tea_snapshot(_request: ViewRequest) -> Result<Response, ViewError> {
    Ok(Response::frame(html! {
        <Stack><Text id="tea-quantity">"Quantity: 2"</Text></Stack>
    }))
}

#[foundation_core::valtron::valtron(seed = 0)]
fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let address = "127.0.0.1:8181";
    let listener = TcpListener::bind(address)?;
    let mut server = http::shared::app::HttpApp::new_serve();
    server.router.mount(tea_summary)?;
    server.router.mount(tea_snapshot)?;

    let channel = LiveChannel::new(1, Default::default(), Default::default());
    let host = server.context().clone();
    let initial = Context::for_render(host.clone());
    place(
        &initial, initial.receiver(), PlacementKind::Append, Target::Receiving,
        None, Some(html! { <Text id="tea-status">"Packing"</Text> }), None::<&()>,
    )?;
    channel.sender().push_messages(prepare_messages(&host, initial.into_receiver().drain())?)?;

    let update = Context::for_render(host.clone());
    place(
        &update, update.receiver(), PlacementKind::Swap, Target::from("#tea-status"),
        None, Some(html! { <Text id="tea-status">"Ready for pickup"</Text> }), None::<&()>,
    )?;
    channel.sender().push_messages(prepare_messages(&host, update.into_receiver().drain())?)?;

    let stream = StreamHandler::create(server.context()).with_channel(channel);
    server.router.at("/items/tea/live", http::get(stream))?;

    for entry in std::fs::read_dir("site")? {
        let entry = entry?;
        if entry.file_type()?.is_file() {
            let name = entry.file_name();
            let route = format!("/{}", name.to_string_lossy());
            let file = StaticFileHandler::file(entry.path(), Default::default());
            server.router.at(&route, http::get(file))?;
        }
    }

    println!("Open http://{address}/index.html");
    server.server(address)
        .serve_with_listener(&listener, &Arc::new(http::ShutdownSignal::new()));
    Ok(())
}
```

#### Run and inspect

Run `cargo run --profile uat` from the example directory. Open [the page](http://127.0.0.1:8181/index.html).

- **Plain summary** changes to **Tea is in stock** after one HTTP GET.
- **Item snapshot** shows **Quantity: 2** after one HTTP GET.
- **Optional live status** shows **Ready for pickup** inside the status panel after replay. The quantity stays visible.
- The local badge changes to **Island ready** without an island request.

Check the individual responses in a second terminal.

```sh
curl --fail --include http://127.0.0.1:8181/items/tea/summary
curl --fail --dump-header /dev/stderr http://127.0.0.1:8181/items/tea/snapshot | xxd -l 8
curl --no-buffer --max-time 2 http://127.0.0.1:8181/items/tea/live
```

The summary returns `text/html` and markup. The snapshot returns `application/vnd.ewe.frame` and one complete frame.
The snapshot starts with a four-byte root offset, then the four letters `EWF1`.
The feed returns `text/event-stream`. Each event contains one base64-encoded frame.
The last command times out after it prints the retained events because the feed stays open.

The item is part of this example's path. In an application, choose, authorize, and load the requested item on the server.
Render its snapshot through the same response API. Give each live feed the same item scope as its snapshot.
Remove the stream element if you only need a snapshot. If you show both for one view, coordinate their mount and replay positions.
A production route can publish later updates through the same live channel. This example sends two updates before a browser connects.

### Mounting without streaming

For an entire static page, return `Response::html(tree)` from a Rust route.
This serializes the tree as markup. It works without installing the browser runtime.
For a single part of a page, use the summary or snapshot route above and mount it once.

### What `registerWebComponents()` does

A custom element is an HTML tag with behavior registered by JavaScript.
`registerWebComponents()` adds the following three tags. Calling the function again keeps the same registrations.

| Element | Attributes and behavior |
|---|---|
| `mount-data` | Set `api` to the request URL. Set `method="GET"` for a read. The default is POST. Optional `data` contains a JSON value for methods with a body. Set `target="parent"` or a selector to update other content. |
| `mount-stream` | Set `api` to your feed. Choose `sse`, `ws` or `websocket`, or `chunked`. The default is `sse`. Use `protocol="frame"` for an ordered frame stream. |
| `primal-island` | Put its content inside the element. Give it an `id` for styles marked `primal:style`. Use `primal:script` for a scoped script. It opens no connection. |
| `mount-point` and other `mount-*` tags | The runtime has no registration for these names. To provide behavior, register your own tag. Use an ordinary element as a mount target. |

A fetch response selects its handler from the media type. A supported `protocol` attribute overrides that selection.
Use `text/html` for HTML. Use `protocol="json"` with ordinary `application/json` for signal patches.
Recognized custom JSON media types include `application/primal-json`.
For frames, install the frame runtime before registering the elements.
A bare view uses `application/vnd.ewe.frame`. A frame sequence uses `application/primal-frame` and a four-byte little-endian length before each frame.

An HTML result replaces its placeholder when no target is set. A frame mount keeps its target and applies the frame to that view.
An HTTP error stops a one-shot mount and appears in the browser console. A missing URL or target also produces an error.
When an island leaves the document, it removes its adopted styles and dispatcher listeners.
When a stream leaves the document, its element closes the connection. A connected SSE or WebSocket stream can reconnect.
A frame stream can resume from its last accepted sequence when the server retains it. A basic chunked mount makes one connection. An expired cursor requires a new snapshot.
Use `transport="local" protocol="frame"` with an installed frame runtime for a frame mount without a connection.
See [transport and replay](./server-and-protocols.md) for response formats and recovery.

---

## Where to go next

| You want to… | Read |
|---|---|
| Master the template syntax | [html! macro](./html-macro.md) |
| Understand signals, events, `<Show>`/`<For>` | [reactivity & events](./reactivity-and-events.md) |
| Build reusable components with slots | [composition](./composition.md) |
| Theme and scope styles | [theming](./theming.md) |
| Serve fullstack / stream to browsers | [server & protocols](./server-and-protocols.md) |
| Understand the runtime + wire internals | [runtime usage](../doc/usage/index.md) |
| Ship a wasm bundle | [shipping](./shipping.md) |
