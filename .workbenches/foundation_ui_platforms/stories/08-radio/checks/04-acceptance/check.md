# Radio gallery review

[Acceptance scenarios](gallery.feature) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/radio_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/55-radio.jpg)

[Visual checks](visuals.md) · [Desktop cases](../../../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/radio/desktop.rs)

Run each case in desktop Local and in-process signed Server modes. Start each case with a fresh fixture.
Use the following case names in the desktop headless test target.

| Scenario | Case |
| --- | --- |
| Open Radio | `open_radio`, `read_delivery_descriptions` |
| Choose Express delivery | `choose_express`, `circles_after_selection` |
| Choose Store pickup | `click_disabled_pickup`, `try_pickup_with_enter` |
| Choose Lifetime | `lifetime_from_yearly` |
| Change size | Eight narrow and wide size cases |
| Compare the visible headings and descriptions | `compare_visible_headings` |

Fail for missing, additional or mislabelled radios, wrong checked states, wrong placement or a changed second group.
Record manual evidence for the remaining [visual checks](visuals.md#evidence-still-required).
Record action counts, assistive activation and spoken output separately. Keep all results pending until verified.
