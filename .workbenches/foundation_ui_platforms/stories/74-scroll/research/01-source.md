# Scroll source evidence

## Question

Which source defines this behavior, and where can a user observe it?

## Evidence

- [Kit source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/scroll/scrollable.rs), pinned to revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
- [Explorer coverage](../../../checks/explorer-coverage/reference-modules.md).

The Kit gallery has no dedicated Scroll registration. Use the [shared ScrollbarStory example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/scrollbar_story.rs).

## Questions and answers (Q&A)

- **What should the example show?** The vertical position changes and the right edge stays visible.
- **What else should the check observe?** An axis stays at its initial offset when its content fits.
- **What is the record status?** These source observations support proposed checks.

## Reference images

Shared example in the Scrollbar. No dedicated Kit capture exists for this story.
The Scrollbar panel shows the scrollable example. Verify independent scrolling on both axes separately.

- [Light Kit capture](../../../design/explorer-review/reference/light/59-scrollbar.jpg)
