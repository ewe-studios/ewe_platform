# Settings gallery review

[Acceptance scenarios](gallery.feature) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/settings_story.rs)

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
