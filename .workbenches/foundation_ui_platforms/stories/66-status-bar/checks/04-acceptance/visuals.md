# StatusBar visual checks

Use the [original light image](../../../../design/explorer-review/reference/light/71-statusbar.jpg).
The image measures 1141 × 1399 pixels. All image coordinates below are approximate.
Measure from the top left. Each box gives left, top, width and height in pixels.
The navigation divider sits at x 254. The white content area starts at x 255.
The bold black StatusBar title starts near (271, 61). Its muted description starts near (271, 100).
The divider runs across the content at y 135.
Match the [four exact descriptions](../../features/03-story.md#scenarios) including punctuation.

## Source dimensions and rules

The [story](../../research/01-source.md) caps each example at 760 logical pixels and centers it.
The outer stack and Alignment stack use gap_6. The bar uses px_2, py_1 and gap_2.
Each region clips overflow, centers items vertically and uses gap_2.
The flexible middle fills the space between pinned groups. Its center can differ from the bar midpoint.
The bar uses text_xs, muted_foreground, status_bar fill and a one-pixel status_bar_border on top.
The Editor separators use h_3. Icon and count pairs use gap_1. The pairs use gap_2 between them.
Connected uses gap_1. The ring and Syncing… use gap_2. Buttons use ghost and xsmall.
Check and status icons use xsmall. The source sets CircleCheck to green and Info to blue.

## Shared image measurements

Each section uses a regular gray heading near 16 pixels and a gray description near 12 pixels.
Both start at x 271. White frames have thin pale gray rounded outlines.
Bars start at x 318, about 47 pixels inside each frame. They span 760 pixels of the 854-pixel frame.
Allow about 17 pixels above and below the group. Each pale gray strip has a fine gray top line.
Each strip uses regular text near 12 pixels. Static labels look gray. Commands look nearly black.
Check vertical centering, about eight pixels of horizontal inset and no clipping at this size.
Reject a full-frame strip, shifted groups, wrapping, overlap, extra buttons, missing labels or repeated rows.
At narrow widths check region clipping. Do not allow content to paint across a neighboring region.

## Editor

[Light Editor](../../../../design/explorer-review/reference/light/71-statusbar.jpg) has heading and description tops near 156 and 179.
The frame measures (271, 203, 854, 63). The strip measures (318, 220, 760, 29).
At y 235 read Github and main near x 330 and 346. A vertical line at x 385 separates the counts.
Green CircleCheck precedes 0 near x 394 and 410. Blue Info precedes 2 near x 426 and 442.
Leave the middle empty. Read Ln 12, Col 34 at x 888, a line at 974, UTF-8 at 987 and Rust at 1040.
Both lines measure about 12 pixels high. Reject swapped counts, extra center text or a missing line.
Hover main for Git branch. Hover the position for Go to Line/Column.
Check all four [command results](../../features/03-story.md#scenarios) separately. Counts stay passive.

## Application

[Light Application](../../../../design/explorer-review/reference/light/71-statusbar.jpg) has heading and description tops near 318 and 341.
The frame measures (271, 365, 854, 63). The strip measures (318, 382, 760, 29).
At y 397 a plain Check near x 328 precedes Connected at 342.
The 16-pixel ring near x 626 has a dark partial arc and a pale track. Its source value stays at 45 percent.
Syncing… starts near x 650. Reject centering this pair on the entire strip.
All changes saved starts near x 928. Bell at 1043 precedes 3 at 1058.
Only the Bell group acts. Hover and click each show 3 notifications in their respective surfaces.
Reject a missing save message, extra separators or a count change.

## Alignment

[Light Alignment](../../../../design/explorer-review/reference/light/71-statusbar.jpg) has heading and description tops near 480 and 503.
The frame measures (271, 527, 854, 270). Each strip measures about 760 × 28 pixels.
Leave 24 pixels between strips. Use the shared typography and colors without icons, separators or commands.

| Top | Start at x 326 | Middle | End near x 1070 |
| --- | --- | --- | --- |
| 544 | Center only → start-aligned | empty | empty |
| 596 | Left | empty | Center → end (only left) |
| 648 | Center → start (only right) | empty | Right |
| 700 | Left | Center → centered (left + right) at x 605 | Right |
| 752 | Left | empty | Right |

Reject a sixth row, equal spacing of all three labels, a centered first caption or any fifth caption.
Check the fourth caption against the remaining space between Left and Right.

## Evidence limits

The image shows idle light mode only. It cannot verify dark colors, hover, click, clipping under stress or callback counts.
Inspect actual glyph shapes, arc sweep, exact paint colors, font metrics, frame corners and separators manually.
Check for unnamed extra items and unexpected notifications manually. Named bounds cannot prove complete painted content.

## Measure the painted progress arc

The [light image](../../../../design/explorer-review/reference/light/71-statusbar.jpg) shows inclusive frame rows 203–265, 365–427 and 527–796.
The ring occupies columns 626–641 and rows 389–404. Its center lies at (634, 397).
The Syncing… label starts at x 650, eight pixels after the ring. Both share the same vertical center.
The dark arc begins at the top, crosses the right side and stops just before the bottom.
The left track stays pale. The center shows the strip fill.

[Kit drawing code](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/progress/progress_circle.rs#L90-L121) uses 15 percent of the width for this stroke.
At width 16 this gives 2.4 logical pixels. The track uses 20 percent opacity.
The source value 45 gives a clockwise sweep of 162 degrees. These numbers come from the source.

1. Open StatusBar in English with the light theme. Use a 1141 × 1399 viewport at unit scale.
2. Wait for motion to stop. Save the full viewport without scaling or cropping.
3. Run these commands from this directory with Python 3 and ImageMagick installed.
4. Replace CAPTURE.png with the saved image. Repeat for local and in-process server delivery.

```sh
python3 -B check-ring.py ../../../../design/explorer-review/reference/light/71-statusbar.jpg
python3 -B check-ring.py CAPTURE.png
```

The desktop driver cannot read painted arc paths. The image check samples 20 sector midpoints at radius 6.8 pixels.
Expect nine dark samples followed by eleven pale samples and a hollow center.
Test thresholds on the 0–255 gray scale are 0–120 for ink, 150–230 for track and at least 235 for center.
These ranges allow image compression. They do not define theme colors.
Magnify the crop and compare both ends with Kit. Reject gaps between samples, rotation, reversed sweep or a filled center.
Check the adjacent label for the single ellipsis and verify the count stays at 3.
Record the capture path, mode, sample result and visual differences. A value of 45 alone cannot pass this check.
