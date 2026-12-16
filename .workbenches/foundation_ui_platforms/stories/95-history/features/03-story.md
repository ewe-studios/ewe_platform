# History — Gallery acceptance

<!-- shared-kit-start -->
## Kit reference for this shared example

Use the editable Rust document in Editor. A single frame cannot establish undo and redo order.

[Related Kit page](../../33-editor/features/03-story.md) · [Page measurements](../../33-editor/checks/04-acceptance/visuals.md)

[Kit source and scope](../research/01-source.md)
<!-- shared-kit-end -->

## Context

This example shares `EditorStory`. Kit has no dedicated `HistoryStory` registration. Use the editor surface as the visual reference. These scenarios describe proposed Foundation outcomes.

## Actions

I have undone two grouped editor changes. I choose Redo. Check that both changes return in their original order.

## Scope

The gallery connects the example to user input. It leaves the application data under application control.

## Laws

- L1. I choose Redo. Both changes return in their original order.
- L2. When I make a new edit after undo, Redo cannot restore the abandoned changes.

## Invariants

- I1. A new branch excludes all abandoned forward entries.

## Scenarios

```gherkin
Feature: History — Gallery acceptance
  Rule: A new branch excludes all abandoned forward entries
    Scenario: Return to a previous entry
      Given I have undone two grouped editor changes
      When I choose Redo
      Then both changes return in their original order

    Scenario: Start a new edit after undo
      Given I undo two grouped changes
      When I make a new edit after undo
      Then Redo cannot restore the abandoned changes
```

## Verification

Run the same example in Local and signed Server modes. Compare the complete visible result and action count.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/03-story.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)

[Kit visual references](../research/01-source.md#reference-images)
