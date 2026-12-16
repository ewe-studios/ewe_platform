# Carousel gallery review

[Acceptance scenarios](gallery.feature) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/carousel_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/12-carousel.jpg)
- [View 2](../../../../design/explorer-review/reference/light/12-carousel-page2.jpg)

Use the [measured visual comparison](visuals.md) for every section.
Run the 27 gallery cases and the extra bounded navigation case in both simulated modes.
Use a fresh fixture for each case. Record the first mismatch and its actual value.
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
