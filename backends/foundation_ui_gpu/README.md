# Local graphics

## Why

Use the graphics service to draw to a view or run a calculation.
The host keeps the device and its queue. The queue holds commands for the device.
An action sends work to this service and receives its result.

[Crate manual](doc/index.md)

A graphics processing unit (GPU) does calculations and draws images.
A shader is a program that runs on the GPU. A surface shows an image in a view.
A texture is an image stored on the device. An adapter identifies a GPU and reports what it supports.
For its own device, the service runs work on one native thread or on the browser event loop.
The browser event loop runs callbacks and submits browser graphics work.
Call `shutdown().await` before the host exits. The service finishes accepted work and releases its resources.

## Follow Todo's Mathalley draw call

The Todo native module accepts a `foundation_ui_native::graphics::NativeDrawingSurface` from the host.
The bridge uses `foundation_ui_gpu` with the native backend selected for that target.
The browser host follows its own WebGPU path. The native caller uses the native crate features.
This excerpt from `MathalleyGame::draw` hands the built scene to the retained surface.

~~~rust
let renderer = self.renderer.clone();
let result = surface
    .present(move |gpu, texture, format| {
        renderer
            .lock()
            .map_err(|_| GpuError::Operation("Mathalley renderer lock failed".into()))?
            .get_or_insert_with(|| {
                Renderer::new(&gpu.device, format, scene.instances.len().max(1))
            })
            .render(gpu, texture, &scene)
    })
    .await;
~~~

`GpuError` comes from `foundation_ui_gpu`. `Renderer` is the game's local renderer.
The callback takes the scene. The game keeps the renderer for later frames.
`NativeDrawingSurface::present` submits the closure to `GpuService::run`.
The renderer encodes its commands and calls `gpu.queue.submit([encoder.finish()])`. The graphics owner presents the surface.
The game keeps the session active if the surface is temporarily suspended.

