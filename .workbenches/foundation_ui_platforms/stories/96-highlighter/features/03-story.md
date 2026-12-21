# Highlighter — Gallery acceptance

<!-- shared-kit-start -->
## Kit reference for this shared example

Use the syntax colors in Editor. Keep syntax colors distinct from selection and tracked range decoration.

[Related Kit page](../../33-editor/features/03-story.md) · [Page measurements](../../33-editor/checks/04-acceptance/visuals.md)

[Kit source and scope](../research/01-source.md)

![highlighter in the Kit gallery, 28-editor with light theme](../../../design/explorer-review/reference/light/28-editor.jpg)

### Distinguish syntax, decorations and completion text

The [Editor page](../../33-editor/features/03-story.md) opens the Rust ProjectOverview example.
Line four reads `pub struct ProjectOverview {`. The next line declares `progress: f32,` after four spaces.
The constructor uses the numeric literal `72.`. Changing the theme may change colors. It preserves these characters.

The separate Decoration styles sample uses plain text.
Its Color, Italic, Underline, Fill and Frame examples remain distinct from language colors.
The Added row combines a line background with a margin symbol. Bookmark has the symbol alone.
The completion field uses Prefix, Contains or Characters to mark matches in suggestions.
A highlight alone adds no characters to the document or clipboard.

<!-- shared-kit-end -->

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

[Kit visual references](../research/01-source.md#reference-images)
