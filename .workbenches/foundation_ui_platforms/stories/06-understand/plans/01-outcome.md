# Browse visual information

## Evidence and scope

The carousel demo pairs previous and next controls with keyboard movement.
See `crates/story/src/stories/carousel_story.rs` at the [local revision](../../../WORKBENCH.md).
The [feature](../features/01-outcome.md) defines the required result. The example supplies the interaction.

## Visual reference

| Image sequence | Alternate state |
| --- | --- |
| One → Two | Image unavailable → Description |

## State and actions

Give each item a stable name and text alternative. Expose the position, direction and available actions. Check chart summaries and image failures. Keep this example separate from Gallery loading rules.

## Foundation integration

Pass the description and navigation actions through the ordinary view path. Keep image loading separate from `foundation_ui_gpu` surface management.
Test a failed image with no graphics acceleration requirement. Check its description and advance to the next image on each host.

Use the [runtime catalog](../../../runtime-catalog.md) to check local and server delivery.

## Host candidates

| Host | First capability to verify |
| --- | --- |
| Browser | Named buttons and image alternatives |
| Apple mobile | Paged TabView |
| Android | HorizontalPager |
| Desktop | Focusable previous and next controls |

## Verification

Write the shared Rust examples before the host drivers. Route each accepted input to the named application action.
Compare visible state, accessible state, focus and action counts after a full view and a named update.
Verify both themes and a language change. Record unavailable native behavior and the effect on the user.
Capture each host before accepting its appearance. Follow the [release conditions](../../../RELEASE.md).

## Independent review check

Fail the active image after selection. Check the position on return. Change chart values and check that the accessible summary changes.
