# History — Styled component

## Context

The themed view presents the current entry and its remaining history. These scenarios describe proposed Foundation outcomes.

<!-- story-kit-preview-start -->
The inventory has no Kit capture for this example. See the [Kit source and scope](../research/01-source.md#reference-images).
<!-- story-kit-preview-end -->

## Actions

C replaces the forward branch from A. I inspect the navigation controls on the new branch. Check that Back is available and Forward appears disabled.

## Scope

The theme controls appearance, layout and accessible names. Base retains the action rules.

## Laws

- L1. I inspect the navigation controls on the new branch. Back is available and Forward appears disabled.
- L2. When I inspect Forward, the disabled control offers no active destination.

## Invariants

- I1. A new branch excludes all abandoned forward entries.

## Scenarios

```gherkin
Feature: History — Styled component
  Rule: A new branch excludes all abandoned forward entries
    Scenario: Return to a previous entry
      Given C replaces the forward branch from A
      When I inspect the navigation controls on the new branch
      Then Back is available and Forward appears disabled

    Scenario: The current entry has no forward branch
      Given the current entry has no forward branch
      When I inspect Forward
      Then the disabled control offers no active destination
```

## Verification

Compare the rendered parts and accessible names in light and dark themes at narrow and wide widths.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/02-styled-component.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)

[Kit visual references](../research/01-source.md#reference-images)
