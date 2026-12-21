# Combobox gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/18-combobox.jpg)
- [View 2](../../../../design/explorer-review/reference/light/18-combobox-page2.jpg)

[Measured layout and manual checks](visuals.md) · [Footer states and source check](visuals.md#footer-review)

Register `acceptance/controls/combobox/mod.rs` in the simulated desktop suite.
Run all 30 tests in Local and in-process Server modes. Compare the rendered results against both images.
Record each mismatch by section and mode. Keep the result pending until all 60 runs and visual checks pass.

The desktop fixture uses a local service. Record external signed Server results separately. These 60 runs cannot verify that connection.

## Case mapping

The 34 examples map to 30 Rust tests in each mode.
Keep the same window for each sequence within `read_universities`, `release_slot` and `remove_count`.
Each Count row starts with the previous result after the initial six choices. The heading scenario uses two fresh windows per mode.
`page_description` checks the Kit sentence and its position between the page title and Default.
`headings` checks the page title and all 15 sections without reading the page description.
Use the prefixes `combobox::desktop_local::` and `combobox::desktop_in_process_server::`.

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
