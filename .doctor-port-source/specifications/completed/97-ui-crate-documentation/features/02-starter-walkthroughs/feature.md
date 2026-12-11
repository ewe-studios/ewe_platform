---
feature: "Starter walkthroughs"
description: "Specify small browser, native, and direct-use exercises with observable results."
status: "completed"
approved: 2026-11-30
priority: "medium"
depends_on: ["01-crate-manuals"]
created: 2026-11-30
last_updated: 2026-11-30
tasks:
  completed: 4
  uncompleted: 0
  total: 4
  completion_percentage: 100%
---

# Feature 02. Starter walkthroughs

## Goal

A developer starts with a small example and sees a named part of a screen change.
The developer can follow configuration, build, and runtime steps across a host boundary.

## Story

| Story | Actor | Trigger | Result |
| --- | --- | --- | --- |
| S1 | Application developer | Creates a web application. | The generated starter opens and increments its counter. |
| S2 | Native application developer | Selects a server-backed or on-device host. | A native screen displays the expected update on the selected host. |
| S3 | Library caller | Needs a smaller example for one boundary. | The caller can verify a named update, a frame, or a guest result. |
| S4 | Application developer | Runs a host build before browser preparation. | The guide identifies the receipt and the recovery command. |
| S5 | Application developer | Adds a local command to an application. | The CLI lists the command and forwards arguments to the Rust task. |

## Bounded context

| Object | Owner |
| --- | --- |
| Cross-package starter entry and command path | `ewe_ui` getting started guide. |
| Generated files and project manifest | `foundation_ui_project` getting started and direct-use guides. |
| Native host selection | `foundation_ui_native` getting started guide. |
| Named updates, wire frames, and the guest boundary | The runtime, wire, and WebAssembly direct-use guides in Feature 01. |
| Build input and receipt | `foundation_resources` build guide. |
| Device tools and workflows | The existing [operations manuals](../../../../../bin/ewe_ui/docs/README.md). |
| Full examples and regressions | The [Todo example](../../../../../examples/ui_todo/README.md) and its tests. |

A developer creates, configures, prepares, builds, runs, checks, or retries a starter.
Each guide starts at a known directory and states where subsequent commands run.
A starter uses neutral labels and values. The Todo example supplies source and scenario references.

## Rules

| Question | Answer |
| --- | --- |
| What stays the same? | A starter action selects the same element name throughout its request and update. |
| What is the scope limit? | Each starter shows one visible change with the listed entry points. |
| What is the inverse? | Stop the application and remove the new starter directory to reset the exercise. |
| What can repeat? | Repeat a compatible preparation and build using the documented inputs. |
| What is the order? | Prepare the browser receipt before the server build that consumes it. |
| What changes only one way? | The counter increases once for each successful increment in the exercise. |
| What is fixed? | The walkthrough fixes the host, feature recipe, tool versions, and initial input before verification. |
| What is linked? | The sample code, command output, and screenshot or transcript refer to the same exercise. |

- I1. Every runnable path names prerequisites, working directory, host, feature selection, and expected behavior.
- I2. Starter code uses element names and the receiving view for updates.
- I3. The walkthrough explains the separation of host features, browser compilation, and mobile outputs.
- I4. The walkthrough uses the configured Cargo target directory and checks that browser preparation and consumption agree.
- I5. Local task examples show discovery, argument metadata, forwarding, and the task result.
- I6. Browser and native walkthrough evidence states the actual platform and host used.

Must have a browser starter, a native starter with each host choice, and a short direct-use path.
Must give separate instructions for mobile device setup and browser package preparation.
Give the reader code or files to write and a command to run a first operation.
Explain the upstream caller and what uses the result.
Give an observable application result before any automated test command.
Use public APIs for every copyable example. Keep numeric node allocation in framework code.
Keep the desktop example as a linked check and name the desktop generator proposal separately.

## Acceptance scenarios

| Scenario | Given | When | Then |
| --- | --- | --- | --- |
| A1. Open the browser starter | The developer has the tools from the build manual and a clean starter directory. | The developer creates, builds, and opens the starter. | The screen shows `0`. One click on **Increment** changes the output to `1`. |
| A2. Run a native starter through a server | A supported simulator or emulator can reach the configured service address. | The developer launches the server-backed screen and invokes its action. | The native screen displays the service result. The guide identifies the service and renderer. |
| A3. Run a native starter on the device | The developer has staged the Rust library and bindings for a supported target. | The developer launches the on-device screen and invokes its local action. | The local core supplies the result. The guide identifies the Rust entry point. |
| A4. Inspect a small update | The direct-use guide defines an element named `entry-count`. | The caller runs one action with initial value `0`. | The named view changes to `1`, and the guide identifies the public call that caused the change. |
| A5. Recover from a missing receipt | No valid receipt exists for the selected Todo browser build. | The reader attempts the server build and follows the recovery step. | The first build reports a receipt error. Preparation produces a valid receipt and the retry reaches the server start. |
| A6. Discover a local task | The project manifest declares the `notes` namespace and a `show` task. | The reader invokes the task with the label `Notebook`. | Help lists the task input, and the task prints `Notebook` with a successful status. |

