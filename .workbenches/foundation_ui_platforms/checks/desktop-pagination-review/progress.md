# Desktop Pagination review

## 15 December 2026

The [Pagination checklist](../explorer-coverage/05-collections.md#pagination) asks for one change when a reader chooses another page.
A disabled command must leave page four selected.
The [scenarios](../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/pagination/spec.rs) cover four outcomes from the [reference examples](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/pagination_story.rs#L30-L128).

| Example | Starting page | Reader action | Expected page | Accepted changes |
| --- | --- | --- | --- | --- |
| Visible Pages | 1 of 50 | Choose page 2 | 2 of 50 | 1 |
| Disabled | 4 of 10 | Try Next | 4 of 10 | 0 |
| Default | 5 of 10 | Choose Previous | 4 of 10 | 1 |
| Compact Style | 3 of 10 | Choose Next | 4 of 10 | 1 |

Each action preserves the total page count.
The initial observation must show Next enabled in the three active examples and disabled in the fourth.
Compact navigation shows a summary without numbered page buttons.

## Evidence

The [desktop registration](../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/pagination/desktop.rs) registers the same four scenarios for Local and signed Server modes.
The [desktop driver](../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/pagination/infra/drivers/desktop.rs) uses named controls in a native application window.
The [shared driver](../../../../backends/foundation_ui/examples/component_explorer/tests/infra/drivers/desktop.rs) requires an isolated hosted display.
The first shared macOS build from `3c43d086c` stops before test discovery.
The log `controls-spec-native-list.log` reports missing radio button and enabled state support in the Select and Rating drivers.
The second build compiles with the updated observer.
The log `controls-spec-native-list-observer.log` lists all eight Pagination cases at lines 63–70.
Both logs are in `/Volumes/MacSSD/worktrees/ui-component-coverage/artefacts/review/detail-shell/`.
Test discovery does not run the scenarios.
The baseline is pending. A failed fixture launch does not prove a failure of page navigation.
The Rust format check passes for the new files.

## Limits

These checks cover accepted page changes. They do not measure transport requests.
The window inspector cannot report button selection or keyboard focus eligibility.
Confirm these properties separately. A page summary cannot prove that a numbered button appears selected.
Size changes, hidden page menus, preview retention, visual comparisons and other hosts remain outside this set.
