# Highlighter — Base behavior

## Context

The headless example tracks the source text and its marked ranges without a visual theme. These scenarios describe proposed Foundation outcomes.

<!-- story-kit-preview-start -->
[![highlighter in the Kit gallery, 28-editor with light theme](../../../design/explorer-review/reference/light/28-editor.jpg)](../../../design/explorer-review/reference/light/28-editor.jpg)

Shared Kit page. The image shows the surrounding gallery context. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Actions

The editor knows the source language. I insert the Rust keyword let. Check that the keyword range covers the three inserted letters.

## Scope

The base defines state and action results without drawing the control.

## Laws

- L1. I insert the Rust keyword let. The keyword range covers the three inserted letters.
- L2. When I copy the line again, the source remains identical without language styling.

## Invariants

- I1. Styling cannot change the underlying source.

## Scenarios

```gherkin
Feature: Highlighter — Base behavior
  Rule: Styling cannot change the underlying source
    Scenario: Read code without changing it
      Given the editor knows the source language
      When I insert the Rust keyword let
      Then the keyword range covers the three inserted letters

    Scenario: Language support is off after the first copy
      Given language support is off after the first copy
      When I copy the line again
      Then the source remains identical without language styling
```

## Verification

Read the public state and action count after each step. Use no theme.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/01-base.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)
