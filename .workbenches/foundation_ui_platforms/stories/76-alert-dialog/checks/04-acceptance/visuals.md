# AlertDialog visual comparison

[Default Light, 1141 × 1399 pixels](../../../../design/explorer-review/reference/light/04-alertdialog.jpg) · [36 scenarios](gallery.feature) · [Kit story](check.md)

The application programming interface (API) example opens a dialog from the window.
“OK” is the confirmation label. Coordinates start at the upper left. Boxes give left, top, width and height.

## Measured image pixels

The sidebar ends at x 254. The main column has 16 pixels of space on each side.
The bold “AlertDialog” starts at x 271, y 61.
“Require a response before the user can continue.” starts at x 271, y 99. The divider sits at y 135.
The heading and description anchors below mark the top of visible letters, not line boxes.
Each complete white frame starts at x 271 and measures 854 × 66. The top edges repeat every 165 pixels.
The rounded gray outline is one pixel wide. Each button center lies near x 698, 33 pixels below its frame top.
The first seven buttons have 17 pixels above and below them, including the frame border.
The last visible frame starts at y 1358. The bottom bar covers the image from y 1370.
Use no inferred image coordinates below that cut.

## Kit source rules for all ten sections

Use the [pinned revision](../../research/01-source.md). See `crates/story/src/lib.rs` and `crates/component/src/dialog/`.
Each group has one left-aligned medium heading, one smaller muted description and one centered outlined trigger.
Use the Kit spacing scale at a 16-pixel root. Separate heading and description by 4 pixels.
The section margin and stack gap each add 24 pixels. The group wraps children and clips horizontal overflow.
Use dark text on white with a pale gray border. Only Delete Account has a red outline, red label and pale red fill.
No trigger has an icon. Keep each label on one line at this width.

All open states below come from source. No image shows an open dialog.
Dim the page. Center the white, rounded, shadowed surface horizontally. Start at one tenth of the usable window height.
Use a one-pixel theme border and 16 pixels of inner space unless the section overrides it.
Cap width and height inside the window margins. Wrap messages and scroll long content without losing the footer.
Use a semibold base-size title and smaller muted description. Preserve the exact strings below.
The default footer aligns buttons to the right with an 8-pixel gap. Standard confirmation uses default Cancel and primary OK.
Only Prevent close shows a close cross. Only Imperative API and Icon add message icons.
Use the Default Light danger red `#EF4444` and warning yellow `#EAB308` from the Kit theme.

The default surface width is 448 pixels. Icon requests 320 pixels with `.w(px(320.))`.
The styled AlertDialog stores that value in its style. The trigger copies the style and properties separately.
The Dialog renderer applies `.w(width)` after `.refine_style(&self.style)` in `dialog.rs` lines 835–851.
The test therefore expects the 448-pixel property. Verify this inference with an open Kit capture before accepting it.

## 1. Default

[Light image](../../../../design/explorer-review/reference/light/04-alertdialog.jpg) · Heading y 156, description y 179, frame y 203, button (644, 220, 108, 32).

“Compose the header, message, and footer actions.” Trigger “Discard Draft”.

Title “Discard unsaved changes?”. Body “Your edits since the last save will be permanently lost.”

Remove outer padding. Pad the header and muted footer by 16 pixels. Add a one-pixel top border to the footer. Put outlined Cancel before danger Discard. Cancel reports “Continuing to edit”. Discard reports “Draft discarded”.

## 2. Imperative API

[Light image](../../../../design/explorer-review/reference/light/04-alertdialog.jpg) · Heading y 321, description y 344, frame y 368, button (653, 385, 90, 32).

“Open an alert directly from the window.” Trigger “Delete File”.

Title “Delete File”. Body “Are you sure you want to delete this file? This action cannot be undone.”

Align a red Info icon to the top left of the title block with an 8-pixel gap. Put Cancel before danger Delete. Delete reports “File deleted”. Cancel gives no message.

## 3. Icon

[Light image](../../../../design/explorer-review/reference/light/04-alertdialog.jpg) · Heading y 486, description y 509, frame y 533, button (623, 550, 150, 32).

“Add a visual cue above the title.” Trigger “Request Permission”.

Title “Network Permission Required”. Body “We need your permission to access the network to provide better services. Please allow network access in your system settings.”

