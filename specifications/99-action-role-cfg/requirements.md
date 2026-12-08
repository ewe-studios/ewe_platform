---
description: "Add public action role macros and a shared build helper for app-local role cfgs."
status: "in-progress"
priority: "medium"
created: 2026-12-08
has_features: false
has_fundamentals: false
builds_on: "specifications/completed/69-foundation-ui-v2"
---

# Specification 99. Action role configuration and public role macros

## Terms

- A compile-time configuration (cfg) is a flag that the Rust compiler evaluates.
- A build script is a Rust program that Cargo runs before it compiles a package.
- A host build can run display actions. It is a browser build or a mobile build.
- A server build can run service actions.
- A role macro keeps a group of Rust items in the builds that match one role.

## Scope

This specification does three things:

1. Add public role macros to `foundation_ui_runtime`.
2. Add a shared build helper that writes the role cfgs for an app.
3. Refactor `ui_todo` to remove the `HostRole` marker, the `HostCache` trait, and the `ActiveRole` alias.

This specification adds no Cargo features.
It does not change action behavior or the wire format.

## Problem

The runtime's build script sets the role cfgs for the runtime crate only.
A consumer crate cannot read those cfgs.

Today `ui_todo` calls hidden macros with `@items` tags.
It also uses a const-generic marker and a trait to select the client state type.
That works, but the trait and the marker add indirection.

## Design

### Public macros

`foundation_ui_runtime` exports these macros:

| Macro | Keeps items in |
| --- | --- |
| `host!` | Browser and mobile builds |
| `not_host!` | Builds that are not hosts |
| `server!` | Server builds |
| `browser!` | Browser builds |
| `mobile!` | Mobile builds |
| `host_enabled!` | Returns `true` on a host build |
| `server_enabled!` | Returns `true` on a server build |

The macros forward to the existing hidden macros.
Users never write `@items` or `@enabled`.

`server!` and `not_host!` are separate gates.
They differ when a build enables both the host role and the server role.

### Build helper

`foundation_buildtools` gains a module with three functions:

```rust
pub fn emit_action_roles();
pub fn emit_action_roles_with(explicit: [bool; 3]);
pub fn resolve_roles(explicit: [bool; 3], os: &str, families: &str) -> [bool; 4];
```

`emit_action_roles()` reads `CARGO_FEATURE_WEB`, `CARGO_FEATURE_MOBILE`, and `CARGO_FEATURE_SERVER`.
`emit_action_roles_with()` accepts the three booleans in this order: browser, mobile, server.
`resolve_roles()` returns four booleans in this order: browser, mobile, server, host.
It applies the auto-detect rule when no explicit role is set:

- Android or iOS: mobile.
- WebAssembly (wasm): browser.
- All other targets: browser, mobile, and server.

The helper prints one line for each role:

```
cargo::rustc-check-cfg=cfg(ewe_action_<name>)
cargo::rustc-cfg=cfg(ewe_action_<name>)
```

The second line appears only for an enabled role.
`host` is `browser || mobile`.

The runtime's build script calls `emit_action_roles_with` with its own `action-*` features.
An aligned app calls `emit_action_roles()` in its `build.rs` and uses `#[cfg(ewe_action_*)]` on items and fields.

### App refactor

`ui_todo` keeps the runtime macros as the source of the decision.
It replaces the trait and the marker with two type aliases:

```rust
foundation_ui_runtime::host! {
    #[derive(Clone, Default)]
    struct ClientState { ... }

    type Client = ClientState;

    impl StoreState {
        fn client_filter(&self) -> Filter { self.client.filter.clone() }
    }
}

foundation_ui_runtime::not_host! {
    type Client = ();

    impl StoreState {
        fn client_filter(&self) -> Filter { Filter::All }
    }
}

#[derive(Clone, Default)]
struct StoreState {
    ...
    client: Client,
    ...
}
```

`snapshot` calls `self.client_filter()`.
`install_cache` has one definition for each role.

