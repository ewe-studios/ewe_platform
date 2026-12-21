# TitleBar source evidence

## Question

Which source defines this behavior, and where can a user observe it?

## Evidence

- [Kit source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/title_bar.rs), pinned to revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
- [Explorer coverage](../../../checks/explorer-coverage/reference-modules.md).

The Kit gallery has no dedicated TitleBar registration. Use the [gallery shell](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/title_bar.rs).

## Questions and answers (Q&A)

- **What should the example show?** The window moves and its title stays visible.
- **What else should the check observe?** A drag that starts on a title-bar action does not move the window.
- **What is the record status?** These source observations support proposed checks.

## Reference images

Shared example in the gallery shell. No dedicated Kit capture exists for this story.
The Introduction capture shows the gallery title bar. Verify dragging separately.

- [Light Kit capture](../../../design/explorer-review/reference/light/01-introduction.jpg)
