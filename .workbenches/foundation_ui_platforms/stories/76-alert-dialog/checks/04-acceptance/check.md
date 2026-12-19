# AlertDialog gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_dialog_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/04-alertdialog.jpg)

## Reference comparison

[Section measurements and open states](visuals.md) · [Local Kit image](../../../../design/explorer-review/reference/light/04-alertdialog.jpg)

Compare all ten sections in Local and signed Server modes. Use fresh state for each of the 40 tests.
The light image shows seven full groups and part of Keyboard. Use source evidence for the remaining states.

Executable cases (`backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/alert_dialog/spec.rs`) · Desktop driver (`backends/foundation_ui/examples/component_explorer/tests/infra/simulated_alert_dialog.rs`)

Register both modules in the desktop headless suite. Expect 40 tests per mode for 39 scenarios.
The driver uses named targets for each trigger, heading, description, frame and prompt part.
A missing target fails the case. A successful lookup alone proves no outcome.
Record the actual result for each mode. Keep the visual checks open until the comparison passes.

## Case mapping

Each mode runs these checks in separate gallery sessions.

| Scenario | Test | Evidence |
| --- | --- | --- |
| Open AlertDialog | `open_alertdialog` | Page title, trigger labels, order, spacing, dimensions, alignment, danger color and initial closed state |
| Compare the visible headings and descriptions, Page row | `read_the_page_description` | Exact page description |
| Compare the visible headings and descriptions, ten section rows | `compare_the_visible_headings_and_descriptions` | Exact heading and description for each section |
| Open AlertDialog | `scroll_from_default_to_prevent_close` | Original viewport, wheel input, visible final frame and vetoed Wait |
| Choose Discard Draft | `inspect_discard_footer_and_overlay` | Full overlay, muted fill, top border and overlay removal |
| Choose Install Update | `inspect_update_footer` | Muted fill without the discard separator |
| Tab from Cancel to OK | `move_focus_through_the_dialog_controls` | Forward step inside the footer |
| Tab wraps from OK to Cancel | `move_focus_through_the_dialog_controls` | Forward boundary |
| Shift Tab wraps from Cancel to OK | `move_focus_through_the_dialog_controls` | Reverse boundary |
| Shift Tab from OK to Cancel | `move_focus_through_the_dialog_controls` | Reverse step inside the footer |
| Click outside the confirmation | `click_outside_the_confirmation` and `move_focus_through_the_dialog_controls` | The overlay blocks Close During Sync |
| Remaining 32 scenarios | Matching scenario names in `desktop.rs` | Prompt contents, actions and outcomes |

The layout test measures the page description box without comparing its text.
A wrong page description must fail its own test and leave all other tests free to run.

## Verify each focus transition

The existing traversal test sends Tab twice and Shift+Tab twice in one session.
It checks that each destination changes and stays on Cancel or OK.
It does not set the named starting control separately for each example.

Run each of the four keyboard examples separately in both modes.
Open Confirmation and establish the specified starting focus before the test key.
Record the starting ring, the single key and the resulting ring.
Reject any intermediate focus on the page, a closed dialog or a new notification.
Use the separate outside-click example to verify that the overlay still blocks the page.
