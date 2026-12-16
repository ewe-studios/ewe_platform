# Progress visual comparison

Use the [original light Kit capture](../../../../design/explorer-review/reference/light/53-progress.jpg) at 1141 × 1399 pixels.
The origin is the upper left corner. Bounds give left, top, width and height in that order.
Image measurements are approximate. Allow one pixel for edge rounding. Compare English text at the same scale.
The capture shows only the closed menus, Medium, 25% and Loading off.
Use the [Kit sources](../../research/01-source.md) for other states.

## Page and toolbar

[Kit page and toolbar](../../../../design/explorer-review/reference/light/53-progress.jpg)

- Image measurements. The white page starts at x 255 below the top strip at y 34.
  A thin gray line separates the navigation from the page. Progress has the selected gray row.
  The bold dark Progress heading starts near (271, 61). The gray description starts near (271, 100).
  It reads “Show task completion with determinate or loading indicators.” A horizontal rule follows at y 135.
- The joined white toolbar occupies about (838, 152, 287, 24). Its right inset is 16.
  Thin pale dividers at x 942, 1032 and 1100 separate four controls without gaps.
  Read “Size: Medium”, “Value: 25%”, “Options”, then an outlined right-facing Play triangle.
  Center the dark regular text and icon vertically. Round only the outside corners. Keep the last control square.
- Source dimensions and behavior. The story uses a vertical gap of 12 logical pixels at the default scale.
  The Size menu lists XSmall, Small, Medium and Large. Value lists 0%, 25%, 75% and 100%.
  Options contains only Loading. A check indicates the matching selection or enabled option.
  During playback no preset matches intermediate values such as 2%.
  Play resets the value to zero. Each 15 millisecond step adds two percentage points until 100%.
- Reject clipped labels, wrapped or detached buttons, a text Play button, extra arrows, duplicated menus or missing controls.
  Reject Start, Cancel, Reset, a visible manual step button and any extra menu rows.

## Upload

[Kit Upload section](../../../../design/explorer-review/reference/light/53-progress.jpg)

- Image measurements. “Upload” begins near (271, 192). Below it at (271, 215) read “Pair progress with a clear label, value, and status.”
  The white outlined frame occupies about (271, 239, 854, 145).
  The white card occupies about (498, 256, 400, 111). Both outlines are pale gray with rounded corners.
  The header starts near (515, 280) with “Uploading design-assets.zip”. The right edge of “25%” is near x 881.
  The bar occupies about (515, 311, 366, 8). Its near-black fill ends near x 606 on a light gray track.
  Both ends are round. The footer at y 336 reads “24.8 MB of 96 MB” left and “About 1 min left” right.
  MB means megabytes. The two rows share the track edges.
- Source dimensions. Kit centers a 560 logical pixel wrapper inside the frame. The wrapper centers the 400 pixel card.
  The card has a one pixel border, 16 pixels of padding and 12 pixel gaps.
  The section title and file label use medium weight. The section title is gray and the file label is dark.
  The percentage uses small muted text. The description and footer use extra-small muted text.
  The Medium bar has height 8 and radius 4. Its track uses the fill color at 20% opacity.
- Check settled fills of zero, one quarter, three quarters and full width from the left.
  Loading keeps the amount and percentage. “Calculating…” replaces the estimate. The sweep repeats every second with motion enabled.
  Reject a stale estimate, a moving amount, extra percentage labels, overflow, shifted edges or a full bar at zero.

## Circular

[Kit Circular section](../../../../design/explorer-review/reference/light/53-progress.jpg)

- Image measurements. “Circular” starts near (271, 424). Below it at (271, 447) read “Use a compact radial indicator for focused tasks.”
  The rounded white outlined frame occupies about (271, 471, 854, 146).
  The rounded muted card occupies about (498, 488, 400, 112). It has no visible outline.
  The ring center is near (552, 544). A dark quarter arc runs clockwise from twelve to three on a light gray ring.
  A dark semibold “25%” sits in its center.
  “Analyzing project” starts near (611, 524). “Scanning components and dependencies.” starts near (611, 553).
  Keep the remaining page clear below the frame.
- Source dimensions. The same 560 pixel wrapper centers the 400 pixel card.
  Kit uses the muted background at 40% opacity, 16 pixels of padding and a 20 pixel horizontal gap.
  The ring has an 80 pixel square allocation after each size choice. Its stroke is 5 pixels.
  The text column has a 4 pixel gap and aligns vertically with the ring center.
  Match the Upload heading and description styles. Use dark medium weight for the task and small muted text below.
  Both sections hide horizontal overflow. Each section has a 24 pixel bottom margin.
- Check settled arcs of 0, 90, 270 and 360 degrees for the four presets.
  Loading removes the center number and replaces the status with “Preparing analysis…”.
  The arc moves on a one second cycle with motion enabled. Clearing Loading restores both determinate displays.
  Reject a second percentage in the text column, an off-center label, clipped copy, missing ring or extra sections.

## Coverage limits

The desktop cases read named text, icon identity, selected flags, control order and layout bounds.
They sample loading states and each playback value. These observations cannot prove the painted fill or animation.
Compare the following in both modes with captures and recorded interactions.

- Check actual bar lengths, arc angles, stroke widths, rounded ends and both loading cycles.
- Check font weight, text size, colors, opacity, border thickness, corner shape and triangle outline.
- Check menu checkmark glyphs, unexpected unnamed rows, duplicate content and clipping.
- Check navigation, page margins, section frame edges and remaining blank space.
- Check the other size choices and their fixed ring allocation. The still image shows only Medium.
- Record live signed Server results separately. The automated server fixture runs in the same process.
