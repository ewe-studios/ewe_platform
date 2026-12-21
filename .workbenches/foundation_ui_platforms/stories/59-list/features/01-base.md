# List — Base

## Context

Check the state or output without rendering a window.



<!-- story-kit-preview-start -->
[![Light theme. GoTo and Options, Search, industry section headers, company rows and totals](../../../design/explorer-review/reference/light/41-list.jpg)](../../../design/explorer-review/reference/light/41-list.jpg)

Kit reference image. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Verbs (actions)

- Select the matching record.

## Scope

Exercise the stated operation and compare state or geometry in a headless fixture.

## Laws

- The selected record has the matching identity.

## Invariants

- Selection identifies a record independently of the viewport offset.

## Scenarios

```gherkin
Rule: The selected record has the matching identity

  Scenario: The selected record has the matching identity
    Given The active search shows one matching record and selection is enabled
    When I select the matching record
    Then The selected record has the matching identity
```



<a id="scenario-reference-1"></a>

### Verification – Preserve row identity and layout

```gherkin
Rule: Preserve row identity and layout

Scenario: Reject a filtered record
  Given the search "hArBoR" leaves only Harbor Labs
  When I select Fine Art
  Then selection fails
  And I can select Harbor Labs

Scenario: Keep the viewport on an invalid jump
  Given the last visible row is Fine Art in a three-row viewport
  When I request a missing key or slot 3
  Then the same three rows keep their order and selection
```

## Verification

Use the [proposed plan](../plans/01-base.md) and the [source evidence](../research/01-source.md).

[See the scenarios for Preserve row identity and layout](#scenario-reference-1).
