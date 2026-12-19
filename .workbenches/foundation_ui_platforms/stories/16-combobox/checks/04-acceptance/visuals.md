# Combobox visual checks

## Measured light captures

Both images measure 1141 × 1399 pixels. Coordinates start at the upper left. Ranges include both ends.
The sidebar ends at x 254. The header ends at y 135. The bottom bar starts at y 1370.
The bold black Combobox title starts near (271, 60). The gray subtitle starts near (271, 100).
It reads “An autocomplete input paired with a searchable dropdown list.”
Keep the header fixed between views. Scroll the section column vertically.

Each row below inherits these measurements. Align its gray heading and smaller description at x 271.
The first two vertical ranges show visible text ink. The next two show border edges.
Use white rounded frames with thin light gray borders at x 271–1124. Leave 16 pixels on each side.
Center each rounded white trigger at x 558–837. Leave 17 pixels above and below.
The 14 picker frames measure 854 × 66 each. Each trigger measures 280 × 32.
The Values frame measures 854 × 162 and has no trigger. Successive frames start 157 pixels apart within each image.
Start content about 11 pixels inside the trigger. Center text vertically. Use gray prompts and dark selections.
Place a small gray down chevron near x 819 except where the table excludes it.
Keep the initial content on one line. Show no open list on entry.

| Order and section | Heading | Description | Frame | Trigger | Exact description | Initial content | State and exceptions |
|---|---|---|---|---|---|---|---|
| 1. [Default](../../../../design/explorer-review/reference/light/18-combobox.jpg) | 155–167 | 179–189 | 203–268 | 220–251 | Search and choose one option. | Select framework... | Enter confirms one match. Escape preserves the old value. |
| 2. [Multiple](../../../../design/explorer-review/reference/light/18-combobox.jpg) | 312–327 | 336–346 | 360–425 | 377–408 | Select more than one option. | Select frameworks... | Keep Next.js and Remix checked together. |
| 3. [Groups](../../../../design/explorer-review/reference/light/18-combobox.jpg) | 471–484 | 493–503 | 517–582 | 534–565 | Organize results into groups. | Apples | Show Apples in black. Tea replaces it. Disable Broccoli and Coffee. |
| 4. [Disabled items](../../../../design/explorer-review/reference/light/18-combobox.jpg) | 626–638 | 650–660 | 674–739 | 691–722 | Keep unavailable options visible. | Select item... | Keep Bananas and Broccoli visible but disabled. |
| 5. [Icons](../../../../design/explorer-review/reference/light/18-combobox.jpg) | 787–795 | 807–817 | 831–896 | 848–879 | Show icons in options and the trigger. | Select industry category | Truncate the label before the caret. Show Heart before Healthcare after selection. |
| 6. [Check icon](../../../../design/explorer-review/reference/light/18-combobox.jpg) | 940–952 | 964–974 | 988–1053 | 1005–1036 | Replace the default selection mark. | Select framework... | Only the selected Remix row gets CircleCheck. |
| 7. [Footer](../../../../design/explorer-review/reference/light/18-combobox.jpg) | 1099–1109 | 1121–1131 | 1145–1210 | 1162–1193 | Add an action below the option list. | Harvard University | Show Harvard University in black. Put Plus before New university below the list. |
| 8. [Custom trigger](../../../../design/explorer-review/reference/light/18-combobox.jpg) | 1254–1269 | 1278–1288 | 1302–1367 | 1319–1350 | Render custom trigger content. | Select framework | Lead with Palette. Use a rounded primary pill for Remix after selection. |
| 9. [Badges](../../../../design/explorer-review/reference/light/18-combobox-page2.jpg) | 178–193 | 202–212 | 226–291 | 243–274 | Show removable selected badges. | React × then +1 | One outlined chip has Close. The muted +1 has no border or Close. |
| 10. [Maximum selections](../../../../design/explorer-review/reference/light/18-combobox-page2.jpg) | 335–347 | 359–369 | 383–448 | 400–431 | Limit how many items can be selected. | Select up to 2 frameworks | Start empty. Disable the other eight rows after two choices. |
| 11. [Pinned items](../../../../design/explorer-review/reference/light/18-combobox-page2.jpg) | 492–504 | 516–526 | 540–605 | 557–588 | Keep required items selected. | Select framework... | Keep the prompt despite two locked checks. |
| 12. [Rich items](../../../../design/explorer-review/reference/light/18-combobox-page2.jpg) | 649–661 | 673–683 | 697–762 | 714–745 | Render supporting content in option rows. | Select framework... | Only Next.js has Featured. Put the selected check between label and badge. |
| 13. [Overflow](../../../../design/explorer-review/reference/light/18-combobox-page2.jpg) | 806–818 | 830–840 | 854–919 | 871–902 | Collapse selections after a visible limit. | React, Angular, +3 more | Three outlined chips wrap together. Mute the last label. No caret or Close. |
| 14. [Count](../../../../design/explorer-review/reference/light/18-combobox-page2.jpg) | 965–975 | 987–995 | 1011–1076 | 1028–1059 | Summarize selections as a count. | 6 frameworks selected | Use a white digit in a red circle before the black label. No caret. |
| 15. [Values](../../../../design/explorer-review/reference/light/18-combobox-page2.jpg) | 1120–1132 | 1144–1154 | 1168–1329 | None | Read selected values from each delegate. | Four lines below | No picker or icons. Keep the four reports on separate lines. |

