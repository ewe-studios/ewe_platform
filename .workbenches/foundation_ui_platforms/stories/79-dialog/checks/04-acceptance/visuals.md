# Dialog visual checks

Compare Local and signed Server with the four original Kit images. Use English and the matching theme.
The [scenarios](../../features/03-story.md#scenarios) define the actions. The [source index](../../research/01-source.md) identifies the Kit revision.

## Measured screenshot pixels

Each image measures 1141 × 1399 pixels. Coordinates start at the upper left. The ranges include both endpoints.
Compression and rounded corners can shift an edge by one pixel. Measure the straight part of each edge.

[Light top][L] and [dark top][D] show the same arrangement.
The navigation divider sits at x 254. The status bar begins at y 1370.
The page starts at x 271 with 16 pixels of space on each side of the content.
The large bold Dialog heading occupies y 61–83. The smaller muted line at y 99–111 reads “Present focused content above the current view.”
A horizontal rule at y 135 separates the fixed header from the scrolling page.
Options sits alone at the upper right, above Default. Do not move it into the Default box.

Each row below has one left-aligned medium heading and one smaller muted description.
The description starts about 23 pixels below the heading. The rounded outline starts 48 pixels below the heading.
Each outline spans x 271–1124. It contains one centered text button with a thin rounded outline and no icon.
The button is 32 pixels high. Leave 16 pixels inside each horizontal border above and below it.
The row pitch is 165 pixels. The first image clips the page after the Custom content heading.
[Light continuation][P] keeps the fixed header. Scrollable moves up 450 pixels. Its button remains visible at y 148–179.
Keep one vertical scrollbar on the right. Reject horizontal page overflow or a repeated section after scrolling.

| Order and section | Exact description | Heading top | Outline y | Button and x range |
| --- | --- | ---: | --- | --- |
| 1 [Default][L] | Compose form controls and footer actions. | 203 | 251–316 | Open Dialog 647–748 |
| 2 [Custom actions][D] | Replace the default footer actions. | 368 | 416–481 | Custom Buttons 635–760 |
| 3 [Scrollable][L] | Keep long content inside a fixed dialog size. | 533 | 581–646 | Scrollable Dialog 632–762 |
| 4 [Data table][L] | Embed a full interactive component. | 698 | 746–811 | Table Dialog 647–748 |
| 5 [Without title][L] | Render content without a heading. | 863 | 911–976 | Dialog without Title 624–770 |
| 6 [Padding][L] | Control spacing around dialog content. | 1028 | 1076–1141 | Custom Paddings 630–765 |
| 7 [Custom style][L] | Customize color, radius, and foreground. | 1193 | 1241–1306 | Custom Dialog Style 621–773 |
| 8 [Custom content][P] | Compose header, body, and footer explicitly. | 909 | 956–1021 | Custom Width (400px) 613–782 |
| 9 [Selectable text][P] | Embed selectable rich text. | 1073 | 1121–1186 | TextView Dialog 635–759 |

Use the light image for button widths. The dark image checks matching order and placement.
Light uses a white background, near-black type, gray secondary text and pale gray borders.
Dark uses a near-black background, light type, gray secondary text and dark gray borders.
Keep the button labels centered. Reject filled launchers, extra icons, missing descriptions and duplicated headings.

10. [Focus return check][P] ends the desktop page. The pale card spans x 506–889 and y 1235–1353.
    Its 384 × 119 pixel frame shares the section center at x 697.5.
    Keep its heading above “Type here, then open and close any dialog.”
    Place “Type before opening a dialog” in the left input. Place Run Action on its right.
    Both controls span y 1309–1340. The input spans x 519–776. Run Action spans x 785–876.
    The input measures 258 × 32 pixels. The button measures 92 × 32 pixels.
    Leave eight pixels between them and twelve pixels inside the left, right and bottom borders.
    Reject a full-width card, stacked controls at this width or a clipped button.

[Open Basic Dialog][O] dims the underlying gallery. The surface spans about x 347–794 and y 140–462.
Center it on the window, not the example column. Keep the title near x 364 and the Close cross near x 774.
The focused name field has a bright ring. The select and calendar icons sit on the right.
The lighter footer starts near y 397. Open Other Dialog sits left. Cancel and the bright Confirm button sit right.
Reject a shifted background, an undimmed page, a missing focus ring or an extra footer action.

## Kit source dimensions and states

Kit uses logical pixels (px). The spacing names below refer to Kit style methods.
The section container uses gap_6. Each outlined group adds mb_6. Heading and description use gap_1.
Use the theme's normal foreground and muted description color. Keep long content inside the available window.
The standard surface requests 448 px and starts one tenth of the window height from the top when space permits.
The following open states use source evidence. Only Basic Dialog has an open screenshot.

1. [Default][O] has zero outer padding. Use p_4 on the header and muted footer.
   The title “Basic Dialog” precedes “This is a basic dialog created using the declarative API.”
   The body starts with “This is a dialog dialog, you can put anything here.”
   Use gap_3 between the body, Your Name, Please select and Date of Birth. Use px_4 and pb_4.
   ChevronDown opens Option 1, Option 2 and Option 3 in order. Calendar belongs to Date of Birth.
   Use gap_2 between Cancel and Confirm. Other Dialog contains “This is another dialog.” and has minimum height 100 px.
   Escape closes only the upper layer. Keep the name, choice and date.
2. [Custom actions][L] centers TriangleAlert at size_8 inside a size_12 square with large rounded corners.
   Use the warning color over its 20 percent tint. Leave gap_3 before “Update successful, we need to restart the application.”
   Put outlined Later before primary Restart Now. Reject a generic Confirm button.
3. [Scrollable][P] requests 720 × 600 px. “Dialog with scrollbar” precedes the rendered Kit project readme.
   Scroll the document. Keep Cancel and Confirm reachable. Reject page movement or numbered filler rows.
4. [Data table][P] requests 800 × 600 px. Put “Dialog with Table” over “This is a dialog contains a table component.”
   Leave gap_3 before the table. Columns ID, Name, Email, Role and Status request 50, 150, 250, 150 and 100 px.
   Scroll 200 rows from 0 through 199. Row 199 reads “199”, “User 199”, “user-199@mail.com”, “User”, “Active”.
   Reject a file list or clipped final column without scrolling.
5. [Without title][P] starts directly with “This is a dialog without title, you can use it when the title is not necessary.”
   Reject a blank heading row or an added footer.
6. [Padding][P] uses p_3 on every side of “Custom Dialog Title” and the body.
   The body reads “This is a custom dialog content, we can use paddings to control the layout and spacing within the dialog.”
7. [Custom style][P] uses the theme's cyan surface, info_foreground text and radius_lg corners.
   Put “Custom Dialog Title” above “This is a custom dialog content.” Reject a plain surface.
8. [Custom content][P] requests 400 px. “Custom Width” precedes “This dialog has a custom width of 400px.”
   The body reads “Content area with custom width configuration, and the footer is used flex 1 button widths.”
   Center outlined Cancel and primary Done with equal flexible widths. Reject unequal buttons or overflow.
9. [Selectable text][P] uses the same header and footer padding as Default. The title reads “TextView Dialog”.
   The body reads “This is a dialog with a selectable TextView in it. This text should be selectable.”
   Keep Cancel and Confirm outside the selection. Reject copying the full message for a partial selection.
10. [Focus return check][P] uses max_w_96, p_3, gap_3, a one-pixel border, large corners and 45 percent muted fill.
    Use gap_1 for the heading and hint. Use gap_2 between the flexible input and fixed button.
    Hover Run Action to read “Verify actions still dispatch after a dialog closes.”

## Repeat the desktop focus check

Use the [light continuation][P] for the resting state. Repeat in both delivery modes at 1141 × 1399 pixels.
The image shows the prompt. The Kit source supplies the tooltip text. No capture shows the tooltip.

1. Scroll to the bottom. Leave the field empty. Check the heading, hint and control edges against the measurements above.
2. Read “Type before opening a dialog” in muted type. Check that the field has no entered value.
3. Hover over Run Action without clicking. Wait for one tooltip reading “Verify actions still dispatch after a dialog closes.”
4. Check that the tooltip stays inside the window. Check that no action notification appears.
5. Move away. The tooltip disappears. Scroll to Default, choose Open Dialog, then choose Cancel.
6. Check the focus indicator on Open Dialog before moving the pointer. Confirm that the dialog closes without a notification.
7. Return to the card. Repeat steps 2 through 4. Check that the prompt and tooltip match their original text.
8. Move away. Type “keep me” in the input. The prompt disappears. Open Basic Dialog and use its Close cross.
9. Verify focus on Open Dialog. Return to the card. Check that “keep me” remains without the prompt.
10. Choose Run Action once. Expect one “You have clicked the TestAction.” notification and the same draft.

The frame test reads the placeholder before opening and after Cancel. The hover test reads the accessible tooltip label.
Check the painted prompt, tooltip clipping, focus ring and notification count by eye. Save captures before and after dismissal.

## Checks that need a separate observation

- Compare actual glyph shapes, font weights, focus rings, borders, corner curves, theme colors and warning tint against Kit.
- Check the fixed header, clipping, scrollbar, page margins, overlay coverage and footer alignment during resize.
- Inspect the actual highlight, tooltip, calendar popup, last table row and readme ending. Check duplicate and extra items visually.
- Compare entrance opacity and distance across frames. A change in painted color alone cannot prove the opacity curve.
- Check the saved greeting in a component state test. Kit displays only the notification.
- Obtain separate evidence for dark lower sections, other open dialogs, menus and narrow layouts. The four images omit those states.

[L]: ../../../../design/explorer-review/reference/light/23-dialog.jpg
[P]: ../../../../design/explorer-review/reference/light/23-dialog-page2.jpg
[D]: ../../../../design/explorer-review/reference/dark/23-dialog.jpg
[O]: ../../../../design/explorer-review/reference/dark/23-dialog-open.jpg
