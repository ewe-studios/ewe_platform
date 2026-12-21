# Searchable List behavior

## Context

The base control specifies the Searchable List result for a consumer that has no renderer.

[Source evidence](../research/01-source.md)

<!-- story-kit-preview-start -->
[![searchable list in the Kit gallery, 18-combobox with light theme](../../../design/explorer-review/reference/light/18-combobox.jpg)](../../../design/explorer-review/reference/light/18-combobox.jpg)

Shared Kit page. The image shows the surrounding gallery context. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Searchable List behavior

  Rule: Rust is the only matching result

    Scenario: Apply the query rus
      Given the shared list delegate contains Go, Ruby and Rust
      When I apply the query rus
      Then Rust is the only matching result
```

## Verbs (actions)

I apply the query rus.

## Scope

Use values and input events. Theme, layout and gallery navigation belong to later features.

## Laws

When I apply the query rus, Rust is the only matching result.

## Invariants

A visible search result satisfies the active query.

## Verification

Observe the control through its public behavior contract without a renderer.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/01-base.md).
