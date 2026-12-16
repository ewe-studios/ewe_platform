# Command visual comparison

## Measurement key

Both light captures measure 1141 × 1399 image pixels. Count from the top left, starting at zero.
Ranges below include both endpoints. Height equals the bottom coordinate minus the top coordinate plus one. They describe visible ink or border pixels, not layout boxes.
Compression can change edge shades. Compare at the same scale. Use the reference files, never an Explorer capture, as expected images.

- [First view](../../../../design/explorer-review/reference/light/19-command.jpg) and [lower view](../../../../design/explorer-review/reference/light/19-command-page2.jpg) keep the same header.
- The bold black Command title starts at x272, y61. Its ink ends at y78.
- “A searchable list of commands and quick actions.” starts at x272, y100. A thin gray divider crosses y135.
- The six initial sections follow the order below. The lower view moves shared frames up 506 pixels.
- Each white frame spans x271–1124. Its pale gray rounded outline encloses one centered example.
- Each embedded palette spans x508–887. Each side leaves 237 pixels. The upper and lower border offsets are 17 pixels.
- Successive frame starts lie 100 pixels below the preceding bottom border. Reject narrower frames, uneven margins and left-aligned examples.
- Section headings start at x272. Descriptions start 23 pixels below their heading ink. Use the exact text below.
- Reject missing, repeated, extra or reordered headings, descriptions, rows, icons and shortcuts. Reject clipped text or overlapping controls.

### Frame measurements

At x900 the horizontal borders give these inclusive image coordinates. A blank entry means the frame is outside that view.

| Section | First view | Lower view | Height in image pixels |
| --- | --- | --- | --- |
| Inline | 203–560 | | 358 |
| Dialog | 660–725 | 154–219 | 66 |
| Quick actions | 825–973 | 319–467 | 149 |
| Scrollable | 1073–1361 | 567–855 | 289 |
| Variable-height rows | | 955–1164 | 210 |
| Search panel | | 1264–1329 | 66 |

The 100-pixel distance between successive borders leaves 99 clear pixels between the frames.

## Shared source rules

