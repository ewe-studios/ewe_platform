# Avatar gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/avatar_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/06-avatar.jpg)

## Run the gallery cases

Use the [measurements and manual checks](visuals.md) with the [scenarios](../../features/03-story.md#scenarios).

Run the 40 desktop cases and eleven integration cases from the project root.

```sh
cargo test --locked --profile uat -p component_explorer --features desktop-headless-acceptance --test desktop_headless -- avatar::desktop:: avatar_integration:: --test-threads=1
```

- `first_avatar_view_matches_the_reference_column` measures the five frames, headings and Size button at 1141 × 1399 pixels.
- `narrow_avatar_detail_keeps_all_five_examples_inside_the_window` repeats the layout checks at 800, 620 and 390 pixels.
- `narrow_large_avatar_group_scrolls_to_both_ends` checks the first portrait and the ellipsis at 390 pixels.
- `standard_portraits_change_bounds_and_custom_portraits_stay_fixed` opens Size before and after every selection.
  It checks menu alignment, the painted check mark, the accessible selection and both 100-pixel custom portraits.
- `custom_portraits_keep_their_corners_and_border` checks the first frame before any size change.

Run the desktop cases (`backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/avatar/desktop.rs`) in Local and in-process Server modes.
Open a fresh panel for each case. Record each menu choice separately.
Compare the complete detail page. Run preview removal, failed loading, restoration, Back and Reset separately.
Reject preview controls on the detail page. Record manual evidence before reporting visual agreement.

## First view evidence

Run `initial_portraits_have_the_original_images_without_a_theme_change` in each desktop mode.
This case checks all twelve picture positions in a fresh fixture.
It compares the original file fingerprints and rejects recorded text fallbacks.
The group integration check compares the paint order, clipping bounds and all four corners.
The custom portrait integration check compares all four border widths and radii.
The desktop observer checks both painted shadow layers on Custom style. It rejects a shadow on Custom shape.
Review the image pixels and loading fill separately.
Use the [first frame comparison](visuals.md#first-settled-frame) to check those results manually.
Record separate results for Local and signed Server. The in-process Server check does not verify a signed connection.

| Mode | First frame and recording | Twelve picture comparisons | Overlap and clipping | Custom shadow |
| --- | --- | --- | --- | --- |
| Local | [Opening](desktop/local/opening.mp4) | 12 pass | Pass | Two layers |
| Signed Server | [Opening](desktop/server/opening.mp4) | 12 pass | Pass | Two layers |

The [Mac comparison](desktop/results.md) lists one pending narrow menu capture.

## Mac headless results on 20 December 2026

All 20 Local cases, 20 in-process Server cases and 11 integration cases pass. The runner skips no cases.
The five frames start at column 271 and measure 854 pixels wide.
Their top edges are at rows 239, 408, 577, 814 and 1035. Size ends at column 1125.
The Size menu paints one check mark. The accessible selection matches it before and after each choice.
Both custom portraits remain 100 pixels square. Only Custom style paints the two shadow layers.
At 390 pixels, the Large group scrolls from the first portrait to the ellipsis and back.

The preview checks open the Visuals category so the pointer can reach Remove.
The failed image checks select an invalid portrait on purpose. The decoder reports an error for `invalid-portrait.png`.
Jason Lee then shows the initials JL. Reset restores his original picture.
