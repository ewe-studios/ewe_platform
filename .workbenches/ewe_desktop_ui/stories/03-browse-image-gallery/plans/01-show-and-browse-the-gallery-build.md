# Prepare Gallery with the shared browser builder

## Scope

Use the project resource handle for Gallery. Remove `web/build.sh` after the shared path passes.
WebAssembly (Wasm) runs the application and the SQLite worker as separate modules.
The existing [screen references](../design/sqlite-storage.md) apply. This change preserves the screen layout and server routes.

## Design

The preparation command builds both packages before the host build takes the Cargo lock.

```mermaid
flowchart LR
  A[browser.toml] --> B[ewe_ui browser-prepare]
  B --> C[Application bindings]
  B --> D[Separate worker package]
  C --> E[Checked output record]
  D --> E
  E --> F[Gallery build.rs]
  F --> G[Four server assets]
```

Keep the Gallery build script small. The following call stages the selected browser resources during the host build.

```rust
let resources = foundation_resources::ResourceBundler::from_manifest("resources.toml")?;
resources.web()?.build_browser_from_manifest()?;
```

1. Extend the typed browser settings in `foundation_resources` with a bindings-only output mode.
2. Support a companion from an explicit workspace package. Allow an output name and a checked destination.
3. Keep existing application companions, page generation and Todo settings compatible.
4. Reuse the existing command, package discovery, input hashes, output checks and atomic publication.
5. Prepare `ui_gallery` with its web feature and bundler bindings. Build `foundation_db_sqlite_worker` separately with web bindings.
6. Keep the SQLite engine in the worker only. Preserve `bindings.js`, `gallery.wasm`, `rusqlite.js` and `rusqlite_bg.wasm`.
7. Give Gallery a resource manifest, a browser manifest and a host build script. Skip staging on Wasm builds.
8. Use the shared command in automated checks and guides. Remove the application shell script and its callers.

## Acceptance

- Reject duplicate names, escaping paths, stale inputs, missing packages and corrupted outputs.
- Verify that changing worker inputs invalidates the prepared assets. An unchanged preparation reuses valid outputs.
- Check the existing Todo build and resource tests. Check Gallery with no application JavaScript entry or Node dependency.
- Run both headless Gallery modes, browser restart, multiple tabs and performance checks.
- Check the four response types and isolation headers. Confirm that the client contains no SQLite engine.