Launch a Todo native host and select **Play Mathalley**. The game draws its title, then changes the scene when you start.
Use the [first GPU consumer](doc/getting-started/index.md) to submit and read back a compute job without a view.
[Launch Mathalley](../foundation_ui_native/examples/ui_todo/README.md#play-mathalley), [draw call](../foundation_ui_native/examples/ui_todo/src/mathalley/native.rs#L72-L101), [surface bridge](../foundation_ui_native/src/graphics/mod.rs#L261-L279), [queue submission](../foundation_ui_native/examples/ui_todo/src/mathalley/gpu.rs#L272-L280)

## Run a shader from Rust

Install the service when the host creates its context. Local actions read the same service from that context.
The first job that needs a device opens it. Concurrent jobs share that device.

```rust
use foundation_context::Ctx;
use foundation_ui_gpu::{GpuConfig, GpuError, GpuService};

async fn compute(ctx: &Ctx, shader: String) -> Result<Vec<u32>, GpuError> {
    let graphics = GpuService::install(ctx, GpuConfig::default())?;
    graphics.run(move |owner| Box::pin(async move {
        owner.compute_words(&shader, &[0, 2, 7], 3).await
    })).await
}
```

The shader has a writable storage buffer at group zero and binding zero. Its entry point is `main`.
The example shader doubles each word and adds one. It returns 1, 5, and 15. [Shader](doc/getting-started/index.md#submit-compute-work-from-a-native-host)

A job can also use `owner.device().await?` to get the wgpu adapter, device, and queue.
Read the adapter to see which features and limits it supports.
Set the required features and limits in `GpuConfig` before you install the service.
Keep graphics resources on the owner. Give the caller its own copy of the result.

## Draw to a view

Declare a target with `html! { <DrawingSurface id="preview" width="200px" height="100px"/> }`.
The renderer keeps the platform target. Local Rust uses the name to find the target after the renderer attaches it.

```rust
use foundation_ui_gpu::{wgpu::Color, GpuError, GpuService};

async fn clear_preview(graphics: &GpuService) -> Result<(), GpuError> {
    graphics.run(|owner| Box::pin(async {
        let surface = owner.named_surface("preview").ok_or(GpuError::StaleSurface)?;
        owner.clear(surface, Color::BLUE).await
    })).await
}
```

Implement `RenderHost` for a new renderer. Keep the platform target and give its size in physical pixels.
Call `attach`, `resize`, and `detach` as the target starts, changes size, and ends.
A width or height of zero stops drawing until the size increases.
Call `present` to give a job the current texture. The service shows it after the job submits its commands.
The service rejects work for a removed target. Other targets and calculations continue.
A remote frame can create a drawing control. The local application alone can send GPU work.

## Handle errors

The service reports a separate error for an unsupported device, device loss, a paused target, or an old target reference.
The service remembers a device setup error. Call `reinitialize` to release the old resources and try again.
Attach each active target again. Drop a queued job before it starts to cancel it.
The device finishes commands that it already received.

## Set up the browser

Build the WebAssembly (Wasm) module and its JavaScript bindings from the repository root.
Use Python 3 to read the build directory that Cargo selects.

```sh
cargo build --locked --profile uat --target wasm32-unknown-unknown -p foundation_ui_gpu --lib
cargo_output=$(cargo metadata --no-deps --format-version 1 | python3 -c 'import json, sys; print(json.load(sys.stdin)["target_directory"])')
mise exec -- wasm-bindgen --target web \
  "$cargo_output/wasm32-unknown-unknown/uat/foundation_ui_gpu.wasm" \
  --out-dir "$cargo_output/ui-gpu-web"
```

On Windows, use `py -3` in place of `python3`.

Use a secure browser context with WebGPU support. Pass the same graphics object to the frame renderer.

See the [browser host setup](../foundation_ui_native/examples/ui_todo/web/app.js).

A browser application built in Rust calls `BrowserGraphics::install(&ctx, config)` and passes that object to JavaScript.
An existing canvas can also call `await graphics.attach("preview", canvas)`. Call `remove()` when the application removes it.
The frame renderer handles resize and removal for a DrawingSurface control.

## Lend a browser device

Use `BrowserDeviceExchange::install` with the context and action manager of the application.
Register `GraphicsReady` in the action registry and pass `host:foundation_gpu_ready` to `install`.
To use a different action, register a host action with typed input `lease::Notice`.
In that action, get `DeviceExchange` from the context and call `accept(&event.input_value)`.
The graphics action stays local when the action manager also has a server transport.

A Rust action gets `DeviceExchange` from its context and calls `request(Selection { device, surface })`.
The request returns a ticket. Await its `wait()` method to obtain a lease or an error.
Call `lease.compute` for buffer work or `lease.process_texture` to change the supplied texture.
Drop the lease when Rust finishes its work.

Pass a JavaScript callback to `install` before the application asks for a device. Read the device and surface names.
Call `deny` if the host cannot lend the requested resources.
Pause host access and call `ready` if the host can lend them.
[Browser request interface](src/browser_handoff.rs#L143-L182)

The generation is a positive JavaScript `BigInt` that identifies this version of the resources.
Increase the generation when the host replaces the device or target.
The JavaScript host creates and owns the WebGPU device, its command queue, and the optional texture.
Pass these existing objects to `ready` on the browser event loop that uses them.
The Rust lease sends work to that event loop. JavaScript submits commands on the supplied device's queue.
The lease can calculate with a buffer or update the supplied image.
The host keeps control of the canvas, presents the image, and destroys its device when finished.

The browser bridge keeps the original device. The lease uses that device for all its work.
Before it accepts a texture, the bridge binds the texture on that device. WebGPU rejects a texture from another device.
Supply a two-dimensional `rgba8unorm` texture with one sample per pixel and the `TEXTURE_BINDING` and `COPY_DST` flags.
For a buffer job, omit the texture and surface name. [Browser device checks](src/web_device.js)

Stop host access before you call `ready`.
The bridge waits for earlier queue work before lending the resources.
It calls the return function after the last queued command finishes or the device fails.
Resume host access or copy the image to the canvas after the return function runs.
Call `withdraw()` on the grant before you remove its target.
A request can fail after denial, cancellation, a device change, or an incompatible resource.
The return function also runs if the bridge rejects or cancels the grant.

## Borrow a device from the host

A lease gives local Rust code temporary access to a device that the application already owns.
The application keeps its native handles in its provider. Rust receives a request number and the names of the resources.

Register `GraphicsReady` in the local action registry before installing the platform provider.
The built-in action reference is `host:foundation_gpu_ready`.
A custom local action that accepts `Notice` can call `DeviceExchange::accept` on the same context.
The provider must finish its previous use of the resources before it grants access.

Start the request from a local action. Return from the action so the host can dispatch its reply.
Wait for the result in a separate task.

```rust
use foundation_context::Ctx;
use foundation_ui_gpu::lease::{DeviceExchange, LeaseError, PendingLease, Selection};

fn request_preview(ctx: &Ctx) -> Result<PendingLease, LeaseError> {
    let exchange = ctx.get::<DeviceExchange>()
        .ok_or_else(|| LeaseError::Unavailable("No graphics provider".into()))?;
    exchange.request(Selection {
        device: "editor".into(),
        surface: Some("preview".into()),
    })
}

async fn update_preview(ticket: PendingLease, shader: String) -> Result<(), LeaseError> {
    let lease = ticket.wait().await?;
    lease.process_texture(shader, [1, 1, 1]).await?;
    drop(lease);
    Ok(())
}
```

For computation without a surface, use `surface: None` and call `lease.compute`.
Dropping a pending ticket cancels its request. A denied request returns `LeaseError::Denied`.
A replacement generation invalidates the old lease. A lost device requires a fresh host device.
The host resumes use only after its completion callback. The host owns final presentation and device destruction.

## Doc

- [Graphics overview](doc/index.md)
- [Run a graphics computation](doc/getting-started/index.md)
  - [Submit compute work from a native host](doc/getting-started/index.md#submit-compute-work-from-a-native-host)
  - [Follow the Mathalley drawing path](doc/getting-started/index.md#follow-the-mathalley-drawing-path)
- [Check and use drawing surfaces](doc/usage/index.md)
  - [Check a surface size](doc/usage/index.md#check-a-surface-size)
  - [Present to a named surface](doc/usage/index.md#present-to-a-named-surface)
  - [Lend a browser device](doc/usage/index.md#lend-a-browser-device)
