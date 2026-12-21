# Select behavior

## Context

The base control specifies the Select result for a consumer that has no renderer.

[Source evidence](../research/01-source.md)

<!-- story-kit-preview-start -->
[![Light theme. Search and clear, Menu width, Disabled, Title prefix, Menu height, Search, Empty, Custom appearance (heading)](../../../design/explorer-review/reference/light/60-select.jpg)](../../../design/explorer-review/reference/light/60-select.jpg)

Kit reference image. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Select behavior

  Rule: The stored value becomes Rust and the list closes

    Scenario: Confirm Rust
      Given the open Language fixture offers Rust and shows Go as selected
      When I confirm Rust
      Then the stored value becomes Rust and the list closes
```

## Verbs (actions)

I confirm Rust.

## Scope

Use values and input events. Theme, layout and gallery navigation belong to later features.

## Laws

When I confirm Rust, the stored value becomes Rust and the list closes.

## Invariants

A confirmed value comes from the options list.

## Verification

Observe the control through its public behavior contract without a renderer.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/01-base.md).
