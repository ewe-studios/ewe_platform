# Bubble gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/bubble_story.rs)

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

Each mode has 30 Bubble cases and two disclosure workflow cases. A fresh window opens for each case.
The driver (`backends/foundation_ui/examples/component_explorer/tests/infra/simulated_bubble.rs`) reads text, layout, paint, icon sources, focus, tooltips and link requests.
The link check reads the destination request. Check the browser separately on a live host.
Opening Bubble gives Back to components focus. Each Tab case checks the immediate predecessor and the next stop after one key press.
Confirm actual icon strokes, text weight, letter size, corner radii and side margins against both captures.
Check that each tooltip appears and disappears on screen. A name alone cannot establish a visible tooltip.

| Section | Cases |
| --- | --- |
| All sections | headings_and_descriptions, message_column_and_frames |
| Variants | variant_sentences, light_treatments |
| Alignment | incoming_precedes_outgoing |
| Reactions | opposite_reaction_edges, like_by_pointer, tab_keeps_reactions_unchanged, like_by_space, like_hint, leave_like |
| Group | group_pairs |
| Links and buttons | guide_destination, report_has_no_action |
| Collapsible content | expand_review, collapse_review |
| Tooltip | attached_indicators, read_time, leave_read_indicator |
| Popover | attached_indicators, error_hint, leave_error_control, open_failure, escape_failure, outside_failure |
| Rich content | rich_content |
| Custom style | custom_style |

## Keyboard order

Each case starts with a fresh window. Establish its starting focus through the preceding checked steps.
Never assign focus to a stop. Verify each destination immediately. Reject an extra stop, skipped button or focus loss.
Check both counts and the unselected state before and after each Tab. No Tab sends a link request.

| Gallery example | Starting focus | Focus after one Tab | Case |
| --- | --- | --- | --- |
| Focus Like this message | Back to components | Like this message | tab_keeps_reactions_unchanged |
| Focus Open report | Like this message | Open report | tab_reaches_report |
| Focus the collapsed review | Open report | Show more | tab_reaches_disclosure |
| Focus the read indicator | Show more | Circled check | tab_reaches_read_indicator |
| Focus the failure control | Circled check | Show error details | tab_reaches_failure_control |

The Explorer header supplies Back to components. The [Kit story](../../research/01-source.md) supplies the five buttons in reading order.
The pinned [Button](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/button/button.rs#L306-L307) enables a Tab stop by default.
The [Link](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/link.rs#L74-L116) registers a click handler without a Tab stop.
The sparkle is text. Check documentation activation separately with guide_destination.
Use like_by_space for Space after the first stop. Use like_by_pointer for the click.
Check hover and departure separately with like_hint and leave_like, read_time and leave_read_indicator, error_hint and leave_error_control.

## Current difference

The existing Explorer shows one reply with Like and Reset. Kit shows ten sections.
The Kit example has no reaction toggle. Only Show more and Show less change the review text.
The original Kit images and the source agree on the reaction counts. Both images show resting states.
Keep the product check open until each mode shows the required results.

## Evidence boundaries

Use the 1141 × 1399 light window for the frame checks. The scroll case uses the same width and 530 pixels of height.
Start at the failure message. Verify that scrolling moves the paragraph into view and leaves the whole tile visible.
The driver checks the live painted surface and the accessible hint before and after pointer movement.
The host rebuilds the accessibility tree in another window. A transient hint can be absent there.
Record a missing accessible hint separately. Check the exact visible label and dismissal in the original window.

Record these live checks in each mode before closing the review.

- Compare type size, weight, baselines, text insets, line breaks, link underline and all icon strokes.
- Compare pill edges, border colors, fill opacity, shadow and corner curves with the [measurements](visuals.md).
- Check the visible focus ring. Confirm that focus alone sends no activation.
- Check for extra unnamed content, clipped controls and horizontal overflow.
- Follow the documentation link in a browser. Verify that Open report creates no window, extra message or result.
- Confirm the failure overlay has popover semantics. Check its attachment and dismissal on the live host.
- Record the [base action](../../features/01-base.md) and [direction changes](../../features/02-styled-component.md) separately. The Kit gallery has static reactions.
