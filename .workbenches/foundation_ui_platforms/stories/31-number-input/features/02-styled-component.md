# NumberInput · Themed component

## Context

The themed NumberInput presents the state the base feature supplies. The [source record](../research/01-source.md) lists the visual references.

<!-- story-kit-preview-start -->
[![Light theme. Default, Disabled, Suffix, Range, Number format, Custom style](../../../design/explorer-review/reference/light/49-numberinput.jpg)](../../../design/explorer-review/reference/light/49-numberinput.jpg)

Light theme. Default, Disabled, Suffix, Range, Number format, Custom style. See the [gallery images and section notes](03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: NumberInput Themed component

  Rule: The user can show an unavailable increment

    Scenario: Show an unavailable increment
      Given the quantity is at its maximum
      When I look at the step buttons
      Then the increment button appears disabled and decrement stays available

    Scenario: Compare the six fields
      Given I open NumberInput in the light theme
      When I compare each row with the Kit capture
      Then Suffix alone uses the small height and shows Info before Plus
      And Disabled fades both steps and Range fades only Plus at 10
      And Custom style omits the standard field outline
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Show an unavailable increment | The increment button appears disabled and decrement stays available. |

## Scope

Own the appearance and accessibility needed to show an unavailable increment. The base contract owns value changes and effects.

## Laws

L1. The displayed step state agrees with the current value and bounds.

## Invariants

I1. A rejected step emits no value change.

## Verification

Render the case with the configured theme. Compare the output and inspect the accessibility tree where the case specifies it. See the [proposed plan](../plans/02-styled-component.md).

[Kit visual references](../research/01-source.md#reference-images)

[Detailed gallery checks](../checks/04-acceptance/visuals.md)
