# Breadcrumb source evidence

## Question

Which source defines this behavior, and where can a user observe it?

## Evidence

- [Kit source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/breadcrumb.rs), pinned to revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
- [Explorer coverage](../../../checks/explorer-coverage/04-navigation.md#breadcrumb).

The gallery registers [BreadcrumbStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L74). See the [render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/breadcrumb_story.rs#L51).

## Questions and answers (Q&A)

- **What should the example show?** The example displays “Selected: Documents”.
- **What else should the check observe?** Activating a segment without a callback leaves the selection unchanged.
- **What is the record status?** These source observations support proposed checks.

- [08-breadcrumb](../../../design/explorer-review/reference/light/08-breadcrumb.jpg)
- [Breadcrumb](../../../design/explorer-review/foundation/1320x1000-light/components/Breadcrumb.png)
