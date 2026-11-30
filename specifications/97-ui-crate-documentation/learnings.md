# Learnings

- The native core package name is `foundation_ui_native`. The workspace has separate runtime, wire, and renderer packages.
- Current operations and scenario pages already have stable links under `docs/`. Crate indexes can link to these pages.
- The Todo browser build prepares a receipt before the server build. The server build reads and validates that receipt.
- The Todo application uses one package with host-specific features. The generator can use separate packages.
- The native server-backed path and the on-device path differ in where an action runs.
- The project generator supports web, Android, and iOS. The Todo desktop smoke test uses its own Tauri example.
- The Todo operations manuals now link to the browser preparation step in the example. [Issue 1429](https://github.com/ewe-studios/ewe_platform/issues/1429).
- The generated web counter calls the WebAssembly guest through bindings. The separate named-update exercise uses the UI runtime.
- The generated server-backed mobile host needs a compatible service. The Todo service supplies the starter route and refresh action.
- The generated web project pins a resource version that the public registry did not supply during verification. [Issue 1440](https://github.com/ewe-studios/ewe_platform/issues/1440).
- The checkout web test uses local packages through its documented command option.
- Portable runtime element updates use a selector that begins with `#`. The markup declares the name without that prefix.
- The Android and iOS starter defaults use different Todo server ports. Read the configured native template before you give a command.
- The isolated Todo check confirms the same host check succeeds after preparation with a matching debug receipt.
- The graphics compute example uses Metal on the Apple M5 test host and runs without a view.
- A single path entry for the resource crate lets the generated web project build from the checkout.
- The resource example selects the same crate features in its regular and build dependencies.
- The component tabs support Enter activation. Space remains open in [issue 1450](https://github.com/ewe-studios/ewe_platform/issues/1450).
