# Plan for Button gallery example

The original plan records approval on 15 December 2026. This revision awaits review.

## Implementation

- Open Button with Size: Medium and Options above Pressed style.
- Follow the [twelve sections](../features/03-story.md#gallery-acceptance-checks) in order.
- Keep shared options and selection controls in sync. Apply Loading only to the affected examples.
- Keep application Save controls and action receipts outside this gallery.

## Test

- Run the [26 scenarios and four size rows](../checks/04-acceptance/gallery.feature) in Local and signed Server modes.
- Compare word order, symbols, progress arcs, joined edges, sizes and the final scroll position.
- Reject repeated activation during Loading. Check that caret actions open no menu.
- Compare the [three Kit images](../research/01-source.md#reference-images). Use the [measurements](../checks/04-acceptance/visuals.md). Record missing evidence separately.

## Reference

Use the [source evidence](../research/01-source.md).

## Kit captures

- [Light top](../../../design/explorer-review/reference/light/10-button.jpg)
- [Light continuation](../../../design/explorer-review/reference/light/10-button-page2.jpg)
- [Dark top](../../../design/explorer-review/reference/dark/10-button.jpg)
