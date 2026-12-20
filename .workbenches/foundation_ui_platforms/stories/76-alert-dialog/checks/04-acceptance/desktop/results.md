# AlertDialog on macOS

[Gallery scenarios](../../../features/03-story.md#scenarios) · [Kit measurements](../kit/README.md)

The Foundation window measures 1141 by 923 points. It includes the Explorer header and navigation.
The isolated Kit window measures 1000 by 1750 logical pixels. Each image uses double scale.
Compare each prompt inside its border. The screenshots have different page origins.

## Gallery

[Top](Top.png) · [Scroll down 660 pixels](Scroll.png) · [Bottom](Bottom.png)

## Open prompts and outcomes

| Trigger | Kit | Foundation | Result |
| --- | --- | --- | --- |
| Discard Draft | [Reference](../kit/default.png) | [Open](draft-cancel.png) | [Cancel](draft-cancel-result.png) or [Discard](draft-confirm-result.png) |
| Delete File | [Reference](../kit/imperative.png) | [Open](file-confirm.png) | [Delete](file-confirm-result.png) |
| Request Permission | [Reference](../kit/icon.png) | [Open](permission-confirm.png) | [Allow](permission-confirm-result.png) |
| Delete Account | [Reference](../kit/destructive.png) | [Open](account-confirm.png) | [Delete](account-confirm-result.png) |
| Continue without Title | [Reference](../kit/untitled.png) | [Open](untitled-confirm.png) | [Confirm](untitled-confirm-result.png) |
| Show Session Expiry | [Reference](../kit/expiry.png) | [Open](session-confirm.png) | [Sign in](session-confirm-result.png) |
| Install Update | [Reference](../kit/update.png) | [Open](update-confirm.png) | [Later](update-cancel-result.png) or [Update](update-confirm-result.png) |
| Review Notice | [Reference](../kit/keyboard.png) | [Open](notice-confirm.png) | [Got It](notice-confirm-result.png) |
| Open Confirmation | [Reference](../kit/confirm.png) | [Open](confirmation-cancel.png) | [Cancel](confirmation-cancel-result.png) |
| Close During Sync | [Reference](../kit/sync.png) | [Open](sync-confirm.png) | [Close](sync-confirm-result.png), [Wait](sync-cancel-result.png) or [Cross](sync-cross-result.png) |

The synchronization prompt stays open on all three paths. Check the message in the top right of each result.
The white margin around the Update action row differs from the full gray footer in Discard Draft.

## Measurements

All 29 local images match their server images byte for byte.
Each dialog measures 448 logical pixels across.
Nine dialog heights match the Kit measurements after rounding to whole pixels.
Review Notice measures 129 pixels in Explorer and 128 in Kit. The two-pixel tolerance covers this difference.
The permission message uses three lines. The Allow button starts 176.5 pixels below the top edge.

The images show individual frames. They do not measure animation timing or prove callback counts.

## Narrow view

At 390 by 923 points, each of the 29 local captures matches its server capture.
The permission result fits on one line. The synchronization warning remains above the page.

- [Discard Draft](narrow-draft-confirm.png)
- [Request Permission](narrow-permission-confirm.png)
- [Install Update](narrow-update-confirm.png)
- [Blocked Close](narrow-sync-confirm-result.png)
