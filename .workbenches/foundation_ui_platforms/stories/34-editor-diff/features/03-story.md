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

## Verification

Run the case in the preview and detail where available. Record each result for Local and signed Server modes. See the [proposed plan](../plans/03-story.md).

## Named acceptance checks

- **Reference behavior.** Open. The toolbar changes gutter sides and icons before line numbers. Both editor states receive the changes. Exercise the applicable controls and assert the described result. [editor_diff_story.rs:181](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/editor_diff_story.rs#L181)
- **Reference behavior.** Open. The main view renders an editable two-sided example. Exercise the applicable controls and assert the described result. [editor_diff_story.rs:267](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/editor_diff_story.rs#L267)
- **Gutters face the center.** Open. Choose this gutter setup. Check both editor views. [editor_diff_story.rs:181](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/editor_diff_story.rs#L181)
- **Gutters on the left.** Open. Choose this gutter setup. Check both editor views. [editor_diff_story.rs:181](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/editor_diff_story.rs#L181)
- **Icons before line numbers.** Open. Choose this gutter setup. Check both editor views. [editor_diff_story.rs:181](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/editor_diff_story.rs#L181)
- **Left editor.** Open. Edit this side and verify that the resulting diff and caret update. [editor_diff_story.rs:267](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/editor_diff_story.rs#L267)
- **Right editor.** Open. Edit this side and verify that the resulting diff and caret update. [editor_diff_story.rs:267](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/editor_diff_story.rs#L267)
- **Panel controls.** Open. Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source. [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/editor_diff_story.rs#L267)
