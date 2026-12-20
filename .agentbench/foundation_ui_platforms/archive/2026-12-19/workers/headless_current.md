# headless_current

Worktree: .worktrees/foundation_ui

Workbench: foundation_ui_platforms

## Assignment

Mac. Verify current headless Carousel opening and Date Picker sizes using the repository harness. Diagnose any measurement failure without editing product files.

## 1 · verifying

The documented macOS headless build runs with both filters. The current Carousel source mounts carousel-items. The acceptance test asks for carousel-horizontal and five other example frames.

Evidence: .artefacts/kit-spec-review/headless-current/focused.log

## 2 · blocked

The current Explorer build stops in the catalog generator. The untracked integration draft related.rs ends inside its STORIES array at line 41. Neither test runs. The Carousel fixture still renders carousel-items, while the opening test expects carousel-horizontal and five additional example frames.

Evidence: .artefacts/kit-spec-review/headless-current/focused.log

## 3 · verifying

The coordinator selects an isolated source copy for diagnosis. The copy restores the committed story_catalog.rs and omits its untracked incomplete module. The cached executable passes the Date Picker size test. The isolated Cargo run starts.

Evidence: .artefacts/kit-spec-review/headless-current/isolated.log

## 4 · blocked

The isolated macOS run passes Date Picker at both sizes in both modes. Carousel fails at Measure carousel-horizontal. The diagnostic restores the committed story catalog and excludes Icon Only registration. Both tests match the checkout. The isolated source copy is removed. Carousel work remains blocked on the gallery fixture.

Evidence: .artefacts/kit-spec-review/headless-current/isolated-without-icon-only.log
