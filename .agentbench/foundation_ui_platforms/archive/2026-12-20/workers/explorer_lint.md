# explorer_lint

Worktree: .worktrees/foundation_ui

Workbench: foundation_ui_platforms

## Assignment

Dark Tower Linux or Mac fallback. Fix strict Component Explorer Clippy checks under issue 2541.

## 1 · verifying

I reproduce all 56 Clippy errors on the Mac. I prepare the source patch and check all features. The tests worker shares the clean source copy.

## 2 · completed

I fix the Component Explorer source and desktop drivers. I check drawing writes and document failures. The Mac passes all 43 Explorer feature checks and 11 focused desktop tests. The combined check uses a compiler wrapper to resolve the UniFFI dependency path. The coordinator owns commits and delivery.

Evidence: .artefacts/ci2663 contains explorer.patch, drawing.patch, explorer-full.log, combined-match.log, combined-strict-wrapped.log, explorer-targeted-combined.log, explorer-audit.log and slider-check.log.
