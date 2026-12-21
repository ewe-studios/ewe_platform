# Foundation packages and the component plan

The owner places the cross-platform component library above the existing runtimes.
The owner also moves `foundation_gpui` into the desktop core of `foundation_ui`.
This plan describes the migration. The source links show the current implementation.

## Terms

- User interface (UI) means the controls and content that a person uses.
- GPUI is the desktop rendering library. A graphics processing unit (GPU) runs drawing and compute work.
- WebAssembly (Wasm) runs compiled application code in the browser.
- Hypertext Markup Language (HTML) describes a browser document.
- Hypertext Transfer Protocol (HTTP) carries requests and responses. A remote procedure call (RPC) invokes a service operation.
- A frame carries a view or a change to a view. The wire format defines how hosts exchange these data.
- A binding connects two programming languages. A host runs the application and displays its controls.
- An adapter maps a shared control to a host capability. A named target identifies the part of a view to change.

## Follow one setting

```mermaid
flowchart TD
    A[Application value and named action] --> C[Shared switch rule]
    C --> V[Typed view and runtime]
    V --> D[First browser document]
    V --> F[Full frame or named update]
    D --> B[Browser]
    F --> B
    F --> N[NativeCore]
    N --> G[Desktop GPUI]
    N --> I[SwiftUI]
    N --> K[Android Compose]
    B & G & I & K --> R[Local action or server request]
    R --> A
```

The arrows show view delivery and input flow for the planned switch. They do not show package imports.

1. Give Product updates a name, a value and a locked flag in the [setting plan](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/02-choose/plans/01-outcome.md).
2. Map the control through the existing [switch vocabulary](../../backends/foundation_ui_wire/src/vocab/web.rs).
3. Let the host display one focusable control and keep its focus across a named update.
4. Send one named action for accepted input. Reject changes when the setting is locked.
5. Compare the displayed value, spoken state and committed change count in local and server sessions.

## Current packages and reuse rules

### From source text to a view

