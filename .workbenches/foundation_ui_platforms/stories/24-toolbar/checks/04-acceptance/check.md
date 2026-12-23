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

### Scenario results

| # | Scenario | Local | In-process Server | External signed Server |
| --- | --- | --- | --- | --- |
| 1 | Open Toolbar | Pass | Pass | Pending |
| 2 | Move right with the keyboard | Pass | Pass | Pending |
| 3 | Move left with the keyboard | Pass | Pass | Pending |
| 4 | Choose Bold | Pass | Pass | Pending |
| 5 | Choose Georgia | Pass | Pass | Pending |
| 6 | Choose Hong Kong | Pass | Pass | Pending |
| 7 | Search for fill | Pass | Pass | Pending |
| 8 | Confirm Filled | Pass | Pass | Pending |
| 9 | Choose XSmall (with Small and Medium follow-ups) | Pass | Pass | Pending |
| 10 | Try to open Market (with re-enable follow-up) | Pass | Pass | Pending |
| 11 | Compare the visible headings and descriptions | Pass | Pass | Pending |
| 12 | Read the default selections | Pass | Pass | Pending |
| 13 | Clear Bold | Pass | Pass | Pending |
| 14 | Toggle Italic | Pass | Pass | Pending |
| 15 | Toggle Underline | Pass | Pass | Pending |
| 16 | Read the market choices | Pass | Pass | Pending |
| 17 | Keep the toolbar query separate | Pass | Pass | Pending |
| Ref | Choose Toolbar among matching titles (`bar`) | Pass | Pass | Pending |

### Open items

- External signed Server verification remains pending.
- Manual native pixel inspection items listed in [visuals.md](visuals.md#evidence-still-required) remain open.
