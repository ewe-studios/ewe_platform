# Getting started

[Crate manual](../index.md)

Start with the surface extent check on a native host. It has no graphics device requirement.
A surface is a target where the host presents an image.

```sh
cargo test --locked --profile uat -p foundation_ui_gpu --test integration phone_sized_extent_is_within_the_adapter_limit
```

A size within the adapter limit succeeds. A zero width or height suspends a surface.
An oversized nonzero extent returns `GpuError::ExtentUnsupported`. [Surface checks](../../tests/surfaces.rs)

For a graphics processing unit (GPU) compute job, use a native device with compute support.
The fixture installs `GpuService` in the host context and runs a shader on the device owner.
Run the ignored adapter test explicitly when the machine has a supported device.

```sh
cargo test --locked --profile uat -p foundation_ui_gpu --test integration compute_without_a_view -- --ignored --nocapture
```

The shader returns `[1, 5, 15]` for the input `[0, 2, 7]`.
The test prints the adapter and waits for service shutdown. [Compute test](../../tests/mod.rs), [shader](../../tests/shaders/double.wgsl)
