# GroupBox gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/group_box_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/32-groupbox.jpg)

Use the [section measurements](visuals.md). Compare all five sections in order.
Run the desktop specification (`backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/group_box/spec.rs`) on local and signed server fixtures.
Expect 12 cases per fixture. Record each manual comparison separately.

## Observation limits

The driver reads named GroupBox controls and compares their accessible values and bounds.
The proposed names use the `group-box-` prefix. The current two-choice sample lacks the Kit controls.
Switches require a checked value. The desktop observer exposes the checkbox role for this check.
The keyboard case sends Tab and Space through text input. Verify actual key delivery and focus separately.
A text event alone cannot prove native radio navigation.
Check for dialogs outside the observed window and messages outside the group after both button presses.
Use the [manual comparison list](visuals.md#manual-evidence-still-required) before marking a visual result complete.