| Current source | What it supplies | Component rule |
| --- | --- | --- |
| [`foundation_ui`](../../backends/foundation_ui/Cargo.toml) | `shared/ui_base` owns portable rules. The optional `web` module uses traits, wire types, signals and Wasm UI. | Preserve the [browser contracts](web-components.md) through [the web adapter](../../backends/foundation_ui/README.md#browser-compatibility). |
| [`foundation_signals`](../../backends/foundation_signals/src/lib.rs) | Signals notify readers when a value changes. The current controls select single-threaded signals. | Keep browser signal handles out of shared control signatures. |
| [`foundation_ui_template`](../../backends/foundation_ui_template/src/localization.rs) and [`foundation_macros`](../../backends/foundation_macros/src/html_macro/codegen.rs) | The parser identifies complete messages. The macros generate view operations. | Share extraction rules with [`foundation_i18n_build`](../../backends/foundation_i18n_build/README.md). Keep parsing in build tools. |
| [`foundation_ui_traits`](../../backends/foundation_ui_traits/src/html.rs) | `Html`, [text](../../backends/foundation_ui_traits/src/text.rs), markup parts and [platform types](../../backends/foundation_ui_traits/src/platform_types.rs) describe a view. | Keep authored text distinct from private values. Reuse these types at the view boundary. |
| [`foundation_context`](../../backends/foundation_context/src/lib.rs) and [`foundation_i18n`](../../backends/foundation_i18n/src/lib.rs) | The render context carries the language and message resolver. | Resolve a complete message once per render snapshot. Check the [consumer](../../integration/foundation_i18n_consumer) against both locale files. |
| [`foundation_ui_runtime`](../../backends/foundation_ui_runtime/src/view/platform.rs) | Selects a platform view. [Rendering](../../backends/foundation_ui_runtime/src/view/render.rs) supports full views and named placement. [Lowering](../../backends/foundation_ui_runtime/src/view/lower.rs) converts trees to operations. | Use existing targets and the [dispatcher](../../backends/foundation_ui_runtime/src/dispatch/dispatcher.rs). Keep numeric handles internal. |
| [`foundation_ui_wire`](../../backends/foundation_ui_wire/schema) | Defines operations, frames, actions, state and the initial capability exchange. | Check existing vocabulary and fallback rules first. Add a shared operation only when hosts need a new meaning. |

### From a view to a host

| Current source | What it supplies | Component rule |
| --- | --- | --- |
| [`foundation_ui_http`](../../backends/foundation_ui_http/src/media_html.rs) | Selects a document or frame. [Action routes](../../backends/foundation_ui_http/src/action_route.rs) and [sockets](../../backends/foundation_ui_http/src/socket.rs) reach the dispatcher. | Exercise the first document separately. The [Hello server](../../backends/foundation_ui_native/tests/acceptance/hello/app/server.rs) shows both responses. |
| [`foundation_ui_connectrpc`](../../backends/foundation_ui_connectrpc/src/lib.rs) | `ConnectActionTransport` carries wire frames through the [service contract](../../backends/foundation_ui_connectrpc/proto/actions.proto). | Reuse the same action and capability checks when an application selects Connect. Keep transport selection outside controls. |
| [`foundation_wasm`](../../backends/foundation_wasm/runtime/foundation-wasm.js) | `WasmLoader` connects browser memory and calls to compiled code. | Reuse the loader through the [browser entry](../../backends/foundation_wasm_jsruntime/runtimes/runtime-entry.js). |
| [`foundation_wasm_ui`](../../backends/foundation_wasm_ui/src/actions.rs) | `LocalApp` handles named local actions. [`App`](../../backends/foundation_wasm_ui/src/app.rs) also supports reactive rendering and server output. | Exercise [local Rust actions](../../backends/foundation_ui_native/examples/ui_todo/src/web.rs). Keep receivers and browser form bindings in the web adapter. |
| [`foundation_wasm_jsruntime`](../../backends/foundation_wasm_jsruntime/src/lib.rs) | Packages browser scripts. [Actions](../../backends/foundation_wasm_jsruntime/runtimes/foundation-ui-actions.js) select delivery. [Frames](../../backends/foundation_wasm_jsruntime/runtimes/foundation-ui-frames.js) update elements. | Reuse the [behavior registry](../../backends/foundation_wasm_jsruntime/runtimes/foundation-ui-behaviours.js) for initial markup and later updates. Check cleanup after removal. |
| [`foundation_ui_native`](../../backends/foundation_ui_native/src/core.rs) | `NativeCore` connects desktop, Apple mobile and Android to frames and structured input. The [application workflow](../../backends/foundation_ui_native/README.md) also covers web delivery. | Preserve the host, application entry points and build tasks. Route each adapter through the existing host. |
| [`foundation_ui_gpu`](../../backends/foundation_ui_gpu/src/lib.rs) | `GpuService` runs work on the device owner. [Named surfaces](../../backends/foundation_ui_gpu/src/surfaces.rs) support [native](../../backends/foundation_ui_native/src/graphics/mod.rs) and [browser](../../backends/foundation_ui_gpu/src/browser.rs) drawing. | Use this path for custom graphics. Ordinary controls need no custom surface. Test surface release and reuse for custom drawing. |
| [`foundation_ui_project`](../../backends/foundation_ui_project/src/application.rs) | Loads project settings and generates applications from [templates](../../backends/foundation_ui_project/templates). | Update starter imports and package references with the migration. Build generated applications in both modes. |

## Desktop core in foundation_ui

The optional [`foundation_ui::gpui::inspection`](../../backends/foundation_ui/src/gpui/inspection.rs) module exposes [window inspection](../../backends/foundation_ui/src/gpui/inspection/inspector.rs).
The [native desktop host](../../backends/foundation_ui_native/src/desktop/mod.rs) uses upstream GPUI for rendering.
The target `foundation_ui/gpui` core owns reusable desktop capabilities and tooling. Inspection is its first tool.

1. Move the inspector, process support and platform dependencies together. Keep inspection optional for desktop builds.
2. Keep reusable focus, input and accessibility mappings in the desktop core. Let the host own windows and frame delivery.
3. Preserve the [native test exports](../../backends/foundation_ui_native/src/infrastructure/testing/desktop.rs). Switch both [native feature paths](../../backends/foundation_ui_native/Cargo.toml) and [inspection tests](../../backends/foundation_ui_native/tests/inspection_spec) together.
4. Keep the dependency direction from `foundation_ui_native` to `foundation_ui`. Prevent a return dependency, including optional features.
5. Update workspace membership, [build checks](../../ci/packages.toml) and lockfiles. Remove the old package after consumers migrate.
6. Check the default and inspection builds. Check that browser and mobile builds exclude desktop tooling.
7. Run the window checks on Linux, macOS and Windows. Use isolated sessions for input tests.

## Native libraries and tools

The Rust adapters describe the control and its actions. Each mobile library implements the device behavior.
Check the existing control first. Add missing capabilities in the library so generated applications can use them.

| Work | Apple mobile (iOS) | Android |
| --- | --- | --- |
| Render | Extend [Screen.swift](../../mobile/ios/Sources/EweUI/Screen.swift) and [SwiftUI controls](../../mobile/ios/Sources/EweUI/ControlViews.swift). | Extend [EweScreen.kt](../../mobile/android/ui/src/main/kotlin/ewe/ui/compose/EweScreen.kt) and [Compose controls](../../mobile/android/ui/src/main/kotlin/ewe/ui/compose/ControlComponents.kt). |
| Return input | Preserve accessibility names and events through [Host.swift](../../mobile/ios/Sources/EweUI/Host.swift) and [NativeCoreAdapter.swift](../../mobile/ios/Sources/EweUI/NativeCoreAdapter.swift). | Preserve semantics and events through [EventBridge.kt](../../mobile/android/core/src/main/kotlin/ewe/ui/runtime/EventBridge.kt) and [CoreBinding.kt](../../mobile/android/binding/src/main/kotlin/ewe/ui/android/CoreBinding.kt). |
| Mount and package | Test [local](../../mobile/ios/Sources/EweUI/LocalScreen.swift) and [server](../../mobile/ios/Sources/EweUI/ServerScreen.swift) screens with the [Swift package](../../Package.swift). | Test both [host modes](../../mobile/android/ui/src/main/kotlin/ewe/ui/compose/EweHost.kt) with the [Gradle modules](../../mobile/android/settings.gradle.kts). |
| Validate | Extend [renderer and conformance tests](../../mobile/ios/Tests/EweUITests). Launch both [starters](../../backends/foundation_ui_project/templates/ios-app) in the simulator. | Run core and control tests. Extend [device tests](../../mobile/android/ui/src/androidTest/kotlin/ewe/ui/compose). Launch both [starters](../../backends/foundation_ui_project/templates/android-app) in the emulator. |

1. Preserve each device's focus, text entry, selection, gestures and assistive input. Send only accepted actions to the application.
2. For wire changes, regenerate [Swift](../../mobile/ios/Sources/EweWire) and [Kotlin](../../mobile/android/core/src/generated/kotlin) tables. Compare decoded fixtures on both platforms.
3. For Rust interface changes, update [binding generation](../../backends/foundation_ui_native/src/tasks/bindings.rs). Stage the matching libraries before testing.
4. Extend [device build and launch tasks](../../backends/foundation_ui_native/src/tasks/project) when a capability requires new resources or device setup.
5. Reuse the [Apple](../../backends/foundation_ui_native/tests/acceptance/hello/ios.rs) and [Android](../../backends/foundation_ui_native/tests/acceptance/hello/android.rs) driver patterns. Keep each story's checks in its own suite.
6. Record the device, delivery mode, visible result, accessible state and action count for each scenario.

## Verification order

| Check | Evidence to collect before migration passes |
| --- | --- |
| Representation | Run [platform selection](../../backends/foundation_ui_runtime/tests/render_platform_tests.rs), [named operations](../../backends/foundation_ui_runtime/tests/view_lower_tests.rs), [wire gates](../../backends/foundation_ui_wire/tests/writer_gate_tests.rs) and [fixtures](../../backends/foundation_ui_wire/tests/fixtures_tests.rs). |
| Delivery | Compare [HTTP responses](../../backends/foundation_ui_http/tests/response.rs) and [Connect exchanges](../../backends/foundation_ui_connectrpc/tests/exchange.rs) for supported transports. |
| Browser | Run component and browser behavior tests. Extend the [Chrome switch check](checks/chrome-switch/check.md) to local actions. Verify focus and one listener after replacement. |
| Native | Run desktop inspection and mobile library tests. Repeat every story scenario locally and through a server on each host. |
| Distribution | Run [template builds](../../bin/platform/tests/templates_build.rs) and [application checks](../../bin/ewe_ui/tests/application.rs). Launch generated applications against the staged packages. |

These checks define future acceptance evidence. See [current results](handoff.md) and the [component catalog](catalog.md).

## Platform inspection in foundation_ui

Move the reusable inspection work from [Hello](../ewe_desktop_ui/stories/01-render-hello/hello-test-plan.md) and [Greeting](../ewe_desktop_ui/stories/02-submit-greeting/greeting-test-plan.md) into the following modules.
Start with web. Keep expected words, colors, artwork, request counts and application actions in the story fixtures.

| Target module | Operations to expose | Existing support to use | Proof |
| --- | --- | --- | --- |
| `foundation_ui/web/inspection` | Read named text, bounds, identity and changes. Send input and locate a modal. | Use [browser automation](../../backends/foundation_browser/src/web.rs), the [named collector](../../backends/foundation_inspect/js/named-elements.js) and [measurement script](../../backends/foundation_wasm_jsruntime/runtimes/foundation-ui-stats.js). | Observe an early update without changing the page. Test missing elements, timeout and cleanup. Check the tools bundle and direct import separately. |
| `foundation_ui/gpui/inspection` | Select a window, send input, read accessibility data, capture the window and sample a border. | Use [desktop inspection](../../backends/foundation_ui/src/gpui/inspection) and [Apple observations](../../mobile/ios/Sources/EweMacOSObservations). | Check text, bounds, focus, pixels and process cleanup on macOS, Windows, Linux X11 and Wayland. |
| `foundation_ui/ios/inspection` | Select and retain a test window. Read named observations, attachments and capture scope. | Use [XCTest observations](../../mobile/ios/Sources/EweIOSObservations), [device tasks](../../backends/foundation_ui_native/src/tasks/device/ios.rs) and the [report reader](../../backends/foundation_mobile/src/inspection.rs). | Check the original window after input. Distinguish display captures from window captures. Preserve failure reports and release the simulator. |
| `foundation_ui/android/inspection` | Select the application window, read accessibility data, send input and match bounds to display pixels. | Use the [device host](../../mobile/android/device-host), [device tasks](../../backends/foundation_ui_native/src/tasks/device/android.rs) and the shared report reader. | Check the selected application after launch. Confirm the modal and border sample. Remove temporary reports on success and failure. |

### Shared services and dependency direction

- Keep [`foundation_browser`](../../backends/foundation_browser/src/lib.rs) independent. Reuse sessions, selectors, page access, screenshots and errors. Preserve existing macro import paths.
- Keep [`foundation_testbed`](../../backends/foundation_testbed/src/wasm/browser.rs) independent. Use its Wasm test runner for browser modules. It already uses `foundation_browser`.
- Keep [`foundation_inspect`](../../backends/foundation_inspect/src/window.rs) responsible for observation types, capture metadata and [rule evaluation](../../backends/foundation_inspect/src/shared/mod.rs). Report unavailable measurements explicitly.
- Reuse [`foundation_mobile`](../../backends/foundation_mobile/src/inspection.rs) for common report conversion. Keep Swift and Kotlin device operations in their native libraries.
- Let the test host supply device operations to the adapters. Keep imports of `foundation_ui_native` out of `foundation_ui`.
- Keep inspection optional per platform. Verify that production starts without loading inspection scripts, browser drivers or device tools.

Run each adapter suite independently. Run every Hello and Greeting scenario through local and server delivery on each applicable host.
Compare the same named target before and after an update. Preserve the original captures and report the capture scope.
Use the [design check contract](../../specifications/runtime-design-checks.md) for repeatable findings.
