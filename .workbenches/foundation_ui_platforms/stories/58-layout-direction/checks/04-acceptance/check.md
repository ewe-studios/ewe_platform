# LayoutDirection gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/layout_direction_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/40-layout-direction.jpg)

Use the [measured visual checks](visuals.md) for each section.
Run all eight scenarios locally and through the in-process server. Start each scenario with a fresh application.
The Kit image shows the initial state only. Record the other states separately.

## Additional action checks

After “Read its original controls”, edit the form. Activate حفظ, إلغاء and التالي separately.
After each activation, verify that the form stays open, retains every edit and shows no result.
The `read_original_controls` test performs this additional check in both modes.
