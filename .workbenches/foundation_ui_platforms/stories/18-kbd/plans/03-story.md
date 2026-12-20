# Plan for Kbd gallery example

The owner approves this revision on 20 December 2026 for pull request 2673.
Implement the gallery examples in Local and signed Server modes.
Keep the existing checks. Compare the rendered examples with the following Kit captures.

- [Light Kit capture](../../../design/explorer-review/reference/light/38-kbd.jpg)

## Implementation

- Set up Default, Outlined and Label in source order. Keep the catalog preview separate.
- Use the public control interface to perform the action in the [scenario](../features/03-story.md).
- Expose the result for inspection so the check can confirm that each hint displays its own key and reading them emits no command.

## Test

- Start with a fresh fixture and confirm the starting state.
- Exercise the example in Local and signed Server modes on desktop.
- Verify that each hint displays its own key and reading them emits no command.
- Record the input path and observed result. Keep the result pending until the check runs.

## Reference

Use the [source evidence](../research/01-source.md).

## Comparison procedure

Use the [measured Kit layout](../checks/04-acceptance/visuals.md) and [four gallery cases](../features/03-story.md#scenarios).
Check all four heading and description pairs. Compare each group with its own description.
Read eight plain hints, three outlined hints and four literal labels in order.
Reject extra controls, missing symbols and command effects. Check the preview separately from the open page.

## Desktop observation names

Use `panel-title` and `panel-description` for page copy.
The test expects `kbd-{section}-title` and `kbd-{section}-description` for default, outlined and label.
The [driver](../../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/kbd/infra/drivers/desktop.rs) lists individual hint names.
These are proposed observation names. The current sample supplies only plus, minus and Escape.
The full-page check rejects unexpected named elements under `kbd-`.
