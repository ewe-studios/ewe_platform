# VirtualList gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/virtual_list_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/84-virtuallist.jpg)

Use the [section measurements](visuals.md). Run each scenario on a fresh local desktop and an in-process server desktop.
Compare the named cells, menu choices, checked states, scrollbar bounds and scroll results.
Complete the [manual checks](visuals.md#manual-observations) before accepting the appearance.

The proposed test names use virtual-list-row-R-C for each row R and column C.
Column zero contains the row label. Menu items use the menu name and a zero-based index.
The open_list case reads the opening reply before window creation. It checks the same view after layout and redraw.
Expect `Visible: 0..0` first and `Visible: 0..34` next. No scroll action separates these observations.
The Top case checks the return from Bottom independently. Follow the [paint checks](visuals.md#manual-observations) in both modes.
