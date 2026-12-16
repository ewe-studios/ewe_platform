# AlertDialog gallery review

[Acceptance scenarios](gallery.feature) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_dialog_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/04-alertdialog.jpg)

## Reference comparison

[Section measurements and open states](visuals.md) · [Local Kit image](../../../../design/explorer-review/reference/light/04-alertdialog.jpg)

Compare all ten sections in Local and signed Server modes. Use fresh state for each of the 36 cases.
The light image shows seven full groups and part of Keyboard. Use source evidence for the remaining states.

Executable cases (`backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/alert_dialog/spec.rs`) · Desktop driver (`backends/foundation_ui/examples/component_explorer/tests/infra/simulated_alert_dialog.rs`)

Register both modules in the desktop headless suite. Expect 36 tests per mode.
The driver uses named targets for each trigger, heading, description, frame and prompt part.
A missing target fails the case. A successful lookup alone proves no outcome.
Record the actual result for each mode. Keep the visual checks open until the comparison passes.
