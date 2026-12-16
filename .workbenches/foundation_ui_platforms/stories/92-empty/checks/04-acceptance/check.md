# Empty gallery review

[Acceptance scenarios](gallery.feature) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/empty_story.rs)

Run each case in Local and signed Server modes. Use a fresh page for each case.
The capture stops after the Avatar introduction. Compare later examples with the linked Kit source.
Check both links against `https://gpui-kit.com/docs/getting-started`. Dismiss each dialog and check its unchanged panel.
Check the [geometry and icons](../02-visual-reference/check.md). Minimal contains only No recent activity and New activity will appear here.

- [View 1](../../../../design/explorer-review/reference/light/29-empty.jpg)

## Desktop scenarios

Each row starts a separate Local and signed Server session. The desktop driver uses named targets.
The [visual checks](visuals.md) identify limits of the desktop observations.

| Gallery case | Desktop scenario |
| --- | --- |
| Open Empty | `open_empty` |
| Choose Create project | `create_project` |
| Choose Reset example | `reset_example` |
| Choose Import sample | `import_sample` |
| Choose Upload files… | `upload_files` |
| Choose Refresh | `refresh` |
| Choose Leave a message… | `leave_message` |
| Choose Invite members… | `invite_members` |
| Search for Archive | `archive` |
| Choose Clear search | `clear_search` |
| Focus Search pages… | `search_pages` |
| Read the constrained message | `constrained_layout` |
| Compare the visible headings and descriptions | `headings` |
| Read the Search sample | `initial_search` |
| Clear the project search field | `clear_field` |
| Search for wEb | `mixed_case` |
| Choose 添加文件… | `add_file` |
| Dismiss 添加文件 | `dismiss_file` |
