# Menu gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/menu_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/43-menu.jpg)

Run each scenario in Local and signed Server delivery. Use the simulated desktop.
Compare the closed page at 1141 by 1399 pixels. The three regions span 640 pixels.
They have dashed borders, at least 80 pixels of height and gaps of 16 pixels.
Read the first hint under its title. Confirm the first About omits the external link icon.
Compare each lower About with the first. Follow Settings through Deepest and verify the leaf action.
Compare the custom subtitle below its label with the inline checked caption.
Check link destinations through captured requests. Compare both check marks after each change.
Align both scroll menus to the right of their triggers. Check the 100-pixel minimum width.
Inspect separators before each group of five long rows. The short list has none.


## Executable checks

Use `component_explorer` and the `desktop_headless` test target.
The files are under `backends/foundation_ui/examples/component_explorer/tests/desktop_headless/menu/`.

- `desktop.rs` registers 29 gallery cases and 7 supplemental cases in each mode.
- `spec.rs` lists the steps. Each case starts with a fresh desktop.
- `steps.rs` saves observations. The files in `steps/` check the results.
- `protocol.rs` defines input actions and observations.

Use `menu::desktop::desktop_local::` or `menu::desktop::desktop_in_process_server::` before the test name.
Open means that the case still needs verification.

The files in `driver/` measure the layout, move the pointer and send keyboard input.
Use the [measured layout](visuals.md) to check image details separately.
Check the More 99 trigger before scrolling, after scrolling and after hovering.
Compare the visible trigger edge with the submenu and read both leaf labels.
Check the focus on Edit after Toggle and again after the keyboard shortcut.
The G7 run includes the trigger focus and scroll position changes.
A hover sends one request. Redrawing or moving inside the same row must not send another request.
Browser and mobile checks remain open.

## Scenario mapping

| Feature line | Example | Test name | Local | Signed server |
| --- | --- | --- | --- | --- |
| 246 | Open Menu | `open_menu` | Pass G7 | Pass G7 |
| 255 | Open Edit | `open_edit` | Pass G7 | Pass G7 |
| 265 | Choose Copy | `copy` | Pass G7 | Pass G7 |
| 272 | Choose Cut | `cut` | Pass G7 | Pass G7 |
| 279 | Choose Paste | `paste` | Pass G7 | Pass G7 |
| 286 | Choose Handle Click | `handle_click` | Pass G7 | Pass G7 |
| 293 | Activate Custom Element above This is sub-title | `custom_subtitle` | Pass G7 | Pass G7 |
| 300 | Choose Disabled Item | `disabled` | Pass G7 | Pass G7 |
| 307 | Read the destinations | `link_destinations` | Pass G7 | Pass G7 |
| 315 | Inspect the action order | `destructive_order` | Pass G7 | Pass G7 |
| 324 | Right-click the first region | `first_region` | Pass G7 | Pass G7 |
| 332 | Open Settings | `open_settings` | Pass G7 | Pass G7 |
| 340 | Open More | `open_more` | Pass G7 | Pass G7 |
| 348 | Open Even More | `open_even_more` | Pass G7 | Pass G7 |
| 357 | Open Deepest | `open_deepest` | Pass G7 | Pass G7 |
| 366 | Choose Leaf 2 | `choose_leaf` | Pass G7 | Pass G7 |
| 375 | Right-click the other region | `second_region` | Pass G7 | Pass G7 |
| 382 | Open the 100-item menu | `open_long` | Pass G7 | Pass G7 |
| 390 | Open the five-item menu | `open_short` | Pass G7 | Pass G7 |
| 397 | Compare the visible headings and descriptions | `headings` | Pass G7 | Pass G7 |
| 409 | Right-click the third region | `third_region` | Pass G7 | Pass G7 |
| 416 | Inspect About in the first context menu | `first_about` | Pass G7 | Pass G7 |
| 423 | Choose Check Side once | `enable_checks` | Pass G7 | Pass G7 |
| 430 | Choose Check Side a second time | `move_checks` | Pass G7 | Pass G7 |
| 437 | Choose Check Side a third time | `clear_checks` | Pass G7 | Pass G7 |
| 444 | Try Delete Permanently | `disabled_delete` | Pass G7 | Pass G7 |
| 451 | Scroll from Item 0 to More 99 | `last_branch` | Pass G7 | Pass G7 |
| 461 | Read all five rows | `read_short` | Pass G7 | Pass G7 |
| 469 | Choose Rename | `rename` | Pass G7 | Pass G7 |
| 485 | Choose Rename | `rename_action` | Pass G7 | Pass G7 |
| 497 | Dispatch a menu command by keyboard | `shortcut` | Pass G7 | Pass G7 |
| 509 | Choose Menu among matching titles | `exact_title` | Pass G7 | Pass G7 |
| 523 | Keep the same check position across menus | `shared_check` | Pass G7 | Pass G7 |
| 529 | Move the check to the other side | `custom_check` | Pass G7 | Pass G7 |
| 535 | Clear both checks | `clear_shortcut` | Pass G7 | Pass G7 |
| 541 | Keep the last submenu attached after scrolling | `last_duplicate` | Pass G7 | Pass G7 |
