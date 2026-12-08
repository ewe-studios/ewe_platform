# Display shared text

## Context

I write one view that says `hello`. A shared view is the view I open on desktop, in a browser, and on iOS.

## Scenarios

```gherkin
Feature: Display shared text

  Rule: The desktop application displays the shared text in a native window

    Scenario: Open the shared view in a real desktop window
      Given I define one view that says "hello"
      When I open it on desktop
      Then I see "hello" in the window

  Rule: The browser and iOS applications display the text from the same view

    Scenario Outline: Open the same view on web and iOS
      Given I use the same view as my desktop application
      When I open it on <target>
      Then I see "hello" in the view

      Examples:
        | target |
        | web    |
        | iOS    |
```

## Verbs (actions)

| Verb | Trigger | Effect |
| --- | --- | --- |
| Open the shared view | The author opens the application on a target. | The application shows the text from the shared view. |

## Scope

One shared Rust view displays `hello` on desktop, web, and iOS.

## Laws

| Law | Statement |
| --- | --- |
| L1 | The desktop application displays the shared text in a native window. |
| L2 | The browser and iOS applications display the text from the same view. |

## Invariants

| Invariant | Statement |
| --- | --- |
| I1 | Each target displays the text from the same Rust view definition. |

## Verification

| Check | Setup and action | Expected observation | Status |
| --- | --- | --- | --- |
| Framework tests | Pass the shared Rust view through the public renderer interfaces. | Each renderer produces text from the shared view. | Pending executable specification. |
| Consumer demonstration | Open the application in a native GPUI window, in a browser, and on iOS. | A real GPUI window displays `hello`. The browser and iOS screens display the same text. | Pending demonstration. |

## Code layout

The generated Rust counter uses the `html!` macro and the Foundation `<Text>` element. The macro compiles the markup into a typed `Html` value. The counter passes that value to `full_view` to send the complete view. [Generated counter template](../../../../../backends/foundation_ui_project/templates/mobile-rust/src/lib.rs#L18) · [Macro](../../../../../backends/foundation_macros/src/lib.rs#L740)

The runtime creates a node of kind `TEXT` with `CreateNode`. It sets the node's text with `SetText`. The browser renderer applies these operations to browser elements. The iOS renderer applies them to its view state and displays the text with SwiftUI. [Text kind](../../../../../backends/foundation_ui_runtime/src/view/properties.rs#L10) · [View operations](../../../../../backends/foundation_ui_runtime/src/view/lower.rs#L237) · [Browser renderer](../../../../../backends/foundation_wasm_ui/runtimes/foundation-ui-frames.js#L730) · [iOS operations](../../../../../mobile/ios/Sources/EweUI/Operations.swift#L44) · [iOS view](../../../../../mobile/ios/Sources/EweUI/Screen.swift#L88)

This feature requires `foundation_ui_native` to map the shared text operations to an element in a native GPUI window. GPUI is Zed's Rust user interface framework. The `ewe_ui` command creates projects, builds targets, and launches mobile apps. Its current target list contains web, Android, and iOS. [Command implementation](../../../../../bin/ewe_ui/src/operations.rs#L120) · [Run guide](../../../../../bin/ewe_ui/docs/operations/running.md) · [Target list](../../../../../backends/foundation_ui_project/src/application.rs#L14)

Renderer tests belong in each framework crate's `tests/` directory. The shared view belongs in the separate consumer example.

## Implementation

The executable specification is pending for the desktop scenario and for both rows of the web and iOS scenario.

## Research

- [Direct GPUI window evidence](../research/01-direct-gpui-window.md) (draft)
- [Retained views and appearance](../research/02-retained-views-and-appearance.md) (draft)
