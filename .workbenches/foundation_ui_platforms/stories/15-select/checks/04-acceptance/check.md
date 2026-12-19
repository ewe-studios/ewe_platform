# Select gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/select_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/60-select.jpg)
- [View 2](../../../../design/explorer-review/reference/light/60-select-page2.jpg)

Use the [section measurements and open checks](visuals.md) for each of the 20 examples.
Record Local and signed Server separately. Compare both scroll positions and all interactive states.
The source defines open menus. The images show the closed fields only.

## Executable examples

- [Native desktop scenarios](../../../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/select/spec.rs) use Local and signed Server.
- Simulated desktop scenarios (`backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/select/headless.rs`) use Local and an in-process server.
- [Settings navigation](../../../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/workflows/settings_forms/spec.rs) filters Orange before confirmation.

The native checks read the accessible names and bounds in vertical order.
The simulated checks inspect image sources and scroll the limited list at the default 16-pixel root size.
The drivers describe required targets. The current two-fruit sample does not expose the complete page.
Keep product acceptance open until the checks run and the visual review passes.
