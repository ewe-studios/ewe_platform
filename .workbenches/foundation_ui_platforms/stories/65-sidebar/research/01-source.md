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

## Source boundaries

The story starts on Playground. The switch belongs to the story and all first children read it.
The [company actions](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sidebar_story.rs#L529-L546) have no story handler.
The [project controls](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sidebar_story.rs#L605-L647) supply a tooltip and two empty child handlers.
The [path handlers](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sidebar_story.rs#L682-L707) separate parent selection from child clearing.
Choose the parent before Home in the return example. Home alone only changes the parent.
The [layout](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/sidebar/mod.rs#L35-L126) sets the collapsed width and transition.
The [menu](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/sidebar/menu.rs#L790-L874) separates visible labels from icon buttons.

## Reference images

Only the expanded left layout has a Kit capture. See the [measurements](../checks/04-acceptance/visuals.md).

- [Light Kit capture](../../../design/explorer-review/reference/light/66-sidebar.jpg)
