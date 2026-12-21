# Scrollbar gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/scrollbar_story.rs)

Compare the initial page with Kit. Scroll inside the list to check the other states.

- [View 1](../../../../design/explorer-review/reference/light/59-scrollbar.jpg)

Use [section measurements and open checks](visuals.md) for the single list.
Run the twelve cases in `tests/acceptance/controls/scrollbar` on both simulated desktop routes.
The driver in `tests/infra/simulated_scrollbar.rs` uses the existing panel heading names and list frame.
The proposed names use `scrollbar-` followed by the lowercase choice, group or options.
Group arrows use `-icon`. Choice marks use `-check`.
Rows use zero-based `scrollbar-row-{index}` and a separate `-label` target.
Track and thumb names use `scrollbar-{vertical|horizontal}-{track|thumb}`.
These names describe test observations. The current product does not supply all of them.
