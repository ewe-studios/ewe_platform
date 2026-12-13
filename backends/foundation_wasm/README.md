# Foundation WASM

## Why

When I deliver Rust code as WebAssembly (Wasm), I need a clear boundary between the guest and its host.
This crate gives the host and guest a way to exchange messages, manage temporary memory, and schedule work.
I can check the host and its required imports before I add browser-specific behavior.

### Initialize Todo's WebAssembly host services

The browser calls Todo's Rust entry after it supplies the guest's imports.
The entry gets a host context and installs the task environment for this guest.

```rust
use foundation_context::Ctx;

fn todo_guest_context() -> Result<Ctx, u32> {
    let ctx = Ctx::try_host().map_err(|_| 3u32)?;
    let env = foundation_core::env::wasm(&ctx).map_err(|_| 3u32)?;
    ctx.store(env);
    Ok(ctx)
}
```

This extracts the first part of `init_todo_host`. The production entry returns status `3` when host services are absent.
The `foundation_core` feature `js-foundation-wasm` selects the `foundation_wasm` web interface. Todo enables it with feature `web`.
Build the guest for `wasm32-unknown-unknown` with default features off.
The browser loader supplies the imports and calls the export. The export then uses the context to register Todo's actions.
[Todo Rust entry](../foundation_ui_native/examples/ui_todo/src/web.rs) · [Browser loader and host setup](../foundation_ui_native/examples/ui_todo/web/app.js) · [Todo features](../foundation_ui_native/examples/ui_todo/Cargo.toml)

[Manual](doc/index.md)

## Overview

`foundation_wasm` connects WebAssembly guests to their hosts. A guest is a compiled module that runs inside the host. The crate provides these interfaces.

- Memory allocation and management for Wasm guests
- JavaScript API bindings for Wasm modules
- Animation frame and interval callback handling
- Scheduling and registry systems for async operations
- Type-safe parameter encoding/decoding between Wasm and JavaScript

## Change history

### Version 0.0.2 (2026-01-24)

#### Synchronization changes
- **Migrated to `foundation_nostd::comp` compatibility module**
  - Use `foundation_nostd::comp` for `Mutex`, `RwLock`, and `CondVar`.
  - The common interface selects the implementation with or without the Rust standard library.
  - Handle `LockResult` from `.lock()` with `.unwrap_or_else(foundation_nostd::comp::PoisonError::into_inner)`
  - Clippy simplifies 74 closures.

#### Files Updated
- `schedule.rs`: Updated `Mutex` imports and lock handling
- `registry.rs`: Updated `Mutex` imports and lock handling
- `intervals.rs`: Updated `Mutex` imports and lock handling
- `frames.rs`: Updated `Mutex` imports and lock handling
- `wrapped.rs`: Updated `WrappedItem` to use comp module
- `mem.rs`: Updated `MemoryAllocation` lock handling (~15 methods)
- `jsapi.rs`: Updated all static Mutex operations (~50+ lock calls)

#### Benefits
- **Unified API**: Single compatibility layer for all sync primitives
- **Compatibility layer**. The shared interface hides implementation changes.
- **Better abstraction**: Cleaner separation between std/nostd implementations
- **Consistent**: All mutex usage goes through the same interface

#### Tests
- All 41 unit tests passed.
- No behavioral changes to existing functionality
- Lock poisoning handled gracefully in all contexts

---

## Doc

- [WebAssembly host overview](doc/index.md)
  - [Targets and features](doc/index.md#targets-and-features)
  - [Topics](doc/index.md#topics)
- [Run and call a guest](doc/getting-started/index.md)
  - [Use it in an application](doc/getting-started/index.md#use-it-in-an-application)
  - [Read a returned number](doc/getting-started/index.md#read-a-returned-number)
- [Choose a host and send a message](doc/usage/index.md)
  - [Select the host](doc/usage/index.md#select-the-host)
  - [Send a message or a stream](doc/usage/index.md#send-a-message-or-a-stream)
  - [Generate binary entries](doc/usage/index.md#generate-binary-entries)
