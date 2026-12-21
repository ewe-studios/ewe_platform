# Empty gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/empty_story.rs)

Run each case in Local and signed Server modes. Use a fresh page for each case.
The capture stops after the Avatar introduction. Compare later examples with the linked Kit source.
Check both links against `https://gpui-kit.com/docs/getting-started`. Dismiss each dialog and check its unchanged panel.
Check the [geometry and icons](../02-visual-reference/check.md). Minimal contains only No recent activity and New activity will appear here.

- [View 1](../../../../design/explorer-review/reference/light/29-empty.jpg)

## Desktop scenarios

The 19 written examples map to 18 desktop scenarios in each mode.
The former “Focus Search pages…” case uses focus as setup.
In `search_pages`, check both field values and the help row before activating the link.
Then check the single link request. Each other row maps to a separate desktop scenario.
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
| Type guide in Search pages… | `search_pages` before link activation |
| Choose Read the documentation | `search_pages` at link activation |
| Read the constrained message | `constrained_layout` |
| Compare the visible headings and descriptions | `headings` |
| Read the Search sample | `initial_search` |
| Clear the project search field | `clear_field` |
| Search for wEb | `mixed_case` |
| Choose 添加文件… | `add_file` |
| Dismiss 添加文件 | `dismiss_file` |
