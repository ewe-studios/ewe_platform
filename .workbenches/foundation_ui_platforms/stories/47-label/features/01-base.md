# Label · Base behavior

## Context

The headless contract lets a caller find text in a label while protecting masked values. The reference implements this contract in the component layer. The base feature specifies the result through a headless check.

<!-- story-kit-preview-start -->
[![Light theme. Default, Highlighting, Layout, Masked](../../../design/explorer-review/reference/light/39-label.jpg)](../../../design/explorer-review/reference/light/39-label.jpg)

Kit reference image. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Label Base behavior

  Rule: The user can match a character range

    Scenario: Match a character range
      Given the label contains AAA中文BB
      When I search for 中文
      Then the result spans exactly the two matching characters
```

<a id="scenario-reference-1"></a>

### Search boundaries – The user can match a character range

```gherkin
Rule: The user can match a character range

Scenario: Restrict a substring search
  Given system matches bytes 7 through 12 in Design system documentation
  When I enable Prefix Match
  Then system stays in the field without a match
  And Design matches bytes 0 through 5 in a new prefix search
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Match a character range | The result spans exactly the two matching characters. |

## Scope

Own the state and emitted effects needed to match a character range. The themed component owns drawing and focus appearance.

## Laws

L1. The match span starts and ends on character boundaries.

## Invariants

I1. Highlighting leaves the source characters intact.

## Verification

Drive the state through its public contract. Read the result and count emitted effects where the case specifies a count. See the [proposed plan](../plans/01-base.md).

## Search boundaries

[See the scenarios for The user can match a character range](#scenario-reference-1).

中文 occupies bytes 3 through 8 in AAA中文BB. Count bytes from zero.
