# Plan for App Menu Bar gallery example

The owner approves this plan on 15 December 2026.

## Implementation

- Set up the fixture so the shared application menu bar has Edit open.
- Use the public control interface to perform the action in the [scenario](../features/03-story.md).
- Expose the result for inspection so the check can confirm that Edit closes and no item action runs.

## Test

- Start with a fresh fixture and confirm the starting state.
- Exercise the example in Local and signed Server modes where supported.
- Verify that Edit closes and no item action runs.
- Record the input path and observed result. Keep the result pending until the check runs.

## Reference

Use the [source evidence](../research/01-source.md).

## Shared menu comparison

Use the [feature](../features/03-story.md) and [Kit source](../research/01-source.md).
Kit has no capture for this menu. Use the application source for the open state.
Open Edit in the application menu bar. Press Escape. Check focus recovery, dismissal and the unchanged action count.
Select Français, then Dark. Check that only Français and Dark remain selected in their respective menus.
Use the application menu bar for these examples. The Edit popup in Menu has a different role.
Record separate local and signed server results.
Keep setup, input and measurements in the driver. Use explicit Given, When and Then steps.

## Open the Components page

The owner selects the Components page on 22 December 2026.
[The shared menu feature](../features/03-story.md) requires one Open action for both commands.
The [Kit source](../research/01-source.md) supplies the menu labels and order.

1. Start on the Stories page.
2. Choose Open... from the application menu.
3. Check that Explorer displays the Components page.
4. Repeat from Stories with Open Website in Help.
5. Repeat with Command-O on macOS.
6. Check that each input sends one Open action and closes the menu.
7. Check that Explorer opens no external page.
8. Repeat in local and signed server modes.
