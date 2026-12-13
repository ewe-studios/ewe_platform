# Getting started

[Crate manual](../index.md)

## Submit compute work from a native host

Use the graphics processing unit (GPU) service from a command-line application.
The host installs one graphics owner. A small shader doubles each input word and adds one.
Use the default package features. Run the work from the terminal.
Use a machine with a supported compute adapter. Cargo selects the native graphics backend for your operating system.

Create an empty directory outside the framework checkout. Copy the checkout's `rust-toolchain.toml` into it.
Add this `Cargo.toml`.
Replace `/path/to/ewe_platform` with the absolute path to the framework checkout.

~~~toml
[package]
name = "first-ui-gpu"
version = "0.1.0"
edition = "2024"

[profile.uat]
inherits = "dev"

[dependencies]
foundation_context = { path = "/path/to/ewe_platform/backends/foundation_context" }
foundation_ui_gpu = { path = "/path/to/ewe_platform/backends/foundation_ui_gpu" }
futures-lite = "2.6"
~~~

Add `src/main.rs`.

~~~rust
use foundation_context::Ctx;
use foundation_ui_gpu::{GpuConfig, GpuError, GpuService};

fn main() -> Result<(), GpuError> {
    futures_lite::future::block_on(run())
}

async fn run() -> Result<(), GpuError> {
    let ctx = Ctx::host();
    let graphics = GpuService::install(&ctx, GpuConfig::default())?;
    let result = graphics
        .run(|owner| Box::pin(async move {
            let shader = include_str!("double.wgsl");
            owner.compute_words(shader, &[0, 2, 7], 3).await
        }))
        .await;
    graphics.shutdown().await;
    println!("{:?}", result?);
    Ok(())
}
~~~

Add `src/double.wgsl`. WebGPU Shading Language (WGSL) defines the work that runs on the device.

~~~wgsl
@group(0) @binding(0) var<storage, read_write> words: array<u32>;

@compute @workgroup_size(1)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
    words[id.x] = 2u * words[id.x] + 1u;
}
~~~

Run `cargo run --profile uat` from the new directory. Expect `[1, 5, 15]`.
The last argument of `compute_words` starts three workgroups. A workgroup is a set of shader operations that run together.
This shader uses one operation per workgroup. Each operation reads and updates one word.
The service creates the buffer, submits the shader and reads the output. The caller receives owned words.
The owner keeps the device and queue. The host awaits shutdown even when the computation fails.

## Follow the Mathalley drawing path

The Mathalley screen in Todo draws a scene into a native target instead of returning words.
Its `draw` method hands a closure to `NativeDrawingSurface::present`.
That bridge calls `GpuService::run` and `owner.present`. Mathalley's renderer submits the draw commands to the queue.
The graphics owner presents the target after drawing finishes.
[Todo native drawing callback](../../../foundation_ui_native/examples/ui_todo/src/mathalley/native.rs#L72-L101), [queue submission](../../../foundation_ui_native/examples/ui_todo/src/mathalley/gpu.rs#L272-L280), [native service bridge](../../../foundation_ui_native/src/graphics/mod.rs#L261-L279)

See [surface setup and browser leases](../usage/index.md) to draw on a named surface or use a device owned by the host.
