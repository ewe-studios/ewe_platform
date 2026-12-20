# Accordion gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/accordion_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/02-accordion.jpg)

## Comparison

Use the [measured section checklist](visuals.md). The light image shows the initial state only.
Check all 27 standalone scenarios and the four Size examples on local and in-process server routes.
Each case opens a new gallery. Compare visible answers, expansion flags, bounds, image keys and painted outlines.
The [test cases](../../../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/accordion/spec.rs) use a [simulated desktop](../../../../../../backends/foundation_ui/examples/component_explorer/tests/infra/simulated_accordion.rs).
Each case starts a new document. It opens Components and Accordion through the registered actions before the first paint.
The desktop uses a 1141 by 1399 pixel window and the Explorer theme.

## Run the desktop checks

Run this command at the repository root.

```sh
cargo test --locked --profile uat -p component_explorer --test desktop_headless \
  --features desktop-headless-acceptance -- --nocapture --test-threads=1 accordion::desktop::
```

Expect 76 passing tests. Each delivery mode runs 36 gallery checks and two additional checks.
The keyboard check opens Size with Enter. XSmall receives focus.
Down moves focus to Small. Up returns to XSmall. Enter applies XSmall and closes the menu.
The motion check starts with the first answer open. It closes the answer with reduced motion.
It enables motion and starts opening the answer. After 45 milliseconds, it checks the next header position and chevron angle.
It reverses the disclosure, checks the intermediate movement and waits for the simulated spring to settle.
The final opening restores the original position and turns the chevron through half a rotation.
The checks do not establish the final appearance on physical displays. Compare the [visual checklist](visuals.md) separately.

## Check the catalog route

Run the same command with these three filters in place of `accordion::desktop::`.

- `opening_accordion_content_keeps_account_open`
- `disabled_accordion_item_preserves_both_answers`
- `returning_from_accordion_restores_its_component_card_focus`

Expect six passing tests. Each test opens Accordion from Navigation.
It requests reduced motion before it checks the final answer positions.
The last test in each mode checks focus after Back.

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

[Compare the eight macOS captures](desktop/results.md) with the Kit reference.
