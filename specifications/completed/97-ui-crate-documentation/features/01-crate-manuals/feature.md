---
feature: "Crate manuals"
description: "Define first-use and direct-use guides for each package in scope."
status: "completed"
approved: 2026-11-30
priority: "medium"
created: 2026-11-30
last_updated: 2026-11-30
tasks:
  completed: 4
  uncompleted: 0
  total: 4
  completion_percentage: 100%
---

# Feature 01. Crate manuals

## Goal

A developer can find the right package for a task.
Each manual shows how to use its public interface, follow its code, and identify where to extend it.

## Story

| Story | Actor | Trigger | Result |
| --- | --- | --- | --- |
| S1 | Application developer | Opens a crate readme. | The developer reaches an index and finds the first-use guide. |
| S2 | Library caller | Needs a specific operation. | The caller finds a public example with a known result. |
| S3 | Developer | Wants to follow an example in the source. | The developer reaches the real caller or public interface. |
| S4 | Developer | Encounters an uncertain platform or feature. | The manual identifies the supported choices and links to limits. |

## Bounded context

| Object | Owner |
| --- | --- |
| Readme, manual index, and package topic pages | The package in the scope table. |
| Build, run, device, and release procedures | The current [operations manuals](../../../../../bin/ewe_ui/docs/README.md). |
| Steps for a starter that uses more than one package | [Feature 02](../02-starter-walkthroughs/feature.md). |
| Todo application tests and platform variants | The [Todo example](../../../../../examples/ui_todo/README.md). |
| Public types, feature flags, and behavior | The package manifests, public source, and test code. |

The reader opens a readme, selects a topic, follows an example, or locates the public code that the example calls.
The author adds a route to a topic and updates the page that owns its content.
The reviewer checks each route and claim against the source.

## Rules

| Question | Answer |
| --- | --- |
| What stays the same? | Each reused procedure has one source of truth. |
| What is the scope limit? | The package map below defines all manuals for this feature. |
| What is the inverse? | Revert a documentation edit to restore its previous text and links. |
| What can repeat? | Readers can follow a route again without a state change. |
| What is the order? | Identify the owner before writing or linking a topic. |
| What changes only one way? | No value. |
| What is fixed? | The reviewed package scope applies until the owner approves a change. |
| What is linked? | Each documented command, feature, interface, and platform maps to current evidence. |

- I1. Each scoped readme links to its own index. Each index links to its topic areas and back to its readme.
- I2. A new topic gives one canonical location for each procedure.
- I3. Every use example names the public entry, required options, execution context, and observable result.
- I4. Each worked example links to a real caller or public source.
- I5. Every supported path has current source evidence. A planned path links to its proposal.

Provide a getting started topic and a direct-use topic for each package.
The owner defers separate internals pages.
Keep install hints and existing stable links in the readme when readers need them.
Use the actual Cargo names in links, commands, and examples.
Keep generated code, protocol schemas, package metadata, and runtime source outside this change.

## Acceptance scenarios

| Scenario | Given | When | Then |
| --- | --- | --- | --- |
| A1. Find a package topic | The reader starts at a scoped readme. | The reader follows the manual link. | The package index links to the starter and direct-use guides. |
| A2. Find an existing procedure | An operations manual or scenario already gives the steps. | The reader selects that topic from the index. | The reader reaches the existing procedure through a relative link. |
| A3. Use a low-level interface | The reader has the named tools and options. | The reader runs the documented example. | The example produces the documented result with public interfaces. |
| A4. Find the public code | The reader opens a worked example. | The reader follows a source link. | The source shows the real caller or the public interface. |
| A5. Check an unsupported selection | The reader wants to generate a desktop starter. | The reader checks the host table. | The guide shows web, Android, and iOS and links to the desktop generator proposal. |

## Technical breakdown

### File layout

```text
<package>/
  README.md
  doc/
    index.md
    getting-started/
      index.md
    usage/
      index.md
```

The readme gives the package purpose and the manual entry link.
Add a second-level `Why` section near the start of each readme.
Use the owner's first-person voice to explain how this package helps deliver an application.
Name the package's own mechanisms and the result they give a developer. Preserve existing sections and links.
Follow the purpose with a small application code sample. Link to the Todo caller or another direct consumer.
Give the inputs and explain how the example calls the crate and uses its result.
List the manual files and direct section links under `Doc` in each readme.
Give a first operation that a reader can run and observe. Keep checks that use test files in the verification record.
The manual index lists intended readers, supported targets, feature selection, and the route to each topic.
Put each group of topics below its directory.
Use descriptive page names. Add a short index entry for each page.
Each topic links back to its crate index. Use relative links across the repository.
Link to useful existing pages in place. Keep stable links when a later edit moves content.

