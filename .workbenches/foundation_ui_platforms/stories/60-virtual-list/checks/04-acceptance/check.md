# VirtualList gallery review

[Acceptance scenarios](gallery.feature) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/virtual_list_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/84-virtuallist.jpg)

Use the [section measurements](visuals.md). Run each scenario on a fresh local desktop and an in-process server desktop.
Compare the named cells, menu choices, checked states, scrollbar bounds and scroll results.
Complete the [manual checks](visuals.md#manual-observations) before accepting the appearance.

The proposed test names use virtual-list-row-R-C for each row R and column C.
Column zero contains the row label. Menu items use the menu name and a zero-based index.
The coordinator registers virtual_list and simulated_virtual_list. Execution remains pending.
