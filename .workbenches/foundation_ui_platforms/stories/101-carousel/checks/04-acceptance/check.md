# Carousel gallery review

[Acceptance scenarios](gallery.feature) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/carousel_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/12-carousel.jpg)
- [View 2](../../../../design/explorer-review/reference/light/12-carousel-page2.jpg)

Use the [measured visual comparison](visuals.md) for every section.
Run the 31 gallery examples and the extra bounded navigation check in both simulated modes.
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
