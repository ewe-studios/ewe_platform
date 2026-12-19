# Breadcrumb visual checks

Use the original [Kit image](../../../../design/explorer-review/reference/light/08-breadcrumb.jpg). It measures 1,141 by 1,399 pixels.
Measure from the top left. The horizontal coordinate is x. The vertical coordinate is y.
Both endpoints count. Text bounds describe visible ink, including descenders. They do not give the font size.
Use the light theme and English for this comparison.

| Section and local reference | Bounds in image pixels | Type, placement and state |
| --- | --- | --- |
| [Page](../../../../design/explorer-review/reference/light/08-breadcrumb.jpg) | Title x 272–404, y 61–78. Description x 272–846, y 99–114. | Bold Breadcrumb above one muted line. Align both with the section headings. |
| [Default](../../../../design/explorer-review/reference/light/08-breadcrumb.jpg) | Heading y 155–167. Description y 179–189. Frame x 271–1124, y 203–259. Text x 590–805, y 226–239. | Center Home, Documents and Projects. Two right chevrons separate the labels. Only Projects uses foreground text. No links or report appear. |
| [Interactive](../../../../design/explorer-review/reference/light/08-breadcrumb.jpg) | Heading y 311–323. Description y 334–346. Frame x 271–1124, y 359–415. Text x 552–843, y 382–394. | Center Home, Documents, Projects and Current. Three right chevrons separate the labels. Only Current uses foreground text. Home has no action. |
| [Initial selection](../../../../design/explorer-review/reference/light/08-breadcrumb.jpg) | The lower frame ends at y 415. No report occupies a second line. | No Reset button, Report label, status line or button frames appear. |

Each rounded frame measures 854 by 57 image pixels. The horizontal center is x 697.5.
The heading rows and frame tops repeat at 156-pixel intervals.
The Default path spans 216 pixels, about 25% of the frame. The Interactive path spans 292 pixels, about 34%.
Default has 319 pixels of empty space on each side. Interactive has 281 pixels on each side.
The Default chevron ink starts at x 639 and 739. Interactive chevron ink starts at x 601, 701 and 780.
The image shows the initial state only.

## Source measurements

Kit sets each inner example to 480 logical pixels. The outer border spans the wider section.
The story uses six spacing units between sections. Each group box adds six units of bottom space.
Section headings use medium weight. Their smaller descriptions use muted text.
The component uses small text and muted icons. The last item uses the foreground color.
Kit sets each chevron to 3.5 spacing units and each gap to 1.5 units.
At four logical pixels per unit, these values give 14 and six logical pixels.
The ink occupies only part of the icon box. Do not compare ink width with box width.
The [component](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/breadcrumb.rs#L162-L212) defines these settings.
The [section](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/lib.rs#L392-L429) defines the frame and heading.

## Changes to reject

- Reject either missing section. Reject a single shared frame, a reversed section order or an extra Reset action.
- Reject left-aligned paths, staggered frame edges or unequal frame heights in the initial view.
- At the reference size, reject a frame that spans only the 480-pixel inner region.
- Reject equal path widths. Reject a wrapped path or labels that touch a chevron.
- Reject text arrows, larger button icons, extra separators or a separator after the current location.
- Reject a selection that changes the text emphasis. Only the final label uses the foreground color.
- Reject a second report after a new selection. The single report belongs below the Interactive path.
- In right-to-left reading order, reject a Home label on the left or any right-pointing separator.

Check the [interaction cases](../../features/03-story.md#scenarios) separately. The reference image cannot prove those outcomes.

## Current location and link contrast

Kit uses muted foreground text for earlier labels and normal foreground text for the last label.
The link handler does not add a button frame. The [Kit component](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/breadcrumb.rs#L89-L122) applies these rules.

I sample the [original image](../../../../design/explorer-review/reference/light/08-breadcrumb.jpg) in grayscale. Black is 0 and white is 255.
The frame interior reads 255 at (378,226) and (378,382).
The fifth percentile gives a dark ink sample for each label. Five percent of the pixels fall at or below that value.

| Trail and image rows | Home | Documents | Projects | Current |
| --- | --- | --- | --- | --- |
| Default, 226–239 | 106 | 105 | 15 | Absent |
| Interactive, 382–394 | 105 | 105 | 104 | 16 |

The image shows strong emphasis on Projects in Default and Current in Interactive.
Do not use these grayscale samples as fixed values for a dark theme.
Compare each label with the background inside its own frame. Require higher contrast on the last label in each trail.
Reject reversed emphasis, invisible earlier labels and individual borders or background fills around the links.
Keep the outer border around each complete example.
