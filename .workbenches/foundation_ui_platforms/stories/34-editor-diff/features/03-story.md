# EditorDiff · Gallery story

## Context

The Kit registers [EditorDiffStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L93) for EditorDiff. The [source record](../research/01-source.md) lists the example and its visual references.

## Scenarios

```gherkin
Feature: EditorDiff Gallery story

  Rule: The user can compare synchronized scrolling

    Scenario: Compare synchronized scrolling
      Given the Editor Diff panes show the same start position with mirrored gutters
      When I scroll Original
      Then Modified follows and the original and modified contents are intact

  Rule: Compare both revisions of editor_preview.rs

    Scenario: Open the comparison
      Given I open the component gallery in English
      When I choose Editor Diff
      Then Options sits above equal panes labeled Original · editor_preview.rs and Modified · editor_preview.rs
      And only lines 10, 38, 44 and 51 show a red minus and a green plus

    Scenario: Copy a changed value
      Given I select progress: 84. in Modified
      When I copy the selection
      Then the clipboard reads progress: 84. without a number or a plus sign
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Compare synchronized scrolling | Modified follows and the original and modified contents are intact. |

## Scope

Own the example setup and observation needed to compare synchronized scrolling. The base and themed features own reusable behavior.

## Laws

L1. A scroll update preserves the horizontal offset of the receiving pane.

## Invariants

I1. The two source buffers remain distinct.

## Kit sections and images

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Changed lines | Place a danger Minus on removed lines and a success Plus on added lines. Keep markers with their source when gutter placement changes. |

### Light · Options, Original and Modified editor_preview.rs with center-facing gutters

[![Light · Options, Original and Modified editor_preview.rs with center-facing gutters](../../../design/explorer-review/reference/light/27-editor-diff.jpg)](../../../design/explorer-review/reference/light/27-editor-diff.jpg)

<!-- end Kit sections -->

## Verification

Run the case in the preview and detail where available. Record each result for Local and signed Server modes. See the [proposed plan](../plans/03-story.md).

## Named acceptance checks

Use the [section measurements](../checks/04-acceptance/visuals.md) and [gallery scenarios](../checks/04-acceptance/gallery.feature).
Check the page title and description, Options menu, both pane labels, complete sources, marks, gutters, copying and rejected edits.
Check both scroll directions, independent horizontal movement, folding and dragging before release.