Values starts near x 445. The four lines start at y 1191, 1225, 1259 and 1293.

```text
basic: []
grouped: ["Apples"]
multi_badges: ["React", "Angular"]
multi_count: ["React", "Nextjs", "Angular", "VueJS", "Django", "Astro"]
```

## Kit source dimensions and open states

See [source evidence](../../research/01-source.md). The story uses 280 logical pixels for each picker and full width for Values.
The section wrapper in `crates/story/src/lib.rs` uses medium headings, extra-small muted descriptions and `gap_1`.
It uses `mb_6` between sections with the outer column's `gap_4`. It clips horizontal overflow.
The Count circle has height 16, minimum width 16 and text size 10 in logical pixels.
Use extra-small text and half-radius corners for badge outlines. Use `gap_1` between overflow chips.
Place Search… above results. Use small muted Cpu, Heart, Globe, BookOpen and Star in industry order.
Use an extra-small muted Check before Featured. Show Inbox at 28 logical pixels for empty results.
Check the [actions and option sets](../../features/03-story.md#scenarios) separately. Both captures show closed controls.

## Footer review

Repeat these steps in Local and in-process Server modes. Record the mode, selected label and visible rows.
Use the [first light image](../../../../design/explorer-review/reference/light/18-combobox.jpg) for the closed state.

1. Open a fresh panel. Locate Footer below Check icon and above Custom trigger.
2. At the image scale, compare row 1178. The frame edges are x 271 and 1124.
3. Check the trigger edges at x 558 and 837. Harvard University starts near x 570.
4. Check the gray chevron near x 819. Reject a clear button or the prompt “Select university”.
5. Open Footer. Check Search… above Harvard University, MIT, Stanford and Cambridge in that order.
6. Check the thin top divider and padded footer. A full-width ghost button aligns Plus and New university left.
7. Select Harvard University again. The list closes. Reopen it and verify only Harvard University has a check.
8. Type Northbridge College. Verify that no choice remains visible. The trigger still shows Harvard University.
9. Check the centered Inbox below the query. Expect a muted icon at 60% opacity with vertical padding.
10. Check that Plus and New university remain below Inbox. Reject an extra empty-result label.
11. Press Escape. Check the closed trigger for Harvard University and the chevron. Inbox must disappear.

### Source check for the unused prompt

The gallery has no action that clears Footer. An empty result list keeps the selection.
Use the [story and component links](../../research/01-source.md) to check these details manually.

1. Inspect `combobox_story.rs` lines 405–413. Verify that the initial index selects Harvard University.
2. Inspect lines 639–675. Verify the exact placeholder `Select university` and the separate search prompt `Search…`.
3. Check that Footer omits `.cleanable(true)`. In `component/src/combobox.rs`, verify `cleanable: false` at line 97.
4. Check lines 423–446. Single selection replaces the value even when the user chooses the same row.
5. Inspect `default_trigger_body` at lines 580–593. Only an empty selection displays the placeholder.

Record the prompt as source evidence only. Neither image shows an empty Footer selection.

## Manual checks

Reject missing, extra, repeated or reordered sections, rows, icons, labels or report lines.
Reject stretched or displaced controls, clipped text, horizontal scrolling, incorrect gaps and misplaced marks.
The desktop checks cannot verify font weight, glyph shapes, exact colors, corner radii, border paint or text clipping.
Compare these manually. Also check fixed chrome, absolute scroll anchors, extra unnamed nodes, wrapping and focus paint.
The images do not establish dark colors, narrow layout or open popup coordinates. Inspect those states separately.
