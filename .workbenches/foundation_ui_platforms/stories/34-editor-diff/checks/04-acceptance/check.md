# Check the two Editor Diff revisions

The Kit source sets both editors to read-only. The earlier feature descriptions incorrectly call both panes editable.
Use these checks for the requested Kit comparison. The standalone Editor accepts changes.

- **Reference behavior.** Open. Compare the two read-only source revisions. Verify that the marked rows match the source changes. [editor_diff_story.rs:259](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/editor_diff_story.rs#L259)
- **Left editor.** Open. Try to type in the original pane. Check that both source revisions stay unchanged. [editor_diff_story.rs:259](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/editor_diff_story.rs#L259)
- **Right editor.** Open. Try to type in the modified pane. Check that both source revisions stay unchanged. [editor_diff_story.rs:259](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/editor_diff_story.rs#L259)

```gherkin
Rule: Protect each source revision

  Scenario Outline: Reject typing in one comparison pane
    Given Original shows progress 72 and Modified shows progress 84
    When I type x in <pane>
    Then the complete original source stays unchanged
    And the complete modified source stays unchanged

    Examples:
      | pane     |
      | Original |
      | Modified |
```

## EditorDiff gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/editor_diff_story.rs)

Compare the opening page with the light Kit image. Scroll through both documents to line 64.

- [View 1](../../../../design/explorer-review/reference/light/27-editor-diff.jpg)

## Run the comparison

Use the [section measurements and interaction matrix](visuals.md). Run the [desktop cases](../../../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/editor_diff/desktop.rs)
at 640 and 1320 pixels in Local and in-process Server modes. Record failures separately for each width and mode.
Check the signed Server path separately if the fixture does not verify signatures.
Use the [complete documents](../../features/03-story.md#scenarios) for every comparison. A visible heading alone cannot establish a match.
Record the first wrong line, symbol, position or value. Complete the manual checks in the visual record.
