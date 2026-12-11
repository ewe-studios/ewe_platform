# Build and connect a view

## Define and register an index view

Add `foundation_ui_runtime`, `foundation_ui_traits`, and `foundation_ui_wire` from the same checkout. The `html!` macro uses their types.

An index action supplies the first view. Register one instance with the native core.
The `view_defaults` attribute supplies unit state and string input when you omit those types.
It uses the type name in snake case by default, such as `album_view` for `AlbumView`.
Use `name = "..."` or `const NAME` to select a different action name.

```rust,ignore
use foundation_ui_runtime::{
    action::{ActionRegistry, ActionResult, Context, Interaction},
    html, view_defaults,
    view::{index_content, RenderPlatform},
};

struct IndexView;

#[view_defaults(name = "index")]
impl RenderPlatform for IndexView {
    async fn web(&self, ctx: &Context, _event: Interaction<()>) -> ActionResult {
        index_content(ctx, html! {
            <Stack>
                <Text id="greeting">hello</Text>
            </Stack>
        }).await
    }
}

let mut registry = ActionRegistry::new();
registry.register(IndexView)?;
```

The default origin is `Host` and the default scope is `All`. Origin selects where a bound action runs. Scope selects which hosts can use it. The receiving platform selects the render method. The default mobile and desktop methods use `web`. Override either when that platform needs different content.

These settings are separate from transport. An embedded core can call the index directly. A service can expose the same index through HTTP.

Use the host's context to supply services and view identifiers. The full example shows the action registry and view together. [Hello index action](../../tests/acceptance/hello/app/application.rs)

## Create a local core

Pass the platform, context, and registry to `NativeCore::builder(platform, ctx, registry).build()`. Call `core.open_index::<IndexView>().await` for the first frame. On mobile, export this call through the generated Swift or Kotlin bindings.

| Host | On-device startup |
| --- | --- |
| Android | Pass the core and first-frame function to `LocalEweScreen`. [Hello activity](../../tests/acceptance/hello/app/android/MainActivity.kt) |
| iOS | Pass the core and first-frame function to `LocalScreen`. [Hello app](../../tests/acceptance/hello/app/ios/App.swift) |
| Desktop | Use `desktop::run_index::<IndexView>` on the main thread. [Hello desktop entry](../../tests/acceptance/hello/app/desktop/app.rs) |
| Browser | A generated standalone web app runs through its browser runtime. [Generated browser starter](../../../../bin/ewe_ui/doc/getting-started/index.md) |

## Serve a negotiated index

Register `MediaHtmlRoute::new(render)` as the GET handler for `/`. The renderer receives a `ViewRequest` and returns rendered `Html`.
The Hello renderer runs its index action once for the requesting platform. Other renderers can read typed input or load application state from the request.
Use `.with_document(document)` to add a browser document shell. The wrapper accepts and returns `Html`. It applies only to the HTML representation.

Browsers receive the complete HTML document. HTML means HyperText Markup Language. Native hosts request `application/vnd.ewe.frame` and send their capabilities in `X-Ewe-Hello`. The service returns a render frame for the receiving host. [Service entry point](../../tests/acceptance/hello/app/server.rs)

| Host | Server-backed startup |
| --- | --- |
| Android | Use the read-only `RemoteEweScreen` overload from this checkout. |
| iOS | Use the read-only `ServerScreen` initializer from this checkout. |
| Desktop | Use `run_remote_view` with the service and the application's splash assets. |
| Browser | Open the route directly. The runtime attaches to the initial page and opens declared streams. |

For the generated server starter, use the Android `server` launch extra or the iOS `EWE_SERVER` environment variable to change the service address. The read-only path loads the index and its stream without a server action exchange. Keep the action-backed core if your screen also sends bound events to the server. [Published package status](../index.md#release-and-checkout-builds)

## Send a named stream update

Add a named text element and a mount stream to the shared view.

```rust,ignore
html! {
    <Stack>
        <Text id="greeting">hello from the server</Text>
        <MountStream endpoint="/live" channel={1_u64} shared="false"/>
    </Stack>
}
```

The mount opens a server-sent event stream. Register the matching route with `StreamHandler` and connect it to the same `LiveChannel`. Publish a swap for `Target::Named("#greeting".into())`. Keep the target name on the replacement element so a later update can find it again.

A stream channel identifies a subscription. An element name identifies its render target. The host allocates the numerical identifier for an element. [Named update producer](../../tests/acceptance/hello/app/application.rs) · [Channel and route](../../tests/acceptance/hello/app/server.rs)

Use the open-window check in the [Hello walkthrough](../getting-started/index.md#run-the-desktop-hello-application). The lower greeting changes after the service publishes. The same page or window stays open and its upper greeting stays visible.

## Create a remote core

For an action-backed server, use `NativeCore::remote` with the platform, server action names, and a `HostTransport`. Pass the capability reply to the core, then forward renderer events with `trigger`. [Transport and event types](../../src/host.rs) · [Action-backed Todo bridge](../../../../examples/ui_todo/src/mobile.rs)

To keep both on-device and service actions in one core, supply the sender with `with_host_transport` or await `with_service` on the builder. Stateful actions need the same signer and render settings when you draw the view and handle its events.

## Receive an update or a resource

Use `FrameListener` for later frames from `push_ops`. Use `CoreSink` with the `app` feature for updates from local signals. [Core methods](../../src/core.rs)

Use the resource adapter to read packaged application files. [Resource adapter](../../src/resources.rs) · [Resource manual](../../../foundation_resources/doc/usage/index.md)
