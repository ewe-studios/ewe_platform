# Highlighter — Gallery acceptance

## Context

This example shares `EditorStory`. Kit has no dedicated `HighlighterStory` registration. Use the editor surface as the visual reference. These scenarios describe proposed Foundation outcomes.

## Actions

I edited a Rust keyword in the editor. I copy the edited line. Check that the marked range follows the edit and the copy matches the updated line.

## Scope

The gallery connects the example to user input. It leaves the application data under application control.

## Laws

- L1. I copy the edited line. The marked range follows the edit and the copy matches the updated line.
- L2. When I copy the line again, the source remains identical without language styling.

## Invariants

- I1. Styling cannot change the underlying source.

## Scenarios

```gherkin
Feature: Highlighter — Gallery acceptance
  Rule: Styling cannot change the underlying source
    Scenario: Read code without changing it
      Given I edited a Rust keyword in the editor
      When I copy the edited line
      Then the marked range follows the edit and the copy matches the updated line

    Scenario: Language support is off after the first copy
      Given language support is off after the first copy
      When I copy the line again
      Then the source remains identical without language styling
```

## Verification

Run the same example in Local and signed Server modes. Compare the complete visible result and action count.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/03-story.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)

[light 28-editor](../../../design/explorer-review/reference/light/28-editor.jpg)
