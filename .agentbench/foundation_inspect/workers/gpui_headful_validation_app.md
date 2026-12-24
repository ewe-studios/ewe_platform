# gpui_headful_validation_app

Worktree: .worktrees/foundation_inspect

Workbench: foundation_inspect

## Assignment

Add a real visible GPUI desktop window mode (--window / --headful) to inspect_validation_app wired to --inspection-driver and live findings, keeping all macOS and Kiri Linux headless tests green.

## 1 · completed

Added visible GPUI desktop window mode (--window / --headful) and --stream-file NDJSON streaming to inspect_validation_app with live rule findings, card divs, swatches, interactive controls, and Unix socket wiring.

Evidence: cargo fmt --check PASS; cargo build --features desktop,inspection-driver and --features desktop PASS; macOS & Kiri Linux validation_binary 2/2 feature-off and 2/2 feature-on PASS; 0 clippy warnings in inspect_validation_app.rs
