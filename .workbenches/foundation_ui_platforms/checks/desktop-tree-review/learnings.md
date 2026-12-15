# Desktop Tree findings

The selected row can differ from the focused row.
A context command must use the row that receives the input.
For example, select the file and move focus to Documents. Shift-F10 must open the folder menu.

The [Tree panel](../../../../backends/foundation_ui/examples/component_explorer/src/panels/collections.rs) previously accepted context input only for the file.
It now checks the source of each row action and keeps the command target with the result.
The public Tree hides a collapsed child. The panel keeps the selected key so expansion restores the same child.

The shared desktop host routes right-click and Shift-F10 through the same named Tree action.
The [test host](../../../../backends/foundation_ui_native/src/desktop/host/headless.rs) supplies `pointer_secondary_click`.
[Pointer routing](../../../../backends/foundation_ui_native/src/desktop/host/layout_input.rs) uses the [Tree input handler](../../../../backends/foundation_ui_native/src/desktop/host/collection_input.rs).
The named popover attaches to the invoked row. Its cancel button lets [Escape restore focus](../../../../backends/foundation_ui_native/src/desktop/host/overlay_input.rs).

The translation scanner rejects message calls inside `vec!`.
The panel resolves the labels before it creates the menu entries.
The retry compiles and runs all four [checks](progress.md).

## Pinned reference audit

The [gallery](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L150) registers one Tree story.
The checklist gives a count of six candidate sites and only one starting line.
The following groups trace the complete panel, including code outside its File tree section.
The count does not represent six different examples.

1. [Data sources](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tree_story.rs#L37-L124). Line 117 calls the browser fixture. Some nested folders start open.
   Desktop reads directories recursively. It excludes ignored entries and `.git`, then sorts folders before files and each group by label.
2. [Loading](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tree_story.rs#L126-L155). The desktop story starts empty. Loading fills the tree and the list of roots for the toolbar.
   The original Explorer uses one fixed folder and one file.
3. [Commands](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tree_story.rs#L157-L198). Five handlers read the selected entry. Without selection, they do nothing.
   They report names or paths and leave files and the clipboard unchanged.
4. [Panel and bindings](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tree_story.rs#L201-L237). The panel has no zoom control. It tracks tree focus and registers five handlers.
   [Enter](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tree_story.rs#L25-L30) requests Rename. The original Explorer uses Enter to select a row.
5. [Toolbar](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tree_story.rs#L238-L251). Lines 240–244 create one outlined Select Item button, label it, bind its click and choose a random root.
   Empty input leaves selection unchanged. [Selection by identity](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/base/src/tree.rs#L256-L267) can expand hidden ancestors.
   The toolbar samples roots only. The original Explorer has no equivalent button.
6. [File tree](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tree_story.rs#L253-L336). One section contains instructions, generated rows, a context menu, a focus frame and selection details.

### Row and frame

[Rows](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tree_story.rs#L264-L298) show a file, closed folder or open folder icon.
Left padding starts at 12 pixels and increases by 16 pixels per depth level.
Lines 279 and 318 apply the theme radius to the row and frame respectively.
The [frame](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tree_story.rs#L311-L334) uses a one-pixel border with a focus color. The section width is 480 pixels. Tree height is 540 pixels.
Line 333 puts the selected path in secondary text beside the selection label, outside the rows.
The separate index uses the flattened row order. The first change shows a path but omits the index.
No capture verifies the typography, icons, spacing, corners or focus frame.

### Targets and dismissal

A [full row click](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/base/src/tree.rs#L498-L542) selects the entry and toggles a folder.
A drag away cancels the click. Right-click marks a separate row.
The first change uses a separate expansion button and selects the invoked context row.
The [menu builder](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/tree.rs#L113-L139) checks row identity and enabled state. The keyboard trigger belongs to the selected row.
The story handlers read selection separately. The code alone cannot prove a command acts on a different right-clicked row.
Explorer tests deliberately check the invoked row when focus or right-click differs from selection.

[Open](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tree_story.rs#L300-L310) applies only to files. The first change also offers it on Documents.
Both reference row types offer Rename, Copy Name, Copy Path and Delete. A divider precedes Delete.
The first change lacks that divider. The [component checks](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/tree.rs#L207-L260) navigate the submenu with arrow keys and Enter.
The initial tests check named activation, pointer selection and Escape. A separate check covers arrow keys.

## Extended behavior

The [public Tree](../../../../backends/foundation_ui/src/components/collections.rs) keeps generic keyboard activation by default.
File rows opt into separate selection and Rename events.
Space selects a row. Enter selects a new row or requests Rename on the selected row.
The [desktop host](../../../../backends/foundation_ui_native/src/desktop/host.rs) uses the menu anchor for the temporary highlight and focus return.
This lets Copy Path refer to Documents while Project brief.pdf stays selected.

The desktop sample uses Documents and Notes.txt as roots. It does not scan the user's files.
Filtering roots gives a repeatable empty state without a loading delay.
The application gets random bytes from the context environment. A single bit selects one of the two roots.
The test supplies seed 2435 in both modes. It compares repeated choices with and without an empty selection attempt.
The signed Server client keeps a separate context.

## Command navigation

The outer file actions are in a popover. The Copy submenu already has arrow handling.
Focus must enter the first command when the popover opens.
The shared keyboard handler checks the nested menu first. Only unhandled vertical arrows move between the outer file commands.
The counter changes when the application accepts a command. Menu navigation and dismissal do not change it.

The detail and preview share selection and the active menu.
[Back](../../../../backends/foundation_ui/examples/component_explorer/src/catalog.rs) must clear the Tree menu before it refreshes the preview.
The panel keeps the selected key and the folder state.
