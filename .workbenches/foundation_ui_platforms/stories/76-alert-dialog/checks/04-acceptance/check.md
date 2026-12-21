# AlertDialog gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_dialog_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/04-alertdialog.jpg)

## Reference comparison

[Section measurements and open states](visuals.md) · [Local Kit image](../../../../design/explorer-review/reference/light/04-alertdialog.jpg)

Compare all ten sections in Local and signed Server modes. Use fresh state for each of the 43 tests.
The light image shows seven full groups and part of Keyboard. Compare open prompts with the separate Kit captures.

Executable cases (`backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/alert_dialog/spec.rs`) · Desktop driver (`backends/foundation_ui/examples/component_explorer/tests/infra/simulated_alert_dialog.rs`)

The desktop headless suite registers both modules. Expect 43 tests per mode for 39 scenarios.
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
| Choose Install Update | `inspect_update_footer` | White outer margin, muted button gap and no separator |
| Tab from Cancel to OK | `tab_from_cancel` | Forward step inside the footer |
| Tab wraps from OK to Cancel | `tab_from_confirm` | Forward boundary |
| Shift Tab wraps from Cancel to OK | `shift_tab_from_cancel` | Reverse boundary |
| Shift Tab from OK to Cancel | `shift_tab_from_confirm` | Reverse step inside the footer |
| Click outside the confirmation | `click_outside_the_confirmation` | The overlay blocks Close During Sync |
| Remaining 32 scenarios | Matching scenario names in `desktop.rs` | Prompt contents, actions and outcomes |

The layout test measures the page description box without comparing its text.
A wrong page description must fail its own test and leave all other tests free to run.

## Verify each focus transition

Each test starts with a fresh page. It sets focus on the specified control.
The test checks the focused name before and after one key. It also checks the prompt and the absence of a notification.
A separate outside click checks that the overlay blocks the page.
After dismissal, check that the trigger receives focus again.
Use the native window to inspect the visible ring.

## Run the desktop checks

Run this command at the repository root. The test runner reports the duration of each case.

```sh
cargo test --locked --profile uat -p component_explorer --features desktop-headless-acceptance \
  --test desktop_headless -- --test-threads=1 -Z unstable-options --report-time alert_dialog::desktop::
```

The driver opens a new document through the public catalog actions before the first paint.
It uses a window of 1141 by 2000 logical pixels to show all ten triggers.
The scroll check changes the height to 1399 pixels before it sends wheel input.
The Discard check measures the painted strip across the top of the footer.
The Update check samples the white outer margin and the muted gap between the two controls.
A separate check uses the registered frame actions to cancel Discard Draft and reject Close During Sync.

## Mac results on 20 December 2026

The first run against the previous gallery fails at the missing Discard Draft heading.
The new gallery passes 43 examples per mode. Four workflow tests and the 28-panel replay also pass.
The runner reports 91 passes and zero skipped tests. Three additional integration tests pass.
The Kit permission prompt measures 448 logical pixels wide. The desktop driver checks that width.
The Discard footer has a full-width separator. The Update footer has a white margin around the muted row.
The simulated driver verifies focus by control name. It cannot establish the visible ring or layer order from a name.
