# gallery_fix

Worktree: .worktrees/foundation_ui

Workbench: foundation_ui_platforms

## Assignment

Repair the first File click on the Gallery page for #2282. Use the Mac and preserve the single click.

## 1 · completed

Gallery updates the sync button and notification independently for #2282. File keeps focus when a pending startup snapshot fails. Both modes pass the unchanged single click check, the new focus test and File menu imports in Chrome on macOS. Four startup cases passed ten repeats. Twelve notification and refresh cases pass. Strict host and WebAssembly Clippy pass.

Evidence: .artefacts/ci2663/gallery-repeat.log
