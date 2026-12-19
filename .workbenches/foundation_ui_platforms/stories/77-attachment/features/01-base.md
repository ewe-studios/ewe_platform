# Attachment — Base behavior

## Context

The headless example tracks the draft file and its current upload attempt without a visual theme. These scenarios describe proposed Foundation outcomes.

<!-- story-kit-preview-start -->
[![Light theme. Composer, Lifecycle, Preview card, Sizes](../../../design/explorer-review/reference/light/05-attachment.jpg)](../../../design/explorer-review/reference/light/05-attachment.jpg)

Kit reference image. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Actions

Photo.png has a network error in my draft. I retry the file. Check that one attempt starts for the existing file.

## Scope

The base defines state and action results without drawing the control. The gallery uses fixed examples instead of this draft.

## Laws

- L1. I retry the file. One attempt starts for the existing file.
- L2. When the removed file reports success late, the file stays absent and no success announcement occurs.

## Invariants

- I1. A late result cannot restore a removed file.

## Scenarios

```gherkin
Feature: Attachment — Base behavior
  Rule: A late result cannot restore a removed file
    Scenario: Remove a failed upload safely
      Given photo.png has a network error in my draft
      When I retry the file
      Then one attempt starts for the existing file

    Scenario: Remove the retrying photo from the draft
      Given photo.png is retrying in my draft
      When I remove it before completion
      Then the file leaves the draft and the text stays editable

    Scenario: I remove the file during retry
      Given I remove the file during retry
      When the removed file reports success late
      Then the file stays absent and no success announcement occurs
```

## Verification

Read the public state and action count after each step. Use no theme.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/01-base.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)
