# Desktop Toggle findings

## 15 December 2026

The [baseline](progress.md) shows why a Day to Week check alone misses the initial state.
The [reference defaults](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toggle_story.rs#L24-L34) select Week and Preview.
Density starts empty. Each icon and formatting choice starts off.
The [single selection example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toggle_story.rs#L190-L239) clears a selected option on a second click.
A single Boolean value for Week cannot represent Month or an empty selection.
The sample now clears other choices only within the active single selection group.

The [reference group](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/button/toggle.rs) separates connected edges from single selection.
Bold, Italic and Code share edges. Each keeps its own pressed state.
The Ghost and Outline groups each have a separate Bell, Inbox and Check.

The [desktop renderer](../../../../backends/foundation_ui_native/src/desktop/host.rs#L3364-L3409) uses the accessible label as the visible text.
The sample pairs each icon with a name. The reference shows icons alone.
Four size buttons use existing styles. The [reference toolbar](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/lib.rs#L580-L610) uses a menu.
The reference story sets no disabled examples.
