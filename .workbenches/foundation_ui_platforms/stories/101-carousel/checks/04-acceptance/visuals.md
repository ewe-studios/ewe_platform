# Carousel visual comparison

Use the two local Kit captures below. Each image measures 1141 × 1399 pixels.
Coordinates start at the upper left. Each box lists left, top, width and height.
Measurements are approximate to one pixel. Compare relative positions when the window size changes.

## Common frame

**Measured in the light captures.** The rail ends at x 254. The content runs from x 271 to 1125.
The fixed title starts near (271, 60). The description starts near (271, 100). The divider sits at y 135.
The first capture shows “Size: Medium” at (1020, 152, 105, 24). The bottom bar starts at y 1370.
The white panels have thin light gray outlines and rounded corners. Numerals are nearly black.
Buttons have white fills and light outlines. Disabled buttons use pale gray marks.

**Source rules for every section.** See [the story](../../research/01-source.md) and
[the control](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/carousel/carousel.rs).
Use the [exact heading and description pairs](../../features/03-story.md#scenarios) in order. The page title is “Carousel”.
Each medium-weight heading sits above muted extra-small copy. The gap is 0.25 root font units.
The outlined group clips horizontal overflow. Center the track inside the group. Clip neighboring cards to the viewport.
Each card has a one-pixel theme border, extra-large corner radius and theme background.
Center the semibold foreground numeral on both axes. Use 1.5 root font units of padding.
The horizontal maximum width is 24 root font units. Single horizontal cards are square with 2.25-unit text.
Place outlined round controls one root font unit outside the viewport, centered on the cross axis.
Dim only unavailable directions. The size menu offers XSmall, Small, Medium and Large.
It changes arrows, custom buttons and page buttons. Keep each position when the size changes.

## 1. [Basic](../../../../design/explorer-review/reference/light/12-carousel.jpg)

- Measured heading y 196, description y 218, group (271, 243, 854, 466), card (506, 260, 384, 384).
- The 32-pixel circles center at (474, 452) and (922, 452). The numeral 1 centers at (698, 452).
- The page row starts at (642, 660). Three 32-pixel squares have eight-pixel gaps and labels 1, 2, 3.
- Source requires ChevronLeft and ChevronRight. Disable Previous on 1 and Next on 3.
- Fill only the selected page light gray. Reject dots, duplicate selection, extra pages and adjacent slide fragments.

## 2. [Custom controls](../../../../design/explorer-review/reference/light/12-carousel.jpg)

- Measured heading y 753, description y 776, group (271, 800, 854, 418), card (506, 817, 384, 384).
- Back measures about (436, 993, 54, 32). Forward measures about (906, 993, 75, 32).
- Source uses three slides. Show 1 first. Match Basic typography and border. Keep both text pills centered at card mid-height.
- Use “Previous project” and “Next project” as accessible names. Dim Back initially. Reject icons, clipped labels and pagination.

## 3. [Multiple items](../../../../design/explorer-review/reference/light/12-carousel.jpg)

- Measured heading y 1262, description y 1285, group top y 1309. The card tops start at y 1326.
- The three left edges sit near x 506, 635 and 765. The capture cuts off the numerals and controls.
- Source uses five square cards, one third per item, with 0.25-unit left padding and matching negative track margin.
- Use the two-extra-large text style. Expect three equal squares with four-pixel gaps at the reference scale.
- ChevronLeft and ChevronRight flank the row. Show 1–3, then 2–4, then 3–5. Disable Next at 3–5.
- Reject a fourth visible card, unequal widths, a partial final row or a leading gap.

## 4. [Vertical](../../../../design/explorer-review/reference/light/12-carousel-page2.jpg)

- The fixed header hides the heading. The description starts near y 135. The group measures (271, 160, 854, 226).
- Measured cards (570, 177, 256, 88) and (570, 281, 256, 88) have a 16-pixel gap.
- Source caps width at 16 root font units. Height is 12 units. Each item takes half the padded track.
- Use the three-extra-large text style. Show 1 above 2, then 2 above 3. Disable the upper then lower direction.
- Source places ChevronUp above and ChevronDown below. Neither arrow appears in this crop. See the archive geometry below.
- Reject side arrows, horizontal movement, square cards and any third visible numeral.

### Vertical archive geometry

The [1600 × 1200 Kit archive](../../../../design/explorer-review/reference/states/kit-carousel-vertical.png) shows 1 above 2.
Read these pixel intervals from the top left of that image. Each interval excludes its end.

| Area | Horizontal extent | Vertical extent |
| --- | --- | --- |
| Slide viewport | 799–1055 | 436–628 |
| Story surface interior | Across the section | 420–644 |
| Previous button layout box | 911–943 | 388–420 |
| Next button layout box | 911–943 | 644–676 |

The measured border rows are 419 and 644 at x800. The measured card border columns are 799 and 1054 at y470.
The viewport and button bounds follow from those samples and the layout source. Both button boxes touch the clipping edge with zero overlap.
Their inferred centers are (927, 404) and (927, 660). Both centers lie within the displayed page.

From the worktree root, use ImageMagick to check the image and sample the borders.

```sh
frame=.workbenches/foundation_ui_platforms/design/explorer-review/reference/states/kit-carousel-vertical.png
magick identify "$frame"
magick "$frame" -crop 1x280+800+390 +repage -depth 8 txt:-
magick "$frame" -crop 340x1+750+470 +repage -depth 8 txt:-
```

Add the crop origin to the reported coordinates.

## 5. [Looping](../../../../design/explorer-review/reference/light/12-carousel-page2.jpg)

- Measured heading y 430, description y 452, group (271, 477, 854, 418), card (506, 494, 384, 384).
- The numeral 1 centers at (698, 686). The 32-pixel circles center at (474, 686) and (922, 686).
- Source uses four slides. Keep ChevronLeft and ChevronRight active at 1 and 4. Match Basic card styling.
- Reject a blank frame after wrapping, dimmed directions, page buttons and visible duplicate slides.

## 6. [Controlled](../../../../design/explorer-review/reference/light/12-carousel-page2.jpg)

- Measured heading y 939, description y 962, group top y 986. The card starts at (506, 1003) and spans 384 pixels.
- The numeral 2 centers at (698, 1195). Both 32-pixel circles center on y 1195 at x 474 and 922.
- Source uses three slides and Basic card styling. ChevronLeft and ChevronRight start enabled.
- The capture cuts off the lower edge and report. Source places a centered row 0.75 root font units below the carousel.
- Show “Selected slide: 2”, “Go to first” and “Go to last” in order with half-unit gaps.
- Reject a stale report, a zero-based number, swapped commands, extra pagination or a wrapped command row at reference width.

## Evidence limits

Run both modes. Compare each section with its capture and the source separately.
The simulated driver checks named geometry at all four sizes, icon source names, text, selected pages and input results.
Inspect actual glyph paths, paint colors, border thickness, corner radius, font weight, text size and disabled contrast visually.
Inspect rail and header placement, group margins, offscreen clipping, extra unnamed controls and transition frames separately.
Check menu paint in a running view. Use the [Vertical procedure](check.md#check-vertical-in-kit) for clip and input checks.
The captures do not show a dark theme, intermediate actions or the full Multiple items and Controlled groups.

## Button sizes from source

[Kit button styles](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/button/button.rs#L741-L766) use a four-pixel spacing step at the reference scale.
Only Medium appears in the captures. These other values come from the source.

| Size | Arrow square | Back and Forward height | Horizontal padding per side | Page height and minimum width |
| --- | --- | --- | --- | --- |
| XSmall | 20 | 20 | 4 | 20 |
| Small | 24 | 24 | 8 | 24 |
| Medium | 32 | 32 | 10 | 32 |
| Large | 32 | 32 | 12 | 32 |

All values use pixels. Keep the eight-pixel page gaps and 16-pixel arrow offsets.
Large and Medium share a height. Inspect the custom button padding separately.
The Controlled commands keep their default size. The slide dimensions and selected numbers stay fixed.
