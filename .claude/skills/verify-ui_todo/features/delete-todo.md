# Delete a todo

Delete todo lets a user remove an item after a confirmation dialog.

## Sub-features

- `delete-open` opens the confirmation dialog for one item.
- `delete-confirm` removes the item from the store.
- `delete-cancel` closes the dialog and keeps the item.
- `delete-count` updates `#open-count`.
- `delete-row` removes the row from the list.

## How to get to it (user POV)

- Add an item first.
- Choose `Delete` on the item row.
- Choose `Confirm` in the dialog, or choose `Cancel`.

## Driving it with drive.mjs

Preconditions:

- Add an item titled `Delete me`.
- The item row shows the text `Delete me`.

- **Open the dialog.** Choose `Delete`. The script clicks `button[primal:onclick="host:open_delete_dialog"]`. A `dialog:modal` element appears with the text `Delete this todo?`.
- **Cancel first.** Choose `Cancel`. The dialog closes and the row `Delete me` stays.
- **Confirm the delete.** Choose `Delete` again, then `Confirm`. The script clicks `button[primal:onclick="host:submit_delete"]`. The row `Delete me` disappears.
- **Check the count.** The script reads `#open-count`. It reads `0 open todos`.
- **Check the store.** The script reads the SQLite tables. The title `Delete me` is absent.
- **Proof.** The script writes `delete-*.png` and `evidence.json` to `.verify/ui_todo/<run-id>/`.

Run: `node .claude/skills/verify-ui_todo/scripts/drive.mjs --feature delete`.

## Gotchas

- The delete button carries the item identifier as its value. Find the row first, then the button inside it.
- The confirm button appears only after the delete dialog opens. Wait for `dialog:modal`.
- The row can show `Deleting…` while the server reply is pending. Wait for the row to disappear, not for a click.
- Cancel removes the dialog only. It does not roll back a pending delete. Do not cancel after you confirm.
- The store writes asynchronously. Read it after the row disappears.
