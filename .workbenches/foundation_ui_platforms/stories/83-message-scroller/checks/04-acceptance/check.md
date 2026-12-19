# MessageScroller gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_scroller_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/46-messagescroller.jpg)
- [View 2](../../../../design/explorer-review/reference/light/46-messagescroller-page2.jpg)

[Measured positions, Kit dimensions and visual gaps](visuals.md)

Run the 23 cases in file order in local and in-process server modes.
Each case opens a fresh gallery. Compare the result with the matching section.
The desktop driver prefixes observation names with `message-scroller-`.
Row numbers identify current one-based positions within each list. They do not identify stored messages.
The proposed observation names require product support. Record missing targets as failures.
