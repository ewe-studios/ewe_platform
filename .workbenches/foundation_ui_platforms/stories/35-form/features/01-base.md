# Form · Base behavior

## Context

The headless contract lets a caller edit one form field while retaining neighboring drafts. The reference implements this contract in the component layer. The base feature specifies the result through a headless check.

<!-- story-kit-preview-start -->
[![Light theme. Name, Email, Bio, full width field, birthday, newsletter, Theme color and future events](../../../design/explorer-review/reference/light/30-form.jpg)](../../../design/explorer-review/reference/light/30-form.jpg)

Kit reference image. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Form Base behavior

  Rule: The user can change only email

    Scenario: Change only email
      Given Email, Bio and birthday have drafts
      When I replace Email with pat@example.test
      Then Email changes and Bio and birthday retain their drafts

  Rule: Both choices share one value

    Scenario: Clear the future events choice
      Given I select a birthday and choose #EF4444
      When I enable Subscribe our newsletter
      Then both choices turn on
      When I clear Use this color for future events
      Then both choices turn off and the date and color stay unchanged
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Change only email | Email changes and Bio and birthday retain their drafts. |
| Toggle either choice | Both controls change together. |

## Scope

Keep field drafts independent and share one value between the two choices. The themed component owns drawing and focus appearance.

## Laws

L1. Each text, date, title and color edit changes only that value.

L2. Both choice controls read and write one Boolean value.

## Invariants

I1. Field identity stays stable across layout changes.

## Verification

Drive the state through its public contract. Read the result and count emitted effects where the case specifies a count. See the [proposed plan](../plans/01-base.md).
