# Alert gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/03-alert.jpg)
- [View 2](../../../../design/explorer-review/reference/light/03-alert-page2.jpg)

[Dark appearance · 03-alert](../../../../design/explorer-review/reference/dark/03-alert.jpg)

Compare the [measured layouts](visuals.md) in Local and signed Server modes.
Run all 15 gallery examples in each mode. Check the complete page after each close or size change.
Record each visual check separately. The dark capture ends before the calendar card.

## Rust correspondence


**Pending local test mapping.** The paths and case names below refer to the local worktree. This documentation update excludes the revised tests.

The Rust specification (`backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/alert/spec.rs`) has 12 scenarios per mode.
Start each Rust scenario with a fresh fixture. Keep the same page throughout the four size transitions.
The size checks (`backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/alert/dsl.rs`) record the initial Medium positions and spacing once.
Each row starts with the previous selection. For an isolated row, replay the preceding choices as setup.
Compare spacing with the previous row. Compare icon positions with the original Medium page.
After the last choice, verify the original spacing and reopen the menu to check Medium alone.

| Gallery example | Rust scenario |
| --- | --- |
| Open Alert | `open_the_four_sections` |
| Read the four alerts | `read_the_four_variants` |
| Close Scheduled maintenance | `dismiss_only_reporting_and_keep_it_closed` after dismissal and `closing_maintenance_adds_no_message` on a fresh page |
| Scroll to Banner | `compare_the_five_banner_strips` |
| Dismiss the reporting banner | `dismiss_only_reporting_and_keep_it_closed` |
| Scroll to Custom icon | `wrap_calendar_details_beside_the_icon` |
| Read the workspace details | `read_workspace_bullets` |
| Compare the leading symbols | `compare_leading_symbols_and_close_controls` |
| Read the payment instructions | `read_payment_instructions` |
| Read the scheduling conflict | `read_the_schedule_conflict` |
| Medium to Small, Small to XSmall, XSmall to Large, Large to Medium | `change_the_checked_size_and_restore_medium` in that order |
| Compare the visible headings and descriptions | `compare_headings_and_descriptions` |

The Rust scenarios check the visible contents of each section. Verify scrolling and painted details with the [visual checks](visuals.md).
