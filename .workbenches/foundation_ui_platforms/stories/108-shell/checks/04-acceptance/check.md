# Shell gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/shell_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/63-shell-visual-only.jpg)
- [View 2](../../../../design/explorer-review/reference/light/63-shell-visual-only-page2.jpg)

The Off case also checks [paused pointer movement](visuals.md#check-the-paused-javascript-rows-with-the-feed-off).
Compare its still and hover intervals in both delivery modes.

## Desktop checks

[Section measurements](visuals.md) distinguish visible samples from source sizes.
Run all 15 scenarios separately in Local and in-process Server modes. Start with tick zero and no watches.
Use the scenario methods (`backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/shell/spec.rs`) in gallery order.
The driver (`backends/foundation_ui/examples/component_explorer/tests/infra/simulated_shell.rs`) uses proposed shell-prefixed targets.
The desktop fixture uses 1141 × 1600 to expose the bottom section. Compare scrolling separately at 1141 × 1399.
Check that the simulated clock drives market updates and reporting in both modes before accepting timing results.
Verify disabled actions, actual marker fill, direction palette and the remaining visual checks separately.
Record mode, scenario, actual values and capture. A missing observation leaves that case open.
Verify signed Server delivery separately. The in-process fixture cannot prove it.
