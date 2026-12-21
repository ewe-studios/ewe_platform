# Select visual checks

Use the two original Default Light images at 1141 × 1399 pixels each.
Compare Local and signed Server independently. Start at Medium with Options → Disabled off.
The [source record](../../research/01-source.md) identifies the Kit revision.
The [20 examples](../../features/03-story.md#scenarios) give the actions and exact text.

## Measured image pixels

Coordinates start at the upper left. Rectangles use left, top, width and height.
Text anchors approximate the top of the visible letters. Compression softens edges.
Both images keep the white header above the rule at y 135.
The content starts 16 pixels after the sidebar edge at x 255 and ends 16 pixels before the right edge.
The footer starts at y 1370. The second image moves the examples up 399 pixels.
Do not count repeated examples as extra sections.

[Page one](../../../../design/explorer-review/reference/light/60-select.jpg) shows bold black Select at (271,61).
At (271,100), muted text reads “Displays a list of options for the user to pick from—triggered by a button.”
Two adjoining outlined buttons occupy (952,152,173,24). Size: Medium precedes Options, with a divider near x 1056.
Reject a third button, a Reset action or a toolbar over the heading.

Apply these measurements to every row below unless the row gives an exception.

- Align regular gray headings and smaller gray descriptions at x 271. Their visible letters start about 22 pixels apart.
- Leave about 14 pixels below the description letters before the thin pale gray rounded panel border.
- Each white panel spans x 271 to 1125. Leave about 44 pixels from its bottom to the next heading.
- Center a single white rounded field at x 558 to 838. Leave 17 pixels above and below it.
- Use a thin pale gray outline. Align regular dark values or muted prompts near x 569, vertically centered.
- Keep one line. Clip long titles with an ellipsis before the trailing icon. Keep the full value in state.
- Center the muted ChevronDown near x 819 unless the row specifies another icon. Keep the icon inside the field.
- Reject a missing, repeated, displaced or additional heading, description, panel, value, control or icon.
- Reject stretched fields, shifted centers, uneven gaps, wrapped triggers, clipped icons and content across panel borders.

| Order and Kit image | Heading y and exact description | Panel top and height | Field top and height | Content and state |
| --- | --- | --- | --- | --- |
| 1 [Search and clear][first] | 196 · Search options and clear the value. | 243, 66 | 260, 32 | Argentina (AR), dark Close at (821,276). After Clear show Please select and ChevronDown. |
| 2 [Menu width][first] | 353 · Set trigger and menu widths independently. | 400, 66 | 417, 32 | Please select with small muted Search at (821,433). Reject ChevronDown here. |
| 3 [Disabled][first] | 510 · Keep the selected value visible. | 557, 66 | 574, 32 | Pale gray fill, faint Please select and faint ChevronDown. Never show Apple or open a menu. |
| 4 [Title prefix][first] | 667 · Prefix the selected value. | 714, 66 | 731, 32 | UI: GPUI and ChevronDown. Keep the prefix after choosing Slint. |
| 5 [Menu height][first] | 824 · Limit the popup height. | 871, 66 | 888, 32 | UI: GPUI and ChevronDown. Only the menu scrolls when choosing WinUI. |
| 6 [Search][first] | 981 · Filter options from the popup. | 1028, 66 | 1045, 32 | Language and ChevronDown. Show Language: Rust only after confirmation. |
| 7 [Empty][first] | 1138 · Render a custom empty state. | 1185, 66 | 1202, 32 | Please select and ChevronDown. Center muted No Data in the open menu without rows or Inbox. |
| 8 [Custom appearance][second] | 896 · Compose an appearance-free select with another control. | 943, 84 | 960, 50 | One shared border. Align CN, ChevronDown, muted Your and dark Send on the same center line at y 985. |
| 9 [Values][second] | 1071 · Read selected values from state. | 1118, 212 | No field | Center one left-aligned column of five regular dark lines without icons or inner borders. |

[first]: ../../../../design/explorer-review/reference/light/60-select.jpg
[second]: ../../../../design/explorer-review/reference/light/60-select-page2.jpg

On [page two][second], the phone group spans x 558–837 and y 960–1009, including the border.
The table gives inclusive bounds for visible marks with grayscale values below 205 on a scale of 0–255.
These measurements exclude the empty space inside each control. They do not measure hit areas.

| Visible mark | Horizontal pixels | Vertical pixels |
| --- | --- | --- |
| CN | 573–590 | 979–990 |
| ChevronDown | 675–684 | 982–987 |
| Your | 717–745 | 980–989 |
| Send | 786–817 | 979–989 |


The prompt clips to available space. Reject overlap with Send, a second outline or calling codes.
The five Values lines start at x 621–622. Their first dark pixels occur at y 1141, 1179, 1217, 1256 and 1293.
The text boxes repeat at 38-pixel intervals. Letter shapes account for small differences in visible ink.

1. `Country: Some("AR")`
2. `fruit: None`
3. `UI: Some("GPUI")`
4. `Language: None`
5. `This is other text.`

## Source dimensions and actions

Read [select_story.rs lines 198–388](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/select_story.rs#L198-L388).
These are logical units. A rem equals the root font size. The captures show closed menus only.

- Use 280 logical pixels for the first seven triggers and the phone group. The fruit popup alone uses 400.
- Limit the Menu height list to six rem. Allow less room near a window edge. Keep the trigger fixed.
- The empty content uses h_24. The custom row uses border_1, the input border color, radius_lg and gap_1.
- Use a 140-pixel region wrapper, vertical separator, flexible input and ghost Send with p_2 around it.
- The region uses pl_3 and py_2. The input uses pr_3 and py_2. Its full prompt is Your phone number.
- Values uses w_128 and gap_3. Compare the rendered panel and column separately.
- Search countries with Search… and group by initial. Show Japan under J. Show Japan (JP) only in the trigger.
- Mark only the selected option with Check. A failed language search shows muted Inbox at 28 logical pixels.
- Options marks Disabled with Check when active. It disables all seven standard fields. The region and phone remain active.
- The size menu offers XSmall, Small, Medium and Large in order. Mark only the active size.
- [Kit input sizing](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/sizing.rs) uses h_5, h_6, h_8 and h_11 respectively.
  At a 16-pixel root, the fields measure 20, 24, 32 and 44 logical pixels high.

## Check the two empty prompts

Repeat these steps on the Mac in Local and signed Server modes.
Use Default Light, Medium and the same 1141 × 1399 capture size.
Read each prompt on its own input. A selected value or a Values line cannot establish the prompt.

1. Open Search and clear on [page one][first]. Leave the country query empty.
2. Check the muted prompt `Search…` before typing. Use one ellipsis character. Reject three periods or a blank query without a prompt.
3. Type `j`. Check that only the typed letter occupies the query. Press Backspace once.
4. Check that `Search…` returns. Dismiss the popup without choosing a country.
5. Scroll to Custom appearance on [page two][second]. Focus the empty input between CN and Send.
6. Compare the visible prefix `Your` with the measured marks above. Check the full input property `Your phone number`.
7. Type `123456`. Reject a prompt drawn through the digits. Press Backspace six times and move focus away.
8. Check that the muted prefix returns in the same place. Reject overlap, wrapping, stale digits or a displaced Send button.
9. Save the empty, filled and cleared views for each field. Record the mode and any difference.

[Kit line 110](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/select_story.rs#L110) supplies the full phone prompt.
[Kit line 229](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/select_story.rs#L229) supplies the country query prompt.
The first image does not expose the open query. The second shows only part of the phone prompt.
The simulated tests read the initial placeholder and the live draft before and after input.
Inspect the painted prompt after clearing manually. The host does not expose its painted glyphs through the draft.

## Checks that still need direct observation

Inspect typeface, font weight, foreground and fill colors, corner radii, stroke colors, separator and padding in both modes.
Check actual icon shapes, focus styling, title ellipsis, prompt clipping, report wrapping and viewport clipping.
Check the search prompt, Programming language accessibility name, menu check marks and the Disabled action count.
Check the six-rem limit at other font sizes and the placement near window edges.
Check the updated Send size and the region padding at each toolbar size. No open-menu or dark Kit image accompanies this pair.
A missing measurement or inaccessible offscreen row leaves the corresponding check open.
