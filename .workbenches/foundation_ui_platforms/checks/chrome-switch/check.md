# Check the setting in Chromium

Install Chromium or Google Chrome on the machine that runs this check.
Run the command from the assigned worktree with its configured Cargo storage.

```sh
cargo test -p foundation_ui_native --features test-infrastructure --test integration \
  choose::chrome::chrome_changes_a_setting -- --ignored
```

The check opens an isolated browser and a loopback server. Both close after the case.
It uses the same Rust setting fixture as the [desktop contract checks](../../../../backends/foundation_ui_native/tests/acceptance/choose/desktop.rs).
The browser starts with a Hypertext Markup Language (HTML) document or a full frame from the server.
Both paths use the production script and one named Rust action.

The browser finds the switch by its accessible role and name.
Tab reaches the enabled switch. Space turns it on and the named reply keeps focus.
Touch turns it off. Each input sends one action and commits one change.
The locked switch stays off and sends no action.

Set `EWE_SWITCH_CAPTURES="$PWD/.artefacts/foundation-ui-platforms/switch"` to save four screenshots in the worktree.
The screenshots show enabled and locked states in the light and dark themes.
The test passed on macOS with headless Chrome.
Browser-local Rust, screen reader speech, and live mobile and desktop host checks remain open.
