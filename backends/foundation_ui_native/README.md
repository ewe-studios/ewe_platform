# Native UI core

## Why

I use the native core to give Android and iOS screens a common action and update flow.
The core gives Swift and Kotlin a common interface to Rust actions.
I can choose to run an action on the device or send it to a service through the application's transport.

### Ask the local core for a first screen

The Swift and Kotlin apps use generated bindings, which let native code call this Rust function.

```rust,ignore
#[uniffi::export]
pub async fn initial_todo_frame(core: Arc<NativeCore>) -> Result<Vec<u8>, CoreError> {
    core.trigger("host:initialize_todos".into(), EventInput::receiving_view())
        .await?
        .ok_or_else(|| CoreError::Write {
            detail: "Missing initial todo frame".into(),
        })
}
```

The host passes its core to the function. The request selects the view that receives the update.
The core runs the action and sends back a frame, a message that describes the first screen.
[Rust bridge](../../examples/ui_todo/src/mobile.rs) · [Android caller](../../examples/ui_todo/android/todo_on_device/app/src/main/kotlin/ewe/todo/local/MainActivity.kt)

[Open the crate manual](docs/index.md).

The native user interface (UI) core runs Rust actions and can send actions to a server.
Unified Foreign Function Interface (`UniFFI`) generates Swift and Kotlin code that calls the compiled Rust library.
Each call carries a full message. A host can also keep a socket open to receive later messages.

## Start the core

Create a remote core when the server runs your actions. Give the core the action names at startup.
The transport sends the messages. It also supplies credentials and sets the allowed wait and retry rules.
Pass one EWF1 frame to or from the core. EWF1 identifies the message format.
When the Hypertext Transfer Protocol (HTTP) response includes a four-byte length, remove that length before passing the frame.

```rust,ignore
use foundation_ui_native::{CoreError, EventInput, HostTransport, NativeCore, NativePlatform};
use std::sync::Arc;

async fn save(
    transport: Arc<dyn HostTransport>,
    event: EventInput,
) -> Result<Option<Vec<u8>>, CoreError> {
    let core = NativeCore::remote(NativePlatform::Ios, vec!["save".into()], transport.clone())?;
    let caps = transport.send(core.hello()).await?.ok_or_else(|| CoreError::Transport {
        detail: "Missing server capabilities".into(),
    })?;
    core.apply_caps_frame(caps)?;
    core.trigger("server:save".into(), event).await
}
```

The platform apps use the same factory and exchange. See the [Swift host](../../mobile/ios/Sources/EweUI/ServerScreen.swift) and [Kotlin host](../../mobile/android/ui/src/main/kotlin/ewe/ui/compose/EweHost.kt).
Pass the event from the renderer. Use the bytes on the control that produced the event. Use empty bytes if that control has no state.
If the socket accepts the request, the action can return its frame later. The host gives that frame to the renderer.
The core checks received frames and rejects operations that require a browser.

## Run local Rust actions

Register the Rust actions and make the core factory available to Swift or Kotlin.
Before creating the core, install the signer and render settings in the context. The context holds services shared by the screen and its actions.
Use the same signer and binding rules when you build the screen and handle its events.

```rust,ignore
use std::sync::Arc;
use foundation_context::Ctx;
use foundation_ui_native::{command, CoreConfig, NativeCore, NativePlatform};
use foundation_ui_runtime::{action, action::{ActionRegistry, ActionResult, Context, Interaction}};
use foundation_ui_runtime::state::{install_state_signer, HmacStateSigner, StateConfig};
use foundation_ui_wire::writer::WriterConfig;

#[action(host)]
async fn feedback(ctx: &Context, _event: Interaction<()>) -> ActionResult {
    ctx.receiver().render_op(command::haptic());
    Ok(())
}

fn create(ctx: Ctx, key: [u8; 32]) -> Result<Arc<NativeCore>, Box<dyn std::error::Error>> {
    install_state_signer(&ctx, Arc::new(HmacStateSigner::new(key, StateConfig::default())?));
    let mut registry = ActionRegistry::new();
    registry.register(feedback)?;
    Ok(NativeCore::new(CoreConfig {
        ctx, registry: Arc::new(registry), platform: NativePlatform::Ios,
        writer: WriterConfig::default(),
    }, None))
}
```

The actions run in the integration tests, so ignoring the fence does not remove coverage.
The open and share commands each pass a named text value. The native host chooses which system operation to run.
Attach a `FrameListener` before calling `push_ops` to send a later message.
The core assigns the next sequence number when the push succeeds.
Enable `app` to use `CoreSink` for updates that come from local signals.

## Open a desktop view with GPUI

Enable the `desktop` feature on macOS, Windows, or Linux to use Zed's Rust user interface framework (GPUI).
Build the native core for `NativePlatform::Desktop` and register a host action that returns `full_view`.
Call the desktop host from the application's main thread.

```rust,ignore
use foundation_ui_native::{
    desktop::{run_action, GeneratedTheme, LaunchAssets, WindowOptions},
    NativeCore, NativePlatform,
};

let core = NativeCore::builder(NativePlatform::Desktop, ctx, registry).build();
let launch = LaunchAssets::new(
    foundation_resources::bundled_desktop_launch!(),
    "Application startup artwork",
);
run_action(
    core,
    "host:open_view".into(),
    WindowOptions::default(),
    GeneratedTheme::from_tokens(Vec::new()),
    launch,
)?;
```

