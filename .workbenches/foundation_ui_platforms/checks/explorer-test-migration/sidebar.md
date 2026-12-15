# Sidebar test migration

[Issue 2510](https://github.com/ewe-studios/ewe_platform/issues/2510) tracks the migration.
The [Sidebar story][story] defines route selection and retention. The [Switch story][switch] defines the independent notification state.
Each [shared example][spec] starts with a fresh fixture. Earlier inputs set up one trigger.
The [registration][registration] runs each example in Local mode and with an in-process Server.
The [desktop driver][driver] maps typed targets and keys to the simulated desktop.
The [integration tests][renderer] check rendered placement and the accessibility tree.

| Original check | Named examples and expected observations | Desktop integration |
| --- | --- | --- |
| [Retained route][old-retained] | `retained`. Search Sidebar and select Research notes in the preview. Opening detail keeps Research notes selected. Focusing Home keeps the selection and shows the Research project parent. Pointer collapse hides the header. Offcanvas hides the item and keeps its title. Opening restores the selection. Back keeps the preview title. Returning to detail restores the selected route. The parent breadcrumb opens Research project. The root breadcrumb selects Home. | Each visible selected route has one toggled Button with its label. |
| [Placement and modes][old-placement] | `wide` and `narrow`. Click Research notes. On each side, Fixed hides the toggle and keeps Research notes selected. Icon collapse clears the toggle selection. Research notes accepts focus. Reopening keeps its selection. Reset selects Home and clears the right setting. | The rail lies beside the content and inside the window at 1320 × 1000 and 640 × 760 pixels. Each visible selected route has one toggled Button. |
| [Routes and locked items][old-routes] | `routes`. Enable click to open. Select Models, Documentation, Settings and Playground and every listed child. A child shows its parent title and clears the parent's selected flag. Pointer input on Quantum or Travel leaves Explorer selected. Both reject focus and direct invocation. Sales opens Sales and Marketing. | Each selected route has one toggled Button with its label. |
| [Dynamic children and notifications][old-dynamic] | `dynamic`. Child A starts hidden. Enable dynamic children and select Child A and Child B with Enter. Each shows Design Engineering as the parent. A notification pointer click keeps Child B selected. Focus the switch and press Space to clear its checked flag. Remove dynamic children to hide Child B and select Design Engineering. | Check the selected route Buttons. The notification pointer click exposes one toggled Switch labelled Notifications. |
| [New project][old-project] | `project`. Open the prompt with the pointer. Direct invocation rejects an empty Create. Cancel hides the name field. Open again with Enter, type atlas and create. The first created route is selected and the second is absent. Go Home, then click the new route to return to atlas. Reset removes atlas. | Atlas has one toggled Button after creation and after pointer return. |
| [Workspace and company][old-workspace] | `workspace`. Read the counts 12, 28 and 84%. Read the design review, project brief and Maya activity messages. Enter on Company shows Twitter Inc., Meta Platforms and Google Inc. Enter on Meta sets the company title to Meta Platforms. | |
| [Disclosure][old-disclosure] | `disclosure`. Enter on Models selects it and leaves Genesis hidden. Pointer disclosure makes Genesis focusable. Enter on Genesis selects it. Closing its disclosure hides it and retains the title. Enable click to open and select Models. Genesis accepts focus. Compact mode hides the disclosure and switch while Genesis accepts focus. Reopening makes both controls focusable. | Models has one toggled Button after its first selection. |
| [Context commands][old-context] | `context`. Focus Playground and press Shift+F10 to read About. Dismiss closes the context item and keeps Home selected. Focus History and press Shift+F10 to read This is a label. Dismiss closes the context item and keeps Home selected. | Home has one toggled Button after each dismissal. |

Pointer inputs scroll the target into the detail viewport when needed. The desktop helper checks full target containment before it clicks.
The original test has no paint assertion.

## Controlled wrong observations

Apply one temporary change at a time. Run the named example and restore the observation after the check.

| Observation | Temporary change | Check that must fail |
| --- | --- | --- |
| Current route | Report an incorrect route title after returning to the detail panel. | `returning_to_detail_restores_the_nested_selection` |
| Selected flag | Return false for Research notes after returning to the detail panel. | `returning_to_detail_restores_the_nested_selection` |
| Focus | Report a false focus result after the Home focus input. | `focusing_home_keeps_research_notes_selected` |
| Hidden item | Report the Notes item as visible in Offcanvas mode. | `switching_to_offcanvas_hides_the_route_but_keeps_its_title` |
| Locked item | Return true from direct invocation of Quantum. | `quantum_rejects_invocation` |
| Switch | Return true after Space clears Notifications. | `space_turns_notifications_off` |
| Project count | Report the second created route as visible. | `create_adds_one_atlas_route` |
| Menu label | Report incorrect text for the History context label. | `shift_f10_shows_the_history_context_label` |
| Accessibility tree | Change the matched route Button's toggled state to False. | `sidebar_accessibility_tree_marks_selected_routes_and_enabled_notifications` |
| Placement | Use the left content edge as the left edge of the right rail. | `sidebar_rail_stays_on_the_selected_side_at_both_widths` |

## Verification

The migration registers 77 examples per delivery mode and two integration cases that each run both modes.
The macOS static check covers Rust formatting, registration and types against the desktop API shape.
On macOS, all eight originals pass from the clean baseline executable in 127.21 seconds.
With the originals still registered, 77 Local and 77 in-process Server scenarios pass.
Both desktop renderer checks pass in each mode.
A wrong observation after the checked input makes each of the 154 shared cases fail at the intended assertion.
A separate check reports the selected route as unselected in both modes.
A wrong measurement makes each renderer case fail in each mode.
The runner checks the controlled assertion message for each failure.
A scoped Valtron runner keeps the desktop on its owning thread during the accessibility check.
Both changed sources return to their original bytes before the clean build.
All 156 replacements pass after retirement. Discovery removes exactly the eight originals.
The combined run takes 358.34 seconds. The controlled run takes 318.78 seconds.
The final run takes 356.77 seconds and discovers 1,859 tests.
The Cargo test target uses the `desktop-headless-acceptance` feature and the default test profile.
The placement checks preserve the original expanded rail measurements at both widths.
The collapsed right rail geometry, live signed Server, physical device input and browser evidence remain open.
Apple mobile, Android, screen reader speech and Kit image comparisons also remain open.

[story]: ../../stories/65-sidebar/STORY.md
[switch]: ../../stories/10-switch/STORY.md
[spec]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/sidebar/spec.rs
[registration]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/sidebar/desktop.rs
[driver]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/sidebar/infra/drivers/desktop.rs
[renderer]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/sidebar_simulated_desktop.rs
[old-retained]: https://github.com/ewe-studios/ewe_platform/blob/93f2661e11accb61c92ad84dbd4967e7f79b3470/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/sidebar_review.rs#L82-L111
[old-placement]: https://github.com/ewe-studios/ewe_platform/blob/93f2661e11accb61c92ad84dbd4967e7f79b3470/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/sidebar_review.rs#L114-L152
[old-routes]: https://github.com/ewe-studios/ewe_platform/blob/93f2661e11accb61c92ad84dbd4967e7f79b3470/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/sidebar_review.rs#L155-L217
[old-dynamic]: https://github.com/ewe-studios/ewe_platform/blob/93f2661e11accb61c92ad84dbd4967e7f79b3470/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/sidebar_review.rs#L220-L244
[old-project]: https://github.com/ewe-studios/ewe_platform/blob/93f2661e11accb61c92ad84dbd4967e7f79b3470/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/sidebar_review.rs#L247-L265
[old-workspace]: https://github.com/ewe-studios/ewe_platform/blob/93f2661e11accb61c92ad84dbd4967e7f79b3470/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/sidebar_review.rs#L268-L292
[old-disclosure]: https://github.com/ewe-studios/ewe_platform/blob/93f2661e11accb61c92ad84dbd4967e7f79b3470/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/sidebar_review.rs#L295-L318
[old-context]: https://github.com/ewe-studios/ewe_platform/blob/93f2661e11accb61c92ad84dbd4967e7f79b3470/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/sidebar_review.rs#L321-L337
