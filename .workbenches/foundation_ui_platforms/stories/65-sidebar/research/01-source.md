# Sidebar source evidence

## Question

Which source defines this behavior, and where can a user observe it?

## Evidence

- [Kit source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/sidebar/mod.rs), pinned to revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
- [Explorer coverage](../../../checks/explorer-coverage/04-navigation.md#sidebar).

The gallery registers [SidebarStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L133). See the [render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sidebar_story.rs#L433).

## Questions and answers (Q&A)

- **What should the example show?** The breadcrumb shows the chosen parent and child.
- **What else should the check observe?** Open a nested menu and verify its action does not select its parent route.
- **What is the record status?** These source observations support proposed checks.

- [66-sidebar](../../../design/explorer-review/reference/light/66-sidebar.jpg)
- [Sidebar](../../../design/explorer-review/foundation/1320x1000-light/components/Sidebar.png)
