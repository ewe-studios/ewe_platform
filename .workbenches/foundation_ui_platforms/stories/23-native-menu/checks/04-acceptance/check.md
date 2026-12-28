# NativeMenu gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/native_menu_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/47-nativemenu.jpg)

Use the [measured visual guide](visuals.md) for each section.
Run the desktop cases (`backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/native_menu/desktop.rs`) in Local and signed Server modes.
The twelve desktop cases cover the following examples. Each row lists the observations in test order.
The driver (`backends/foundation_ui/examples/component_explorer/tests/infra/simulated_native_menu.rs`) reads named controls on the simulated desktop.
Record the native checks separately. Product verification remains pending.

Run the [macOS keyboard focus check](visuals.md#verify-keyboard-focus-with-the-macos-system-menu) after the simulated cases.

## Map examples to desktop cases

| Desktop case | Gallery examples |
| --- | --- |
| `open_native_menu` | Open NativeMenu → Primary click in Builder API → Primary click in Menu Items |
| `right_click_builder` | Right-click Right-click here |
| `choose_word_wrap` | Choose Word Wrap → Reopen the builder after clearing Word Wrap |
| `open_more` | Open More |
| `open_edit` | Open its Edit menu → Expand Share → Choose Email |
| `choose_open_menu` | Choose Open Menu → Dismiss Dropdown → Inspect the builder after dismissal |
| `read_descriptions` | Compare the visible headings and descriptions |
| `clear_in_builder` | Clear Word Wrap in the builder → Inspect Dropdown after clearing Word Wrap |
| `enable_in_dropdown` | Enable Word Wrap in Dropdown → Inspect the builder after enabling Word Wrap |
| `inspect_open_recent` | Inspect the first level of Open Recent |
| `open_github_once` | Open Github once |
| `reject_disabled_item` | Reject Disabled item from the keyboard → Reject Disabled item from the pointer |

Record the keyboard result before the pointer click. The current driver checks keyboard rejection immediately.
It reads the full menu and link results only after the click. Inspect the intermediate state manually in both modes.
Fail the keyboard example if the menu closes, the check changes or any action fires before the click.
Verify the pointer example separately. A later unchanged result cannot establish the earlier state.

## Recorded verification

Date: 2026-12-24. Host: macOS (`1141 × 1399` simulated desktop target).

### Commands run

- `CARGO_HOME=/Volumes/MacSSD/worktrees/foundation_ui/cache cargo clippy --locked -p foundation_ui --no-deps --features stories --tests -- -D warnings` — Pass (0 warnings).
- `CARGO_HOME=/Volumes/MacSSD/worktrees/foundation_ui/cache cargo test --locked -p component_explorer --all-features --test desktop_headless -- native_menu:: settings:: --test-threads=8` — Pass (86 passed, 0 failed; includes all 26 `NativeMenu` cases across Local and in-process signed Server modes).
- `CARGO_HOME=/Volumes/MacSSD/worktrees/foundation_ui/cache cargo test --locked -p component_explorer --test integration -- server_sessions::toolbar_and_menus` — Pass (4 passed, 0 failed; includes `signed_native_menu_shares_word_wrap_and_keeps_disabled_item_inert`).

### Wired suites

- Desktop acceptance suite ([native_menu](../../../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/native_menu/mod.rs)): Pass (26 passed, 0 failed across all 12 Story 23 cases and the sidebar `menu` case in `desktop_local` and `desktop_in_process_server`).
- External signed Server session test ([toolbar_and_menus.rs](../../../../../../backends/foundation_ui/examples/component_explorer/tests/integration/server_sessions/toolbar_and_menus.rs)): Pass (`signed_native_menu_shares_word_wrap_and_keeps_disabled_item_inert` verifies `Panel::open("NativeMenu")`, disabled `nm-item-disabled-item`, shared `nm-item-word-wrap` state, and `More -> project-c`).

### Open items

- Add `nm-item-github` (`https://github.com`) to `desktop_assets.rs` `launch_assets()` for the live desktop binary (already registered in the acceptance driver).
- Run the manual native menu and macOS system menu focus checks.
