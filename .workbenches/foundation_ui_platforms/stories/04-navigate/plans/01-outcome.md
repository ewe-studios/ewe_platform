# Return to my workspace

## Evidence and scope

The tabs demo includes a width limit and a menu for additional tabs.
See `crates/story/src/stories/tabs_story.rs` at the [local revision](../../../WORKBENCH.md).
The [feature](../features/01-outcome.md) defines the required result. The example supplies the interaction.

## Visual reference

| Open tabs | Alternate state |
| --- | --- |
| Notes → Photos → Notes | Overflow → Notes |

## State and actions

Store selected names separately from visible positions. Preserve history and focus when the layout changes. Test back navigation and narrow widths.

## Foundation integration

Bind the tab action to the document name in `foundation_ui_runtime`. Let each host control focus.
Resize the window and replace the tab strip by name. Check that one Notes tab remains active with its original content.

Use the [runtime catalog](../../../runtime-catalog.md) to check local and server delivery.

## Host candidates

| Host | First capability to verify |
| --- | --- |
| Browser | Tab list with roving focus |
| Apple mobile | TabView and NavigationStack |
| Android | TabRow and navigation state |
| Desktop | Named tab strip with overflow menu |

## Verification

Write the shared Rust examples before the host drivers. Route each accepted input to the named application action.
Compare visible state, accessible state, focus and action counts after a full view and a named update.
Verify both themes and a language change. Record unavailable native behavior and the effect on the user.
Capture each host before accepting its appearance. Follow the [release conditions](../../../RELEASE.md).

## Independent review check

Open Photos through the menu. Return to Notes. Check focus and one selection per accepted action.
