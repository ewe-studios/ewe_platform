# LiveRegion visual comparison

Use the [original light capture](../../../../design/explorer-review/reference/light/42-liveregion.jpg) at 1141 × 1399 pixels.
Measure from the upper left. Coordinates include both end pixels.
Text bounds describe visible ink with a red channel below 175. They do not measure font size.
The capture shows the initial English state only.

## Source rules

See the [story and component](../../research/01-source.md) and the Kit files below.
Source spacing names describe theme units. The measurements in the next sections describe screenshot pixels.

- `crates/story/src/gallery.rs`, lines 309–340, uses header padding `p_4`, gap `gap_1` and a bottom border.
  The title uses `text_2xl` and semibold weight. The description uses muted foreground.
- `crates/story/src/lib.rs`, lines 392–443, uses outlined groups with `mb_6`, large corner radius and centered content.
  Each medium heading precedes muted `text_xs` copy with `gap_1`.
  The full-width wrapper permits wrapping and hides horizontal overflow. The story scrolls vertically.
- `crates/story/src/stories/live_region_story.rs`, lines 46–100, uses a full-width centered column with `gap_6`.
  Each section has one horizontal, vertically centered pair with `gap_3`. Each button has only a label.

## Page anchors

The white pane starts at x 255. The title “LiveRegion” occupies x 272–389 and y 61–83 in near-black.
“Announce status changes to screen readers without moving focus.” occupies x 272–751 and y 100–114 in gray.
A light gray divider crosses the pane at y 135.
Both frames start at x 271 and end at x 1124. This leaves 16 pixels on each side.
Both have a white fill and a thin rounded light gray outline. At x 400, the upper outline has gray levels 226 and 226 at y 203 and 268.
The lower outline has gray levels 225 and 224 at y 368 and 433. Each channel ranges from 0 to 255.
Reject additional sections, icons, a Reset control, horizontal scrolling, clipped text and overlapping rows.

## 1. Polite

[Kit light image, upper group](../../../../design/explorer-review/reference/light/42-liveregion.jpg)

- “Polite” occupies x 272–310 and y 156–167 in medium gray type.
- “Focus stays on the button; the status is announced after current speech.” occupies x 272–680 and y 179–189 in smaller gray type.
- The frame spans y 203–268. It measures 854 × 66 pixels.
- The white rounded “Save” button has a thin gray border at x 628–681 and y 220–251.
  Its near-black label occupies x 640–669 and y 231–240. No icon appears.
- The larger dark “Not saved” text occupies x 695–765 and y 229–241.
  The centered pair shares a vertical midpoint. The row leaves 17 pixels above and below the button.
- Keep the message to the right with a 12-pixel layout gap at this scale.
  Recenter the pair for “Saved 1 time” and “Saved 2 times”.
  Reject a fixed “Saved”, a second copy, a displaced button, truncation or a wrapped count at the reference width.

## 2. Assertive

[Kit light image, lower group](../../../../design/explorer-review/reference/light/42-liveregion.jpg)

- “Assertive” occupies x 272–337 and y 321–332 in medium gray type.
- “Interrupts current speech. Reserve for errors that block the task.” occupies x 272–634 and y 344–354 in smaller gray type.
- The frame spans y 368–433. It matches the upper frame and starts 165 pixels below its top.
  The open space between outlines measures 99 pixels and contains the heading and description.
- The white rounded “Fail Save” button has a thin gray border at x 652–730 and y 385–416.
  Its near-black label occupies x 664–718 and y 395–405. No icon appears.
  The button leaves 17 pixels above and below. Its center lies about six pixels left of the frame center.
- The empty region reserves the trailing gap. Reject placeholder text or an initial error.
  Failure adds “Could not save: disk full” on the right with the same 12-pixel gap.
  Center the complete pair and retain the upper count. Save clears the error and restores the initial lower alignment.
  Reject clipping, overlap, swapped rows, extra buttons, missing labels or different frame widths.

## Evidence limits

The desktop examples check named text, priority, accessible message counts, keyboard focus, pointer actions and relative geometry.
At the reference viewport, allow one pixel for layout rounding. Measure the frame margins from the detail pane.
They check image sources on buttons. Inspect nested or decorative icons, extra unnamed content, font size and weight, colors, border thickness and corner shape manually.
Compare text ink bounds, wrapping, clipping and scrolling against the light image at its original size.
Check narrow layouts separately. No dark or changed-state image exists here.
Use a screen reader to check timing, interruption, duplicate speech, silence on clearing and focus during speech.
The [speech sequence](check.md#check-the-speech-sequence) requires a real reader. Repeated tree snapshots cannot prove speech counts.
