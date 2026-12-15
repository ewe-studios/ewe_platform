# Explorer acceptance inventory

This inventory records assertions visible in the source.
It gives migration locations and preserves coverage for each host and delivery mode.
Run evidence belongs to the case record.
The [registration review](review.md) gives the counts and their source revisions.
The [headless inventory](headless.md#mac-discovery-and-job-budget) gives the Mac discovery totals.

[Package targets]: ../../../../backends/foundation_ui/examples/component_explorer/Cargo.toml
[Acceptance module]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/mod.rs
[Shared control target]: ../../../../backends/foundation_ui/examples/component_explorer/tests/controls_spec.rs
[Apple mobile target]: ../../../../backends/foundation_ui/examples/component_explorer/ios/component_explorer.xcodeproj/project.pbxproj
[Continuous integration (CI) registration]: ../../../../ci/packages.toml

The [package targets] register the [acceptance module], the dedicated desktop runner, and the [shared control target].
The [CI registration] enables the dedicated and shared desktop targets with the desktop acceptance feature.
The `android-acceptance` and `overlap-acceptance` features add separate cases.
Android adds 14 device entries and one registration-table check. The device entries use the ignore attribute by default.
Overlap adds three Chromium tests and three native service fixture entries.
The Chromium entries and the fixture server use the ignore attribute by default.
The [Apple mobile target] registers ten XCTest methods, including two batches of seven language cases.
The dedicated desktop runner is a custom executable. It runs the Local and Server sequences.

## Language and native desktop

| Source and registrations | Host and delivery | User outcome and numbered story | Separate evidence |
| --- | --- | --- | --- |
| [browser.rs], language cases | Chromium, Local and Server | 01 Read in my language. Focused File survives language and list changes. Missing terms fall back. Japanese count order and private names survive. | Browser focus and language direction. Catalog return restores the named story. Server also checks document isolation and focus loss when a command becomes disabled. |
| [android.rs], seven named cases in each mode | Dedicated Android emulator, Local and Server | 01. Focused command, missing command, updated list, concurrent list, photo order, private name and missing counter. | Native focus, menu activation and Arabic bounds. The registration test compares case names with the source table. |
| [LanguageUITests.swift], language and keyboard cases | Apple mobile, Local and Server | 01. The same seven language outcomes and keyboard use of the translated command. | Verify platform focus and input on Apple mobile. |
| [LanguageUITests.swift], VoiceOver and held reply cases | Apple mobile, Local and Server | 01 and 42 Speech. VoiceOver reads the French command. A held reply announces the focused command only. | Accessibility identifiers, speech observations and reply gating belong to the Apple test boundary. |
| [desktop.rs], local and server | Native desktop, Local and Server | 01. Preserve the command, translated labels, private names, counter order and fallback. Keep focus through list and language changes. | Native accessible text and same-window position check 58 Layout Direction. Enter activates the command once. |
| [desktop.rs], stories-scroll, and [catalog.rs], stories scroll | Native desktop Local; Chromium Server | 74 Scroll. Reach the final Message story and return to the Stories catalog. | Desktop and browser scrolling are separate host observations of the same outcome. |
| [desktop components] | Native desktop, Local and Server | 10 Switch and 26 Settings. Change product updates and keep disabled settings from accepting changes. | Native focus, action availability and accepted count. Browser also reads checked state through page attributes. |
| [desktop forms] | Native desktop, Local and Server | 28 Input, 31 Number Input, 35 Form. Reject invalid order quantities and keep entered values. Corrected submission succeeds. | Native keyboard focus, draft values and accepted count. The browser separately checks request counts and field identity. |
| [desktop overlap], [desktop runner], [browser overlap], [browser Local overlap] | Native desktop and Chromium, Local and Server fixtures as applicable | 01. Preserve both translated command and refreshed list when replies arrive in either order. Desktop Server runs French and Arabic. | Reply order, held probe release, and local delivery failure checks belong to integration. Keep both browser delivery fixtures and the desktop transport boundary. |
| [native overlap tests], [native overlap fixture], [local overlap preparation], [browser focus fixture] | Fixture services and drivers | Support 01. The probe service confirms held calls return before the action and progress with two blocked reads. | Integration and setup. Serving the fixture and preparing a browser build do not establish acceptance. |
| [desktop review] | Guarded macOS, Local or Server endpoint | Captures catalog and story surfaces for visual review. | Visual evidence. The review records capture inputs and outputs separately from shared scenario assertions. |

The seven language cases share outcomes across Chromium, Android, Apple mobile and native desktop.
Their host registrations provide complementary evidence for accessibility, input and layout.
Keep the held reply cases for explicit concurrent delivery. The sequential concurrent-list example does not establish both reply orders.

## Browser workflow cases

The default acceptance target at `022780686` registers 50 Chromium tests and one registration-table check.
The 50 live tests use the ignore attribute by default.
The [language module][browser.rs] registers 15 Local and 17 signed Server browser cases. The [catalog module][catalog.rs] registers four.
The [language migration](browser-language.md) records the original batches, replacements and results.
Collection, Task, Message, Order, Settings, Image and Workspace each register a Local and a Server entry.
Each entry can include several outcomes. The table includes the separate Server-only catalog checks.
Page identity, request counts and rendering measurements are separate from the user outcome.

| Source | User outcomes and story | Separate evidence or mapping gap |
| --- | --- | --- |
| [catalog.rs], catalog and checkbox workflow | 07 Checkbox and 26 Settings. Change selection, visit settings, return to Checkbox, and use the restored example. | Catalog search, empty results, locale and focus persist. Catalog navigation belongs to the [Explorer plan](../../plans/component-explorer.md#structure). |
| [catalog.rs], footer hit target, Server only | 49 Link and the [Explorer plan](../../plans/component-explorer.md#structure). Open Gallery detail from the footer at wide and phone widths. | One pointer target and footer hit testing are browser integration assertions. |
| [collection.rs], long, empty and insert | 60 Virtual List, 92 Empty. Keep Row 50 selected after scrolling and after insertion. Select Row 51. Explain an empty list. | Rendered row count and selected-row attributes complement the visible selection. |
| [interrupt.rs], interrupted task cases | 79 Dialog, 51 Live Region and 86 Progress. Stop or finish the task once and return to the draft. | Focus return, draft identity and status reporting have separate assertions. No numbered record names the complete task workflow. |
| [message.rs], retry, remove and held retry | 77 Attachment, 82 Message and 83 Message Scroller. Retry succeeds once. Removal clears the attachment. A pending retry cannot restore a removed attachment. | Draft value remains editable across view replacement. Draft identity checks distinguish replacement from a local patch. Held reply gating belongs to integration. |
| [order.rs], order validation | 31 Number Input and 35 Form. Reject bad quantities, preserve both draft values, and accept a corrected order once. | Request count in Server delivery and stable field identity are integration evidence. |
| [settings.rs], product updates and translated settings | 10 Switch and 26 Settings. Change selection and accepted count. Reset restores defaults. Locked settings reject changes. 01 covers translated labels. | The repeated setting workflow overlaps desktop components and catalog return. Stable identity, disabled attributes and Server dispatch counts are complementary. |
| [visuals.rs], next, descriptions and recovery | 101 Carousel and 104 Image. Move through images, read the current description and recover from an unavailable image. | Browser load and decode state, image metadata and capture are separate checks. |
| [workspace.rs], return, overflow and narrow | 69 Tabs and 22 Popup Menu. Return to the saved notes, select an overflow tab once and keep the current selection when the narrow layout moves it into overflow. | Retained draft identity and narrow layout are complementary checks. |

## Simulated desktop navigation cases

These cases exercise pointer and keyboard input in Local and in-process Server modes.
Each mode registers six Rating cases and three Pagination cases.

| Source | Numbered story | Observations and related evidence |
| --- | --- | --- |
| [Rating navigation] | 12 Rating | Select star five with the pointer. Check locked focus and the unchanged locked rating. Move focus right. Check Enter with the fifth star selected and with four stars selected. |
| [Pagination navigation] | 14 Pagination | Click Next for page two. Check locked focus. Use Enter on Next for page three. |
| [Image scenarios] | 104 Image | Read each image description, recover from failure, and keep the preview state and search when returning from detail. See the [Image migration record](image.md). |

[Image scenarios]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/image/spec.rs
[Rating navigation]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/rating/navigation/mod.rs
[Pagination navigation]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/pagination/navigation/mod.rs

## Simulated desktop Tree cases

The [Tree scenarios] check file selection, folder disclosure, menu navigation, command results, and return to the gallery.
Each mode runs 63 cases. The [Tree migration record](tree.md) maps the cases to the original checks.

[Tree scenarios]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/tree/spec.rs

## Simulated desktop Calendar cases

The [Calendar scenarios] check date selection and rejection, month movement, picker focus, independent examples, reset and Back.
Each mode runs 57 cases. The [Calendar migration record](calendar.md) maps the cases to the original checks.

[Calendar scenarios]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/calendar/spec.rs

## Simulated desktop detail cases

Each scenario runs at 1320 and 640 pixels in both Local and in-process Server modes.

| Source | Numbered story | Observations and related evidence |
| --- | --- | --- |
| [Button detail scenarios] | 02 Button | Check rejected Enter and pointer input, one accepted Save, the rejected repeat, completion and the accepted count. See the [Button detail migration](button-detail.md). |
| [EditorDiff detail scenarios] | 34 EditorDiff | Check both headings and source rows. Show and hide line numbers. Scroll down and back with fixed headings and aligned rows. See the [EditorDiff migration](editor-diff.md). |

[Button detail scenarios]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/button/spec.rs
[EditorDiff detail scenarios]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/editor_diff/spec.rs

## Simulated desktop Button variants and Collection Viewports

The [Button variant scenarios] run 32 cases in each mode for 02 Button and 03 Button Group.
They check named actions, focus, option combinations, progress, group selection and size choices.
The [Button variant migration](button-variants.md) maps these observations to the original tests.

The [Collection Viewports scenarios] run 12 cases in each mode for 59 List, 60 VirtualList, 68 DataTable, 70 Tree and 92 Empty.
The [Collection migration](collection-viewports.md) covers batch loading, row restoration, search and file commands.

[Button variant scenarios]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/button/variants/desktop.rs
[Collection Viewports scenarios]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/workflows/collection_viewports/desktop.rs

## Simulated desktop NumberInput cases

| Source | Numbered story | Observations and related evidence |
| --- | --- | --- |
| [NumberInput scenarios] | 31 Number Input | Forty-nine named cases run per mode. Check signed edits, disabled targets, suffix help, range, decimal format, custom steps, and preview quantity. See the [NumberInput migration](number-input.md). |

[NumberInput scenarios]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/number_input/spec.rs

## Simulated desktop Date Picker cases

| Source | Numbered story | Observations and related evidence |
| --- | --- | --- |
| [Date Picker scenarios] | 38 Date Picker, with 37 Calendar and 39 TimeField examples | Sixty-two cases run per mode. Check partial ranges, presets, disabled days, time changes, birthday limits, sizes and navigation. See the [migration record](date-picker.md). |

[Date Picker scenarios]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/date_picker/spec.rs

## Simulated desktop Popover cases

The [Popover scenarios] check default opening, form drafts, list selection, context dismissal and asynchronous menus.
They also check focus restoration at two widths and for all eight anchors.
Each mode runs 76 scenarios. The [Popover migration record](popover.md) maps them to the original checks.

[Popover scenarios]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/popover/spec.rs

## Simulated desktop Sidebar cases

The [Sidebar scenarios] check route selection and retention, layout options, disclosure, notifications and project creation.
Each mode runs 77 scenarios. The [Sidebar migration record](sidebar.md) maps them to the original checks.

[Sidebar scenarios]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/sidebar/spec.rs

## Simulated desktop Dialog cases

The [Dialog scenarios] check nested dismissal, draft retention, focus, restart choices, scrolling, table selection, clipboard text and action reach.
Each mode runs 47 scenarios. The [Dialog migration record](dialog.md) maps them to the original checks.

[Dialog scenarios]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/dialog/spec.rs

## Simulated desktop Input cases

The [Input scenarios] check text editing, independent drafts, masking, composed actions, context commands, suggestions, and size changes.
Each mode runs 84 cases. The [Input migration record](input.md#desktop-behavior-and-rendering) maps them to the original checks.

[Input scenarios]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/input/desktop.rs

## Simulated desktop DataTable cases

The [DataTable scenarios] check file identity, stock selection, navigation, table settings, loading, and export.
Local and in-process Server each run 78 cases.
The [DataTable migration record](datatable.md#assertion-map) maps them to the original checks.

[DataTable scenarios]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/datatable/desktop.rs

## Additional simulated desktop control cases

The [headless suite root](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/mod.rs) registers these cases in both delivery modes.

| Source | Numbered story | Cases per mode | Observations and migration |
| --- | --- | ---: | --- |
| [Avatar registration] | 99 Avatar and 119 Avatar Group | 13 | Check portrait removal and recovery, initials, group overflow, sizes and Back. [Avatar](avatar.md) |
| [Badge registration] | 100 Badge | 18 | Check count changes, status styles, Pinned text and the accessible label. [Badge](badge.md) |
| [Checkbox registration] | 07 Checkbox | 47 | Check individual and group selection, disabled input, linked text, resizing and reset. [Checkbox](checkbox.md) |
| [GridLayout] | 56 Grid Layout | 3 | Reject an occupied drop, move Activity to an available cell and stack the cards with Enter. [Grid Layout](grid-layout.md) |
| [Progress registration] | 86 Progress | 20 | Read line and circle values. Check independent examples, size choices and reset. [Progress](progress-control.md) |
| [Radio registration] | 08 Radio and 09 Radio Group | 30 | Check single selection, disabled choices, sizes, and independent examples. [Radio](radio.md) |
| [Slider registration] | 11 Slider | 53 | Check pointer and key changes, locked controls, ranges, colors, and reset. [Slider](slider.md) |
| [Stepper registration] | 13 Stepper | 29 | Check step changes, limits, axes, sizes and reset. [Stepper](stepper.md) |
| [Switch registration] | 10 Switch | 31 | Check pointer and keyboard changes, locked controls, sizes, and reset. [Switch](switch.md) |
| [Tabs registration] | 69 Tabs | 121 | Check activation, disabled states, navigation, overflow, sizing, reorder and reset. [Tabs](tabs.md) |
| [Toggle registration] | 05 Toggle and 06 Toggle Group | 39 | Check single and multiple choices, pressed states, keyboard input, size and reset. [Toggle](toggle.md) |

[Avatar registration]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/avatar/desktop.rs
[Badge registration]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/badge/desktop.rs
[Checkbox registration]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/checkbox/desktop.rs
[Progress registration]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/progress/desktop.rs
[Radio registration]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/radio/desktop.rs
[Slider registration]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/slider/desktop.rs
[Stepper registration]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/stepper/desktop.rs
[Switch registration]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/switch/desktop.rs
[Tabs registration]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/tabs/desktop.rs
[Toggle registration]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/toggle/desktop.rs

## Shared desktop control cases

The [shared control target] uses one specification per row.
Seven specifications register 57 Local cases and 57 signed Server desktop cases.
The linked source lists the complete case names. Keep the registered outcomes while migrating overlapping desktop checks.

| Source | Numbered story | Cases per mode | Observations and related evidence |
| --- | --- | ---: | --- |
| [Alert] | 75 Alert | 14 | Dismiss once, reject a repeated dismissal, preserve other banners, restore a banner, keep notice text, read severities and compare sizes. Readable labels and native size checks are distinct. |
| [Keyboard Hint] | 18 Kbd | 9 | Preserve punctuation, Escape, modifier names, literal labels and outline hints. The preview shows three distinct shortcuts. Hint text does not establish that a shortcut executes. |
| [Pagination] | 14 Pagination | 4 | Update the large result set once, keep disabled Page Four, return to the preceding page, and advance the compact example. |
| [Rating] | 12 Rating | 5 | Reflect the new rating in green, reject changing the locked rating, lower a rating, change green independently, and keep values when stars resize. |
| [Select] | 15 Select | 15 | Search, confirm, reopen to read selection, reject locked activation, clear, preserve groups, compare width, keep title and summary, read empty state, select region, resize and reset. See the [Select review](../desktop-select-review/check.md) for individual cases and open product gaps. |
| [Tag] | 106 Tag | 8 | Read the same labels across variants, preserve the custom label, check shape and color examples, and keep Danger across sizes. Text and appearance are separate observations. |
| [Tooltip] | 91 Tooltip | 2 | Removing the button offers Restore. Restoring the button brings back Remove Me. Hover delay, placement and spoken description need separate evidence. |

[browser.rs]: https://github.com/ewe-studios/ewe_platform/blob/022780686b241153899a5f71a363d1979d9065d8/backends/foundation_ui/examples/component_explorer/tests/acceptance/browser/language/mod.rs
[android.rs]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/android.rs
[LanguageUITests.swift]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/ios/LanguageUITests.swift
[desktop.rs]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/desktop.rs
[desktop components]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/desktop/components.rs
[desktop forms]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/desktop/forms.rs
[desktop overlap]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/desktop/overlap.rs
[desktop runner]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/desktop/runner.rs
[desktop review]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/desktop/review.rs
[browser overlap]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/overlap.rs
[browser Local overlap]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/local_overlap.rs
[native overlap tests]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/native_server_overlap.rs
[native overlap fixture]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/fixtures/native_server_overlap.rs
[local overlap preparation]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/fixtures/prepare_local_overlap.py
[browser focus fixture]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/focus_fixture.rs
[catalog.rs]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/catalog.rs
[collection.rs]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/collection.rs
[interrupt.rs]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/interrupt.rs
[message.rs]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/message.rs
[order.rs]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/order.rs
[settings.rs]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/settings.rs
[visuals.rs]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/visuals.rs
[workspace.rs]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/workspace.rs
[Alert]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/alert/spec.rs
[Keyboard Hint]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/kbd/spec.rs
[Pagination]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/pagination/spec.rs
[Rating]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/rating/spec.rs
[Select]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/select/spec.rs
[GridLayout]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/grid_layout/spec.rs
[Tag]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/tag/spec.rs
[Tooltip]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/tooltip/spec.rs

## Simulated desktop Chart cases

Guide, summary, visit and annual report actions appear in the [Chart scenarios].
The seven chart family stories, numbered 110 to 116, link from [story 102](../../stories/102-chart/STORY.md).
Local and in-process Server modes each run 185 cases from the [desktop Chart registration].
To trace the original assertions, use the [Chart interaction record](chart-interactions.md).

[Chart scenarios]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/chart/spec.rs
[desktop Chart registration]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/chart/desktop.rs

## Sample and workflow cases

Each shared case opens a fresh fixture. Each case runs in Local and in-process Server mode.

| Source | Cases per mode | Fixture and observations |
| --- | --- | --- |
| [Clipboard and Message samples](message-samples.md) | 8 | Simulated desktop. Clipboard copy and confirmation, the edited reply draft, and the sample response chunks. [Clipboard registration], [Message registration] and [Message Scroller registration]. |
| [Gallery detail](gallery-detail.md) | 12 | Simulated desktop. Catalog and detail queries, visible entries, selection, focus and return after resize. [Gallery detail registration]. |
| [Owned frame outcomes](owned-outcomes.md) | 71 | Action frames. Named nodes, text, labels and enabled state across 28 panels, nine Stories, categories and Share. [Owned outcome registration]. |
| [Detail Share](owned-outcomes.md#action-and-renderer-evidence) | 4 | Simulated desktop. Keyboard dismissal and opener focus after Cancel, Close and Escape. Check the access value after reopening. [Owned outcome registration]. |

[Clipboard registration]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/clipboard/desktop.rs
[Message registration]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/message/desktop.rs
[Message Scroller registration]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/message_scroller/desktop.rs
[Gallery detail registration]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/workflows/gallery_detail/desktop.rs
[Owned outcome registration]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/workflows/owned_outcomes/desktop.rs

## Simulated desktop sample routes and Settings and Forms

| Source | Cases per mode | Observations |
| --- | --- | --- |
| [Sample route registrations] | 230 | Check control and Story outcomes, focus, language, selection, assets and return. [Migration record](sample-routes.md) |
| [Settings and Forms registrations] | 70 | Check drafts, search, pressed keys, setting changes, validation, receipts and categories. [Migration record](settings-forms.md) |

Each case starts a fresh Local or in-process Server fixture.

[Sample route registrations]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/workflows/sample_routes/desktop.rs
[Settings and Forms registrations]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/workflows/settings_forms/desktop.rs
