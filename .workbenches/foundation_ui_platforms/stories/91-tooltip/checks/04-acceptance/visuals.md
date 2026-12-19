# Tooltip in the light theme

[Original Kit capture][kit] · [21 cases](../../features/03-story.md#scenarios) · [Source index](../../research/01-source.md)

## Measured screenshot pixels

The image measures 1141 × 1399 pixels. Measure from the upper left. Rectangles use left, top, width and height.
The Button frame covers rows 203 through 268 inclusive. Its height is 66 pixels.
The navigation ends at x 254. The content starts at x 271. The right margin measures 16 pixels.
The bold black title “Tooltip” centers vertically near y 70. “Describe a control on hover.” appears in gray near y 106.
Both align at x 271. A thin divider crosses the page at y 135. The footer starts at y 1370.

Apply these rules to every row below. Read each heading and caption from the left edge at x 271.
The two vertical anchors identify their approximate text centers. Headings use medium gray type. Captions use smaller gray type.
Each caption fits on one line. Each white frame starts at x 271 and spans 854 pixels.
A thin light gray line rounds each corner. Center the group horizontally at x 698 and vertically inside its frame.
Keep about 16 pixels inside each top and bottom border where visible.
Use regular dark text for controls unless the row specifies another style.
Keep every group on one line at this width. No popup, shortcut or focus ring appears initially.

Sampled red, green and blue values are equal in each channel.
Search at (600,224) and the track at (684,812) read 24. The frame edge at (470,203) reads 226.
The frame interior at (500,245) and thumb at (704,812) read 255. Image compression affects edge samples.

| Order and image | Heading and caption centers | Exact caption | Frame top and height | Contents from left to right |
| --- | --- | --- | --- | --- |
| 1 [Button][kit] | 162, 183 | Prefer the left, bottom, or right side, with an optional keyboard shortcut hint. | 203, 66 | Search (584,220,65,32), Info (665,220,47,32), Hover me (728,220,84,32). Leave 16 pixels between rounded buttons. Search has white text on black. The others have white fills and thin gray outlines. No icons. |
| 2 [Show delay][kit] | 315, 336 | Override the delay per trigger. Moving between triggers switches without waiting again. | 356, 66 | Immediate (576,373,90,32), Default (682,373,69,32), Slow (767,373,53,32). Use 16 pixel gaps. All three have white fills, thin gray rounded outlines and no icons. |
| 3 [Checkbox][kit] | 468, 489 | Tooltips work on selection controls. | 509, 51 | A white Check sits in a black rounded square (639,527,16,16). Remember me starts at x 663, eight pixels after the square. |
| 4 [Radio][kit] | 606, 627 | Explain an individual radio option. | 647, 51 | A white Check sits in a black circle (629,665,16,16). Radio with tooltip starts at x 653. Reject a dot or an empty ring. |
| 5 [Switch][kit] | 744, 765 | Add context without extending the visible label. | 785, 54 | One black pill (680,802,36,20) holds a white circular thumb at the right, centered at (706,812). No label or icon. |
| 6 [Toggle][kit] | 885, 906 | Describe text and icon-only toggles. | 926, 66 | Regular Bold text centers at (677,959). The unfilled Heart centers at (725,959). No visible button outline, selected fill or favorite text. |
| 7 [Clipboard][kit] | 1038, 1059 | Clarify the copy action. | 1079, 54 | One small dark Copy outline shows two overlapping sheets at (698,1106). No visible text, separate border or Check at rest. |
| 8 [Custom content][kit] | 1179, 1200 | Build tooltip content with an action hint. | 1220, 60 | Plain Hover me centers at (698,1250). Its type appears larger than the first button label. No icon, border or button fill. |
| 9 [Removed trigger][kit] | 1326, 1347 | Dismiss cleanly when the trigger leaves the view. | 1367, bottom outside capture | Only the rounded upper edge appears above the footer. Scroll before checking either button. No button dimensions or colors can be measured here. |

## Kit source dimensions and states

The numbers below refer to Kit style steps unless a unit follows them.
In crates/story/src/lib.rs, StorySection uses an outlined group, bottom margin 6 and a large theme radius.
The title uses medium weight. Its extra small muted caption follows with gap 1.
The full width row centers items on both axes, wraps with gap 4 and hides horizontal overflow.
In tooltip_story.rs, the column uses gap 3. Toggle and Removed trigger use nested rows with gap 2.
Keep groups inside their frames at narrow widths. Scroll vertically to reach the last group.

- Button prefers left for Search, below for Info and right for Hover me when space permits.
  Only Info and Custom content show Control+Shift+Delete. Use the exact messages in [gallery cases](../../features/03-story.md#scenarios).
- Show delay uses zero, the application default and one second. Kit starts with 500 milliseconds and a 300 millisecond grace period.
  A visible hint changes immediately on a direct move. Reject two hints or a stale message.
- Checkbox and Radio both use Check. Switch uses a 36 × 20 pixel track and a 16 pixel thumb with a two pixel inset.
  All three start checked. Hover must preserve each value.
- Toggle puts Bold before Heart. Reading their hints must leave both unselected.
- Clipboard copies “Hello, World!” only on activation. Check replaces Copy for two seconds.
- Custom content uses a plain text trigger. The popup uses the Info action.
- Removed trigger centers one danger button named Remove me. Activation replaces it with one standard Restore button.
  Restore returns the danger button. Reject a reset action, a retained hint or both buttons together.

The styled popup uses the popover fill and foreground, a single border, theme radius and medium shadow.
It uses small text, horizontal padding 2, vertical padding 0.5 and gap 3 before the extra small muted shortcut.

## Removed trigger after scrolling

[Light capture][kit] shows the top edge at row 1367. The following dimensions come from source and the visible Button group.
Kit uses the same medium button height in both groups.
In crates/component/src/button/button.rs, the medium text button uses height 8 and horizontal padding 2.5.
At the captured scale these measure 32 and 10 pixels.
In crates/component/src/group_box.rs the outline adds one border pixel and 16 padding pixels per side.
The derived frame height is 32 + 2 × (16 + 1) = 66 pixels.
The frame spans 854 pixels. Its top stays 147 pixels below the Custom content frame top after scrolling.

1. Open Tooltip at 1141 × 1399 in Default Light. Repeat in Local and in-process Server modes.
2. Scroll until both frame borders appear above the footer. Keep the pointer outside the frame.
3. Check the left edge at x 271 and the right edge at x 1125, exclusive.
4. Check the button center at x 698 and 33 pixels below the frame top.
5. Check 17 pixels above and below the button. Reject a stretched button or cropped label.
6. Compare Remove me with the Kit danger style. Check a red tint and danger text without an icon.
7. Hover until “Clicking this button removes the trigger.” appears. Click Remove me.
8. Check immediate dismissal. Move the pointer outside the frame and wait for the resting style.
9. Compare Restore button with Info. Check white fill, dark text, thin light gray outline and matching corner radius.
10. Reject a retained danger tint, missing paint, extra icon, frame shift or second button.
11. Use Tab or Shift+Tab to reach Restore button. Check its focus ring and activate it with Enter.
12. Confirm the same centered danger button returns. Check that the warning stays hidden until a new hover.

In button/button.rs the standard button uses input_background in its normal state.
The light theme returns the page background in theme/mod.rs. The Info interior at (670,230) measures white.
The danger style uses button_danger in theme/schema.rs. Compare the exact tint against live Kit.
The image cannot establish the danger color, focus ring, text width, outline or changing hover colors.
The simulated checks compare solid painted fills over white, button height, alignment and frame bounds.
Compare the outline, corner radius, text insets, exact tint, keyboard sequence and focus ring manually.

## Review limits

Use a two pixel tolerance for automated coordinate comparisons. This tolerance is a test choice.
Reject wrong dimensions, shifted edges, incorrect gaps, reordered controls, cropping, missing items and extra items in every row.
Review font family, weight, size, color, border thickness, corner shape, shadow and actual icon strokes visually.
Check unlabeled extra children, text clipping, wrapping, narrow widths, dark colors and focus rings separately.
The still image does not show popup geometry, timing, clipboard changes, keyboard navigation or either removal button.
Check those states live. The simulated tests cannot count application events or prove keyboard traversal by setting focus.

[kit]: ../../../../design/explorer-review/reference/light/82-tooltip.jpg
