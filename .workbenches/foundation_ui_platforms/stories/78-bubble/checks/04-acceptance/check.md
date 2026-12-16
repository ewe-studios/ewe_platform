# Bubble gallery review

[Acceptance scenarios](gallery.feature) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/bubble_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/09-bubble.jpg)
- [View 2](../../../../design/explorer-review/reference/light/09-bubble-page2.jpg)

[Compare measurements for all ten sections](visuals.md).

## Executable acceptance

Run the shared examples (`backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/bubble/spec.rs`) against Local and in-process Server on a Mac.
Run this command at the worktree root.

```sh
cargo test --locked -p component_explorer --features desktop-headless-acceptance --test desktop_headless -- bubble:: expanding_the_review_shows_the_menu_advice collapsing_the_review_keeps_the_opening_line
```

Each mode has 22 Bubble cases and two disclosure workflow cases. A fresh window opens for each case.
The driver (`backends/foundation_ui/examples/component_explorer/tests/infra/simulated_bubble.rs`) reads text, layout, paint, icon sources, focus, tooltips and link requests.
The link check reads the destination request. Check the browser separately on a live host.
The reaction test moves focus directly before Space. Verify the Tab sequence in the live window.
Confirm actual icon strokes, text weight, letter size, corner radii and side margins against both captures.
Check that each tooltip appears and disappears on screen. A name alone cannot establish a visible tooltip.

| Section | Cases |
| --- | --- |
| All sections | headings_and_descriptions |
| Variants | variant_sentences, light_treatments |
| Alignment | incoming_precedes_outgoing |
| Reactions | opposite_reaction_edges, like_by_pointer, like_by_space, like_hint |
| Group | group_pairs |
| Links and buttons | guide_destination, report_has_no_action |
| Collapsible content | expand_review, collapse_review |
| Tooltip | attached_indicators, read_time, leave_read_indicator |
| Popover | attached_indicators, error_hint, open_failure, escape_failure, outside_failure |
| Rich content | rich_content |
| Custom style | custom_style |

## Current difference

The existing Explorer shows one reply with Like and Reset. Kit shows ten sections.
The Kit example has no reaction toggle. Only Show more and Show less change the review text.
The original Kit images and the source agree on the reaction counts. Both images show resting states.
Keep the product check open until each mode shows the required results.
