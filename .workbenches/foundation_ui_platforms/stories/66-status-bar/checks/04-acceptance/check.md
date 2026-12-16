# StatusBar gallery review

[Acceptance scenarios](gallery.feature) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/status_bar_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/71-statusbar.jpg)

Use the [visual checks](visuals.md) for positions, sizes, negative cases and manual observations.
Compare 13 fresh examples in local and in-process server modes.
The proposed tests use named text bounds, icon file names and a ring value of 45.
They allow two pixels for rounding. This tolerance belongs to the tests.
The existing single bar and toggle controls do not implement the three Kit sections.
The tests await registration and execution. Report missing named observations separately from visual differences.

Run the [painted arc check](visuals.md#measure-the-painted-progress-arc) for each delivery mode after Inspect Syncing….
