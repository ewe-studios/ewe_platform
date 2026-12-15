# WindowBorder source evidence

## Question

Which source defines this behavior, and where can a user observe it?

## Evidence

- [Kit source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/window_border.rs), pinned to revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
- [Explorer coverage](../../../checks/explorer-coverage/reference-modules.md).

The Kit gallery has no dedicated WindowBorder registration. Use the [shared desktop window frame](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/window_border.rs).

## Questions and answers (Q&A)

- **What should the example show?** The tiled edge loses its outer inset.
- **What else should the check observe?** Check only the edges the platform exposes to the application.
- **What is the record status?** These source observations support proposed checks.

## Reference images

Shared example in the desktop window frame. No dedicated Kit capture exists for this story.
The available captures omit the window border in the tiled or resize states.
