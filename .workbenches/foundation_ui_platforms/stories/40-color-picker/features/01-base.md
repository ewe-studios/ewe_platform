# ColorPicker · Base behavior

## Context

The headless contract lets a caller preview a color and commit it only by choosing it. The base reference defines behavior before the themed component presents it.

<!-- story-kit-preview-start -->
[![Light theme. Theme Color, Color Select](../../../design/explorer-review/reference/light/17-colorpicker.jpg)](../../../design/explorer-review/reference/light/17-colorpicker.jpg)

Kit reference image. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: ColorPicker Base behavior

  Rule: The user can separate hover from selection

    Scenario: Separate hover from selection
      Given indigo is committed and red is the hover preview
      When I move away from red
      Then the committed color remains indigo
```

<a id="scenario-reference-1"></a>

### Additional cases – Independent color choices

```gherkin
Feature: Independent color choices

  Rule: Only the active picker can commit a valid choice

    Scenario: Preview and dismiss
      Given the committed accent is "#6366F1"
      When I preview "#EF4444" and press Escape
      Then the popup closes without a change event

    Scenario: Choose a swatch
      Given the first field shows "#6366F1"
      When I select green-500
      Then that field emits one change to "#22C55E"

    Scenario: Reject an invalid replacement
      Given the second field holds "#FF0000"
      When I submit "#GG0000"
      Then the committed value remains "#FF0000"
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Separate hover from selection | The committed color remains indigo. |

## Scope

Own the state and emitted effects needed to separate hover from selection. The themed component owns drawing and focus appearance.

## Laws

L1. Hover changes the preview without committing a color.

## Invariants

I1. Only a selection changes the committed color.

## Verification

Drive the state through its public contract. Read the result and count emitted effects where the case specifies a count. See the [proposed plan](../plans/01-base.md).

## Additional cases

[See the scenarios for Independent color choices](#scenario-reference-1).
