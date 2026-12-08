---
status: approved
approved: true
approved-by: user
approval-quote: "ok, approving research and stories, lets commit nad sign, then lets write the tests for the executable specification"
session-id: 01a20c97-a390-7911-819a-b54cd6877fce
approval-time: 2026-12-08T15:13:08.595Z
content-sha256: a9ebcd1ef79771a7fefe791429ef60cde0419d2ab68189cc1c6f7849959ac5fb
---

# Selection across child views

Recovered from the owner discussion.

Who owns the current image when the user selects a thumbnail and two parts of the gallery need the selection?

In the cookbook, clicking a chat row emits `ChatSelected` with its chat identifier.
The parent keeps a subscription, which calls its handler when the child emits that event.
The parent updates shared selection and requests a redraw when the value changes.
The row list and message pane each read that selection. [Row event](https://github.com/BriteSnow/rust-gpui-cookbook/blob/5c4a833bf4b6ce5ccaa133d3976dd739f73e1b26/src/view/minis/chat/chat_list_view.rs#L50-L81) · [Parent subscription](https://github.com/BriteSnow/rust-gpui-cookbook/blob/5c4a833bf4b6ce5ccaa133d3976dd739f73e1b26/src/view/minis/chat/chat_mini_view.rs#L20-L35) · [Selection update](https://github.com/BriteSnow/rust-gpui-cookbook/blob/5c4a833bf4b6ce5ccaa133d3976dd739f73e1b26/src/view/minis/chat/chat_mini_view.rs#L58-L66) · [Message pane](https://github.com/BriteSnow/rust-gpui-cookbook/blob/5c4a833bf4b6ce5ccaa133d3976dd739f73e1b26/src/view/minis/chat/chat_view.rs#L23-L45)

For example, the third thumbnail can report which image the user chose. The part that owns the current image can then supply the selection to both views.
The chat example shows how a child reports a selection to its parent. A menu request instead names the receiver that should perform the operation.
The gallery feature requires the matching large image and the thumbnail behavior described in its scenarios. The chat source gives evidence for the state flow only.
It does not verify image delivery, order, the slide effect, or what happens at the first and last images.

[Related feature](../features/01-show-and-browse-the-gallery.md)
