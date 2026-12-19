# Popover visual checks

Compare Local and signed Server in English. Use only the original [Kit light image](../../../../design/explorer-review/reference/light/52-popover.jpg) as the image reference.
The [19 scenarios](../../features/03-story.md#scenarios) give the exact page and section descriptions in order.

## Image measurements

The image measures 1141 × 1399 pixels. Coordinates start at the top left. Values approximate visible edges to one pixel.
The sidebar ends at x254. The header ends at y135. The footer starts at y1370.
Bold black Popover starts near (271,61). Its gray description starts near (271,100).
Each white rounded frame spans x271–1124 with a thin pale gray outline and 16 pixels of inner space.
The first six frames measure about 854 × 66. Their top edges repeat every 165 pixels.
Each section below gives heading, description and frame top coordinates in that order.
Use gray medium headings above smaller muted descriptions at x271. Keep dark centered labels on white outlined rounded buttons.
Regular buttons measure 32 pixels high. Small buttons measure 24. No story trigger has an icon.
Reject extra controls, missing text, swapped sections, clipping, unequal margins, wrong sizes or displaced groups.

## Source dimensions

See [Kit story](check.md) and [section layout](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/lib.rs#L392-L445).
A root font unit (rem) equals 16 pixels at the default scale.
The story gap and section bottom margin each use 1.5 rem. Title lines use a quarter rem gap.
Center wrapping groups with a one rem gap. Hide horizontal overflow inside the large-radius frame.
Use the theme border and muted foreground. Keep popups above the frame. Allow vertical page scrolling.
The following source rules supplement each image measurement. Only Default Open appears expanded in the image.

## 1. [Default](../../../../design/explorer-review/reference/light/52-popover.jpg)

Image y156,179,203. At y220, Popover spans x598–673 and active gray Default Open spans x690–797.
At native scale the outer ring spans x689–1092 and y255–306 inclusive (404 × 52 pixels).
The white surface spans x690–1091 and y256–305 inclusive (402 × 50 pixels).
The button ends at y251. Four pixels separate its lower edge from the white surface.
Dark text spans approximately x703–1077 and y274–289 on one line.
The image shows a soft shadow below the ring. At x829 the shadow fades from y307 to about y314.
Read “This popover is open by default when first rendered.” No Close or tip appears.
Source places the panel below the left edge with a quarter rem gap when space permits.
Default Open sizes to its text with three-quarter rem padding. It has no explicit 400 pixel width.
The separate Popover trigger opens small text at width 400 pixels, maximum 600, with half rem gaps.
Read “Hello, this is a Popover.”, a horizontal rule, then “You can put any content here, including text,buttons, forms, and more.”
The source line continuation removes the space after “text,”. Allow wrapping.

### Check the initial panel by hand

1. Open a fresh English gallery in the light theme at 1141 × 1399 pixels and normal scale.
2. Select Popover. Keep the page at the top. Wait for the opening animation to finish.
3. Compare the first frame at y203 and Form at y368. Check the 165 pixel interval through Async submenu.
4. Zoom into the capture. Compare the white surface, text and ring with the coordinates above.
5. Trace the ring around all four rounded corners. Reject square ends, gaps, a second border or a clipped shadow.
6. Check the shadow below the panel against the image at x829. It must fade before the Form heading.
7. Press Escape. Check that the text, ring and shadow disappear together. Reopen Default Open.
8. Read the complete original sentence once. Reject wrapping, missing punctuation, an ellipsis or a greeting underneath.
9. Press Escape and choose Popover. Measure the separate 400 pixel surface and read both lines around the divider.
10. Repeat these steps in the other delivery mode. Save both captures and record any differences.

The desktop driver measures the surface and painted corners. It cannot separate shadow layers or measure glyph ink.
For [Kit shadow settings](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/styled.rs#L30-L77), compare the resting style with these source values.
The one pixel outer ring uses 10 percent foreground with no blur. The surface uses the theme radius.
Both black shadow layers use 10 percent opacity and zero horizontal offset.
The first uses vertical offset 4, blur 3 and spread −1 in pixels.
The second uses vertical offset 2, blur 2 and spread −2 in pixels.

## 2. [Form](../../../../design/explorer-review/reference/light/52-popover.jpg)

Image y321,344,368. Center Popup Form at x647–747, y385–416.
Source uses zero outer padding, small text, three-quarter rem inner padding and half rem vertical gaps.
Stack “This is a form container.”, “Click submit to dismiss the popover.”, a focused input and primary Submit.
Keep the field visible. Escape retains the draft. Submit closes the form.

## 3. [List](../../../../design/explorer-review/reference/light/52-popover.jpg)

Image y486,509,533. Center Popup List at x652–742, y550–581.
Source uses 16 rem width, 200 pixels height, small text and no outer padding.
Use a muted Search icon before “Search...” and a bottom rule. Show the clear action for nonempty input.
Focus search above exactly Item 0 through Item 9 in order.
Typing 7 keeps ten rows. The [default search handler](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/list/delegate.rs#L18-L25) leaves the data unchanged. Scroll only the rows. Reject selection feedback on confirmation.

## 4. [Right click](../../../../design/explorer-review/reference/light/52-popover.jpg)

Image y651,674,698. Center Right Click Popover at x623–771, y715–746.
Source uses the default top-left panel anchor and maximum width 600 pixels.
Stack “Hello, this is a Popover on the Bottom Right.”, a divider and primary Dismiss at half rem intervals.
Dismiss measures 80 pixels wide. Only secondary click opens this pointer example.
Show “You have clicked dismiss via DismissEvent.” once as a notification.

## 5. [Custom style](../../../../design/explorer-review/reference/light/52-popover.jpg)

Image y816,839,863. Center Style Popover at x642–753, y880–911.
Source removes the normal surface. Use primary fill and primary foreground, half theme radius and shadow_2xl.
Inset small “A styled Popover with custom background and text color.” by half rem horizontally and quarter rem vertically.
Limit width to 600 pixels. Reject a second border or clipped shadow.

## 6. [Async submenu](../../../../design/explorer-review/reference/light/52-popover.jpg)

Image y981,1004,1028. Async Menu spans x639–740, y1045–1076. The empty result reserves the trailing gap.
Source places feedback after the button. Copy precedes a separator and Async Submenu.
Use no leading icons. The trailing ChevronRight reverses in right-to-left layout.
Keep the parent open beside the child. Replace disabled Loading... after one second from parent opening.
Show only Loaded Item 1, Loaded Item 2 and Loaded Item 3 in order.
Report “You have clicked copy” or “You have clicked info: N” with the chosen number in place of N.

## 7. [Boundary](../../../../design/explorer-review/reference/light/52-popover.jpg)

Image y1146,1169,1193. The footer cuts off the frame. Panes span x288–689 and x706–1107 from y1210.
Without and With boundary start near x301 and x719 at y1230. Align each small Open below at y1257, width 53.
Source splits the row equally with one rem between panes. Each pane measures ten rem high.
Use a one pixel theme border, theme radius, three-quarter rem padding and half rem vertical gap.
Both panels use the top-right anchor, width 16 rem and “Opens leftward from the trigger, wider than the room.”
Only Without extends left outside its pane. Reject window overflow and any bounded edge outside its pane.

## 8. [Anchor](../../../../design/explorer-review/reference/light/52-popover.jpg)

Below the image. No measured coordinates exist. Source places unchecked Arrow opposite the heading above a full-width group.
Space three rows evenly across at least 14 rem of height. Spread small outline buttons across each row.
Use TopLeft, TopCenter, TopRight then LeftCenter, RightCenter then BottomLeft, BottomCenter, BottomRight.
Leave the middle empty. Show only “Popover content”. Top anchors open below and bottom anchors above.
LeftCenter opens right and RightCenter opens left. Align the named panel edge with its trigger when space permits.
Source uses a quarter rem gap and a three-eighths rem pointer depth. Only Arrow adds a pointer toward the trigger. Reject an extra center button or a detached tip.

## Manual evidence still required

Check font weight, glyph size, foreground colors, fill tokens, border colors, corner shapes, padding, wrapping and shadow extent.
Check heading coordinates, frame margins, separators, Search icon, placeholder, clear action, submenu chevron direction, pointer shape and all extra unnamed controls.
Check notification placement, speech count, outside focus, submission count, scrolling by wheel and clipping during resize.
Capture Anchor, the bottom of Boundary, dark theme and each changed state separately. No Kit still covers those states.
