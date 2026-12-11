# Usage

[Crate manual](../index.md)

## Check a surface size

An adapter reports which features and sizes a graphics device supports.
Before you attach a surface, pass the size limit and the requested dimensions in physical pixels.

```rust
use foundation_ui_gpu::{check_surface_extent, GpuError};

fn check_size(limit: u32, width: u32, height: u32) -> Result<(), GpuError> {
    check_surface_extent(limit, width, height)
}
```

## Present to a named surface

Declare a `DrawingSurface` with the name `preview` in an application.
The renderer attaches that surface before the host calls this function.

```rust
use foundation_ui_gpu::{wgpu::Color, GpuError, GpuService};

async fn paint(service: &GpuService) -> Result<(), GpuError> {
    service.run(|owner| Box::pin(async {
        let target = owner.named_surface("preview").ok_or(GpuError::StaleSurface)?;
        owner.clear(target, Color::BLUE).await
    })).await
}
```

The host shows a blue image on the active surface. A job gets an error if the target has changed or paused.
For a new renderer, use `RenderHost` to supply a target that the renderer keeps. Give its size in physical pixels.
Use `attach`, `resize`, and `detach` from a job on the owner. [Surface owner](../../src/surfaces.rs)

## Lend a browser device

Use a secure page on a browser that supports WebGPU, the browser graphics interface.
A lease gives Rust temporary access to a device or texture. A texture is an image stored on the device.
Pause host access before granting the lease. Resume when the return callback reports completion.
[Browser setup](../../README.md#set-up-the-browser), [lease example](../../README.md#lend-a-browser-device)

Call `shutdown().await` on the host service before the host exits.
Keep graphics resources on their owner. Return application data from a job.
