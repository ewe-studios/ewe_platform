# Desktop Stepper findings

## 15 December 2026

The [pinned story](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/stepper_story.rs#L43-L189) gives each group its own current step.
The first baseline failure shows Step 1 selected instead of Step 2.
The second shows that Medium is missing. The original example has two steps and no size controls.

| Group | Initial selection | Other settings |
| --- | --- | --- |
| Horizontal | Step 2 of 3 | The Explorer also changes orientation. |
| Icon | Order Details | Calendar, inbox, frame and information symbols identify the four steps. |
| Vertical | Step 3 of 4 | Each step has a description and a building, asterisk, folder or check symbol. |
| Text Center | Step 1 of 3 | Three short descriptions accompany the centered labels. |

The [toolbar](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/lib.rs) supplies XSmall, Small, Medium and Large.
One Disabled setting applies to all groups.
The [public Stepper](../../../../backends/foundation_ui/src/components/choices.rs#L280) renders named radio controls.
Each control keeps its name when the layout changes. The panel stores each selected name separately from orientation.
See [results and limits](progress.md).
