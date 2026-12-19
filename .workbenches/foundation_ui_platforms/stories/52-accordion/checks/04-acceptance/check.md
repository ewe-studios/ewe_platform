# Accordion gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/accordion_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/02-accordion.jpg)

## Comparison

Use the [measured section checklist](visuals.md). The light image shows the initial state only.
Check all 27 standalone scenarios and the four Size examples on local and in-process server routes.
Each case opens a new gallery. Compare visible answers, expansion flags, bounds, image keys and painted outlines.
The proposed named elements are in `tests/acceptance/controls/accordion` and `tests/infra/simulated_accordion.rs` under the component explorer.
The existing example still uses the previous controls. Keep product verification open.

## Case mapping

“Compare the visible headings and descriptions” uses three independent cases in each delivery mode.
The 31 gallery examples and their independent checks run as 36 tests per mode.

| Case | Observation |
| --- | --- |
| `new_tag_outline` | Read the custom header icons. Check the green one pixel New outline and transparent center. |
| `custom_frame_tint` | Open Accordion. Check the half opacity outer border and fill independently of the inner card. |
| `answer_inset_with_icons` | Toggle Icons and disable Icons. Check that only the header title moves. |
| `page_description` | Compare the exact page description with Kit. |
| `page_description_position` | Check the description bounds between the page title and Default without reading the text. |
| `headings` | Check the title, both section headings, Default description, order and absence of a Custom style description. |

Each case starts with a fresh gallery. Section and interaction checks run even when the page description differs.
