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

[Acceptance scenarios](gallery.feature) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/editor_diff_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/27-editor-diff.jpg)
