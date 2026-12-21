# StatusBar gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/status_bar_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/71-statusbar.jpg)

Use the [visual checks](visuals.md) for positions, sizes, negative cases and manual observations.
Compare 19 fresh examples in local and in-process server modes.
The proposed tests use named text bounds, icon file names and a ring value of 45.
They allow two pixels for rounding. This tolerance belongs to the tests.
The existing single bar and toggle controls do not implement the three Kit sections.
The tests await registration and execution. Report missing named observations separately from visual differences.

Run the [painted arc check](visuals.md#measure-the-painted-progress-arc) for each delivery mode after Inspect Syncing….

## Map the 19 examples to the 13 desktop cases

Use the same mapping for local and in-process server delivery.
Start each manual example with a fresh gallery. Check the immediate response and then the next redraw.

| Gallery example | Existing desktop case |
| --- | --- |
| Open StatusBar | `open_status_bar` |
| Hover over main | `read_its_tooltip` branch hint |
| Hover over the line position | `read_its_tooltip` position hint |
| Read its groups | `read_its_groups` initial layout |
| Click Connected | `read_its_groups` connected label |
| Click All changes saved | `read_its_groups` saved label |
| Click Syncing… | `read_its_groups` sync label |
| Click the Info count | `read_its_groups` count 2 |
| Click the CircleCheck count | `read_its_groups` count 0 |
| Hover over the count | `hover_over_the_count` |
| Compare the five rows | `compare_the_five_rows` |
| Compare the visible headings and descriptions | `compare_the_visible_headings_and_descriptions` |
| Click main | `click_main` |
| Click the line position | `click_the_line_position` |
| Inspect Syncing… | `inspect_syncing` |
| Activate UTF-8 | `activate_utf_8` |
| Activate Rust | `activate_rust` |
| Activate the Bell beside 3 | `activate_the_bell_beside_3` |
| Read the alignment captions | `read_the_alignment_captions` |

The desktop cases still share setup across the two Editor hints and across the five passive clicks.
Check each hint and its unchanged label separately. Check each passive value again after redraw.
The existing click loop checks notification absence only. Record the unchanged values manually.
