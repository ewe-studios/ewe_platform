# Settings behavior

## Context

The base control specifies the Settings result for a consumer that has no renderer.

[Source evidence](../research/01-source.md)

<!-- story-kit-preview-start -->
[![Light theme. General with Appearance, Font and Other (partial), Preferences and Application navigation](../../../design/explorer-review/reference/light/62-settings.jpg)](../../../design/explorer-review/reference/light/62-settings.jpg)

Kit reference image. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Settings behavior

  Rule: Software Update opens Updates and highlights Auto Update without moving keyboard focus

    Scenario: Request Reveal Auto Update
      Given the settings fixture exposes Auto Update in Updates
      When I request Reveal Auto Update
      Then Software Update opens Updates and highlights Auto Update without moving keyboard focus
```

<!-- supplemental-cases-start -->
```gherkin
Feature: Foundation application contracts

  Rule: The Settings focus command moves to the requested row

    Scenario: Reveal Auto Update with keyboard focus
      Given General is current and the Auto Update setting belongs to Updates
      And the application exposes Reveal Auto Update as a keyboard focus command
      When I invoke Reveal Auto Update
      Then Updates becomes current
      And the Auto Update row receives keyboard focus
```
<!-- supplemental-cases-end -->

## Verbs (actions)

I request Reveal Auto Update.

## Scope

Use values and input events. Theme, layout and gallery navigation belong to later features.

## Laws

When I request Reveal Auto Update, Software Update opens Updates and highlights Auto Update without moving keyboard focus.

## Invariants

Revealing a setting selects the page that owns its key.

## Verification

Observe the control through its public behavior contract without a renderer.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/01-base.md).
