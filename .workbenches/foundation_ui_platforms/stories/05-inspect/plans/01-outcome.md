# Find a row in a long list

## Evidence and scope

The virtual list demo jumps to row 50 and back to the top.
See `crates/story/src/stories/virtual_list_story.rs` at the [local revision](../../../WORKBENCH.md).
The [feature](../features/01-outcome.md) defines the required result. The example supplies the interaction.

## Visual reference

| Selected row | Alternate state |
| --- | --- |
| Row 50 → Top → Row 50 | Empty → No selection |

## State and actions

Use stable row keys and bounded pages. Preserve the logical selection when a row leaves the visible range. Check focus across page boundaries and data replacement.

## Foundation integration

Keep row identity in the shared component. Use named targets in `foundation_ui_runtime` when the visible page changes.
Scroll away from row 50 and insert a row before it. Compare the selected item across browser and native hosts.

Use the [runtime catalog](../../../runtime-catalog.md) to check local and server delivery.

## Host candidates

| Host | First capability to verify |
| --- | --- |
| Browser | Semantic rows with a bounded visible range |
| Apple mobile | List or LazyVStack |
| Android | LazyColumn with keyed items |
| Desktop | Virtual list with a scroll handle |

## Verification

Write the shared Rust examples before the host drivers. Route each accepted input to the named application action.
Compare visible state, accessible state, focus and action counts after a full view and a named update.
Verify both themes and a language change. Record unavailable native behavior and the effect on the user.
Capture each host before accepting its appearance. Follow the [release conditions](../../../RELEASE.md).

## Independent review check

Insert before a selected row outside the visible range. Cross a page boundary and check identity and current order.