```mermaid
flowchart TD
    RBS[Runtime build script] --> RC[Runtime role cfgs]
    RC --> HM[Hidden role macro]
    HM --> PM[Public role macros]
    PM --> APP[App items]
    ABS[App build script] --> H[emit_action_roles]
    H --> AC[App role cfgs]
    AC --> FIELD[App items and fields]
```

Caption: The runtime path gates app items. The app path enables field gating for aligned apps.

## Requirements

### R1. Public names

The runtime exports the seven macros.
Each macro hides the internal tags.
A user writes `host! { ... }`, not `host! { @items ... }`.

### R2. Host and not-host

`host!` keeps its items when `ewe_action_host` is set.
`not_host!` keeps its items when `ewe_action_host` is not set.
Exactly one of the two keeps the same item group.

### R3. Server

`server!` keeps its items when `ewe_action_server` is set.
`server!` and `not_host!` are separate gates.
They differ when both the host role and the server role are enabled.

### R4. Build helper

`emit_action_roles()` writes the four role cfgs for the calling package.
It writes a check-cfg line for every role name.
It writes a cfg line only for an enabled role.
When no app role feature is set, it uses the target rule.

### R5. App simplification

`ui_todo` has no `HostRole`, `HostCache`, or `ActiveRole`.
`StoreState.client` has type `Client`.
`Client` is `ClientState` on a host build and `()` on a non-host build.

### R6. No new Cargo features

No feature is added to the runtime, the build helper, or the app.

## Scenarios

### Scenario 1. Host item gate

Given a browser build
When the runtime compiles
Then `host!` keeps its items
And `not_host!` removes its items

### Scenario 2. Server item gate

Given a server build
When the runtime compiles
Then `server!` keeps its items
And `not_host!` keeps its items
And `host!` removes its items

### Scenario 3. Field gate in an aligned app

Given an app that calls `emit_action_roles()` in its build script
And a host build
When the app compiles
Then `#[cfg(ewe_action_host)]` fields remain

### Scenario 4. No trait in the app

Given the refactored `ui_todo`
When a developer reads the role code
Then no role trait and no const-generic marker appear

## Files

| File | Change |
| --- | --- |
| `backends/foundation_buildtools/src/action_roles.rs` | New helper. |
| `backends/foundation_buildtools/src/lib.rs` | Declare and export the module. |
| `backends/foundation_buildtools/tests/action_roles_tests.rs` | Test role resolution. |
| `backends/foundation_ui_runtime/src/action/roles.rs` | Add the public wrappers and the `@not_items` arm. |
| `backends/foundation_ui_runtime/build.rs` | Use the helper. |
| `backends/foundation_ui_runtime/Cargo.toml` | Add the build-dependency. |
| `examples/ui_todo/src/shared/mod.rs` | Remove the trait and marker. |
| `examples/ui_todo/src/shared/countdown.rs` | Use `host!`. |
| `examples/ui_todo/src/shared/pending/mod.rs` | Use `host!`. |
| `examples/ui_todo/src/shared/countdown/host/mod.rs` | Use `host!`. |

## Verification

```sh
cargo test -p foundation_buildtools
cargo check -p foundation_ui_runtime
cargo check -p foundation_ui_runtime --features action-server
cargo check -p foundation_ui_runtime --features action-browser
cargo check -p foundation_ui_runtime --features action-mobile
cargo test -p ui_todo --features server --test actions
cargo check -p ui_todo --features mobile --lib
```

The browser check follows the existing `ewe_ui browser-prepare` recipe in Specification 95. The local Cargo target is shared. Do not set an alternate target directory.

## Risks

- The app and runtime role sets can differ when a dev-dependency adds roles. App-local field cfgs are safe only when the two sets match. `ui_todo` uses the runtime macros, so it does not depend on the app-local cfgs.
- The public macros add seven names to the runtime's interface. Keep them documented and stable.
- `server!` and `not_host!` are not the same. Document the difference.

## Done when

- The seven macros exist.
- The helper has tests.
- `ui_todo` has no role trait and no const-generic marker.
- All verification commands pass.
- `progress.md` and `learnings.md` are current.