[Story sections](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/lib.rs#L392-L445) use medium headings and muted extra-small descriptions.
Each section uses a one-unit title gap, six-unit bottom margin and a centered wrapping content row. Hide horizontal overflow.
The [Command story](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/command_story.rs#L603-L780) uses six spacing units between sections.
Source pixels below are logical dimensions. Spacing units refer to Kit style names, independent of the captured pixels.

[Command rows](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/command/state.rs#L1040-L1350) use small text, two units of horizontal padding and 1.5 units of vertical padding.
Use a two-unit icon gap and size-four icons. Group headings use muted extra-small text.
Use a white popover background, dark text, a rounded one-pixel border and a pale accent behind the current row.
Clip overflow to the palette. Keep each search field above a thin divider with a muted Search icon on the left.
The default placeholder reads “Type a command or search...”. Apply these rules to every section unless specified below.

## 1. Inline

[First view](../../../../design/explorer-review/reference/light/19-command.jpg) shows heading y156, description y179, frame y203–560 and palette y220–543.
“A palette rendered in place, with groups, icons and shortcuts.”

Source width is 380 pixels. The field divider lies at y253. Suggestions starts at y269.
Icons start near x522. Labels start near x546. Shortcut ink ends near x869.
Calendar uses Calendar with a light gray highlight. Search Emoji uses Search with a right check. Calculator uses muted Frame and muted text.
The three rows start near y299, 334 and 369. A divider at y398 precedes Settings at y414.
Profile uses User and ⌘P. Billing uses CircleUser and ⌘B. Settings uses Settings and ⌘S.
Keep hints in small pale badges against the right edge. Other desktop platforms use Control.
Reject a second check, enabled Calculator, an extra search field or any hidden row.
Both smile and icon match Search Emoji. Enter on calc leaves the last result unchanged.

## 2. Dialog

[First view](../../../../design/explorer-review/reference/light/19-command.jpg) shows heading y613, description y636 and frame y660–725.
“A dialog palette with its search field focused, a live match count and key hints.”

The single outline button spans x649–745, y677–708. Center the dark “Open Menu” label. No icon appears.
[Lower view](../../../../design/explorer-review/reference/light/19-command-page2.jpg) shows the same button at y171–202.
Reject an expanded palette inside the frame, a full-width trigger or a second button.

The source opens a large rounded borderless palette with zero dialog padding and no close button.
Place Commands on the left and “6 matches” on the right. Focus the default field above the Inline groups.
Use small header text and muted extra-small footer text. Both have three units of horizontal and two units of vertical padding.
Separate the header and footer from the list with thin rules. Allow hints to wrap with three-unit gaps.
Show ↑ ↓ Navigate, ⏎ Select and ⎋ Close on Mac. Use Up Down, Enter and Esc elsewhere.
Calculator gives “1 matches”. Reject closure on disabled confirmation. Escape closes without changing the result.

## 3. Quick actions

[First view](../../../../design/explorer-review/reference/light/19-command.jpg) shows heading y778, description y801, frame y825–973 and palette y842–956.
“A no-search palette focused on arrow-key navigation.”

[Lower view](../../../../design/explorer-review/reference/light/19-command-page2.jpg) shows frame y319–467 and palette y336–450.
Source width is 380 pixels. Show exactly three small dark labels with left icons in the standard rounded panel.
New File uses Plus, Duplicate uses Copy and Move to Trash uses Delete. Ink starts near y353, 386 and 423.
Highlight New File first. Down moves the highlight to Duplicate. Reject search, headings, hints, clipping and empty space for a field.

## 4. Scrollable

[First view](../../../../design/explorer-review/reference/light/19-command.jpg) shows heading y1026, description y1049, frame y1073–1361 and palette y1090–1344.
“More commands than fit, capped at 220px.”

[Lower view](../../../../design/explorer-review/reference/light/19-command-page2.jpg) shows frame y567–855, palette y584–838 and the field divider at y617.
Source width is 380 pixels. Limit only the list to 220 pixels. Keep the default search field fixed.
Use the same alignment, muted headings, shortcut badges and dividers as Inline.
Navigation starts at y633. Highlight Home. Actions starts at y813 after the divider at y797.
The initial view ends before New File. Reject an expanded list or page movement during keyboard navigation.

| Group | Rows in order with icons and Mac hints |
| --- | --- |
| Navigation | Home / LayoutDashboard / ⌘H, Inbox / Inbox / ⌘I, Documents / File / ⌘D, Folders / Folder / ⌘F |
| Actions | New File / Plus / ⌘N, Copy / Copy / ⌘C, Delete / Delete / ⌫ |
| Account | Profile / User, Notifications / Bell, Help & Support / Info |
| Tools | Palette / Palette, Terminal / SquareTerminal, Globe / Globe |

Other desktop platforms use Control and Backspace. Keep each current row fully visible. Twelve Down presses reach Globe.

## 5. Variable-height rows

[Lower view](../../../../design/explorer-review/reference/light/19-command-page2.jpg) shows heading y908, description y931, frame y955–1164 and palette y972–1147.
“Each custom row keeps its own intrinsic height while the list remains virtualized.”

Source width is 380 pixels. Use the default field with divider at y1005. Align both labels and the detail at x522.
Highlight “Compact custom row” at y1027. Show “Expanded custom row” at y1081 and its muted extra-small detail at y1107.
“Its extra detail gives this row a different height.”
Use small labels. The first child has one unit of vertical padding. The second has four and a one-unit detail gap.
Reject equal heights, row icons, hidden detail, extra rows and clipping after Down.

## 6. Search panel

[Lower view](../../../../design/explorer-review/reference/light/19-command-page2.jpg) shows heading y1217, description y1240 and frame y1264–1329.
“A palette used as a search panel whose custom filter checks symbols before company names — try "a", "hk" or "tesla".”

The outlined button spans x640–754, y1281–1312. Center the dark “Search Stocks” label without an icon.
Reject an inline stock picker or a second trigger.
The source opens a borderless rounded palette with zero dialog padding and no close button.
Keep the palette 320 logical pixels high for Popular, loading, results and empty states.
Focus “Search stocks...” with Search on the left. Put Popular above the first five rows only for an empty query.
Keep symbol above muted company at left. Right-align price above signed change. Use small first lines and extra-small second lines.
Use a half-unit line gap and three units between columns. Use bullish theme color for gains and bearish for losses.
Reject mismatched columns, unsigned gains, stale results and clipped quotes.

| Query | Symbol | Company | Price | Change |
| --- | --- | --- | --- | --- |
| Popular | AAPL.US | Apple Inc. | 228.52 | +1.24% |
| Popular | NVDA.US | NVIDIA Corporation | 134.81 | -0.62% |
| Popular, tesla | TSLA.US | Tesla, Inc. | 251.44 | +3.18% |
| Popular | MSFT.US | Microsoft Corporation | 428.02 | +0.41% |
| Popular | AMZN.US | Amazon.com, Inc. | 186.33 | -1.07% |
| hk | 700.HK | Tencent Holdings Ltd. | 412.60 | +0.87% |
| hk | 9988.HK | Alibaba Group Holding Ltd. | 82.15 | -2.31% |
| hk | 3690.HK | Meituan | 128.90 | +1.66% |
| 600519.sh, full company name, shared suffix | 600519.SH | Kweichow Moutai Co., Ltd. | 1482.00 | -0.34% |
| 000858.sz, full company name, shared suffix | 000858.SZ | Wuliangye Yibin Co., Ltd. | 142.77 | +0.19% |

While loading, hide both old rows and the empty message. For zzz, center a size-eight Search above “No stock found.”
Use muted small text, a two-unit gap and six units of vertical padding. Reject a height change or confirmation.

## 7. Last confirmed

[Lower view](../../../../design/explorer-review/reference/light/19-command-page2.jpg) ends after Search panel. Reject a seventh section before confirmation.
“The value reported by the last on_confirm callback.”

After confirmation, use the shared heading, description, margins and outlined frame below Search panel.
Center one plain foreground value with no icon, badge, search or extra row. Keep it inside the frame.
Calendar and New File show “section 0, row 0”. Duplicate shows “section 0, row 1”. Tesla shows “TSLA.US”.
Replace the previous value. Reject an action label, a duplicate section or a changed result after Escape.

## Open visual checks

Neither image shows open dialogs, loading, filtered results, empty states, scrolled Account or Tools, or Last confirmed.
Their absolute positions, rendered font metrics and colors need new Kit captures. Narrow layouts and dark colors also lack references.
The desktop cases can compare named bounds, text, image paths, selection and relative text colors.
Review actual glyph shapes, font weight, border thickness, corner radii, highlights, muted shades and shortcut backgrounds visually.
Check clipping, wrapping, spinner motion, focus treatment, unseen extra elements and the page scroll position in the full gallery.
The tall test window measures inner scrolling. It cannot prove that the shorter page stays fixed.

## Manual comparison for stock search

1. Open the light Command gallery in Local mode at 1141 × 1399. Scroll to the lower view.
2. Align the Search panel frame with y1264–1329. Check its outline and the centered button against the lower image.
3. Open Search Stocks. Compare the five Popular rows with the table above.
4. Type `600519.sh`. During the 400 millisecond delay, check the spinner and the blank list. Reject a premature empty message.
5. Check one result for 600519.SH. Expect Kweichow Moutai Co., Ltd., 1482.00 and -0.34%.
6. Close with Escape. Reopen and type `kweichow moutai co., ltd.` including the final period. Expect the same single result.
7. Repeat with `000858.sz` and `wuliangye yibin co., ltd.` separately. Expect only 000858.SZ, Wuliangye Yibin Co., Ltd., 142.77 and +0.19%.
8. Reopen and type `co., ltd.`. Expect 600519.SH above 000858.SZ. Reject Popular, extra rows and a reversed order.
9. Compare -0.34% with the bearish style of -0.62%. Compare +0.19% with the bullish style of +1.24%.
10. Check the muted company names below the symbols. Reject wrapping, clipped punctuation, missing signs and misaligned right edges.
11. Repeat in signed Server mode. Record the mode, query, observed order, values and capture for each mismatch.

The two Kit images show the closed trigger only. Use [Kit stock data](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/command_story.rs#L261-L272) for quote values.
Use [stock rendering](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/command_story.rs#L550-L595) for alignment, type and color roles.
