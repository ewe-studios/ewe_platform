# Settings gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/settings_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/62-settings.jpg)
- [View 2](../../../../design/explorer-review/reference/light/62-settings-page2.jpg)

[Dark appearance · 62-settings](../../../../design/explorer-review/reference/dark/62-settings.jpg)

Use [the measurements](visuals.md) for all three images. Run the desktop examples (`backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/settings/spec.rs`) in Local and signed Server modes.
Use a new window per scenario. Record the mode, scenario, expected outcome, capture and actual result.

## Outstanding live checks

The desktop observer reports names, roles, bounds, enabled state and check state.
Verify keyboard focus, announcement, scrolling, clipping, reveal tint and fade manually.
Compare font metrics, line wrapping, icon artwork, colors, group borders, fills and selection backgrounds in captures.
Check unchanged application typography after Courier New. Inspect the disabled repository opacity and actual blocked input.
Check both reset scopes and the hidden reset state when resettable is off.
Check General help and Website... against https://gpui-kit.com/.
Check both Repository... actions against https://github.com/longbridge/gpui-kit.
Check Rust Docs... against https://docs.rs/gpui-component.
Observe external requests separately. The desktop inspection protocol cannot report destinations.
No Kit capture shows About, Software Update, search, menus, a narrow window or a reveal.
Keep those pixel comparisons open. Record unexpected unnamed content separately.

## Manual surface and action checks

Repeat each step in Local and signed Server modes. Use [the sample table](visuals.md#measured-surface-samples) for each comparison.

1. Open Settings in light mode. Set Group Variant to Outline and Group Size to Medium.
2. Move the pointer outside Settings. Capture the unscrolled view. Inspect each group edge at its three listed heights.
3. Check all four edges and corners at original scale. Reject gaps, double strokes, square corners and outlines that merge with the background.
4. Inspect both numeric controls at x980. Check their 128 × 32 outer frames independently of the inner values and glyphs.
5. Select Other. Compare the scrolled capture. Check the full path outline, including its lower edge above the status bar.
6. Return to Appearance and enable Dark Mode. Repeat steps 2 through 5. Compare the dark input interior separately from the group background.
7. Choose Fill. Confirm all three outlines disappear. Keep the 16-pixel inner padding. Compare the source fill colors.
8. Choose Normal. Confirm all three groups lose their inner padding. Choose Outline to restore the inset and thin border.
9. Open Other. Activate Repository... beside the Globe. Confirm one browser request to https://github.com/longbridge/gpui-kit.
10. Enable Disable Settings. Check half opacity on the repository row. Try Repository... again. Expect no browser request.
11. Turn Foo off. Confirm Disable Settings turns off and Repository... works again.

The observer checks a left-edge sample. It cannot certify a continuous perimeter or distinguish every rounded corner.
If a host samples inside the stroke, record the actual pixel and retain the failed result for investigation.
