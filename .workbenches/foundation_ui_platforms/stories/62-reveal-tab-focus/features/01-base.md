# RevealTabFocus — Base

## Context

Check the state or output without rendering a window.



<!-- story-kit-preview-start -->
[![Light theme. Nested scroll areas](../../../design/explorer-review/reference/light/58-reveal-tab-focus.jpg)](../../../design/explorer-review/reference/light/58-reveal-tab-focus.jpg)

Kit reference image. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Verbs (actions)

- Press Tab.

## Scope

Click Field 1 and press Tab three times. Check focus and the complete label and input against both viewports.

## Laws

- Field 5 has focus and both clipping regions expose it.

## Invariants

- Revealing a field preserves keyboard focus on that field.

## Scenarios

```gherkin
Rule: Field 5 has focus and both clipping regions expose it

  Scenario: Field 5 has focus and both clipping regions expose it
    Given Focus is on Field 4 and Field 5 is clipped
    When I press Tab
    Then Field 5 has focus and both clipping regions expose it
```



## Verification

Use the [proposed plan](../plans/01-base.md) and the [source evidence](../research/01-source.md).
