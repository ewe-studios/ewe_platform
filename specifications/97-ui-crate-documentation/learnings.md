# Learnings

- The native core package name is `foundation_ui_native`. The workspace has separate runtime, wire, and renderer packages.
- Current operations and scenario pages already have stable links under `docs/`. Crate indexes can link to these pages.
- The Todo browser build prepares a receipt before the server build. The server build reads and validates that receipt.
- The Todo application uses one package with host-specific features. The generator can use separate packages.
- The native server-backed path and the on-device path differ in where an action runs.
- The project generator supports web, Android, and iOS. The Todo desktop smoke test uses its own Tauri example.
- The operations manuals omit the Todo browser preparation step. The example contains that step. [Issue 1429](https://github.com/ewe-studios/ewe_platform/issues/1429).
- The generated web counter calls the WebAssembly guest through bindings. The separate named-update exercise uses the UI runtime.
- The generated server-backed mobile host needs a compatible service. The Todo service supplies the starter route and refresh action.
