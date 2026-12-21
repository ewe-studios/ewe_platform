# Form gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/form_story.rs)

Compare the single Form detail with the [measured Kit layout](visuals.md). Use a fresh window for each scenario.

- [Light appearance · 30-form](../../../../design/explorer-review/reference/light/30-form.jpg)

[Dark appearance · 30-form](../../../../design/explorer-review/reference/dark/30-form.jpg)

## Desktop acceptance

Run the Form specification (`backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/form/spec.rs`) on Local and signed Server fixtures.
The first thirteen methods follow the scenario order. The last changes size through XSmall, Small, Medium and Large.
Expect Email heights of 20, 24, 32 and 44 logical pixels at the default scale.
Use pat@example.test for Email. Append Pat to the multilingual Bio before changing layout.
Reject lost drafts, extra titles, stale options, reversed icons, unlinked choices or changes to unrelated fields.
Record the mode, scenario and actual result. Keep the [manual observations](visuals.md#manual-evidence-still-required) open until review.

The desktop driver uses the panel heading and description plus named Form elements with the `form-` prefix.
The existing three-field example lacks most targets. The new checks describe expected behavior. Product implementation remains paused.
