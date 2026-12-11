# Add a todo

Add todo lets a user open the new-todo dialog, save a title, see a confirmation and find the item after a server restart.

## Sub-features

- `add-open` opens the new-todo dialog from the Add control.
- `add-save` stores the typed title on the server.
- `add-confirm` shows `Todo added` in `#notification`.
- `add-count` increases `#open-count`.
- `add-persist` shows the item after a server restart with the same store.
- `add-cancel` closes the dialog and changes no data.

## How to get to it (user POV)

- Open the printed `http://127.0.0.1:<port>/` address.
- Choose `Add` in the toolbar.
- Type a title in the `Todo title` field and choose `Add` in the dialog.
- Choose `Cancel` to close the dialog.

## Driving it with drive.mjs

Preconditions:

- `node .claude/skills/verify-ui_todo/scripts/doctor.mjs` exits 0.
- The store is a new SQLite file.

- **Open the dialog.** Choose `Add`. The script clicks `button[primal:onclick="host:open_add_dialog"]`. A `dialog:modal` element appears with an input.
- **Save a title.** Type `Verify add` and submit. The script sets `dialog:modal input`, sends an `input` event and clicks `dialog:modal .ewe-submit-button`. `#notification` reads `Todo added`.
- **Check the count.** The script reads `#open-count`. It reads `1 open todo`.
- **Check the store.** The script reads the SQLite tables. The stored title `Verify add` exists.
- **Check persistence.** The script stops the server, starts it again on the same store and reloads the page. The row `Verify add` is visible.
- **Cancel.** Open the dialog, type `Discard me` and choose `Cancel`. The dialog closes and `Discard me` is absent from the page and the store.
- **Proof.** The script writes `add-*.png` and `evidence.json` to `.verify/ui_todo/<run-id>/`.

Run: `node .claude/skills/verify-ui_todo/scripts/drive.mjs --feature add`.

## Gotchas

- The title input needs an `input` event. A value assignment alone does not reach the change handler.
- Wait for the ready line `Open http://127.0.0.1:<port>/`. Do not use a fixed sleep.
- `#open-count` reads `1 open todo` for one item and `N open todos` for other counts.
- The dialog is a modal element. Query it as `dialog:modal`, not as a plain `dialog`.
- A source rebuild first needs `ewe_ui browser-prepare`. The prebuilt binary avoids this step.
- The default store is `todo.sqlite3` in the current directory. Always pass `--store`.
