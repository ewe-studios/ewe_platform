# Complete a todo

Complete todo lets a user mark an item done, change its count and reopen it.

## Sub-features

- `complete-toggle` marks an open item done.
- `complete-reopen` returns a done item to open.
- `complete-count` updates `#open-count`.
- `complete-filter` includes the item in the Done filter.
- `complete-persist` keeps the state after a reload.

## How to get to it (user POV)

- Add an item first.
- Choose `Complete` on the item row.
- Choose `Reopen` on the same row to return it to open.

## Driving it with drive.mjs

Preconditions:

- Add an item titled `Complete me`.
- The item row shows the text `Complete me`.

- **Complete the item.** Choose `Complete`. The script clicks the row button `button[primal:onclick="server:toggle_todo"]`. The row button text changes to `Reopen`.
- **Check the count.** The script reads `#open-count`. It reads `0 open todos`.
- **Check the Done filter.** Choose `Done`. The script clicks `#todo-filter` with text `Done`. The row `Complete me` stays visible.
- **Reopen the item.** Choose `Reopen`. The script clicks the same row button again. The button text changes to `Complete`.
- **Check the count again.** The script reads `#open-count`. It reads `1 open todo`.
- **Check persistence.** Reload the page. The row still shows `Complete`.
- **Proof.** The script writes `complete-*.png` and `evidence.json` to `.verify/ui_todo/<run-id>/`.

Run: `node .claude/skills/verify-ui_todo/scripts/drive.mjs --feature complete`.

## Gotchas

- The row button text is the next action, not the state. `Complete` means the item is open. `Reopen` means the item is done.
- Find the row by `.ewe-checklist-row` and its `.ewe-text`. Do not use row order.
- The count label changes between `todo` and `todos`. Match both forms.
- A toggle and a filter click can race the server reply. Wait for the row text, then the count.
- The store writes asynchronously. Wait for the confirmation state before you read the store.
