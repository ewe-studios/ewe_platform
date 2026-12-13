# Correct a value

## Evidence and scope

The number input demo shows ranges, masks and disabled input.
See `crates/story/src/stories/number_input_story.rs` at the [local revision](../../../WORKBENCH.md).
The [feature](../features/01-outcome.md) defines the required result. The example supplies the interaction.

## Visual reference

| Quantity | Alternate state |
| --- | --- |
| Out of range → Error | Corrected → Accepted |

## State and actions

Keep draft text separate from the accepted number. Parse with the current locale. Keep composition and selection during validation. Test cancellation and denied speech permission.

## Foundation integration

Keep numeric validation in the shared component. Keep browser form bindings in the web adapter.
Use a named update in `foundation_ui_runtime` for the error.
Check that the browser and native hosts preserve the draft and selection. Submit the corrected value once.

Use the [runtime catalog](../../../runtime-catalog.md) to check local and server delivery.

## Host candidates

| Host | First capability to verify |
| --- | --- |
| Browser | Numeric input with associated error |
| Apple mobile | TextField with numeric formatting |
| Android | OutlinedTextField with supporting text |
| Desktop | Editable field with range validation |

## Verification

Write the shared Rust examples before the host drivers. Route each accepted input to the named application action.
Compare visible state, accessible state, focus and action counts after a full view and a named update.
Verify both themes and a language change. Record unavailable native behavior and the effect on the user.
Capture each host before accepting its appearance. Follow the [release conditions](../../../RELEASE.md).

## Independent review check

Check valid grouping for the selected locale. Reject malformed grouping and trailing text without sending an order. Verify one corrected numeric value.
