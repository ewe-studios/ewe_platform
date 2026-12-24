# Breadcrumb gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/breadcrumb_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/08-breadcrumb.jpg)

## What to compare

The [Kit reference](../../../../design/explorer-review/reference/light/08-breadcrumb.jpg) shows the initial state.
Default sits above Interactive. Both headings align with their descriptions and the left edges of their frames.
Each frame centers one path. The labels have no button frames.
At the standard scale, each chevron measures 14 pixels. Each side has a six-pixel gap.
Check the picture for the chevron shape and the muted text. Compare each plain label and each link.
After a click, check the report below Interactive. Only the most recent selection appears.

## Executable examples

Run the desktop checks from the assigned worktree.

```sh
cargo test --locked -p component_explorer --features desktop-headless-acceptance --test desktop_headless -- breadcrumb:: breadcrumb_integration:: --test-threads=1
cargo test --locked -p component_explorer --features desktop-headless-acceptance --test desktop_headless -- choosing_documents_reports_the_selection choosing_projects_replaces_documents choosing_current_replaces_the_report returning_from_breadcrumb choosing_the_parent_breadcrumb choosing_the_root_breadcrumb --test-threads=1
cargo test --locked -p component_explorer --features desktop-headless-acceptance --test integration -- signed_breadcrumb
```

Each mode runs the same 15 cases. The presentation cases also check contrast and individual frames. The server runs in the test process.
Check both modes separately. The [examples](../../features/03-story.md#scenarios) give the expected results.
The route test also checks return focus after activation with the keyboard.
Inspect the picture separately for borders, icon shapes and alignment. An image name cannot prove its appearance.

## Desktop checks for [issue 2588](https://github.com/ewe-studios/ewe_platform/issues/2588)

1. Measure both frames at 1141 × 1399. Each frame spans 854 by 57 pixels from column 271.
2. Check rows 203 and 359. At 390 pixels wide, check that each row stays centered and fits.
3. Check the two navigation landmarks. Only Documents, Projects and Current in Interactive act as links.
4. Press Enter on each link. Check that focus stays on the link.
5. Use the normal foreground color for the report. Check the 16-point gap below the path.
6. Replace the report with each selection. Current and the final Projects label keep the stronger contrast.
7. Check the editable preview independently. Return to the card and verify its focus and previous selection.
8. Check the parent and root links in Sidebar.

[Measured Kit layout and rejection checks](visuals.md)

## Mac automated observations on 20 December 2026

All 15 examples pass in Local. The same 15 pass with the in-process server.
The signed session accepts Documents, Projects and Current and replaces the report.
Five desktop integration checks cover both delivery modes.

- The single-line introduction keeps both frames at the reference positions.
- At 390 by 844, the introduction wraps above the examples. Both paths fit.
- Back restores focus to the card that opened the detail.
- Enter replaces one report and keeps focus on the link. The gap measures 16 points.
- Both paths expose navigation landmarks. The three interactive links retain their original labels.
- The editable preview keeps its own choice after a different selection on the detail page.

The accessibility tree shows roles and labels. Its diagnostic output omits the current-page property.
These checks do not replace the separate visual review.