Center a 40 × 40 warning TriangleAlert above the title. Stack full-width primary Allow above outlined Deny with an 8-pixel gap. Allow reports “Thank you for allowing network access”. Deny gives no message.

## 4. Destructive

[Light image](../../../../design/explorer-review/reference/light/04-alertdialog.jpg) · Heading y 650, description y 674, frame y 698, button (637, 715, 121, 32).

“Use a destructive action for irreversible choices.” Trigger “Delete Account”.

Title “Delete Account”. Body “This will permanently delete your account and all associated data. This action cannot be undone.”

Give outlined Cancel and outlined danger Delete equal shares of the row. Delete reports “Your account has been deleted”. Cancel gives no message.

## 5. Without title

[Light image](../../../../design/explorer-review/reference/light/04-alertdialog.jpg) · Heading y 816, description y 839, frame y 863, button (616, 880, 164, 32).

“Render content without a heading.” Trigger “Continue without Title”.

Body “Continue with this action?”

Start with the body. Leave no title or empty title space. Both standard buttons close silently.

## 6. Custom footer

[Light image](../../../../design/explorer-review/reference/light/04-alertdialog.jpg) · Heading y 981, description y 1004, frame y 1028, button (620, 1045, 156, 32).

“Replace the default action row.” Trigger “Show Session Expiry”.

Title “Session Expired”. Body “Your session has expired due to inactivity.Please log in again to continue.”

Replace the entire standard row with one full-width primary Sign in. It closes and reports “Redirecting to login...”.

## 7. Custom content

[Light image](../../../../design/explorer-review/reference/light/04-alertdialog.jpg) · Heading y 1146, description y 1169, frame y 1193, button (642, 1210, 112, 32).

“Style header and footer regions independently.” Trigger “Install Update”.

Title “Update Available”. Body “A new version (v2.0.0) is available.This update includes new features and bug fixes.”

Use a muted footer with equal-width outlined Later and primary Update. Later reports “Update postponed”. Update reports “Starting update...”.

## 8. Keyboard

[Light image](../../../../design/explorer-review/reference/light/04-alertdialog.jpg) · Heading y 1311, description y 1334, frame y 1358. The button is below the crop.

“Disable keyboard dismissal when required.” Trigger “Review Notice”.

Title “Important Notice”. Body “Please read this important notice carefully before proceeding.”

Use one right-aligned primary Got It. Escape leaves the prompt unchanged. Got It closes silently.

## 9. Confirm mode

[Light image](../../../../design/explorer-review/reference/light/04-alertdialog.jpg) · Below the crop. Continue the same column and spacing after scrolling.

“Provide standard OK and Cancel actions.” Trigger “Open Confirmation”.

Title “Are you sure?”. Body “Continue with this action?”

Use the standard pair. Both buttons close silently. Outside presses leave the prompt open. Tab and reverse Tab stay inside.

## 10. Prevent close

[Light image](../../../../design/explorer-review/reference/light/04-alertdialog.jpg) · Below the crop. Continue the same column and spacing after scrolling.

“Callbacks can keep the dialog open.” Trigger “Close During Sync”.

Title “Sync in progress”. Body “Your changes are still syncing. The dialog remains open until syncing finishes.”

Place a small ghost Close cross at the upper right. Put Wait before primary Close. Close reports “Cannot close: Process still running”. Wait, Escape and the cross report “Waiting...”. Every path keeps the same prompt open.

## Rejection and evidence

Reject missing, repeated, reordered or extra sections, icons, actions and notifications.
Reject shifted frames, uneven margins, clipped text, overlapping buttons or any wrong size or alignment.
Reject a background action while a dialog is open. Reject success feedback after cancellation.
The two joined sentences in Session Expired and Update Available follow the Rust line continuations.

The simulated desktop extends the height to 2000 pixels. It allows two pixels of rounding for geometry.
Check the original crop and scrolling separately. Inspect the dark theme and narrow windows separately.
The image cannot establish lower trigger widths, open states, focus rings, animation or notification positions.
The driver cannot prove font weight, glyph rasterization, exact stroke, background fill, corner radius, shadows or overlay opacity.
It cannot count unnamed extra controls, duplicate callbacks or notifications, or inspect unsaved application data.
Check those details separately. Record each difference and keep missing captures open.
