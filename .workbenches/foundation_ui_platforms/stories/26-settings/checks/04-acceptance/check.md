# Settings gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/settings_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/62-settings.jpg)
- [View 2](../../../../design/explorer-review/reference/light/62-settings-page2.jpg)

[Dark appearance · 62-settings](../../../../design/explorer-review/reference/dark/62-settings.jpg)

Use [the measurements](visuals.md) for all three images. Run the desktop examples (`backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/settings/spec.rs`) in Local and signed Server modes.
Use a new window per scenario. Record the mode, scenario, expected outcome, capture and actual result.

## Outstanding live checks

The desktop observer reports names, roles, bounds, enabled state and check state.
Verify keyboard focus, announcement, scrolling, clipping, reveal tint and fade manually.
Compare font metrics, line wrapping, icon artwork, colors, group borders, fills and selection backgrounds in captures.
Check unchanged application typography after Courier New. Inspect the disabled repository opacity and actual blocked input.
Check both reset scopes and the hidden reset state when resettable is off.
Check General help and Website... against https://gpui-kit.com/.
Check both Repository... actions against https://github.com/longbridge/gpui-kit.
Check Rust Docs... against https://docs.rs/gpui-component.
Observe external requests separately. The desktop inspection protocol cannot report destinations.
No Kit capture shows About, Software Update, search, menus, a narrow window or a reveal.
Keep those pixel comparisons open. Record unexpected unnamed content separately.

## Manual surface and action checks

Repeat each step in Local and signed Server modes. Use [the sample table](visuals.md#measured-surface-samples) for each comparison.

1. Open Settings in light mode. Set Group Variant to Outline and Group Size to Medium.
2. Move the pointer outside Settings. Capture the unscrolled view. Inspect each group edge at its three listed heights.
3. Check all four edges and corners at original scale. Reject gaps, double strokes, square corners and outlines that merge with the background.
4. Inspect both numeric controls at x980. Check their 128 × 32 outer frames independently of the inner values and glyphs.
5. Select Other. Compare the scrolled capture. Check the full path outline, including its lower edge above the status bar.
6. Return to Appearance and enable Dark Mode. Repeat steps 2 through 5. Compare the dark input interior separately from the group background.
7. Choose Fill. Confirm all three outlines disappear. Keep the 16-pixel inner padding. Compare the source fill colors.
8. Choose Normal. Confirm all three groups lose their inner padding. Choose Outline to restore the inset and thin border.
9. Open Other. Activate Repository... beside the Globe. Confirm one browser request to https://github.com/longbridge/gpui-kit.
10. Enable Disable Settings. Check half opacity on the repository row. Try Repository... again. Expect no browser request.
11. Turn Foo off. Confirm Disable Settings turns off and Repository... works again.

The observer checks a left-edge sample. It cannot certify a continuous perimeter or distinguish every rounded corner.
If a host samples inside the stroke, record the actual pixel and retain the failed result for investigation.

## Recorded verification

Date: 2026-12-24. Host: macOS (`1141 × 1399` simulated desktop target).

### Commands run

- `CARGO_HOME=/Volumes/MacSSD/worktrees/foundation_ui/cache cargo clippy --locked -p foundation_ui --no-deps --features stories --tests -- -D warnings` — Pass (0 warnings).
- `CARGO_HOME=/Volumes/MacSSD/worktrees/foundation_ui/cache cargo test --locked -p foundation_ui --features stories` — Pass (0, 3, 5, 54, 82, and 1 doctest).
- `CARGO_HOME=/Volumes/MacSSD/worktrees/foundation_ui/cache cargo test --locked -p component_explorer --all-features --test desktop_headless -- settings:: --test-threads=8` — Pass (60 passed, 0 failed across Local and in-process signed Server modes).
- `CARGO_HOME=/Volumes/MacSSD/worktrees/foundation_ui/cache cargo test --locked -p component_explorer --all-features --test desktop_headless -- choose_open_general_font clicking_auto_update resetting_auto_update --test-threads=4` — Pass (4 `settings_workflows` tests verified in `task-2112` before the `steps.rs` option-label edit; `choose_open_general_font` also verified in `settings::` 60/60).
- `CARGO_HOME=/Volumes/MacSSD/worktrees/foundation_ui/cache cargo test --locked -p component_explorer --test integration -- server_sessions::toolbar_and_menus` — Pass (4 passed, 0 failed; includes `signed_settings_navigates_searches_edits_and_resets`).
- `CARGO_HOME=/Volumes/MacSSD/worktrees/foundation_ui/cache EWE_VISUAL_FILTER="26-settings" cargo test --locked -p component_explorer --features desktop-headless-acceptance --test desktop_visual_compare -- --nocapture` — Pass for Light mode and Dark mode.

### Visual comparison metrics

We measure Structural Similarity Index Measure (SSIM) and mean color difference (DeltaE) against the Kit reference captures.

| Mode | Stage crop | Compared size | SSIM | DeltaE | Mean diff | Diff percent | Result |
| --- | --- | --- | ---: | ---: | ---: | ---: | --- |
| Light | 1772 × 1586 | 921 × 824 | 0.739 | 3.22 | 8.62 | 10.2% | Pass |
| Dark | 1772 × 1586 | 921 × 824 | 0.703 | 4.72 | 11.58 | 11.5% | Pass |

### Wired suites

- Desktop acceptance suite ([settings](../../../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/settings/mod.rs)): Pass (60 passed, 0 failed across all 29 Story 26 cases and the sidebar search Kit reference case in `desktop_local` and `desktop_in_process_server`).
- External signed Server session test ([toolbar_and_menus.rs](../../../../../../backends/foundation_ui/examples/component_explorer/tests/integration/server_sessions/toolbar_and_menus.rs)): Pass (`signed_settings_navigates_searches_edits_and_resets` verifies `Panel::open("Settings")`, `Open General › Font`, `Font Size` increase, `Search "update"`, `Auto Update` toggle, `Reset All`, and clearing search without resetting unrelated edits).

### Open items

- Add external link targets (`settings-general-help`, `settings-other-repository`, `settings-about-repository`, `settings-about-rust-docs`, `settings-about-website`) to `desktop_assets.rs` `launch_assets()` for the live desktop binary (already registered in the acceptance driver).
- Run the manual pixel, scroll, and browser-request checks listed above.
