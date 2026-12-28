# Acceptance check for App Menu Bar

## Summary

All acceptance checks pass on macOS in Local mode and in-process signed Server mode.

## Commands and observed results

1. `no_std` component check:
   - Command: `CARGO_HOME=/Volumes/MacSSD/worktrees/pr-fix-command-settings/cache cargo check --locked -p foundation_ui --no-default-features --features components`
   - Result: Pass (0 errors).

2. Explorer lint check:
   - Command: `CARGO_HOME=/Volumes/MacSSD/worktrees/pr-fix-command-settings/cache cargo clippy --locked -p component_explorer --no-deps --all-features --tests -- -D warnings`
   - Result: Pass (0 warnings).

3. Native menu and `AppMenuBar` contract tests:
   - Command: `CARGO_HOME=/Volumes/MacSSD/worktrees/pr-fix-command-settings/cache cargo test --locked -p foundation_ui_native --features desktop-headless-tests --test desktop_visual_components menus`
   - Result: Pass (7 passed, 0 failed).
   - Verified base `AppMenuBar` navigation without a renderer (`File` open, move right opens `Edit` and closes `File`, Escape closes without running an action).
   - Verified automatic GPUI system menu projection, submenu opening, disabled item rejection, Escape focus recovery, and primary Open shortcut routing.

4. Explorer `AppMenuBar` acceptance tests (Local and in-process signed Server):
   - Command: `CARGO_HOME=/Volumes/MacSSD/worktrees/pr-fix-command-settings/cache cargo test --locked -p component_explorer --all-features --test desktop_headless app_menu_bar -- --test-threads=8`
   - Result: Pass (16 passed, 0 failed; 8 Local, 8 in-process signed Server).

5. External signed Server session test (without a desktop renderer):
   - File: [toolbar_and_menus.rs](../../../../../../backends/foundation_ui/examples/component_explorer/tests/integration/server_sessions/toolbar_and_menus.rs) (`signed_app_menu_bar_updates_locale_theme_and_catalog_section`)
   - Command: `CARGO_HOME=/Volumes/MacSSD/worktrees/foundation_ui/cache cargo test --locked -p component_explorer --test integration -- server_sessions::toolbar_and_menus`
   - Result: Pass (4 passed, 0 failed across `toolbar_and_menus`).
   - Scope: Verify `server:component_catalog`, disabled `app-menu-documentation`, `app-menu-language-fr`, `app-menu-appearance-dark`, `catalog-stories`, `app-menu-open`, tampered `StateRejected`, and invalid `InvalidInput`.

## Scenario matrix

| Scenario | Local | Signed Server | Observed result |
| --- | --- | --- | --- |
| Move right from Application to Edit | Pass | Pass | Edit opens, Application closes, 0 actions run. |
| Escape dismisses Edit | Pass | Pass | Edit closes, focus returns to `catalog-components`, 0 actions run. |
| Appearance change preserves Language | Pass | Pass | Selecting `Français` then `Dark` keeps only `Dark` and `Français` checked in both window and system menus. |
| Open... from Application menu | Pass | Pass | From `Stories`, displays `Components`, sends 1 Open action, closes menu, opens no external link. |
| Open Website from Help menu | Pass | Pass | From `Stories`, displays `Components`, sends 1 Open action, closes menu, opens no external link. |
| Command-O shortcut | Pass | Pass | From `Stories`, displays `Components`, sends 1 Open action, closes menu, opens no external link. |
| Menu groups and disabled Documentation | Pass | Pass | Headings match `Component Explorer`, `Edit`, `Go`, `Help`; `Documentation` stays disabled; `Open...` and `Open Website` share one Open action. |
| Styled active Edit vs idle heading | Pass | Pass | `Edit` shows active fill and expanded state; idle heading shows no active fill at wide (1320) and narrow (640) widths in light and dark themes. |
