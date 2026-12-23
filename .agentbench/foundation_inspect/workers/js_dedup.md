# js_dedup

Worktree: .worktrees/foundation_inspect

Workbench: foundation_inspect

## Assignment

Remove named-elements.js from foundation_inspect/js, eliminate duplicate runtimes/inspection/*.js copies via foundation_inspect embedded-js, and verify foundation_wasm_jsruntime, foundation_wasm_ui, and foundation_inspect.

## 1 · completed

Removed named-elements.js from foundation_inspect/js, deleted 5 duplicate runtimes/inspection/*.js files, and wired foundation_wasm_jsruntime and foundation_wasm_ui to foundation_inspect::embedded.

Evidence: foundation_wasm_jsruntime (4 passed), build_tools_tests (14 passed), foundation_inspect (11 passed + 1 live_browser), foundation_browser web_helpers (3 passed), wasm-bundle:runtime --check (pass), clippy -D warnings (0 warnings).
