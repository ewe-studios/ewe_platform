# Shimmer visual comparison

[Original light image](../../../../design/explorer-review/reference/light/65-shimmer.jpg) · [Kit files](../../research/01-source.md) · [Scenarios](../../features/03-story.md#scenarios)

## Image measurements

The light image measures 1141 × 1399 pixels. Measure from its upper left corner, right and down.
The sidebar ends at x 254. Shimmer has a gray selection behind it near y 660.
The page starts at x 255. The bold black title “Shimmer” starts near (271, 61).
The gray description starts near (271, 100). It reads “Reusable, theme-aware text loading effects with composable timing and appearance.”
A rule at y 135 separates the header from the examples.

Each visible frame spans x 271–1124, with 16 pixels on either side and center x 698.
Each white frame has a thin light gray outline and rounded corners.
The medium gray headings and smaller gray descriptions align at x 271.
The table uses inclusive pixel indices for both borders. The first frame measures 854 × 94 pixels.
Text tops are approximate. Row values give vertical centers.

| Section | Heading | Description | Frame top–bottom | Row centers |
| --- | ---: | ---: | --- | --- |
| Default | 155 | 179 | 203–296 | 233, 267 |
| Color | 340 | 364 | 388–515 | 418, 452, 486 |
| Duration | 559 | 583 | 607–734 | 637, 671, 705 |
| Spread | 778 | 802 | 826–987 | 856, 890, 924, 958 |
| Direction | 1032 | 1055 | 1079–1172 | 1109, 1143 |
| Play once | 1217 | 1240 | 1264–1367 | 1294, 1335 |

The image ends after Play once. Each later link identifies the same page only. No lower section has measured image coordinates.

## Source dimensions and common rules

A root em (rem) scales with the root font size. The example uses 16 pixels per rem for these conversions.
Kit sets a maximum inner width of 42.5 rem (680 pixels). The outer frame fills the available width.
The section stack adds a 1 rem gap after the 1.5 rem bottom margin.
Each heading sits above its extra-small muted description with a 0.25 rem gap.
Center the inner group in each outlined frame. Hide horizontal overflow.
Use a centered vertical stack with a 0.5 rem row gap unless the section specifies another layout.
Use regular foreground text with no icon or inner border unless specified.
Keep all text visible when it fits. Keep the highlight on the letters. Never move the text with the band.
The default sweep repeats from left to right every two seconds. Its half-width equals 30 percent of the label width.
With reduced motion, keep the same text and line breaks without a sweep.
The shared style uses the primary highlight, a three-second cycle and a half-width of 42 percent.
Apply these rules to each section below, in order.

### 1. Default

[Light page](../../../../design/explorer-review/reference/light/65-shimmer.jpg) · Image and source

A readable, theme-aware highlight crosses the existing text.

1. Thinking…
2. Searching the current project…

Use the foreground for the first row and muted text for the second.
Both use the automatic highlight.

### 2. Color

[Light page](../../../../design/explorer-review/reference/light/65-shimmer.jpg) · Image and source

Highlight colors come from semantic theme roles.

1. Automatic theme-aware highlight
2. Primary highlight
3. Success highlight

Use automatic, primary and success highlights in order.
The light image shows a pale band, a dark primary and green success.
Kit assigns neutral-900 (`#171717`) to primary and green-500 (`#22c55e`) to success.
These are source colors before blending. The automatic band mixes the text toward the background in the light theme.

#### Check the moving letters

1. Open Shimmer in English with Default Light and reduced motion off. Repeat in Local and signed Server modes.
2. Record one two-second sweep. Capture frames at 750 and 1250 milliseconds from its start.
3. Inspect the three rows at y 418, 452 and 486 in the [light image](../../../../design/explorer-review/reference/light/65-shimmer.jpg).
4. Compare the left letters with the right letters in each recorded frame. The band moves right past the center.
5. Check for a pale neutral band on Automatic, dark neutral on Primary and green on Success.
6. Check that the letters outside each band keep their foreground color. The white background must stay clear.
7. Reject green on Primary or dark neutral on Success, even if their labels and sweep timings match.
8. Enable reduced motion. Repeat the captures. All three labels must stay readable without moving color.

The desktop check reads the most opaque stop of the moving gradient at both times.
Direct glyph painting requires the recording above. A missing gradient cannot count as a passing color check.
Use the recording to confirm the shape of the letters and the blended color. Image compression can change individual pixels.

### 3. Duration

[Light page](../../../../design/explorer-review/reference/light/65-shimmer.jpg) · Image and source

Each duration controls one complete sweep.

1. Quick sweep · 1 second
2. Default sweep · 2 seconds
3. Relaxed sweep · 4 seconds

Use one, two and four seconds per cycle.
After four seconds the rows finish four, two and one cycles.

### 4. Spread

[Light page](../../../../design/explorer-review/reference/light/65-shimmer.jpg) · Image and source

Spread is a relative or absolute highlight half-width.

1. Narrow highlight · 0.12
2. Default highlight · 0.30
3. Wide highlight · 0.60
4. Fixed highlight · 48px

Use half-widths of 12, 30 and 60 percent, then 48 pixels.
Clip each band to its text.
Keep the last radius fixed.

### 5. Direction

[Light page](../../../../design/explorer-review/reference/light/65-shimmer.jpg) · Image and source

Reverse changes movement without replacing text or layout.

1. Forward · left to right
2. Reverse · right to left

Move the first band right and the second left.
Keep both labels centered and stationary.

### 6. Play once

[Light page](../../../../design/explorer-review/reference/light/65-shimmer.jpg) · Image and source

A stable explicit identity controls one-shot playback and replay.

1. A single sweep completes and then stops
2. Replay

Use a 0.75 rem gap.
Center Replay below the label.
Its outlined white button spans approximately x 665–730 and y 1319–1350 in the image.
Use smaller dark text without an icon.
Stop after one sweep.
Replay changes only this sweep.

### 7. Reusable style

[Light page](../../../../design/explorer-review/reference/light/65-shimmer.jpg) · Source only, below the image

One ShimmerStyle can be shared by independent status labels.

1. Analyzing source files…
2. Preparing a response…

Use the shared style on both independent rows.
Keep both running while Play once stops.

### 8. Typography and wrapping

[Light page](../../../../design/explorer-review/reference/light/65-shimmer.jpg) · Source only, below the image

Text inherits typography, color, and the surrounding layout.

1. Compact supporting status
2. Prominent status
3. Long loading messages remain readable as the surrounding region becomes narrower.

Use a 0.75 rem gap.
Set the first row in small muted text and the second in large semibold text.
Center a 24 rem container below them.
Limit it to the available width.
Wrap the regular message inside it without clipping.

### 9. Marker

[Light page](../../../../design/explorer-review/reference/light/65-shimmer.jpg) · Source only, below the image

Marker applies the same reusable style to its text content.

1. Generating an answer…

Use one full-width plain loading row with a minimum height of 1 rem.
Align small muted text at the start with 1.5 line spacing.
Use the shared style.
Omit the spinner, separator and icon.

### 10. Attachment

[Light page](../../../../design/explorer-review/reference/light/65-shimmer.jpg) · Source only, below the image

An uploading or processing title can share its loading style.

1. meeting-transcript.pdf
2. Extracting key discussion points

Center one horizontal processing card.
Use a 14.5 × 3.5 rem card with a solid one-pixel themed border, rounded corners and a background fill.
Limit its width to the available space.
Use start and end padding of 0.5 and 0.75 rem.
Stack both lines at the start with a 0.125 rem gap and 1.25 line spacing.
Use a medium-weight 0.8125 rem title with the shared style.
Keep the muted 0.75 rem description still.
Truncate each line separately on overflow.
Omit media, progress, spinner, remove and retry controls.

## Reject differences

Reject missing, extra, duplicated or reordered sections, rows, icons and controls.
Reject a misplaced heading, a changed margin, an oversized group, a shifted center or a clipped message.
Reject a moving description, a second automatic replay or a change in another row after Replay.
Compare both modes at the same scale. Check motion across frames. A still image cannot establish a cycle.

## Open observations

Inspect the actual glyph mask, gradient colors, typeface, weight, corner radii and border colors in captures.
Check exact line breaks, ellipsis, horizontal clipping and anonymous extra elements visually.
Check the fixed radius at different label lengths. The gallery supplies one fixed label.
Capture the last four sections, dark theme and narrow layout separately. The light image cannot establish these pixels.
