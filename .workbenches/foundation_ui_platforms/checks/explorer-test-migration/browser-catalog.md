# Chromium catalog search

The two Chromium browser checks use the same search and return workflow.
Their inputs cover the Stories and Components sections, the Checkbox example, and the related Settings view.
[Browser checks](../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/catalog.rs) · [Story 01](../../stories/01-read-in-my-language/STORY.md) · [Story 07](../../stories/07-checkbox/STORY.md) · [Story 26](../../stories/26-settings/STORY.md)

## Retained observations

| Input or action | Observation |
| --- | --- |
| Type `z` in Stories. | The focused-command story disappears. The Stories field shows `z` again on return. |
| Type `~` in Components. Press Backspace after reading the empty result. | The empty message appears and the field keeps focus. Backspace brings back the Checkbox card. |
| Type `checkbox` in Components. | The Checkbox row replaces the old row and is the only openable result. The field keeps focus. |
| Select Notes, open Checkbox, and change Product updates in the related view. | Checkbox shows the mixed preview selection. Settings accepts one change. The return to Checkbox restores the example state. |
| Select all files and go back. | The count and focus checks pass. Back closes the detail, restores `checkbox`, and focuses its card. |
| Clear Stories with Backspace, open the focused command, and choose French. | The command reads Fichier. The catalog, Checkbox panel, and accessible name use French on return. |

## Run on the Mac

Use the assigned worktree's Cargo home and target link.
The Local run serves the existing WebAssembly (Wasm) build in `web/dist`.
The signed Server run starts a loopback Explorer service.
See the [web build commands](browser-language.md#run-on-the-mac).

```sh
CARGO_HOME=/Volumes/MacSSD/worktrees/foundation_ui/cache cargo test --locked -j 2 -p component_explorer --test acceptance catalog_restores_the_component_after_the_related_workflow -- --ignored --test-threads=1
```

## Results on macOS 27.2.1 and Chrome 159.0.8154.59

| Run | Local | Signed Server | Observed result |
| --- | --- | --- | --- |
| Original Components query `z` | Fail | Fail | The empty message is absent after eight seconds. The query matches Speech, Resizable, and Scrollbar. [Issue 2545](https://github.com/ewe-studios/ewe_platform/issues/2545) |
| Components query `~`, followed by original Checkbox query `check` | Fail | Fail | The workflow passes the empty-state check and continues after Backspace. The filtered openable rows are Checkbox and Spinner. Spinner matches through its description. [Issue 2552](https://github.com/ewe-studios/ewe_platform/issues/2552) |
| Replace the visible empty message with `All components match` after it appears. | Fail | Fail | Both existing reads time out at the intended assertion and report the injected text. |
| Corrected source after removal of the temporary fault | Pass | Pass | Both complete workflows pass. Cargo reports two passes and exits with status zero. |

The separate exact Local and signed Server runs each select one test and pass.
