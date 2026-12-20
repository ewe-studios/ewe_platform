# Plan for Rating gallery example

The owner approves this revision on 20 December 2026 for pull request 2673.
Implement the gallery examples in Local and signed Server modes.
Keep the existing checks. Compare the rendered examples with the following Kit captures.

- [Light Kit capture](../../../design/explorer-review/reference/light/56-rating.jpg)

## Implementation

- Use the [Kit layout](../checks/04-acceptance/visuals.md) and [light capture](../../../design/explorer-review/reference/light/56-rating.jpg).
- Start with Medium and three groups of five. Keep Disabled at two.
- Share the Default value with Color. Keep changes in Color local until Default changes.
- Keep hover separate from selection. Apply size changes to all three groups.

## Test

Run the [gallery feature](../features/03-story.md) and [all eleven cases](../features/03-story.md#scenarios) in both modes.
Compare text, frames, icon positions, colors and focus. Reject extra stars, sections or dispatches.
Record [visual and interaction results](../checks/04-acceptance/check.md) separately.

## Reference

Use the [source evidence](../research/01-source.md).
