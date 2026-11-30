---
description: "Define crate manuals and starter walkthroughs for the Ewe user interface stack."
status: "in-progress"
priority: "medium"
created: 2026-11-30
has_features: true
has_fundamentals: false
builds_on: "specifications/completed/69-foundation-ui-v2"
features:
  completed: 0
  uncompleted: 2
  total: 2
  completion_percentage: 0%
---

# Specification 97. Ewe user interface crate documentation

## Glossary

| Term | Meaning |
| --- | --- |
| User interface (UI) | The parts of an application that a user sees or operates. |
| Application programming interface (API) | The public types, functions and commands that callers use. |
| Command-line interface (CLI) | Commands that a developer runs in a terminal. |
| WebAssembly (Wasm) | A compiled format that runs in a compatible host, such as a browser. |
| Host | The process or environment that runs application code. |
| Crate | A Rust library or executable. This specification uses the Cargo package name to identify each manual. |
| Render frame | A structured message that a renderer uses to apply changes to a view. |
| Named target | An element name that an application declares with the `id` attribute and uses to select updates. |
| Starter | A small application that demonstrates a supported setup with a visible result. |
| Contributor guide | A guide to the code path and the supported points for changes or extensions. |

## Scope

Give an application developer a path from the `ewe_ui` command or a crate to a working screen.
Give a caller lower-level examples for the public interfaces that support that screen.
Give a contributor a map from those interfaces to the code, tests, and points for extension.

The names and paths use the workspace manifests. The native core package is `foundation_ui_native`.
The package map covers the CLI, WebAssembly infrastructure, browser UI, and related framework crates.
The map identifies shared dependencies that keep their own guides.

This specification plans documentation. The implementation scope is crate documentation and verified examples in that documentation.
Keep the public interfaces, package formats, supported hosts, and release procedures as they are.
Use the [desktop renderer decision](../92-desktop-renderer-decision/requirements.md) to describe the status of desktop work.

## Stories

| Reader | Goal | Observable result |
| --- | --- | --- |
| Application developer | Choose a host and build a first screen. | A starter shows a label and displays the result of an action. |
| Library caller | Use a public interface at a lower level. | The caller has feature flags, imports, prerequisites, and a checkable result. |
| Contributor | Extend a component, transport, or host integration. | The manual identifies the owning source, contract, extension point, and tests. |
| Application developer | Recover from a missing build input or unsupported selection. | The guide identifies the failing step and gives a supported path. |

## Feature index

| Feature | Owns | Depends on |
| --- | --- | --- |
| [01. Crate manuals](features/01-crate-manuals/feature.md) | Manual structure, package ownership, source maps, and links to current documentation. | Current workspace source. |
| [02. Starter walkthroughs](features/02-starter-walkthroughs/feature.md) | Starter steps, configuration, build sequence, and end-to-end checks. | Feature 01 paths and ownership. |

## Documentation flow

```mermaid
flowchart TD
    R["Crate README.md"] --> I["Crate doc/index.md"]
    I --> G["Getting started"]
    I --> U["Direct use"]
    I --> C["How it works and extension"]
    G --> S["Starter walkthroughs"]
    U --> O["Existing operations and scenarios"]
    C --> A["Public entry points and tests"]
    S --> O
```

Each crate index links to topic pages and to the material that already owns a procedure.

The crate manuals own package-specific guidance. Operations manuals own tool setup, build and device commands, and release procedures.
Example documentation owns its application data, advanced examples, and scenario transcripts.
See the [operations index](../../bin/ewe_ui/docs/README.md) and the [Todo walkthrough](../../examples/ui_todo/README.md).

## Planning sequence

1. Review the package map, starter paths, and acceptance conditions with the owner.
2. Obtain explicit approval before writing the manuals.
3. Create crate indexes and topic pages with the owners in Feature 01.
4. Add and run the walkthroughs in Feature 02. Check links between the two features.
5. Record the evidence in the feature verification and update [progress](progress.md) and [learnings](learnings.md).

## Completion criteria

- Every package in the scope table has a route from its readme to its crate index and topic pages.
- Every public-use example names its features, target, invocation, and expected result.
- The starter paths cover browser and native hosts, plus direct use of the runtime and WebAssembly layers.
- The reviewer can follow a failed build input to the correct recovery step.
- The review identifies each supported target and distinguishes planned work by a source link.
- Verification records the commands, host, results, and any platform checks that still need evidence.