The host renders shared text, stacks, and buttons from a complete view.
Pass the application theme to apply its colors, sizing, and typography.
A bound button sends its tap action and applies the reply to its own receiving view.
A full view replaces the previous content. A named placement changes its target within that receiving view.
For a remote view, pass a service address and HTTP client to `DesktopStreams`.
Call `run_remote_view` to get the initial view and subscribe to its stream declarations.
The initial response contains one Foundation frame.
A dedicated server-sent event stream applies named updates while the window is idle.
The host closes a stream when its mount leaves the view.
The window displays the application's bundled splash while it waits for the initial content.
Use the same editable `public/splash.png` and `public/launch-theme.toml` that mobile launch resources use.
Call `foundation_resources::build::DesktopLaunch::from_cargo("public").build()` in `build.rs`.
Enable the `desktop-launch` build feature of `foundation_resources`.
Generated application packages expose `DESKTOP_LAUNCH` when their `desktop-launch` feature is on.
Set `EWE_DESKTOP_LAUNCH_PUBLIC` to use another directory.
Use `DesktopLaunch::from_inputs` to select both input paths directly.
The host maps named elements to accessibility identifiers through GPUI.

See the [GPUI build requirements](../../examples/gpui/README.md#build-requirements) for each desktop platform.
The acceptance tests need macOS 14 or later, a graphical session, Xcode, and Accessibility and Screen Recording permissions.

```sh
cargo test --locked -p foundation_ui_native --features desktop-test,hello-server --test hello_spec -- desktop::open_the_shared_view_in_a_real_desktop_window --exact
cargo test --locked -p foundation_ui_native --features desktop-test,hello-server --test hello_spec -- desktop_example::see_the_server_greeting_change_in_the_open_view --exact
cargo run --locked -p foundation_ui_native --features desktop-hello --bin foundation-desktop-hello
```

Pass `-- --server URL` to the same application to connect to the Hello demo service.
Omit the option to run the embedded action without a service.
See [Story 01](../../.workbenches/ewe_desktop_ui/stories/01-render-hello/STORY.md).

## Generate and check bindings

Run these commands from the workspace root.

```sh
native-task task run native:bindings:generate --out target/native-ui/bindings
native-task task run native:bindings:generate --check --out target/native-ui/bindings
cargo check --profile uat -p foundation_ui_native --lib --target aarch64-apple-ios
cargo check --profile uat -p foundation_ui_native --lib --target aarch64-linux-android
```

Find the Swift files in `swift/` and the Kotlin files in `kotlin/` below the output directory.
When you omit the output directory in a check, the generator creates the files two times and compares them.
Use bindings and a native library from the same revision in each app.
Import Swift types from `EweCore` and Kotlin types from `io.github.ewe_studios.ewe.core`.

## Send and read wire messages

The transport sends each action frame to the host. The reply can update the view or ask the host to run a native command.
Use the [wire manual](../foundation_ui_wire/doc/usage/index.md) to read a frame and check its message kind.

## Create a core for one screen

Give the builder the action registry and the application's context. Call `build()` to finish the core for an on-device screen.

```rust,ignore
let core = NativeCore::builder(platform, ctx, registry)
    .with_host_transport(sender)
    .build();
```

To look up a named service, call `with_service(&provider, service).await?`.
The provider returns the sender. The core uses that sender for later actions.

## Doc

- [Native core overview](docs/index.md)
  - [Select native core features](docs/index.md#select-native-core-features)
- [Run an Android or iOS screen](docs/getting-started/index.md)
  - [Server-backed screen](docs/getting-started/index.md#server-backed-screen)
  - [Configure the application service](docs/getting-started/index.md#configure-the-application-service)
  - [Try the Todo service](docs/getting-started/index.md#try-the-todo-service)
  - [Run and check the screen](docs/getting-started/index.md#run-and-check-the-screen)
  - [Use checkout resources on Android](docs/getting-started/index.md#use-checkout-resources-on-android)
  - [Use checkout resources on iOS](docs/getting-started/index.md#use-checkout-resources-on-ios)
  - [Set another endpoint](docs/getting-started/index.md#set-another-endpoint)
  - [On-device screen](docs/getting-started/index.md#on-device-screen)
  - [Build the on-device Android starter from a checkout](docs/getting-started/index.md#build-the-on-device-android-starter-from-a-checkout)
  - [Build the on-device iOS starter from a checkout](docs/getting-started/index.md#build-the-on-device-ios-starter-from-a-checkout)
  - [Change an on-device Todo screen](docs/getting-started/index.md#change-an-on-device-todo-screen)
  - [Run the on-device change on Android](docs/getting-started/index.md#run-the-on-device-change-on-android)
  - [Run the on-device change on iOS](docs/getting-started/index.md#run-the-on-device-change-on-ios)
  - [Check the result](docs/getting-started/index.md#check-the-result)
  - [Follow a full example](docs/getting-started/index.md#follow-a-full-example)
- [Create a core and receive updates](docs/usage/index.md)
  - [Create a local core](docs/usage/index.md#create-a-local-core)
  - [Create a remote core](docs/usage/index.md#create-a-remote-core)
  - [Receive an update or a resource](docs/usage/index.md#receive-an-update-or-a-resource)
