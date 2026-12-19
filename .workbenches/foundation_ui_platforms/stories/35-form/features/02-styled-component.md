# Form · Themed component

## Context

The themed Form presents the state the base feature supplies. The [source record](../research/01-source.md) lists the visual references.

<!-- story-kit-preview-start -->
[![Light theme. Name, Email, Bio, full width field, birthday, newsletter, Theme color and future events](../../../design/explorer-review/reference/light/30-form.jpg)](../../../design/explorer-review/reference/light/30-form.jpg)

Light theme. Name, Email, Bio, full width field, birthday, newsletter, Theme color and future events. See the [gallery images and section notes](03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Form Themed component

  Rule: The user can retain names when moving labels

    Scenario: Retain names when moving labels
      Given the form shows Email above its control
      When I enable horizontal labels
      Then Email moves beside the control and still names it
    Scenario: Use two columns with horizontal labels
      Given Horizontal is on and labels reserve 140 logical pixels
      When I enable Multiple columns
      Then labels reserve 100 logical pixels and Name shares a row with Email
      And the plain line below Bio spans both columns without an indent
```

<!-- supplemental-cases-start -->
```gherkin
Feature: Foundation application contracts

  Rule: Layout changes preserve field names and drafts

    Scenario: Keep the Email name when its label moves
      Given the Form example shows the Email label above its field
      When I enable horizontal labels
      Then the Email label appears beside its field
      And the field still exposes Email as its accessible name

    Scenario: Reflow the form without discarding drafts
      Given the Form example has horizontal labels and edited Email and Bio drafts
      When I change the column count
      Then the Email and Bio drafts retain their edited values
      And the Email label still names the same field
```
<!-- supplemental-cases-end -->

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Retain names when moving labels | Email moves beside the control and still names it. |

## Scope

Own the appearance and accessibility needed to retain names when moving labels. The base contract owns value changes and effects.

## Laws

L1. A label identifies its field in both layouts.

## Invariants

I1. Field identity stays stable across layout changes.

## Verification

Render the case with the configured theme. Compare the output and inspect the accessibility tree where the case specifies it. See the [proposed plan](../plans/02-styled-component.md).

[Kit visual references](../research/01-source.md#reference-images)

Compare the [measured positions and source rules](../checks/04-acceptance/visuals.md) in both modes.
