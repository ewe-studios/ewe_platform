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

## Driver assumptions

Kit names the six carousel roots in source order.
The driver measures each root as the slide viewport. It uses these proposed child names for observations.

- Append `-title`, `-description`, `-previous` and `-next` to each root name.
- Append `-icon` to an arrow button name. Read the image source as the Kit icon name.
- Append `-slide-N` to the root for card number N. Append `-label` to the card for its numeral.
- Use `carousel-horizontal-page-N` for each Basic page and `carousel-controlled-report` for the selected slide.
- Use Kit names `story-size`, `controlled-first` and `controlled-last`.

These child names describe the test adapter. Confirm them against the future implementation.
The current visits and trend example cannot satisfy the six-group contract.

The size case uses proposed menu names `carousel-size-xsmall`, `carousel-size-small`, `carousel-size-medium` and `carousel-size-large`.
Run `size_preserves_positions` in both modes. Check all six sections after each choice.

## Rust correspondence


**Pending local test mapping.** The paths and case names below refer to the local worktree. This documentation update excludes the revised tests.

`backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/carousel/spec.rs` covers 27 individual examples and four size transitions.
`backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/carousel/desktop.rs` registers 29 tests per mode, including the extra `bounded` test.
The current mapping covers 31 of the 55 gallery examples.
The `long_drag` and `short_drag` tests hold the pointer at 65 and 10 percent travel before release.

Run the four outline rows in order inside `size_preserves_positions`. Set the six positions once.
Each row starts with the previous result. Keep the same fixture throughout the sequence.
The driver opens the menu and checks the current mark before each choice.
After each choice, `check_size` verifies all six positions and the new control dimensions.

| Rust loop pass | Starting size | Single choice | Height in pixels |
| --- | --- | --- | --- |
| 1 | Medium | XSmall | 20 |
| 2 | XSmall | Small | 24 |
| 3 | Small | Large | 32 |
| 4 | Large | Medium | 32 |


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
