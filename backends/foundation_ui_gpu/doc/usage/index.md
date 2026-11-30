# Usage

[Crate manual](../index.md)

## Check a surface size

Pass the adapter limit and the requested dimensions in physical pixels before you attach a surface.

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

The host presents a blue image on the active surface. Jobs return a typed error when the target is stale or suspended.
For a custom renderer, provide a retained target with `RenderHost`. Use physical pixels for its size.
Use `attach`, `resize`, and `detach` from a job on the owner. [Surface owner](../../src/surfaces.rs)

## Lend a browser device

Use a secure browser context with WebGPU support. Use the existing setup and lease sequence.
A lease gives a Rust job temporary access to the device or texture.
Pause host access before granting the lease. Resume when the return callback reports completion.
[Browser setup](../../README.md#set-up-the-browser), [lease example](../../README.md#lend-a-browser-device), [browser fixture](../../tests/browser/connected.rs)

Call `shutdown().await` on the host service before the host exits.
Keep graphics resources on their owner. Return application data from a job.
