# Command gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/command_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/19-command.jpg)
- [View 2](../../../../design/explorer-review/reference/light/19-command-page2.jpg)

## Desktop comparison

Open the unfiltered gallery. Use the sidebar to select Command.
Compare ordered labels, icons, values and bounds with the [section measurements](visuals.md).
Use the first image for Calendar and the checked Search Emoji.
Use the second image for both custom rows and Search Stocks.
Compare open dialogs and Last confirmed with the Kit source. Neither image shows those states.

Run the `desktop_headless` target with the `desktop-headless-acceptance` feature.
The [registrations](../../../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/command/desktop.rs) run each gallery case in both modes.
The [driver](../../../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/command/driver.rs) opens a fresh desktop and sends the input.
The [readings](../../../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/command/driver/readings.rs) record the result before the outcome step.

Use `command::desktop::desktop_local::` or `command::desktop::desktop_in_process_server::` before each case name.
The first 29 cases cover the gallery. Five additional examples follow.
The Server column records the signed in-process path.

| Feature example | Executable case | Local | Server |
| --- | --- | --- | --- |
| [Open Command](../../features/03-story.md#scenarios) (line 246) | [`open_command`](../../../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/command/spec.rs#L2) | Pass | Pass |
| [Read Suggestions](../../features/03-story.md#scenarios) (line 254) | [`suggestions`](../../../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/command/spec.rs#L7) | Pass | Pass |
| [Search for smile](../../features/03-story.md#scenarios) (line 262) | [`smile`](../../../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/command/spec.rs#L12) | Pass | Pass |
| [Confirm the alternate name](../../features/03-story.md#scenarios) (line 269) | [`confirm_smile`](../../../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/command/spec.rs#L17) | Pass | Pass |
| [Choose Open Menu](../../features/03-story.md#scenarios) (line 276) | [`open_menu`](../../../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/command/spec.rs#L22) | Pass | Pass |
| [Search for Calculator](../../features/03-story.md#scenarios) (line 284) | [`calculator`](../../../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/command/spec.rs#L27) | Pass | Pass |
| [Press Enter](../../features/03-story.md#scenarios) (line 291) | [`confirm_menu`](../../../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/command/spec.rs#L32) | Pass | Pass |
| [Dismiss the next dialog with Escape](../../features/03-story.md#scenarios) (line 298) | [`dismiss_menu`](../../../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/command/spec.rs#L37) | Pass | Pass |
| [Press Down](../../features/03-story.md#scenarios) (line 305) | [`next_action`](../../../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/command/spec.rs#L42) | Pass | Pass |
| [Replace the earlier confirmation](../../features/03-story.md#scenarios) (line 313) | [`replace_result`](../../../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/command/spec.rs#L47) | Pass | Pass |
| [Move down past the visible commands](../../features/03-story.md#scenarios) (line 321) | [`reach_globe`](../../../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/command/spec.rs#L52) | Pass | Pass |
| [Read both custom rows](../../features/03-story.md#scenarios) (line 328) | [`variable_rows`](../../../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/command/spec.rs#L57) | Pass | Pass |
| [Search for tesla](../../features/03-story.md#scenarios) (line 336) | [`tesla`](../../../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/command/spec.rs#L62) | Pass | Pass |
| [Search for hk](../../features/03-story.md#scenarios) (line 343) | [`hk`](../../../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/command/spec.rs#L67) | Pass | Pass |
| [Search for a nonexistent symbol](../../features/03-story.md#scenarios) (line 352) | [`no_match`](../../../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/command/spec.rs#L72) | Pass | Pass |
| [Compare the visible headings and descriptions](../../features/03-story.md#scenarios) (line 360) | [`headings`](../../../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/command/spec.rs#L78) | Pass | Pass |
| [Press Enter on Calculator](../../features/03-story.md#scenarios) (line 376) | [`disabled_enter`](../../../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/command/spec.rs#L83) | Pass | Pass |
| [Read the command groups](../../features/03-story.md#scenarios) (line 383) | [`checked_command`](../../../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/command/spec.rs#L88) | Pass | Pass |
| [Read its three actions](../../features/03-story.md#scenarios) (line 391) | [`quick_entries`](../../../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/command/spec.rs#L93) | Pass | Pass |
| [Read the four groups](../../features/03-story.md#scenarios) (line 399) | [`scroll_groups`](../../../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/command/spec.rs#L100) | Pass | Pass |
| [Read Popular](../../features/03-story.md#scenarios) (line 410) | [`popular`](../../../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/command/spec.rs#L105) | Pass | Pass |
| [Confirm TSLA.US](../../features/03-story.md#scenarios) (line 418) | [`confirm_tesla`](../../../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/command/spec.rs#L110) | Pass | Pass |
| [Read the five Popular rows](../../features/03-story.md#scenarios) (line 426) | [`popular_amounts`](../../../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/command/spec.rs#L117) | Pass | Pass |
| [Read its empty query](../../features/03-story.md#scenarios) (line 439) | [`empty_menu_query`](../../../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/command/spec.rs#L124) | Pass | Pass |
| [Search for 600519.SH](../../features/03-story.md#scenarios) (line 446) | [`moutai_code`](../../../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/command/spec.rs#L129) | Pass | Pass |
| [Search for Kweichow Moutai by company](../../features/03-story.md#scenarios) (line 455) | [`moutai_company`](../../../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/command/spec.rs#L134) | Pass | Pass |
| [Search for 000858.SZ](../../features/03-story.md#scenarios) (line 464) | [`wuliangye_code`](../../../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/command/spec.rs#L139) | Pass | Pass |
| [Search for Wuliangye Yibin by company](../../features/03-story.md#scenarios) (line 473) | [`wuliangye_company`](../../../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/command/spec.rs#L144) | Pass | Pass |
| [Search for the shared company suffix](../../features/03-story.md#scenarios) (line 482) | [`shared_suffix`](../../../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/command/spec.rs#L149) | Pass | Pass |
| [Confirm Calendar](../../features/03-story.md#scenarios) (line 498) | [`confirm_calendar`](../../../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/command/spec.rs#L154) | Pass | Pass |
| [Clear a pending stock lookup](../../features/03-story.md#scenarios) (line 510) | [`cancel_lookup`](../../../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/command/spec.rs#L159) | Pass | Pass |
| [Find all three Hong Kong quotes](../../features/03-story.md#scenarios) (line 524) | [`hong_kong_suffix`](../../../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/command/spec.rs#L168) | Pass | Pass |
| [Find a stock by company name](../../features/03-story.md#scenarios) (line 538) | [`company_by_name`](../../../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/command/spec.rs#L173) | Pass | Pass |
| [Confirm the sole result](../../features/03-story.md#scenarios) (line 544) | [`confirm_sole_result`](../../../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/command/spec.rs#L178) | Pass | Pass |

## Additional keyboard and timer checks

| Behavior | Executable case | Local | Server |
| --- | --- | --- | --- |
| Settings shortcuts | [`settings_shortcuts`](../../../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/command/spec.rs#L210) | Pass | Pass |
| Navigation shortcuts | [`navigation_shortcuts`](../../../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/command/spec.rs#L219) | Pass | Pass |
| Action shortcuts | [`action_shortcuts`](../../../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/command/spec.rs#L230) | Pass | Pass |
| Backspace edits a nonempty query | [`erase_query`](../../../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/command/spec.rs#L237) | Pass | Pass |
| Backspace activates Delete on an empty query | [`delete_action`](../../../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/command/spec.rs#L243) | Pass | Pass |
| Escape from a focused result | [`cancel_focused`](../../../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/command/spec.rs#L248) | Pass | Pass |
| Dismiss and reopen a pending search | [`close_pending`](../../../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/command/spec.rs#L255) | Pass | Pass |
| Results change at 400 milliseconds | [`delayed_lookup`](../../../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/command/spec.rs#L267) | Pass | Pass |

## Existing workflows and integration

| Registered name | Result |
| --- | --- |
| `settings_forms_integration::empty_stock_search_keeps_the_original_320_pixel_result_height` | Pass |
| `settings_workflows::desktop::desktop_in_process_server::a_stock_search_for_zzz_reports_no_stocks` | Pass |
| `settings_workflows::desktop::desktop_in_process_server::down_on_the_stock_chooser_focuses_its_query` | Pass |
| `settings_workflows::desktop::desktop_in_process_server::escape_from_empty_stock_results_restores_chooser_focus` | Pass |
| `settings_workflows::desktop::desktop_local::a_stock_search_for_zzz_reports_no_stocks` | Pass |
| `settings_workflows::desktop::desktop_local::down_on_the_stock_chooser_focuses_its_query` | Pass |
| `settings_workflows::desktop::desktop_local::escape_from_empty_stock_results_restores_chooser_focus` | Pass |

## Observations

The original detail showed no Command sections. It lacked the inline query, the scrollable query and the fixed stock panel.
An early keyboard run selected Globe below the viewport. The list offset stayed at zero in both modes.
The corrected list reveals Globe after twelve Down presses. The page stays still.
The five Popular rows retain their signed amounts in both themes.
Their colors match Kit green 600 and red 600.
The first executable (g4) runs all 91 registrations.
The lint revision (g5) moves the dark theme flag from the aggregate reading to its page.
This changes only the test protocol, driver and quote outcome. Product files are identical.
Revision g5 passes strict Clippy. Both modes repeat `popular_amounts` and `moutai_company` on this revision.
All four repeat checks pass. The table counts each registration once.
These desktop checks do not establish an independent native screenshot comparison.

## Command search fields on macOS (#2932)

Each pair shows Kit on the left and the Metal rendering on the right.
The capture uses a separate rendering of the mounted gallery at 1141 × 1399 points.
The lower view moves the detail by 506 points.

| View | Kit | Local | Signed server |
| --- | --- | --- | --- |
| Opening | [Reference](../../../../design/explorer-review/reference/light/19-command.jpg) | [Pair](native/local.png) | [Pair](native/in_process_server.png) |
| Lower sections | [Reference](../../../../design/explorer-review/reference/light/19-command-page2.jpg) | [Pair](native/local-lower.png) | [Pair](native/in_process_server-lower.png) |

The old fields showed a purple inner border. The corrected fields show only the separator when idle.
At the opening, the search icon spans rows 231–242 in both images.
Kit prompt ink spans rows 231–244. Explorer prompt ink spans rows 232–244.
The Scrollable field repeats these measurements 870 points lower.
The six section frames match the recorded vertical positions in both views.
Both delivery modes produce identical pixels in each view.
Explorer keeps its navigation, page title position, footer and related story link.
The reference includes the pointer and a scrollbar. These captures omit transient pointer and scroll effects.

The separate checks use platform fonts to measure painted text and the caret.
Both modes pass `open_command`, `smile` and `open_menu`.
They check the empty field, caret position after typing, dismissal and reopening.
The caret measures 1 × 14 points. The idle captures do not show keyboard focus.
