# Alert gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/03-alert.jpg)
- [View 2](../../../../design/explorer-review/reference/light/03-alert-page2.jpg)

[Dark appearance · 03-alert](../../../../design/explorer-review/reference/dark/03-alert.jpg)

Compare the [measured layouts](visuals.md) in Local and signed Server modes.
Run all 15 gallery examples in each mode. Check the complete page after each close or size change.
Record each visual check separately. The dark capture ends before the calendar card.

## Desktop acceptance checks

Run this command at the repository root.

```sh
cargo test --locked --profile uat -p component_explorer --test desktop_headless \
  --features desktop-headless-acceptance -- --test-threads=1 alert::desktop_
```

The [specification](../../../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/alert/spec.rs) runs 15 cases in each mode.
Each case opens a fresh document. The [simulated driver](../../../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/alert/simulated.rs) paints each response in a 1141 by 1800 pixel window.
Each size case records the Medium positions. It selects the specified starting size before the action.
The driver measures the padding inside each border and the distance from the icon to the text.
The clear gap between banners stays at eight pixels. The gap between variants stays at twelve pixels.
The distance between message lines changes with the vertical padding.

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
| Medium to Small | `choose_small` |
| Small to XSmall | `choose_xsmall` |
| XSmall to Large | `choose_large` |
| Large to Medium | `choose_medium` |
| Compare the visible headings and descriptions | `compare_headings_and_descriptions` |

The Rust scenarios check the visible contents of each section. Verify scrolling and painted details with the [visual checks](visuals.md).

## Mac results on 20 December 2026

All 30 simulated desktop checks pass. Each delivery mode passes 15 checks. The runner skips no Alert checks.
The simulated font wraps the Medium reporting and expiry messages across two lines.
Those banners measure 68 pixels. Each single-line banner measures 45 pixels.
The top and bottom padding each measure ten pixels inside a one-pixel border.
All four clear gaps measure eight pixels. The native Mac captures show five single-line banners of 45 pixels each.
The driver also checks one-pixel status borders, their colors, and the fills behind the messages.
Use the native captures to check the shape of the selected mark. The driver checks the selected radio state.

## Narrow window checks for issue 2743

Use the same command with the filter `alert::narrow`. Both checks pass on 20 December 2026.
The local and signed server checks resize the window to 390 by 923 points.
Five titles keep one line. The descriptions wrap below them.
The membership sentence wraps between “12 members” and “have access”. Both parts stay inside the workspace card.
The driver increases the window height to expose every label to the accessibility service.
All five labels retain their full titles at the same width. Use the narrow captures to inspect each ellipsis.
