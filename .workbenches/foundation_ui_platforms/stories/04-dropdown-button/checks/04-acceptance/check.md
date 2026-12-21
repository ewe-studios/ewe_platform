# DropdownButton gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dropdown_button_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/26-dropdownbutton.jpg)

Use the [visual comparison](visuals.md) and the desktop cases (`backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/dropdown_button/spec.rs`).
Each scenario maps to one function in file order. Run both Local and signed Server groups.
Expect 26 results per group. Record failures separately from manual visual checks.
The driver (`backends/foundation_ui/examples/component_explorer/tests/infra/simulated_dropdown_button.rs`) uses the existing dropdown-button prefix.
Names for missing controls describe proposed observation points. Confirm those names when product work resumes.

[Check both Shadow changes](visuals.md#check-both-shadow-changes) before marking the three Shadow cases complete.
