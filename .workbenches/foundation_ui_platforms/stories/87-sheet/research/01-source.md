# Sheet source evidence

Kit registers `SheetStory` for this component. Inspect Options, Placement, Scrollable Sheet and Focus back test in the reference example.
The Foundation logical end example differs from the physical Kit placements.
See the [measurements](../checks/04-acceptance/visuals.md). The source supplies the open states.

## Kit revision

`18cbaf6b64be0cc9d06115526bec6abb172bd21d`

- [crates/story/src/gallery.rs](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L131)
- [crates/story/src/stories/sheet_story.rs](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sheet_story.rs)
- [crates/base/src/sheet.rs](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/base/src/sheet.rs)
- [crates/component/src/sheet.rs](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/sheet.rs)
- [crates/base/examples/showcase/components/sheet.rs](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/base/examples/showcase/components/sheet.rs)

## Explorer evidence

[Example inventory](../../../checks/explorer-coverage/07-dialogs.md#sheet) · [Module inventory](../../../checks/explorer-coverage/reference-modules.md)

## Questions and answers (Q&A)

What should the reviewer observe? The opener regains focus after each close.
What does the image establish? It shows the Sheet layout. It cannot establish the action result.

## Approval

This source index makes no claim of owner approval or test success.

## Reference images

The single Kit image shows the closed light gallery.

- [Light Kit capture](../../../design/explorer-review/reference/light/64-sheet.jpg)

[Story](../STORY.md)
