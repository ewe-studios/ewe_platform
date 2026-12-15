# Attachment — Styled component

## Context

The themed view presents the draft file and its current upload attempt. These scenarios describe proposed Foundation outcomes.

## Actions

An upload failed next to an active upload. I compare the failed tile with an upload at 62 percent. Check that the failed tile offers Retry and the active tile shows 62 percent.

## Scope

The theme controls appearance, layout and accessible names. Base retains the action rules.

## Laws

- L1. I compare the failed tile with an upload at 62 percent. The failed tile offers Retry and the active tile shows 62 percent.
- L2. When I inspect its controls, Remove remains available without a network retry command.

## Invariants

- I1. A late result cannot restore a removed file.

## Scenarios

```gherkin
Feature: Attachment — Styled component
  Rule: A late result cannot restore a removed file
    Scenario: Remove a failed upload safely
      Given an upload failed next to an active upload
      When I compare the failed tile with an upload at 62 percent
      Then the failed tile offers Retry and the active tile shows 62 percent

    Scenario: The image exceeds the size limit
      Given the image exceeds the size limit
      When I inspect its controls
      Then Remove remains available without a network retry command
```

## Verification

Compare the rendered parts and accessible names in light and dark themes at narrow and wide widths.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/02-styled-component.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)

[dark 05-attachment](../../../design/explorer-review/reference/dark/05-attachment.jpg) · [light 05-attachment-page2](../../../design/explorer-review/reference/light/05-attachment-page2.jpg) · [light 05-attachment](../../../design/explorer-review/reference/light/05-attachment.jpg)