### Package ownership and topic map

The starter column gives the first exercise. Use the other columns for direct-use topics and source links.
Each source link identifies the owning entry point. Use the manifest and verified behavior when you write.

| Package and source owner | Getting started | Direct use | Source to follow |
| --- | --- | --- | --- |
| [`ewe_ui`](../../../../../bin/ewe_ui/src/main.rs) | Create a FieldNotes starter. Select a target and start it. | Discover commands and task namespaces. Run preparation and build commands. | Command registration, project selection, operations dispatch, and local task discovery. Extend a starter through the project crate. |
| [`foundation_ui_project`](../../../../../backends/foundation_ui_project/src/application.rs) | Generate and inspect a project with `Application`. | Load and validate `ewe-ui.toml`. Select `Target`, `Host`, and `LocalTasks`. | Template staging, validation, and mobile output. Edit the owning templates and run generator checks. |
| [`foundation_ui_native`](../../../../../backends/foundation_ui_native/src/lib.rs) | Start a screen with a native core and choose server or on-device actions. | Build with `NativeCoreBuilder`. Attach host callbacks. Select `app`, `storage`, or `tasks` where needed. | Core, host bridge, command flow, event delivery, resources, graphics, and binding generation. Trace an action and a frame to the renderer. |
| [`foundation_wasm`](../../../../../backends/foundation_wasm/src/lib.rs) | Build and load one small guest with its host. | Use the host boundary, memory, scheduling, frame and stream interfaces, or `WasmBinGenerator`. | Host imports, ownership of guest buffers, scheduling and retry, and binary entry generation. Document host gates before adding an operation. |
| [`foundation_wasm_ui`](../../../../../backends/foundation_wasm_ui/src/lib.rs) | Mount a Rust view in the browser. | Use `App`, `RuntimeBuilder`, scoped signals, event bindings, and the instruction receiver. Apply a named update and receive a live frame. | Mount and disposal, browser action host, renderer, frame translation, and package hooks. Run the browser flow for a new operation. |
| [`foundation_ui_runtime`](../../../../../backends/foundation_ui_runtime/src/lib.rs) | Define and run a shared counter action. | Register an action, decode its input, and update a view with `Target` and `place`. | Action macros, registry, dispatch, state, view compilation, and host feature selection. Add an action or adapter through its current contract. |
| [`foundation_ui_traits`](../../../../../backends/foundation_ui_traits/src/lib.rs) | Construct or return an `Html` value. | Compose template parts, properties, and slots with the public conversion traits. | Template types and platform types. Change a template conversion and try it from a template and a component. |
| [`foundation_ui_components`](../../../../../backends/foundation_ui_components/src/lib.rs) | Build a form from components. | Use configuration and slots. Connect field state, focus, and accessibility behavior. | Component and behavior machinery. Extend a component within shared conventions and update catalog evidence. |
| [`foundation_ui_wire`](../../../../../backends/foundation_ui_wire/src/lib.rs) | Write and read a frame for one view update. | Use the frame builder, reader, limits, vocabulary, and the `reference` feature. | Generated schema, framing, limits, message order, and fixtures. Regenerate and verify a schema change in the owning code. |
| [`foundation_ui_http`](../../../../../backends/foundation_ui_http/src/lib.rs) | Serve a view from a route. | Use `serve_view`, `ActionRegistryRouteHandler`, `ActionRequestPolicy`, and `ActionSocketRoute`. | Response delivery, streamed bodies, action dispatch, event delivery, and live stream. Extend the route while preserving request policy and limits. |
| [`foundation_ui_connectrpc`](../../../../../backends/foundation_ui_connectrpc/src/lib.rs) | Connect a UI action client and service. | Select the browser feature when applicable. Use generated service types and the platform transport. | Action and stream envelopes, generated schema, and transport adapter. Link to the distinct ordinary data service example. |
| [`foundation_ui_gpu`](../../../../../backends/foundation_ui_gpu/src/lib.rs) | Submit a small graphics job. | Select native or browser ownership. Register a surface with `RenderHost` or use a device lease. | Device thread, queue, surface lifetime, and host handoff. Link to platform checks for graphics limits and device loss. |
| [`foundation_theme`](../../../../../backends/foundation_theme/src/lib.rs) | Define a minimal theme and render its output. | Use tokens, curve and palette tools, and output for the browser or native manifest. | Token resolution and output generation. Check changes against both output formats when they apply. |
| [`foundation_resources`](../../../../../backends/foundation_resources/src/lib.rs) | Stage and read a named asset. | Select build and runtime features. Use `ResourceBundler`, `TargetBundler`, browser readers, and server delivery. | Manifest, resource target, generated artifacts, receipt validation, and staged outputs. Add a resource or target adapter with checks. |

