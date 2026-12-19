# Toggle gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toggle_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/80-toggle.jpg)

Run each case with a fresh Local fixture and a fresh in-process Server fixture.
Compare [section measurements](visuals.md) in both modes. Record each difference and the first failed action.
Use the desktop_headless tests under acceptance/controls/toggle and integration/panels/toggle_simulated_desktop.rs.

| Scenario numbers in file order | Desktop cases |
| --- | --- |
| 1, 10, 11 | kit_page |
| 2, 3 | clear_preview, press_star |
| 4, 5 | click_italic, clear_bold |
| 6, 7 | replace_week, click_current_week |
| 8, 9 | choose_comfortable, replace_comfortable |
| 12, 13, 14 | click_bold, click_code, clear_code |
| 15, 16 | ghost_bell, outline_inbox |
| 17, 18 | first_density, clear_density |
| 15 through 18 together | preserve_variant_paint |

The driver expects toggle-size and toggle-{default,variants,group,single} frames with -heading and -description siblings.
It expects -icon children and toggle-ghost-label and toggle-outline-label for the variant captions.
These test names identify observation points. The product still needs verification.
