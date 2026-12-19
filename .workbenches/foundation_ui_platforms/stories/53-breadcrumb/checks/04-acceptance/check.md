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
cargo test --locked -p component_explorer --features desktop-headless-acceptance --test desktop_headless -- breadcrumb::
```

Each mode runs the same 15 cases. The presentation cases also check contrast and individual frames. The server runs in the test process.
Check both modes separately. The [examples](../../features/03-story.md#scenarios) give the expected results.
The route test also checks return focus after activation with the keyboard.
Inspect the picture separately for borders, icon shapes and alignment. An image name cannot prove its appearance.

## Open mismatch

[Issue 2588](https://github.com/ewe-studios/ewe_platform/issues/2588) tracks the single trail with Report, Reset and an initial Home selection.
The live page lacks both Kit sections. Reject this result even if the old route test passes.

[Measured Kit layout and rejection checks](visuals.md)
