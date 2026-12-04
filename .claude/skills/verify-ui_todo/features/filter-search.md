# Filter and search

Filter and search let a user narrow the list by state or by title text.

## Sub-features

- `filter-all` shows every item.
- `filter-open` shows only open items.
- `filter-done` shows only done items.
- `search-match` shows items whose title contains the query.
- `search-clear` restores the filtered list.

## How to get to it (user POV)

- Add two items, `Keep me` and `Finish me`.
- Complete `Finish me`.
- Choose `All`, `Open` or `Done` in the filter control.
- Type in the `Search todos` field.

## Driving it with drive.mjs

Preconditions:

- The store has `Keep me` open and `Finish me` done.
- The page shows both rows.

- **Done filter.** Choose `Done`. The script clicks the `Done` button in `#todo-filter`. The page shows `Finish me` and does not show `Keep me`.
- **Open filter.** Choose `Open`. The script clicks the `Open` button. The page shows `Keep me` and does not show `Finish me`.
- **All filter.** Choose `All`. The page shows both rows.
- **Search match.** Type `Keep` in `#todo-search`. The script sends `input` and `change` events. The page shows `Keep me` and does not show `Finish me`.
- **Search clear.** Clear the query. The page shows both rows again.
- **Proof.** The script writes `filter-*.png`, `search-*.png` and `evidence.json` to `.verify/ui_todo/<run-id>/`.

Run: `node .claude/skills/verify-ui_todo/scripts/drive.mjs --feature filter`.

## Gotchas

- The filter is local to the browser. The open count still counts every open item in the store.
- Search matches titles only. It does not match status text.
- Search is case-insensitive. Assert the row presence, not the query case.
- The search field is `#todo-search`. It is an input, not a button.
- A filter change does not touch the server. Do not wait for a network reply.
- Clear the query before you prove a filter state again.
