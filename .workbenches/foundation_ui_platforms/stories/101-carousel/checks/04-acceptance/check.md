# Carousel gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/carousel_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/12-carousel.jpg)
- [View 2](../../../../design/explorer-review/reference/light/12-carousel-page2.jpg)

Use the [measured visual comparison](visuals.md) for every section.
Run the 55 gallery examples and the extra bounded navigation check in both simulated modes.
The gallery file has 41 standalone scenarios and 14 example rows across three outlines.
Use a fresh fixture for each Rust test. Record the first mismatch and its actual value.
The two drag cases test gallery requirements. The still images cannot prove drag behavior.

## Named controls

Kit names the six carousel roots in source order.
The driver measures each root as the slide viewport. It uses these child names for observations.

- Append `-title`, `-description`, `-previous` and `-next` to each root name.
- Append `-icon` to an arrow button name. Read the image source from the corresponding Kit chevron file.
- Append `-slide-N` to the root for card number N. Append `-label` to the card for its numeral.
- Use `carousel-horizontal-page-N` for each Basic page and `carousel-controlled-report` for the selected slide.
- Use Kit names `story-size`, `controlled-first` and `controlled-last`.

Use the menu names `carousel-size-xsmall`, `carousel-size-small`, `carousel-size-medium` and `carousel-size-large`.
Measure the outer box with the root name and the `-frame` suffix.

## Rust correspondence

Run `desktop_headless` with the `carousel` filter.
Each mode registers 55 independent gallery examples and one extra bounded navigation test.
Each test opens a new desktop. The four size tests each set the starting positions and size before the specified transition.
Read the scenarios in `tests/acceptance/controls/carousel/spec.rs` and the shared steps in `dsl.rs`.
The `desktop.rs` module registers each case. The driver in `infra/drivers/desktop.rs` opens the gallery and sends pointer and keyboard input.

| Example | Test |
| --- | --- |
| 1 | `opening` |
| 2 | `right` |
| 3 | `left` |
| 4 | `third` |
| 5 | `forward` |
| 6 | `back` |
| 7 | `row_next` |
| 8 | `down` |
| 9 | `up` |
| 10 | `wrap_next` |
| 11 | `wrap_previous` |
| 12 | `last` |
| 13 | `first` |
| 14 | `row_end` |
| 15 | `row_back` |
| 16 | `ignore_right` |
| 17 | `ignore_down` |
| 18 | `home` |
| 19 | `end` |
| 20 | `page_one` |
| 21 | `page_two` |
| 22 | `controlled_right` |
| 23 | `controlled_previous` |
| 24 | `long_drag` |
| 25 | `short_drag` |
| 26 | `copy` |
| 27 | `previous_arrow` |
| 28 | `size_xsmall` |
| 29 | `size_small` |
| 30 | `size_large` |
| 31 | `size_medium` |
| 32 | `independent_vertical` |
| 33 | `vertical_upper_bound` |
| 34 | `vertical_lower_bound` |
| 35 | `vertical_home` |
| 36 | `vertical_up_from_end` |
| 37 | `multiple_end` |
| 38 | `multiple_right_bound` |
| 39 | `multiple_left` |
| 40 | `pointer_then_left` |
| 41 | `space_on_next` |
| 42 | `repeat_page` |
| 43 | `hover_forward` |
| 44 | `cross_axis` |
| 45 | `pass_scroll` |
| 46 | `keep_scroll` |
| 47 | `cancel_scroll` |
| 48 | `wheel_pair` |
| 49 | `drag_below_threshold` |
| 50 | `drag_wrap_previous` |
| 51 | `drag_wrap_next` |
| 52 | `repeat_last` |
| 53 | `controlled_drag` |
| 54 | `reduced_motion` |
| 55 | `reopen_large` |

Run `bounded` to check both disabled directions and the return trip.
Run the signed session check in `tests/integration/server_sessions/carousel.rs` for the application report.
Use the sample route checks for the three chart images, multiple items, looping, reset and return focus.

## Check Vertical in Kit

Use the pinned macOS preview at Medium size and default text scale. Check the active window before each input and capture.
Use a new run if focus changes unexpectedly. Record which inputs the run proves.

1. Open Carousel. Scroll beside the cards to show the complete Vertical surface and a gap on each side.
2. Capture 1 above 2. Derive both control centers from the viewport and screenshot scale.
3. Hover over each projected arrow center. Click the Next center. Check that neither arrow appears and the cards stay in place.
4. Click card 1 without dragging. Check that the viewport has no keyboard focus ring.
5. Press Down, Right and Up in order. Capture the settled result after each input.
6. Expect 2 above 3 after Down and Right. Expect 1 above 2 after Up.
7. Use Tab or Shift-Tab to reach the viewport ring. Repeat Down and Up with the ring visible.

The pointer check tests the arrow’s hit area. The card click tests focus for keyboard navigation.
Use [archive geometry](visuals.md#vertical-archive-geometry) to locate the buttons and [source](../../research/01-source.md#vertical-clipping) to explain the clip.


### Recorded macOS observations

The live capture is 1456 × 1762 pixels for a 728 × 881-point window.
The baseline shows 1 above 2. Hover over each projected center leaves both arrows hidden.
A click on card 1 leaves the viewport without a keyboard ring. Down then shows 2 above 3.
Right leaves 2 above 3 in a separate guarded run.
The live input guard stops when preview focus changes.

The [headless Kit check](../../../../checks/kit-headless/check.md) covers the remaining inputs without a desktop window.
The viewport starts at 372 and 1,424.5 points. It measures 256 by 192 points.
A click at 500 and 1,648.5 points leaves card 1 selected and the projected Next area unchanged.
Tab moves focus to Vertical. The border changes in 14,352 sampled pixels.
Down selects card 2. Right keeps card 2 selected. Up returns to card 1.

Find the local captures under `.artefacts/kit-spec-review/carousel-proof/` from the worktree root.

| Capture | Observation |
| --- | --- |
| `vertical-locate.png` | The baseline shows 1 above 2. |
| `vertical-hover-previous.png` | Hover at the projected Previous center leaves both arrows hidden. |
| `vertical-hover-next.png` | Hover at the projected Next center leaves both arrows hidden. |
| `vertical-click.png` | The viewport has no keyboard ring after a click on card 1. |
| `vertical-down.png` | Down changes the visible cards to 2 above 3. |
| `vertical-right.png` | Right leaves 2 above 3. |
