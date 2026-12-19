# Tabs gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/75-tabs.jpg)
- [View 2](../../../../design/explorer-review/reference/light/75-tabs-page2.jpg)

## Execution

Use the [visual checklist](visuals.md) and the [desktop scenarios](../../../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/tabs/spec.rs).
Use a fresh fixture per example in local and in-process server modes.
Keep the product comparison open until both runs and manual checks have evidence.

| Cases in file order | Required observations |
| --- | --- |
| 1–3 | Eight ordered sections, 52 initial tabs, exact labels, shared Mail position and three rejected Profile clicks |
| 4–6 | Ordered width choices, one check, both long captions capped and restored |
| 7–9 | Append 3, remove 3, append 4, check order and active identity |
| 10–13 | Three context commands and selected drag before Tab 0 |
| 14–15 | More selection, previous mark lost, two equal shares across resize |
| 16–18 | Exact descriptions, enabled and disabled Profile actions, Calendar selection |
| 19–20 | Folder actions preserve both lists and their selections |
| 21–23 | Options starts unchecked, six menus toggle, suffix remains |
| 24 | About restores Account and Bot without changing Tab 0 |
