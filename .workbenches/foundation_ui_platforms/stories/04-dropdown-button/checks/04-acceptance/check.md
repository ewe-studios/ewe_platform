# DropdownButton gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dropdown_button_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/26-dropdownbutton.jpg)

Use the [visual comparison](visuals.md) and [desktop examples](../../../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/dropdown_button/spec.rs).
The [driver](../../../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/dropdown_button/driver.rs) opens a fresh gallery for each example.
The [registration](../../../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/dropdown_button/desktop.rs) runs each example locally and with a signed server.
Run the `desktop_headless` target with the `desktop-headless-acceptance` feature.
Use `dropdown_button::desktop::desktop_local::` or `dropdown_button::desktop::desktop_in_process_server::` before each case name.
Each mode runs 26 gallery cases, three extra story examples, two control cases and four additional interaction checks.
Record manual visual checks separately. [Check both Shadow changes](visuals.md#check-both-shadow-changes) before marking them complete.

| Feature example | Desktop case |
| --- | --- |
| [Open DropdownButton](../../features/03-story.md#scenarios), line 137 | `open_dropdown_button` |
| [Choose the main Export button](../../features/03-story.md#scenarios), line 146 | `export_view` |
| [Choose Export all rows (.csv)](../../features/03-story.md#scenarios), line 153 | `export_all` |
| [Choose Download report (.pdf)](../../features/03-story.md#scenarios), line 160 | `download_report` |
| [Choose Save](../../features/03-story.md#scenarios), line 167 | `save_document` |
| [Choose Save as new file…](../../features/03-story.md#scenarios), line 174 | `save_new` |
| [Choose Save as template…](../../features/03-story.md#scenarios), line 181 | `save_template` |
| [Choose Open latest](../../features/03-story.md#scenarios), line 188 | `open_latest` |
| [Choose Quarterly Report.gpui](../../features/03-story.md#scenarios), line 195 | `open_report` |
| [Choose Watchlist Layout.gpui](../../features/03-story.md#scenarios), line 202 | `open_watchlist` |
| [Try the Export arrow](../../features/03-story.md#scenarios), line 209 | `disabled_export` |
| [Turn Loading on](../../features/03-story.md#scenarios), line 216 | `loading_save` |
| [Open Options](../../features/03-story.md#scenarios), line 224 | `default_options` |
| [Turn off the theme shadow](../../features/03-story.md#scenarios), line 232 | `disable_shadow` |
| [Inspect Shadow after turning it off](../../features/03-story.md#scenarios), line 239 | `shadow_disabled` |
| [Inspect Shadow after restoring it](../../features/03-story.md#scenarios), line 246 | `shadow_restored` |
| [Compare the visible headings and descriptions](../../features/03-story.md#scenarios), line 255 | `page_descriptions` |
| [Read the three split buttons](../../features/03-story.md#scenarios), line 264 | `split_faces` |
| [Open the Save arrow](../../features/03-story.md#scenarios), line 275 | `loading_menu` |
| [Hover over Save](../../features/03-story.md#scenarios), line 282 | `save_tooltip` |
| [Open the Export arrow](../../features/03-story.md#scenarios), line 289 | `export_menu` |
| [Press Escape in Open latest](../../features/03-story.md#scenarios), line 296 | `cancel_recent` |
| [Choose Large from Size](../../features/03-story.md#scenarios), line 303 | `large_size` |
| [Enable Selected](../../features/03-story.md#scenarios), line 311 | `selected_faces` |
| [Enable Compact](../../features/03-story.md#scenarios), line 318 | `compact_faces` |
| [Try to open the Save arrow](../../features/03-story.md#scenarios), line 325 | `disabled_save` |
| [Dismiss the Export alternatives](../../features/03-story.md#scenarios), line 339 | `dismiss_export` |
| [Choose an alternate export](../../features/03-story.md#scenarios), line 351 | `alternate_export` |
| [Choose DropdownButton among matching titles](../../features/03-story.md#scenarios), line 364 | `matching_entry` |
| [Activate only the arrow](../../features/01-base.md#scenarios), line 22 | `only_export_arrow` |
| [Focus its trigger with the keyboard](../../features/02-styled-component.md#scenarios), line 24 | `keyboard_focus` |
| Use Enter on the main Export button | `enter_export` |
| Use the keyboard to choose the second Export command | `enter_report` |
| Hover over both parts of Open latest | `recent_hover` |
| Dismiss a selected trigger with Escape | `selected_escape` |

## Existing preview

The [settings workflows](../../../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/workflows/settings_forms/spec.rs#L162) use the gallery preview.
The preview retains its nested Export menu. The detail uses the three split controls.
Use `settings_workflows::desktop::desktop_local::` or `settings_workflows::desktop::desktop_in_process_server::` before each case name.

| Preview result | Desktop case |
| --- | --- |
| Default export | `enter_on_primary_export_uses_the_default` |
| Report exported | `choosing_report_from_more_exports_changes_the_result` |

## Verification

The original detail showed no Size label. Both delivery modes rejected that page.
The corrected page passed all 35 detail cases and both preview cases in each mode on macOS.
The local run took 1472.53 seconds. The signed server run took 1473.10 seconds.
All 74 checks passed. Neither run skipped a selected case.
Formatting and strict Clippy checks passed.
These results cover executable cases. They do not certify a visual match.

## DropdownButton opening on macOS

Compare the [Kit reference](../../../../design/explorer-review/reference/light/26-dropdownbutton.jpg) with the [local pair](native/local.png) and [signed server pair](native/in_process_server.png).
Each pair shows Kit on the left and the Metal rendering on the right.
The capture uses a separate rendering of the mounted gallery at 1141 × 1399 points.

Both modes pass `open_dropdown_button`.
The three frame borders match the reference at rows 279–344, 425–490 and 571–628.
Export, Save and Open latest appear in the same order.
Explorer keeps its navigation, page title position, footer and related story link.
Text edges and arrow strokes vary slightly.
These images show the initial Medium size with the menus closed.
They do not show the Shadow changes or pointer transitions.
