# Combobox behavior

## Context

The base control specifies the Combobox result for a consumer that has no renderer.

[Source evidence](../research/01-source.md)

<!-- story-kit-preview-start -->
[![Light theme. Default, Multiple, Groups, Disabled items, Icons, Check icon, Footer, Custom trigger](../../../design/explorer-review/reference/light/18-combobox.jpg)](../../../design/explorer-review/reference/light/18-combobox.jpg)

Kit reference image. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Combobox behavior

  Rule: Rust and Ruby remain available and Go is filtered out

    Scenario: Enter the query ru
      Given the choices are Rust, Ruby and Go
      When I enter the query ru
      Then Rust and Ruby remain available and Go is filtered out
```

<a id="scenario-reference-1"></a>

### Gallery verification – Selection rules

```gherkin
Feature: Selection rules
  Rule: Escape keeps the last confirmed framework

    Scenario: Cancel a filtered search
      Given I select Astro
      When I search for Remix and press Escape
      Then Astro remains selected
```

## Verbs (actions)

I enter the query ru.

## Scope

Use values and input events. Theme, layout and gallery navigation belong to later features.

## Laws

When I enter the query ru, Rust and Ruby remain available and Go is filtered out.

## Invariants

Filtering does not remove a stored selection.

## Verification

Observe the control through its public behavior contract without a renderer.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/01-base.md).

## Gallery verification


[See the scenarios for Selection rules](#scenario-reference-1).

[Cases](03-story.md#scenarios) · [Kit images and dimensions](../checks/04-acceptance/visuals.md)
