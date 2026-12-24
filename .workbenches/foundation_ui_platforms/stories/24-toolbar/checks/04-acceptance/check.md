# Toolbar gallery review

[17 scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toolbar_story.rs)

Compare [the original light capture](../../../../design/explorer-review/reference/light/81-toolbar.jpg) with the [section measurements](visuals.md).
Use a fresh English window for each scenario.
Run the desktop cases (`backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/toolbar/mod.rs`) in Local and in-process Server modes.
Read the cases in scenario order. Expect 17 results per mode.
Record each failure with its action, expected value and actual value. Missing targets fail the case.
Check external signed Server delivery separately. An in-process run cannot establish that result.
Record manual observations for each [remaining visual check](visuals.md#evidence-still-required).

## Follow-up checks in the desktop cases

- After Choose XSmall, select Small. Check the size label and mark. Restore Medium and verify the original heights and values.
- After Try to open Market, clear Disabled. Open Market and check all four choices in their original order.

## Recorded desktop results

Date: 2026-12-23. Host: macOS headless GPUI desktop (`1141 × 1399`).

### Commands

- `CARGO_HOME=/Volumes/MacSSD/worktrees/pr-fix-color-picker/cache cargo check --locked -p foundation_ui --no-default-features --features components` — passed.
- `CARGO_HOME=/Volumes/MacSSD/worktrees/pr-fix-color-picker/cache cargo test --locked -p foundation_ui --features components --test toolbar_tests` — 5 passed, 0 failed.
- `CARGO_HOME=/Volumes/MacSSD/worktrees/pr-fix-color-picker/cache cargo clippy --locked -p component_explorer --no-deps --all-features --tests -- -D warnings` — passed.
- `CARGO_HOME=/Volumes/MacSSD/worktrees/pr-fix-color-picker/cache cargo test --locked -p component_explorer --all-features --test desktop_headless toolbar:: -- --test-threads=16` — 44 passed, 0 failed (18 Story 24 cases and 4 Story 25 cases per mode).

### External signed Server session suite

- File: [toolbar_and_menus.rs](../../../../../../backends/foundation_ui/examples/component_explorer/tests/integration/server_sessions/toolbar_and_menus.rs) (`signed_toolbar_preserves_independent_formatting_pickers_and_search`).
- Command: `CARGO_HOME=/Volumes/MacSSD/worktrees/foundation_ui/cache cargo test --locked -p component_explorer --test integration -- server_sessions::toolbar_and_menus`
- Result: Pass (4 passed, 0 failed across `toolbar_and_menus`).
- Scope: Open `Panel::open("Toolbar")`, toggle `toolbar-italic`, select `Georgia` and `Hong Kong`, edit `toolbar-search`, and switch to `XSmall` while previous selections stay intact.

### Scenario results

| # | Scenario | Local | In-process Server | External signed Server |
| --- | --- | --- | --- | --- |
| 1 | Open Toolbar | Pass | Pass | Pass (`toolbar_and_menus.rs`) |
| 2 | Move right with the keyboard | Pass | Pass | — |
| 3 | Move left with the keyboard | Pass | Pass | — |
| 4 | Choose Bold | Pass | Pass | — |
| 5 | Choose Georgia | Pass | Pass | Pass (`toolbar_and_menus.rs`) |
| 6 | Choose Hong Kong | Pass | Pass | Pass (`toolbar_and_menus.rs`) |
| 7 | Search for fill | Pass | Pass | Pass (`toolbar_and_menus.rs`) |
| 8 | Confirm Filled | Pass | Pass | — |
| 9 | Choose XSmall (with Small and Medium follow-ups) | Pass | Pass | Pass (`toolbar_and_menus.rs`) |
| 10 | Try to open Market (with re-enable follow-up) | Pass | Pass | — |
| 11 | Compare the visible headings and descriptions | Pass | Pass | — |
| 12 | Read the default selections | Pass | Pass | Pass (`toolbar_and_menus.rs`) |
| 13 | Clear Bold | Pass | Pass | — |
| 14 | Toggle Italic | Pass | Pass | Pass (`toolbar_and_menus.rs`) |
| 15 | Toggle Underline | Pass | Pass | — |
| 16 | Read the market choices | Pass | Pass | — |
| 17 | Keep the toolbar query separate | Pass | Pass | Pass (`toolbar_and_menus.rs`) |
| Ref | Choose Toolbar among matching titles (`bar`) | Pass | Pass | — |

### Open items

- Manual native pixel inspection items listed in [visuals.md](visuals.md#evidence-still-required) remain open.
