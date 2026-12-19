# TimeField gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/time_field_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/79-timefield.jpg)

## Procedure

Use the [measured Kit sections](visuals.md). Open Components and search for TimeField.
Run each example from a fresh detail view in Local and signed Server modes.
Record the mode, case, actual result and first difference. Check preview separately where available.

The desktop examples (`backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/time_field/spec.rs`) cover 14 original cases, an Invalid edit and a size check.
The driver (`backends/foundation_ui/examples/component_explorer/tests/infra/simulated_time_field.rs`) uses proposed named targets.
The coordinator handles registration and execution. No passing result is recorded here.

Use the prefix `time-field-` with `default`, `seconds`, `twelve`, `disabled` and `invalid`.
The field name identifies its frame. Add `-box`, `-title`, `-description` or a segment name for each part.
Use `default-value` for the report and `size` for the menu trigger.
The size entries use `size-` with the lowercase choice. The page uses `panel-title` and `panel-description`.
These names describe the test bindings. The existing Appointment and Locked fields cannot supply the five examples.

## Size transitions in Rust

The 19 gallery examples map to 16 Rust cases per mode.
The first 15 examples each have one case. The four size rows share `change_size` in `spec.rs`.
The Rust case runs `seconds_up` once. It keeps the same view and checks each transition in table order.
For a separate row, start at Medium and step seconds once. Replay only earlier choices during setup.
For the first row, skip the replay. Never reset the time between choices.
Check the new size label, all five heights, every time and the Default report after each choice.