## Technical breakdown

### Walkthrough routes

| Route | Starting point | Evidence |
| --- | --- | --- |
| Web | Generate `FieldNotes` with `ewe_ui new --name FieldNotes --target web --output .`. Link to the current build and run manual. | Record the served address and a browser result. Trace the existing page, script, bindings, and Rust counter. Use the separate direct-update route for named rendering. |
| Mobile with server | Generate `FieldNotes` for Android or iOS with `--app-id com.example.fieldnotes --host server`. | Run the Todo service with a fresh database as a compatible endpoint. Start at `GET /open-count`. Add one record and invoke `server:refresh_count`. Verify the updated count. |
| Mobile on device | Generate a mobile starter with `--host on-device`. Use the native preparation path for its target. | Identify the library, generated binding, host callback, and resulting screen update. Give paths for Android and iOS. |
| Direct update | Declare `id="entry-count"` in an `Html` view. Route an action to the receiving view and use `Target::from("#entry-count")`. | Compile with the selected runtime action feature. Check that only the intended output changes from `0` to `1`. |
| Direct frame | Use `foundation_ui_wire` public writer and reader. Link to the established browser frame example. | Decode the same frame kind and named operation. Use the synchronous read example only for the small in-memory fixture. |
| Direct guest | Use the `foundation_wasm` integration module or a minimal example based on it. Choose its supported host. | Record the Wasm target, feature flags, exported entry, host invocation, and returned value. |
| Local task | Register `notes:show` in a Rust task package under `tools/tasks`. List the task and invoke it with `Notebook`. | Show namespace, positional argument metadata, help, output, and status. |

Use [generator templates](../../../../../backends/foundation_ui_project/templates) to describe the actual starter output.
Verify the first page with the generated template. Its script enables **Increment** after it loads the WebAssembly guest.
Use the app runtime for the separate named-update exercise.
Link to the [server iOS example](../../../../../examples/ui_todo/ios/todo_server/README.md) and [local iOS example](../../../../../examples/ui_todo/ios/todo_on_device/README.md).
Link to the [server Android example](../../../../../examples/ui_todo/android/todo_server/README.md) and [local Android example](../../../../../examples/ui_todo/android/todo_on_device/README.md).
Use a transcript or screen capture of the checked behavior in each implemented walkthrough.
Use the existing [desktop screenshot evidence](../../../../92-desktop-renderer-decision/features/02-tauri-todo-check/feature.md) for the optional Tauri link.
Use the existing starter layout for the generated paths. Use a label and a named output for the direct-use exercise.

### Evidence to carry forward from Todo

| Topic | Source and required lesson |
| --- | --- |
| Package and feature split | [Manifest](../../../../../examples/ui_todo/Cargo.toml) and [library entry](../../../../../examples/ui_todo/src/lib.rs). The default is `server`. The browser selects `web` for `wasm32-unknown-unknown`. The native bridge compiles the `mobile` entry on a non-Wasm target. State the complete flags for each command. |
| Application manifest and tasks | [Example manifest](../../../../../examples/ui_todo/ewe-ui.toml), [task registry](../../../../../examples/ui_todo/tools/tasks/src/lib.rs), and [local forwarding](../../../../../bin/ewe_ui/src/local.rs). Explain relative manifest discovery, namespace, argument kinds, and task execution. |
| Browser manifest | [Browser manifest](../../../../../examples/ui_todo/browser.toml). Explain script entry, page, resource and Connect settings, and companion outputs. |
| Resource manifest | [Resource manifest](../../../../../examples/ui_todo/resources.toml). Explain named files, generated files, target filters, and per-target staging destinations. |
| Build script | [Build script](../../../../../examples/ui_todo/build.rs). Generate the service for server or mobile. Skip host packaging on the Wasm target. Select resource targets, then stage generated version and theme files with the other resources. |
| Browser preparation | [Browser producer and reader](../../../../../backends/foundation_resources/src/package/browser.rs). Prepare before the server build. The producer compiles browser features with defaults disabled. The consumer validates the receipt and artifact. Match the release or development mode. Explain how missing inputs or changed artifacts invalidate the receipt. |
| Build isolation | [Build storage](../../../../../docs/build-storage.md) and [build operations](../../../../../bin/ewe_ui/docs/operations/building.md). Select features for each target and find outputs from the configured target and profile. The local Mac uses `/Volumes/Outside/cargo-target`. Wait for the shared Cargo lock. |
| Named elements | [Shared view and actions](../../../../../examples/ui_todo/src/shared/mod.rs) and [render API](../../../../../backends/foundation_ui_runtime/src/view/render.rs). Declare element names with `id`. Send the replacement to the receiving view with a named target. Preserve the name on the replacement when a later action uses it. |
| Browser and native entry points | [Browser entry](../../../../../examples/ui_todo/src/web.rs), [native entry](../../../../../examples/ui_todo/src/mobile.rs), and [server entry](../../../../../examples/ui_todo/src/bin/server.rs). Explain which host owns the action, view, transport, and local state. |
| Guests and frames | [Wasm integration module](../../../../../backends/foundation_wasm/integration/module/src/lib.rs) and [browser frame scenarios](../../../../../backends/foundation_wasm_ui/docs/scenarios/apps-and-frame-operations.md). Keep guest transport separate from UI frame vocabulary and rendering. |

