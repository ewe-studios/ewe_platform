# Menu behavior

## Context

The base control specifies the Menu result for a consumer that has no renderer.

[Source evidence](../research/01-source.md)

Search and Search (medium icon) use SearchAll. The first context menu calls this action Search All.
The shortcut uses Shift and F with Command on macOS or Control elsewhere.

<!-- story-kit-preview-start -->
[![Light theme. Popup Menu, Context Menu, Scrollable](../../../design/explorer-review/reference/light/43-menu.jpg)](../../../design/explorer-review/reference/light/43-menu.jpg)

Kit reference image. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Menu behavior

  Rule: Both paths emit the same named action exactly once

    Scenario: Invoke Search from each input path
      Given Search is bound to one action in the menu and shortcut map
      When I invoke Search from each input path
      Then both paths emit the same named action exactly once
```

## Verbs (actions)

I invoke Search from each input path.

## Scope

Use values and input events. Theme, layout and gallery navigation belong to later features.

## Laws

When I invoke Search from each input path, both paths emit the same named action exactly once.

## Invariants

Each accepted choice emits one action.

## Verification

Observe the control through its public behavior contract without a renderer.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/01-base.md).
