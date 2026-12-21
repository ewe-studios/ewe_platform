# Desktop Tabs findings

## 15 December 2026

The original [panel](../../../../backends/foundation_ui/examples/component_explorer/src/panels/tabs.rs) uses one responsive strip.
Its gallery preview tests cover Overview and Details. Those tests cannot detect missing detail examples.
The first six [acceptance tests](https://github.com/ewe-studios/ewe_platform/blob/13833d4926e44b2948a0958cd9967370d9debf47/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/tabs_review.rs) fail on missing named controls or labels.

The desktop host finds the named button inside an icon wrapper.
The revised tests keep decorative icons out of the focus order.

The desktop theme gives ordinary buttons a minimum height of 44 pixels.
The tab style sets both height and minimum height. The size check now measures a different height for each setting.
The first style build mixed two color representations. The light and dark palettes now use the same representation.

A tab keeps its key when the user moves or removes another tab.
The host checks that the source and destination share a parent.
The action checks the destination against the current view. It resolves the source within the same row.
The same signed action handles selection, secondary click and drop.
The Tree control reuses its existing keyboard context action for secondary clicks.

## Pinned source audit

The comparisons below describe the first Explorer implementation before the correction.

The [story](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs) uses revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
This audit uses the linked GitHub files. It excludes the external source checkout.
The workbench screenshots show the icons. They cannot establish which buttons change the state.

### Actions

The [standard example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L208-L255) supplies arrows, an inbox and an ellipsis.
The [folder example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L342-L390) supplies close icons and a plus button.
The [dynamic example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L393-L466) also supplies a close icon.
None of those icons has its own click handler.
The [button helper](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/button/button.rs) calls a supplied handler.
This finding does not exclude a click reaching the enclosing tab.

The Explorer arrows skip disabled Profile. Inbox selects Mail. The folder plus button creates a tab.
The folder and dynamic close icons remove tabs. The standard strip lacks a separate ellipsis.
These are local choices. The toolbar and editing tests currently check these choices.

### Selection and layout

The reference shares one active position across seven static strips. The Explorer keeps a separate selection for each strip.
Both disable Profile in the standard, pill and outline rows. Both use the longer documents label in pill and outline.
Both show three icon choices in the segmented row. The last example divides space equally.

The [size helper](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/lib.rs#L538-L570) offers four sizes. The Explorer omits the smallest size.
The reference supports unlimited width and limits of 60, 90, 120 and 160 pixels.
The [tab helper](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/tab/tab.rs) truncates long labels and exempts icon choices.
The Explorer limits the first four strips to two visible choices instead of limiting each label.

The [tab bar](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/tab/tab_bar.rs) creates a separate menu when enabled.
It lists every choice with the full label or icon, selection and disabled state. It reuses the tab action.
The reference starts with More off. The first six strips accept the option.
The Explorer starts with More on. It shows overflow choices for the first four strips when space is limited.

### Dynamic tabs

The [editing functions](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L75-L136) start with three numbered tabs.
Both versions select a new tab, preserve its identity during reorder and support all three context close commands.
The reference scrolls to the new tab, uses a segmented strip and retains at least one tab.
It limits the selected position to the last available position after a close.
The Explorer wraps an outline strip, permits an empty list and keeps the selected key when possible.
The reference uses the pointer half of the target and the text direction to determine placement.
The Explorer moves to the destination position and adds two keyboard menu commands for movement.

## Correction

The first acceptance tests gave actions to passive icons. The revised tests check the parent tab instead.
The Explorer now uses passive content for the toolbar and folder symbols.
The dynamic close symbol also belongs to its parent tab. The context menu performs the close command.

The revised test selects Documents at position three. It expects Map in the segmented strip.
The two-choice strip has no third position, so neither choice shows selection.
The dynamic strip keeps its independent selection.

The corrected More menu has distinct entry names. The strip and its entries share the same selection keys.
A separate menu avoids duplicate strip choices when the host widens the window.
The public control keeps its original overflow behavior unless the caller requests the full menu.

The dynamic example now uses a segmented strip. Its scroll handle reveals the selected tab after an addition.
The edit handler retains the last tab and limits the selected position after a close.
The corrected keyboard action uses Alt with Left or Right. This is an Explorer keyboard equivalent for dragging.
It adds no command to the three-item reference menu.
The drop target records the pointer half. Right-to-left layout reverses the meaning of each half.

[Verification results and open checks](progress.md)
