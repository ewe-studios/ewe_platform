# Sheet visual checks

Use the [original light image](../../../../design/explorer-review/reference/light/64-sheet.jpg) for the closed state.
Use [Kit source](../../research/01-source.md) for interaction states.
No open or dark capture exists in this set.

## Measurement key

The image measures 1141 × 1399 pixels. Coordinates start at the upper left.
Each rectangle gives left, top, width and height in image pixels.
Text anchors give left and approximate vertical centre. Compare edges within one pixel and text centres within three pixels.
These tolerances allow for image compression and glyph shapes.
Compare relative to the Placement frame when the host has different window controls.
Source sizes below use logical pixels. A rem is the root font size.

## Header and Options

[Kit header](../../../../design/explorer-review/reference/light/64-sheet.jpg) starts below the 34-pixel title bar.
The sidebar ends at x 255. Its selected Sheet row has a pale grey fill at (12,610,230,28).
The white content area has 16-pixel side margins.
Align bold black “Sheet” at (271,70) above the regular grey description at (271,106).
Read “Sheet for open a popup in the edge of the window” on one line.
A fine grey rule at y 135 separates the header from Options.
Place one compact outlined “Options” button at (1056,152,69,24), flush with the frames’ right edge.
Reject a second toolbar, leading icon, chevron, wrapping or clipping.
Source anchors the menu at the top right. Show “Overlay” above “Close on overlay click”.
Both start with Check. Remove only the chosen check. Keep both settings independent.

## Placement

[Kit Placement](../../../../design/explorer-review/reference/light/64-sheet.jpg) has “Placement” at (271,210).
Align the smaller muted “Open a sheet from any edge of the window.” at (271,232).
The white frame occupies (271,251,854,66). Centre one row at y 284 with 16-pixel gaps.

| Text in order | Rectangle |
| --- | --- |
| Left Sheet... | 457,268,101,32 |
| Top Sheet... | 574,268,100,32 |
| Right Sheet... | 690,268,110,32 |
| Bottom Sheet... | 816,268,123,32 |

Use three periods on each label. Reject arrow icons, equal widths, reversed edges and extra triggers.

## Scrollable Sheet

[Kit Scrollable Sheet](../../../../design/explorer-review/reference/light/64-sheet.jpg) has “Scrollable Sheet” at (271,375).
Leave out the description. Centre the single “Scrollable Sheet...” button at (628,414,139,32) inside (271,397,854,66).
Reject a 480-pixel outer frame. Source sets the inner group width to 480.
The button has no icon. No long text appears before activation.

## Focus back test

[Kit Focus back test](../../../../design/explorer-review/reference/light/64-sheet.jpg) has “Focus back test” at (271,521).
Leave out the description. The frame occupies (271,543,854,114).
Centre the empty input at (442,560,512,32). Inset the muted placeholder about 11 pixels from the left.
Read “For test focus back on dialog close.” in full.
Centre the text-only “Test Action” at (650,608,95,32), 16 pixels below the input.
Reject a side-by-side button, a narrowed field or a selection report before confirmation.
Keep the remaining canvas blank down to the status strip at y 1370.
The source uses 32 rem for this group. Hover shows two lines exactly.

```text
This button for test dispatch action, to make sure when Dialog close,
this still can handle the action.
```

## Shared style for all three sections

Keep medium grey headings at the same left edge. Use the same sans serif family throughout.
The page title appears about 24 pixels tall in type size. Section headings and the page description appear about 16 pixels.
Button and input text appear about 14 pixels. The Placement description appears about 12 pixels.
These are visual estimates. Use regular near-black button text on white and thin pale grey outlines.
Round frame corners more than control corners. Use one-pixel borders and 16 pixels of inner space.
Reject shadows on closed groups, coloured fills, extra captions, icons or missing controls.
Kit uses a large theme radius, centred wrapping rows, a one-rem gap and hidden horizontal overflow.
Each section adds a bottom margin of 1.5 rem to the parent gap of 1.5 rem.
At smaller widths check order, reachable controls and vertical scrolling. Reject overlaps and horizontal leakage.

## Open states from source

- Attach left and right forms below the 34-pixel title bar down to the bottom. Give each 400 pixels of width.
- Span the window with top and bottom forms. Give each 540 pixels of height. Start the top form below the title bar.
- Use the theme background, an extra-large shadow and one border on the inner edge. Dim the application with the default overlay.
- Put semibold “Sheet Title” at the start and a small ghost Close icon at the end. Use 1 and 0.75 rem insets.
- Scroll the body vertically between header and footer. Use 16-pixel side padding and 0.75 rem between form children.
- Order “Your Name”, “Date of Birth” with Calendar, “Test Notification”, “Open Confirm Dialog”, then the searchable food list.
- Give the list a one-pixel theme border and theme radius. Check the 49 ordered values (`backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/sheet/spec.rs`).
- Align an 18-pixel ghost Heart at each row end. Only a confirmed row gets Check.
- Centre a muted 50-pixel Inbox above “No matches found” on muted fill. Remove all food rows on an empty result.
- Put primary “Confirm” before “Cancel” in the footer. Align their centres and leave 1.5 rem between them.
- After selection show “You have selected:” followed by the red food name below the last section. Separate them by 0.25 rem.
- The separate right “Scrollable Sheet” uses 350 pixels of width. Repeat “This is a scrollable sheet.” on 150 lines.
- Reject form fields or footer actions there. Keep the title and gallery fixed while the body moves.
- Check the [exact messages](gallery.feature). The nested alert has only OK. Reject a second cancel action inside the alert.

## Manual observations

Verify the sidebar, header rule, absolute page origin, font family, sizes, weights, colours, radii, shadows and border paint by capture.
Check icon artwork, menu anchoring, overlay tint, motion, clipping, wrap, alert stacking and the title bar exclusion by interaction.
Check narrow widths, dark appearance, reading direction, accessible names, focus trapping and date picker interaction separately.
Count all controls and actions independently. Named targets cannot exclude arbitrary extra nodes or detect merged duplicate notifications.
Verify every food by scrolling if the renderer creates only visible rows. The driver assumes individually measurable rows and lines. It reads separate placeholder targets for the empty inputs.
