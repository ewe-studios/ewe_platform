---
name: verify-ui_todo
description: "Drive the ui_todo web example in a real Chrome browser and capture proof. Use for changes in backends/foundation_ui_native/examples/ui_todo, or to prove add, complete, delete, filter, search or live-count behavior."
---

# Verify ui_todo

Drive the Todo example (`backends/foundation_ui_native/examples/ui_todo`) in a real Chrome browser.
Prove the user flow: add, complete, delete, filter, search and live count.
Capture screenshots, a JSON record and the stored rows.
Read [features/README.md](./features/README.md) first, then the matching feature file.

**Status:** draft. The author wrote this skill but did not run it.
Run `Doctor` and one feature before you trust the steps.
Record a failure in the feature file's `Gotchas`.

## Launch

The example needs a server and its browser assets.
The assets must sit next to the server binary.

Prebuilt pair (fastest, no build):

```sh
/Volumes/Outside/cargo-target/uat/ui_todo 127.0.0.1:0 --store /tmp/verify-todo/todo.sqlite3
```

The server prints `Open http://127.0.0.1:<port>/`.
The address must be a loopback address.
The server rejects other addresses.

Source build (slow, needs browser preparation):

```sh
cargo run --locked --profile uat -p ewe_ui -- browser-prepare --manifest-path backends/foundation_ui_native/examples/ui_todo/Cargo.toml
cargo run --profile uat -p ui_todo -- 127.0.0.1:0 --store /tmp/verify-todo/todo.sqlite3
```

Run `browser-prepare` before any outer build.
Without it, the `ui_todo` build script stops and asks for the browser assets.
The shared Cargo target holds a global lock. Wait for the lock.

Ready means the line `Open http://127.0.0.1:<port>/` appears.
A live process alone is not ready.
The server binds the socket only after its store opens.

## Doctor

Run one read-only check before you drive:

```sh
node .claude/skills/verify-ui_todo/scripts/doctor.mjs
```

The doctor checks the binary, the assets and Chrome.
It starts one server, fetches `/` and `/open-count`, then stops the server.
It prints JSON and exits 0 when the instance is worth driving.

## Drive

The drive helper starts its own server and Chrome:

```sh
node .claude/skills/verify-ui_todo/scripts/drive.mjs --feature all
```

Options:

- `--feature add|complete|delete|filter|search|live|all`. Default `all`.
- `--binary PATH`. Default `/Volumes/Outside/cargo-target/uat/ui_todo`.
- `--chrome PATH`. Default `/Applications/Google Chrome.app/Contents/MacOS/Google Chrome`.
- `--evidence DIR`. Default `.verify/ui_todo/<timestamp>/`.

Do not point the helper at an instance that you did not start.
The helper uses one port and one store per run.

Stable DOM handles:

- Add control: `button[primal:onclick="host:open_add_dialog"]`.
- Title input: `dialog:modal input`.
- Dialog submit: `dialog:modal .ewe-submit-button`.
- Confirmation: `#notification` text `Todo added`.
- Open count: `#open-count` text `N open todo` or `N open todos`.
- Row: `.ewe-checklist-row` with `.ewe-text` text.
- Complete control: `button[primal:onclick="server:toggle_todo"]`.
- Delete control: `button[primal:onclick="host:open_delete_dialog"]`.
- Delete confirm: `button[primal:onclick="host:submit_delete"]`.
- Filter: `#todo-filter`.
- Search: `#todo-search`.
- Boot flag: `window.todoReady === true`.

## Evidence

The helper writes to `.verify/ui_todo/<timestamp>/`:

- `*.png` screenshots for each step.
- `evidence.json` with the URL, the store path, each step result, the open count, the notification text and the SQLite row counts.
- `server.log` from the server process.

Proof standards:

- Exercise the real user path. Click the Add control, type in the title input and submit.
- Capture the action and the resulting state, not only the final screen.
- Check the side effect. Read the SQLite store, not only the DOM.
- Prove persistence. Add an item, restart the server on the same store and reload.
- Do not call a server endpoint as a substitute for the UI.

## Cleanup

The doctor and the drive helper kill only the processes that they start.
They remove their scratch directory.
They keep the evidence directory.
Never kill a process by name.
If a run leaves a server, read its port from `evidence.json` and stop that process.

## Helpers

- `scripts/doctor.mjs` is the read-only health check. Run `node .claude/skills/verify-ui_todo/scripts/doctor.mjs`.
- `scripts/drive.mjs` runs the user journey and captures evidence. Run `node .claude/skills/verify-ui_todo/scripts/drive.mjs --feature all`.

Both helpers use Node 24 built-ins only.
They import `node:child_process`, `node:fs/promises`, `node:http`, `node:sqlite` and the global `WebSocket`.
The `node:sqlite` import is optional. If it fails, the agent reads the store with the `sqlite3` command-line tool.
