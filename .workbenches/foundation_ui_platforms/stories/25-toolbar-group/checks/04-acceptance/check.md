# Toolbar Group acceptance review

[Story](../../STORY.md) · [Base feature](../../features/01-base.md) · [Styled feature](../../features/02-styled-component.md) · [Gallery feature](../../features/03-story.md) · [Shared Toolbar review](../../../24-toolbar/checks/04-acceptance/check.md)

Use a fresh English window for each desktop scenario.
Run the shared desktop cases (`backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/toolbar/mod.rs`) in Local and in-process Server modes.
Run the renderer-free contract cases (`backends/foundation_ui/tests/toolbar_tests.rs`) for `ToolbarGroup` and `ToolbarToggleGroupState`.

## Recorded results

Date: 2026-12-23. Host: macOS headless GPUI desktop (`1141 × 1399`) and renderer-free unit harness.

### Commands

- `CARGO_HOME=/Volumes/MacSSD/worktrees/pr-fix-color-picker/cache cargo check --locked -p foundation_ui --no-default-features --features components` — passed.
- `CARGO_HOME=/Volumes/MacSSD/worktrees/pr-fix-color-picker/cache cargo test --locked -p foundation_ui --features components --test toolbar_tests` — 5 passed, 0 failed.
- `CARGO_HOME=/Volumes/MacSSD/worktrees/pr-fix-color-picker/cache cargo clippy --locked -p component_explorer --no-deps --all-features --tests -- -D warnings` — passed.
- `CARGO_HOME=/Volumes/MacSSD/worktrees/pr-fix-color-picker/cache cargo test --locked -p component_explorer --all-features --test desktop_headless toolbar:: -- --test-threads=16` — 44 passed, 0 failed (includes all 4 Story 25 scenarios in both desktop modes).

### Scenario results

| # | Scenario | Base (`toolbar_tests`) | Desktop Local | Desktop in-process Server | External signed Server |
| --- | --- | --- | --- | --- | --- |
| 1 | Activate Italic (`group_activate_italic`) | Pass | Pass | Pass | Pending |
| 2 | Inspect their boundaries (`group_inspect_boundaries`, light and dark, wide and narrow) | Pass | Pass | Pass | Pending |
| 3 | Clear Bold while Italic is pressed (`group_clear_bold_while_italic_is_pressed`) | Pass | Pass | Pass | Pending |
| 4 | Keep independent formatting choices (`group_keep_independent_formatting_choices`) | Pass | Pass | Pass | Pending |

### Open items

- External signed Server verification remains pending.
