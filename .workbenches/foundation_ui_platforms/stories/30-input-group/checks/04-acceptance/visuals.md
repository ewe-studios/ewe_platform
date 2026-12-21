# Input Group visual checks

[Light Kit image](../../../../design/explorer-review/reference/light/37-input-group.jpg) · [Kit files](../../research/01-source.md) · [Actions](../../features/03-story.md#scenarios)

## Measured image pixels

The light image measures 1141 × 1399 pixels. Coordinates start at the top left. Ranges include the first pixel and exclude the end coordinate. Allow one pixel for edge rounding.
The sidebar ends at x 254. The title “Input Group” starts near (271, 61).
The description starts near (271, 100). The description reads “Compose inputs and textareas with icons, text, actions, and toolbars in one frame.” The header rule sits at y 135.
The selected sidebar row spans x 12–242 near y 611–639. The status bar starts near y 1370.
The white cards span x 271–1125. Their fields share x 506–890 and a center near x 698.
Each regular frame measures 384 × 32. The two block frames measure about 384 × 71.
The first four rows below give heading tops, card edges and field tops.
Later sections lie outside this capture. Their links show the common style only.

### Verify the painted edges

Read the original image at full size. The following pixel indices include both painted edges.
At y 217, the card edges cross x 271 and 1124. The field edges cross x 506 and 889.
At x 750, the four cards cross these rows.

| Card | First and last painted rows | Height in pixels |
| --- | --- | --- |
| Default | 184 and 249 | 66 |
| Alignment | 341 and 812 | 472 |
| Icons | 904 and 1065 | 162 |
| Text | 1157 and 1366 | 210 |

The first field starts 17 pixels below the card top. The Icons and Text fields have 16 clear pixels between frames.
Alignment has 62 clear pixels between frames for labels and descriptions.
The first three Alignment frames end on rows 414, 508 and 641. The fourth ends on row 774.

## Source dimensions and rules for every row

A root em (rem) equals the root font size. The conversions here assume 16 pixels per rem.
Use the Kit story section in `crates/story/src/lib.rs` and the component rules in `input/group.rs` and `sizing.rs`.
Stack outlined, large-radius cards with a 1.5 rem bottom margin and a 1 rem parent gap.
Use medium headings above each card. Put muted extra-small descriptions 0.25 rem below the heading.
Center a full-width column up to 24 rem wide. Keep 1 rem between groups.
Shrink the column at narrow widths. Hide horizontal overflow at the card. Scroll vertically to later sections.
Use one rounded, one-pixel input border, transparent normal fill, foreground text and no inner shadow.
Default inputs use small text and a 2 rem height. Center inline items vertically.
Keep 0.375 rem at the outer inline edge and 0.5 rem on the adjacent input edge.
Use medium-weight muted additions with a 0.5 rem gap. Block additions span the frame with 0.5 rem outer vertical padding.
Use 1 rem standalone icons. Compact icon buttons measure 1.5 rem square. Small buttons measure 2 rem high.
Multiline controls start at a minimum of 4 rem. Wrap and scroll text inside the editor without moving its toolbar over text.
Use the theme ring on focus. Use danger borders for invalid fields, including disabled fields.
Use half opacity for disabled groups. Reject duplicate borders, clipped controls, overlaps, misplaced icons and extra or missing rows.
Reject changed order, spacing, side, scale, color, labels or punctuation. A placeholder leaves the value empty.

## Compare each section in this order

| Section and light reference | Source content, placement and state |
| --- | --- |
| [Default](../../../../design/explorer-review/reference/light/37-input-group.jpg) | No section description. Heading 155. Card 184–250. Field 201. Search leads “Search components…”. “12 results” trails. Show only the count. |
| [Alignment](../../../../design/explorer-review/reference/light/37-input-group.jpg) | “Place addons before, after, above, or below the control.” Heading 294. Card 341–813. Fields 383, 477, 571, 704. Stack Inline start, Inline end, Block start and Block end. Use “A leading search icon.” and “A trailing icon with a masked input.” below the inline groups. Use “The header is inside the shared frame.” and “The unit sits below the single-line input.” below the block groups. Search leads “Search…”. EyeOff trails masked “Enter password”. “Full Name” sits above “Enter your full name”. “USD” sits below “0.00”. |
| [Icons](../../../../design/explorer-review/reference/light/37-input-group.jpg) | “Leading, paired, and multiple trailing icons.” Heading 857. Card 904–1066. Fields 921, 969, 1017. Inbox leads “Enter your email”. User and Check surround “ada”. Star then Info follow “gpui-kit.com”. |
| [Text](../../../../design/explorer-review/reference/light/37-input-group.jpg) | “Leading and trailing text share the input frame.” Heading 1109. Card 1157–1367. Fields 1174, 1222, 1270, 1318. Show “https://”, “gpui-kit.com”, Star. Toggle Star to primary. Show “$”, “0.00”, “USD”. Surround “example” with “https://” and “.com”. Append “@company.com” to “Enter your username”. |
| [Buttons](../../../../design/explorer-review/reference/light/37-input-group.jpg) | “Multiple native actions retain their own behavior and focus.” Read-only “https://gpui-kit.com” precedes Copy URL and Select all. Copy changes to Check. Eye trails “Enter password”. EyeOff follows reveal. |
| [Tooltips](../../../../design/explorer-review/reference/light/37-input-group.jpg) | “Compact help triggers keep the explanation beside its field.” Info trails masked “Enter password” and “Your email address”. Show “Use at least 8 characters.” and “Used for notifications about this workspace.” respectively. |
| [Dropdown menus](../../../../design/explorer-review/reference/light/37-input-group.jpg) | “Menus act on the filename or choose the search scope and country code.” More follows “notes.txt”. List Copy filename, Reset filename, Clear filename. Documentation follows “Enter search query”. List Documentation, Blog posts, Changelog. +1 leads “Phone number”. List +1, +44, +46. Show carets on the last two triggers. |
| [Popover](../../../../design/explorer-review/reference/light/37-input-group.jpg) | “A native popover keeps contextual details attached to its trigger.” Info and “https://” precede “gpui-kit.com”. Anchor an 18 rem small-text panel with 0.5 rem gaps. Show semibold “Address details”, the full address and “The protocol prefix stays separate from the editable hostname.” |
| [Labels and descriptions](../../../../design/explorer-review/reference/light/37-input-group.jpg) | No section description. Place “Username” above @ and “username”. Show “Clicking the @ addon focuses the input.” below. Place foreground Email and Info above “you@example.com”. Show “We'll use this address for workspace notifications.” on help. |
| [Text and icon actions](../../../../design/explorer-review/reference/light/37-input-group.jpg) | “Use larger buttons for a clear text action; keep secondary actions compact.” Show “Input Group” above small Clear, secondary Reset and right-aligned Copy project name (Copy icon). Clear reveals “Enter a project name”. |
| [Keyboard shortcut and loading](../../../../design/explorer-review/reference/light/37-input-group.jpg) | No section description. Use “A leading search icon.” and “A trailing icon with a masked input.” below the inline groups. Use “The header is inside the shared frame.” and “The unit sits below the single-line input.” below the block groups. Search leads “Search…”. Enter key trails. Insert “Submitted search: Calendar” below after submission. A small spinner leads read-only “Searching…”. “Please wait…” trails. |
| [Spinner placement](../../../../design/explorer-review/reference/light/37-input-group.jpg) | “Progress can lead, trail, or sit next to status text.” Keep three read-only rows. A small spinner follows “Searching…”, precedes “Processing…” and follows “Saving changes…” plus “Saving…”. |
| [Validation and disabled](../../../../design/explorer-review/reference/light/37-input-group.jpg) | No section description. Info leads “you@example.com”. Leave 0.5 rem before muted “Validation comes from the application's field value.” Replace it with danger “Enter an email address such as you@example.com.” on error. Search icon and Search surround disabled “Unavailable”. Under disabled “Invalid saved value” retain danger “The error remains visible while editing is unavailable.” |
| [Textarea variants](../../../../design/explorer-review/reference/light/37-input-group.jpg) | No section description. Use three rows each. Without addons shows “Enter your text here…” and “The text viewport owns wrapping and scrolling.” Put “Ask, search, or chat…” above “Write your question…”. Put “120 characters left” below “Enter your message”. Invalid shows “Write a short summary…” and “Enter a summary to clear the error.” Disabled shows “This textarea is disabled.” above Post with “Text and addon actions are unavailable.” |
| [Textarea toolbars](../../../../design/explorer-review/reference/light/37-input-group.jpg) | No section description. Place File and script.js opposite Copy script above four rows containing `console.log('Hello, GPUI Kit!');`. Place “Run count: 0” opposite secondary Run below. Separate both bars with one-pixel rules. |
| [Comment composer](../../../../design/explorer-review/reference/light/37-input-group.jpg) | “Cancel clears the draft; Post keeps the submitted text below the composer.” Show “Share your thoughts…” across three rows. Put “0 characters” opposite small Cancel and primary Post below. Disable both initially. Show “Posted: Hello” below after posting. |
| [Auto-growing textarea](../../../../design/explorer-review/reference/light/37-input-group.jpg) | “The textarea keeps its own typography; the footer holds a primary submit action.” Use base-size monospace “An automatically growing textarea…” across one to eight rows. Put Plain text opposite primary Submit with ArrowUp below. Disable blank submission. Show “Submitted: Hello” below. |
| [Form composition](../../../../design/explorer-review/reference/light/37-input-group.jpg) | “Use Field and GroupBox to keep labels, descriptions, and the save action together.” Group Contact details above Display name and Ada Lovelace, then Email and Inbox before ada@example.com. Place “Shown in this example only.” below. Right-align primary Save contact. Show “Saved: Ada Lovelace — ada@example.com” below. |
| [Chat textarea](../../../../design/explorer-review/reference/light/37-input-group.jpg) | “The retained textarea grows with the message; its actions remain below it.” Grow “Write a message…” from two to six rows. Put File and notes.txt above only when attached. Put “0/280” opposite Plus and primary Send below. Disable blank or excessive messages. Show “Sent: Hello” below. |
| [Sizes](../../../../design/explorer-review/reference/light/37-input-group.jpg) | No section description. Stack “xs input”, “sm input”, “md input”, “lg input”. Use 1.25, 1.5, 2 and 2.75 rem heights. Use extra-small, small, small and base text. Keep one leading Search of the same size on each row. |

## Manual evidence still required

Check placeholder text, the exact submitted-search announcement count and full keyboard focus traversal.
Compare painted font metrics, weights, exact theme colors, radius, border thickness, ring opacity and focus transitions.
Compare the sidebar, header, status bar, card margins, inner padding, wrapping and narrow-width clipping.
Inspect spinner motion, tooltip delays, menu dismissal, caret drawing and keyboard hints.
Check maximum growth, inner scrolling and toolbar clearance with long drafts.
Check disabled action dispatch counts in a recorder. A retained value alone cannot prove zero dispatches.
Check for unexpected unnamed controls and duplicated sections. Named bounds alone cannot exclude them.
Capture the last sixteen sections and the dark theme separately. The current Kit image supplies no pixels for them.


## Manual comparison procedure

1. Open the English Input Group page in Local mode on the Mac. Select the default light theme.
2. Set the content capture to 1141 × 1399 pixels. Return to the top. Leave the fields unfocused.
3. Capture the full page viewport. Compare the painted edge rows above at the original scale.
4. Trace each field perimeter. Reject gaps, double frames and extra lines around individual editors or additions.
5. Compare each leading and trailing icon with the named symbol in the table. Reject blank or cropped glyphs.
6. Check the first Search icon center near (521, 217). Check Star and Info near (851, 1033) and (875, 1033).
7. Check that Full Name stays above its placeholder. Check that USD stays below 0.00 inside the same frame.
8. Focus each editable field. Confirm one group ring. Move focus to Copy URL and Select all separately.
9. Confirm each button shows its own focus. Confirm the field retains its address. Check the disabled error stays visible.
10. Scroll to Buttons. Capture each remaining section with its heading, description, complete controls and lower border.
11. Use separate, overlapping captures for tall sections. Preserve a common visible row to show continuity.
12. Repeat each menu, tooltip, attachment and submission action from the table. Capture the initial state and each resulting state.
13. Compare each capture with the same Kit section and state. Record the mode, theme, section, filenames and differences.
14. Repeat in signed Server mode. Repeat both modes with the dark theme and at the narrow review width.
15. Keep each comparison open until a matching Kit capture exists. The first four cards cannot establish later section positions.