### Browser build and update sequence

```mermaid
sequenceDiagram
    participant D as Developer
    participant P as Browser preparation
    participant H as Host build
    participant B as Browser
    participant A as Action host
    D->>P: Prepare the selected browser package
    P-->>H: Publish prepared files and receipt
    D->>H: Build and start the matching host
    H->>H: Validate receipt and stage assets
    B->>H: Load the page and browser package
    B->>A: Invoke the action for the receiving view
    A-->>B: Return the named view update
    B->>B: Apply the update
```

The producer prepares browser files before the server build uses them. The action host depends on the selected path.

### Faults

| Failed step | Recovery shown in the guide | Observable result | Established inputs |
| --- | --- | --- | --- |
| The selected browser receipt is missing or invalid. | Run preparation for the same application and mode, then build again. | The preparation prints the receipt path and the host can read the prepared artifacts. | Source, manifests, and the last valid package remain the build inputs. |
| A server-backed native screen cannot reach the service. | Confirm the service address from the simulator or emulator and use the host setup guide. | The service accepts the action and the screen shows the result. | The project and staged native package remain available. |
| Native code or bindings are absent. | Run the native preparation for that target and rebuild the same starter. | The device build loads the library and its matching bindings. | The project manifest still selects the same host. |
| The local task input or namespace is wrong. | Use task list and task help, then pass the documented positional value. | The command lists the input or prints the expected value. | The task package and application manifest remain available. |

### Delivery tasks

1. Write the high-level walkthroughs and link each to the corresponding manual.
2. Add the small direct-use examples and the local task exercise.
3. Verify build, run, state update, and recovery on the applicable hosts.
4. Review support claims, record evidence, and link to advanced scenarios.

## Tests

| Coverage | Check | Pass condition |
| --- | --- | --- |
| I1, I6, A1 | Run the web route. | A fresh build opens the screen and the action changes the output. |
| I1, I3, I6, A2 | Run the native server route. | The endpoint responds and the renderer shows its result. |
| I1, I3, I6, A3 | Run the native local route. | The staged library loads and runs the action on the device. |
| I2, A4 | Run the direct update. | `entry-count` changes from `0` to `1`. A sibling keeps its value. |
| I1, I4, A5 | Reproduce the missing-receipt outcome in an isolated source fixture with the shared local target. | The failure identifies the receipt. Preparation and the second build succeed. |
| I5, A6 | Run task list, help, and invocation. | Help describes the positional input. Execution prints `Notebook`. |
| I1, I3 | Run the direct frame and guest exercises. | The frame reader and the guest host each show the documented result on the declared target. |

## Verify

Run each documented command with the prerequisites and working directory stated above.
For the Todo browser reference, run these operations from the repository root.

```sh
cargo run --locked --profile uat -p ewe_ui -- browser-prepare --manifest-path examples/ui_todo/Cargo.toml
cargo test --locked --profile uat -p ui_todo --features browser-tests --test todo_browser_tests
```

Use [operations](../../../../../bin/ewe_ui/docs/README.md) for the native build and device commands.
Verify Android and iOS with a supported device, emulator or simulator for each intended host choice.
Record the command, host, tool versions, Cargo feature recipe, and observed output for each run.
Use the host tools when they are available. Record a pending check if its host tools are unavailable.
A build result and a device run have separate records.
If a required package stops a build, record the blocked check. Keep its acceptance case open until the expected result is visible.
The Todo browser setup is the current command source for receipt preparation.
The operating manuals link to Todo browser preparation before the host build. [Issue 1429](https://github.com/ewe-studios/ewe_platform/issues/1429)

## Done when

- [x] The browser and both mobile host paths give observable results.
- [x] The named target, frame, guest, and task examples use public interfaces.
- [x] The guide explains the application files and preparation order.
- [x] The verification record includes the receipt failure and recovery.
- [x] Platform evidence and any pending checks are explicit.
