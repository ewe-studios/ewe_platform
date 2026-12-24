# live_browser_deep_collectors

Worktree: .worktrees/foundation_inspect

Workbench: foundation_inspect

## Assignment

Add live CDP script-error recording, nested-cards, and live hit-test text-occlusion collectors in foundation_browser and foundation_ui::inspection::web.

## 1 · completed

Added live CDP script-error capture in foundation_browser and live script-error, nested-cards, and text-occlusion collectors in foundation_ui::inspection::web with headless Chromium tests.

Evidence: cargo test -p foundation_browser PASS; PRIMAL_TEST_HEADFUL=0 cargo test -p foundation_ui --features web-inspection --test web_inspection 11/11 PASS; clippy -D warnings and cargo fmt --check PASS
