# Combobox gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/18-combobox.jpg)
- [View 2](../../../../design/explorer-review/reference/light/18-combobox-page2.jpg)

[Measured layout and manual checks](visuals.md) · [Footer states and source check](visuals.md#footer-review)

## Desktop check on 21 December 2026

The `desktop_headless` target registers the ordinary `tests/desktop_headless/combobox` module.
The scenarios use choice names. The driver finds the visible row, sends the input and records the result.
Each Then step checks the saved result. It cannot issue an action or ask the host for a new measurement.
On macOS, all 52 tests passed in Local mode. All 52 also passed in the in-process Server mode.
The original 30 tests cover 34 examples per mode. The other 22 tests cover the additional rows below.

Each test starts from the Settings list and clicks the visible Combobox card.
The fixture checks the frame edges against the Kit images at 1141 × 1399.
It measures 14 frames at 854 × 66, centered triggers at 280 × 32 and the Values frame at 854 × 162.
The first frame starts at (271, 203). The first trigger starts at (558, 220).
After a 1,233-pixel wheel scroll, the header stays fixed in both modes.
The seven lower frames start at y 226, 383, 540, 697, 854, 1011 and 1168.
The six lower triggers start 17 pixels below their frame edges.
Kit leaves 16 pixels after its sidebar. The Explorer scroll area starts at x 256, 15 pixels before the frame.
[Issue 2817](https://github.com/ewe-studios/ewe_platform/issues/2817) tracks that shared difference.

The search `a` showed Broccoli before the correction. The corrected results keep Carrots and Spinach in Vegetables.
At the two-choice limit, React and Angular stay checked after a third click. All eight other choices remain disabled.
The popup starts two pixels above the trigger bottom. It reaches a six-pixel gap in 150 milliseconds.
Reduced motion shows the final position immediately. The tests also check opacity and shadow.

Four preview workflow tests passed. They search for `bro` and try the unavailable Broccoli option in both modes.
One preview layout test passed. It checks both modes in the same registration.
One signed session test passed separately. It chooses SvelteKit and Tea and checks both independent reports.
The test uses a signed session in the integration target. A separate deployed service and a manual window comparison remain unverified.

## Case mapping

The 34 examples map to 30 Rust tests in each mode.
Keep the same window for each sequence within `read_universities`, `release_slot` and `remove_count`.
Each Count row starts with the previous result after the initial six choices. The heading scenario uses two fresh windows per mode.
`page_description` checks the Kit sentence and its position between the page title and Default.
`headings` checks the page title and all 15 sections without reading the page description.
Use the prefixes `combobox::desktop::desktop_local::` and `combobox::desktop::desktop_in_process_server::`.

| Gallery scenario | Desktop test |
| --- | --- |
| Open Combobox | `open_combobox` |
| Open the framework list | `open_frameworks` |
| Search for sVeLtE | `mixed_case_search` |
| Press Enter | `confirm_match` |
| Add Remix | `add_remix` |
| Open Groups | `open_groups` |
| Choose Tea | `choose_tea` |
| Choose unavailable Bananas | `reject_bananas` |
| Choose Healthcare | `choose_healthcare` |
| Reopen Check icon | `custom_mark` |
| Select Harvard University again | `read_universities` |
| Read the university choices after confirmation | `read_universities` |
| Choose Remix from the custom trigger | `custom_trigger` |
| Remove the first badge | `remove_badge` |
| Try to add a third | `reject_third` |
| Remove one choice at the limit | `release_slot` |
| Fill the place that Angular occupied | `release_slot` |
| Try to clear Next.js | `pinned_choices` |
| Inspect the featured option | `featured` |
| Inspect the selected featured option | `selected_featured` |
| Read Overflow | `read_overflow` |
| Remove Astro from Count at 6 | `remove_count` |
| Remove Django from Count at 5 | `remove_count` |
| Remove VueJS from Count at 4 | `remove_count` |
| Remove Angular from Count at 3 | `remove_count` |
| Compare the visible headings and descriptions | `page_description`, `headings` |
| Read the initial group selection | `initial_groups` |
| Try to choose Coffee | `reject_coffee` |
| Choose Astro with the keyboard | `keyboard_astro` |
| Search for Northbridge College | `empty_university` |
| Activate New university | `new_university` |
| Compare the badge summaries | `summaries` |
| Dismiss Default with Escape | `escape_keeps_astro` |
| Open Disabled items | `disabled_order` |

## Additional checks

| Example | Test |
| --- | --- |
| Attempt a third selection | `reject_third` |
| Choose from grouped food results | `reject_grouped_broccoli` |
| Add the current search as a university | `create_north_campus` |
| Carry a matching industry icon into the closed field | `education_icon` |
| Highlight a disabled vegetable | `highlight_broccoli` |
| Reject the highlighted vegetable | `return_on_broccoli` |
| Confirm the next available vegetable | `confirm_spinach` |
| Add a new result without choosing it | `create_north_campus` |
| Use the palette trigger | `palette_nuxt` |
| Keep the original choices in the three custom lists / Maximum selections | `maximum_search` |
| Keep the original choices in the three custom lists / Pinned items | `pinned_search` |
| Keep the original choices in the three custom lists / Rich items | `rich_search` |
| Reach the two-choice limit | `maximum_nextjs` |
| Replace one of the two choices | `maximum_nextjs` |
| Separate fixed checks from the chosen name | `reopen_pinned` |
| Reopen the pinned selection | `reopen_pinned` |
| Show the featured row inside the popup | `selected_featured` |
| Remove a badge without opening the menu | `remove_badge` |
| Promote the next hidden selection | `promote_overflow` |
| Update the count independently | `remove_count_angular` |
| Reduced motion shows the final position | `popup_reduced_motion` |
| Slide and fade with a delayed shadow | `popup_motion` |
| Fruits | `fruit_heading` |
| Vegetables | `vegetable_heading` |
| BEVERAGES | `beverage_heading` |
| RoC | `match_broccoli` |
| offee | `match_coffee` |
| a matches heading and child | `child_match_wins` |

## Popup and input checks on 21 December 2026

The upward menu originally overlaps the trigger by six points. Both opening directions now leave six points of space.
Pressing Enter with no match preserves the selection. A later search can select a matching row.
The opening case clicks the visible card. The driver observes the actual section and report order.
The preview checks require a visible field and a reachable disabled row.

The simulated Mac desktop passes 109 cases. Two native popup checks and one signed session also pass.
Strict Clippy and formatting pass. The shared sidebar comparison belongs to issue 2817.
