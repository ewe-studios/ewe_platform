# Highlighter — Styled component

## Context

The themed view presents the source text and its marked ranges. These scenarios describe proposed Foundation outcomes.

<!-- story-kit-preview-start -->
[![highlighter in the Kit gallery, 28-editor with light theme](../../../design/explorer-review/reference/light/28-editor.jpg)](../../../design/explorer-review/reference/light/28-editor.jpg)

highlighter in the Kit gallery, 28-editor with light theme. See the [shared Kit page and its notes](03-story.md#kit-reference-for-this-shared-example).
<!-- story-kit-preview-end -->

## Actions

A Rust line contains a variable declaration. I compare the keyword with a neighboring variable. Check that the keyword has its own style and the variable keeps its spelling.

## Scope

The theme controls appearance, layout and accessible names. Base retains the action rules.

## Laws

- L1. I compare the keyword with a neighboring variable. The keyword has its own style and the variable keeps its spelling.
- L2. When I display the source as plain text, no old keyword color remains.

## Invariants

- I1. Styling cannot change the underlying source.

## Scenarios

```gherkin
Feature: Highlighter — Styled component
  Rule: Styling cannot change the underlying source
    Scenario: Read code without changing it
      Given a Rust line contains a variable declaration
      When I compare the keyword with a neighboring variable
      Then the keyword has its own style and the variable keeps its spelling

    Scenario: Language support is off
      Given language support is off
      When I display the source as plain text
      Then no old keyword color remains
```

## Verification

Compare the rendered parts and accessible names in light and dark themes at narrow and wide widths.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/02-styled-component.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)

[Kit visual references](../research/01-source.md#reference-images)
