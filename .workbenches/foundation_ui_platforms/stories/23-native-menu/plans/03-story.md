# Plan for Native Menu gallery example

The [owner decision](../../../progress.md#kit-review-and-desktop-implementation-on-20-december-2026) covers this audited component.

## Implementation

- Set up the fixture so the Native Menu panel is open on a supported host.
- Use the public control interface to perform the action in the [scenario](../features/03-story.md).
- Start Word Wrap checked. Read its current value each time Builder API or Dropdown opens.
- Keep the Edit definition separate. Send ordinary actions to the focused story without adding a report.

## Test

- Start with a fresh fixture and confirm the starting state.
- Exercise the example in Local and signed Server modes where supported.
- Run all [gallery scenarios](../features/03-story.md#scenarios) in both modes.
- Compare the [Kit light capture](../../../design/explorer-review/reference/light/47-nativemenu.jpg) with the [measurements](../checks/04-acceptance/visuals.md).
- Check that Github requests https://github.com once and Disabled item has no effect.
- Record the input path and observed result. Keep the result pending until the check runs.

## Reference

Use the [source evidence](../research/01-source.md).

## Desktop comparison

The existing command wrapper omits the distinct native examples.
Compare the [Kit page](../../../design/explorer-review/reference/light/47-nativemenu.jpg) and [section measurements](../checks/04-acceptance/visuals.md).
Use the [audit](../../../checks/explorer-coverage/kit-audit.md) and [gallery examples](../features/03-story.md#scenarios).

1. Render the builder, menu items and dropdown examples with the correct mouse buttons.
2. Toggle Word Wrap in the builder and Open Menu. Check both full menus after each choice.
3. Exercise Open Recent and dismissal. Reject the disabled item from both keyboard and pointer.
4. Capture the external link request once through the host driver without opening a browser.
5. Start each case with a visible gallery. Use named targets and check local and signed server views.
6. Keep setup, input and measurements in the driver. Compare observations only in explicit Then steps.
7. Record the result of each example. Keep missing platform evidence open.

## Deliver the host menu

The [host support issue](https://github.com/ewe-studios/ewe_platform/issues/2927) tracks the missing popup operation.
Keep the [original example](../../../design/explorer-review/reference/light/47-nativemenu.jpg) and the same command order on every supported host.

1. Build a typed request from named entries, checks, disabled states and the trigger position.
2. Use the receiving window to show the AppKit menu on macOS or the system popup on Windows.
3. Dispatch only the selected enabled command. Dismissal sends no command.
4. Follow the Kit fallback on hosts without native support. Report that result separately from native menu results.
5. Inject a simulated host for the desktop cases. Check the requested anchor before the operating system adjusts placement.
6. Verify native presentation on each supported platform. Keep missing live results open.
7. Keep platform dependencies specific to their target. Use the shared workspace versions.
