# web_visible_validation_app

Worktree: .worktrees/foundation_inspect

Workbench: foundation_inspect

## Assignment

Build visible HTML validation app with images, nested divs, occluded text, password input, and live Chromium test validating DOM snapshots, lossless PNG image comparison, and streaming snapshots to file.

## 1 · completed

Added standalone visible HTML validation app (images, nested cards, occluded text, redacted password), WebInspectionBackend::capture_screenshot, and live Chromium test verifying DOM snapshots, lossless PNG comp-diff/SSIM, and NDJSON file streaming.

Evidence: PRIMAL_TEST_HEADFUL=0 cargo test --locked -p foundation_ui_native --features inspection-driver --test validation_app 6/6 PASS; clippy -D warnings PASS; rustfmt --check PASS
