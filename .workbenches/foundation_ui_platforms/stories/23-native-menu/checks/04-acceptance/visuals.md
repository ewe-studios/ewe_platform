# NativeMenu visual comparison

## Measured light capture

[Kit light image, 1141 × 1399 pixels](../../../../design/explorer-review/reference/light/47-nativemenu.jpg)

Use the top left as (0, 0). Boxes give left, top, width and height in image pixels.
Text ranges give inclusive ink rows below gray level 160. They exclude faint edges.
The vertical divider sits at x 254. Content starts at x 271 and ends at x 1124.
The right margin measures 16 pixels. The page header ends at y 135.
The large bold near-black NativeMenu title occupies rows 61–78. Its gray description occupies rows 99–114.
The right edge clips the single line. Check the full value against the [English text table](../../features/03-story.md#scenarios).

Each section has a left-aligned medium heading above a smaller description.
Both use muted gray on white. Each outer frame has a thin pale gray rounded outline.
The straight vertical borders sample gray levels 225–226. Compression affects individual samples.
Each frame includes columns 271 through 1124. Its full width is 854 pixels.
The right edge of the layout box is 1125. Reject even a one-pixel reduction at this viewport.
The inclusive row ranges are 203–332, 432–561 and 661–726. Each gap contains 99 rows.
Each control has 17 pixels above and below it inside the outer bounds.
All three frames contain one centered control without a leading icon.
The capture shows no open menu, selection report or extra example.

### 1. [Builder API](../../../../design/explorer-review/reference/light/47-nativemenu.jpg)

- Read “Builder API” at rows 156–167 and “Supports disabled items, checked states, and submenus.” at 179–189.
- Compare frame (271, 203, 854, 130) and trigger (438, 220, 520, 96).
- Check equal 167-pixel side insets. Center muted “Right-click here” at rows 262–276 inside a thin rounded gray border.
- Reject a filled button, clipped text, an icon on the trigger or a displaced trigger.

### 2. [Menu Items](../../../../design/explorer-review/reference/light/47-nativemenu.jpg)

- Read “Menu Items” at rows 385–396 and “Existing GPUI menu definitions can be reused directly.” at 408–418.
- Compare frame (271, 432, 854, 130) and trigger (438, 449, 520, 96).
- Match the first trigger's rounded outline, muted text and 167-pixel side insets. Center “Right-click here” at rows 491–505.
- Reject a shorter area, horizontal shift, truncation or a second control in this frame.

### 3. [Dropdown](../../../../design/explorer-review/reference/light/47-nativemenu.jpg)

- Read “Dropdown” at rows 614–628 and “A native menu can open from any anchored control.” at 637–647.
- Compare frame (271, 661, 854, 66) and outlined button (649, 678, 97, 32).
- Check 378 pixels on the left and 379 on the right. Center dark “Open Menu” at rows 689–701.
- Reject a full-width trigger, missing outline, arrow icon, clipped label or content below this example.

## Source dimensions and live states

Read [NativeMenuStory](../../research/01-source.md) and [StorySection](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/lib.rs#L392-L445).
The story centers a vertical stack with `gap_6`. Each section adds `mb_6`.
The inner row has a 520-pixel width. It centers its children and permits wrapping.
The outline container clips horizontal overflow. The title uses medium weight.
The description uses `text_xs` and muted foreground. The title stack uses `gap_1`.
Both context triggers use full row width, `h_24`, one border pixel, theme border color and `radius_lg`.
The button uses the outline style and its natural width.

- Builder API and Menu Items require a secondary press. Place the menu four pixels right of the pointer at the same height.
- Dropdown uses a click. Align the menu left edge with the button and leave eight pixels below it.
- Compare Builder API and Dropdown in this order. Each slash indicates one separator.
  - Cut, Copy, Paste / Github, Inbox, Search (SVG bytes) / Disabled item, Word Wrap / Open Recent / Select All.
  - Use Github and Inbox symbols and the search.svg bytes. Other commands have no explicit icons.
  - Dim Disabled item. Start Word Wrap checked. Share changes across both triggers.
  - Open Recent contains project-a, project-b / More. More contains project-c and project-d.
- Menu Items uses Copy, Paste / Share. Share contains Email and Message. Reject Cut, checks or explicit icons here.
- Reject missing, extra, reordered or misplaced commands and separators. Escape dismisses the menu without selection.
- A supported native menu can extend outside the window. The fallback stays inside with an eight-pixel window margin.

## Open verification

The simulated tests inspect named fallback controls. Compare the following separately on a live host.

- Check actual font faces, weights, ink bounds, color samples, radii, stroke widths and horizontal clipping.
- Check native focus routing, popup origin, screen-edge adjustment, submenu placement and overflow outside a small window.
- Check native checkmarks, disabled contrast, rendered icon artwork, search byte origin and absence of unnamed extra rows.
- Trace each ordinary action once, including Search. Check that disabled input and dismissal dispatch nothing.
- Check dark appearance and narrow windows separately. The Kit image set contains only the closed light view.

## Verify keyboard focus with the macOS system menu

Run this check in Local and signed Server modes on a Mac. Use a fresh NativeMenu view for each mode.
Use the real system popup. The simulated host can only report named view nodes.
The [Kit story](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/native_menu_story.rs#L130-L219) focuses the story before each popup.
The [Mac implementation](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/native_menu/macos.rs#L60-L110) dispatches the selection through the window.

1. Trace the window focus handle and delivered menu actions in a debugger. Start with focus in gallery search.
2. Right-click Builder API. Record the story focus handle immediately before the system popup opens.
3. Use arrow keys to highlight Word Wrap. Check its initial mark. Press Escape.
4. After dismissal, inspect the window focus before further input. Expect the same story handle and zero actions.
5. Click Open Menu. Use arrow keys to highlight Word Wrap. Confirm the mark remains. Press Return.
6. After dismissal, verify one Word Wrap action reaches the story. Confirm the recorded story handle has keyboard focus.
7. Right-click Builder API. Confirm Word Wrap is clear. Press Escape. Confirm no additional action.
8. Right-click Menu Items. Highlight Share, press Right Arrow, highlight Email and press Return.
9. Verify one Email action and the same story focus handle after both menus close.
10. Repeat Menu Items with Escape until both levels close. Verify no further action and the same focus handle.

Reject focus left in the popup, search field or sidebar. Record each handle, action count and final check state.
A closed popup alone cannot prove focus restoration. Leave this check pending without a native focus trace.