Link to shared owners where a caller crosses a package boundary.
Use [signals](../../../../../backends/foundation_signals/README.md), [macros](../../../../../backends/foundation_macros/docs/scenarios/README.md), and [tasks](../../../../../backends/foundation_tasks/README.md).
Use the [browser test harness](../../../../../backends/foundation_browser/src/lib.rs) and [Wasmtime host](../../../../../backends/foundation_wasmtime/src/lib.rs) as supporting references.
The [authentication UI crate](../../../../../backends/foundation_auth_ui/src/lib.rs) exports request and response types. Its separate specification owns future pages.
Keep general guidance for these dependencies with their current owners.

### Existing pages to link

| Topic owner | Use these sources |
| --- | --- |
| Application operations | [Build](../../../../../bin/ewe_ui/docs/operations/building.md), [run](../../../../../bin/ewe_ui/docs/operations/running.md), and [publish](../../../../../bin/ewe_ui/docs/operations/publishing.md). |
| Browser UI | [Browser guides](../../../../../backends/foundation_wasm_ui/README.md) and [frame scenarios](../../../../../backends/foundation_wasm_ui/docs/scenarios/apps-and-frame-operations.md). |
| WebAssembly host | [Target matrix](../../../../../backends/foundation_wasm/docs/wasm-target-matrix.md), [scheduling](../../../../../backends/foundation_wasm/docs/cooperative-scheduling-and-retry.md), and [web transport](../../../../../backends/foundation_wasm/docs/wasm-http-transport.md). |
| Components | [Catalog](../../../../../backends/foundation_ui_components/docs/catalog.md) and [conventions](../../../../../backends/foundation_ui_components/docs/conventions.md). |
| Cross-target behavior | [Specification 69 scenarios](../../../69-foundation-ui-v2/features/12-legacy-wire-retirement/example-scenarios.md) and [Todo](../../../../../examples/ui_todo/README.md). |
| Desktop selection | [Desktop generator proposal](../../../../92-desktop-renderer-decision/features/03-desktop-generator/feature.md). |

### Delivery tasks

1. Inventory each scoped package and confirm its public entries and feature gates.
2. Add the readme link, index, and topic pages from the package map.
3. Add example routes and source links. Preserve existing procedure owners and stable links.
4. Run the link, example, ownership, and scope checks.

### Faults

| Failed step | Reviewer action | Reader result | Remaining material |
| --- | --- | --- | --- |
| A route points to a missing path. | Correct the route and repeat link verification. | The index links to an existing page. | The existing procedure remains available. |
| A command uses a private API or invalid option. | Verify the owning entry and replace the example. | The example uses current public interfaces. | The source and checked operating procedure remain available. |

## Tests

| Coverage | Check | Pass condition |
| --- | --- | --- |
| I1, A1 | Manual route review. | All fourteen paths resolve to the required topic indexes. |
| I2, A2 | Procedure inventory. | Each reused procedure links to its owner. |
| I3, A3 | Public example run. | The named output or view appears with the listed command and feature flags. |
| I4, A4 | Public source review. | The page links to source that uses or defines the documented interface. |
| I5, A5 | Target and feature review. | Each selection agrees with a manifest, command handler, or platform check. |

## Verify

Run from the repository root after the manuals exist.

```sh
git diff --check
for package in bin/ewe_ui backends/foundation_wasm backends/foundation_wasm_ui \
  backends/foundation_ui_native backends/foundation_ui_project \
  backends/foundation_ui_runtime backends/foundation_ui_traits \
  backends/foundation_ui_components backends/foundation_ui_wire \
  backends/foundation_ui_http backends/foundation_ui_connectrpc \
  backends/foundation_ui_gpu backends/foundation_theme backends/foundation_resources
do
  rg -n 'doc/index\.md' "$package/README.md" || exit 1
  test -f "$package/doc/index.md" || exit 1
  for topic in getting-started usage
  do
    test -f "$package/doc/$topic/index.md" || exit 1
  done
done
```

Check each changed relative link and heading link against the repository tree.
From each readme, open every topic route and return to its index.
Run each copyable use example with its documented inputs. Record the command, target, features, and result.
See the [direct-use audit](../../VERIFICATION.md#direct-use-audit) for the worked examples and their source.
Use the checks in [Feature 02](../02-starter-walkthroughs/feature.md) for device and browser walkthroughs.

## Done when

- [x] All fourteen manuals have the required routes.
- [x] Every package has a direct-use example with a public source link.
- [x] Existing operations and scenarios keep a single documented owner.
- [x] Target, feature, and source links pass verification.
