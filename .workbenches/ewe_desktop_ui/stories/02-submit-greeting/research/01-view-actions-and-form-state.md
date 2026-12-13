---
status: approved
approved: true
approved-by: user
approval-quote: "ok, approving research and stories, lets commit nad sign, then lets write the tests for the executable specification"
session-id: 01a20c97-a390-7911-819a-b54cd6877fce
approval-time: 2026-12-08T15:13:08.595Z
content-sha256: af60d862fe66797e8f43304fe1947ad41170cbe439fccd6ff56d7e99302b3184
---

# View actions and form state

Recovered from the owner discussion.

Where should the form keep its text and submission behavior when the user interacts with it?

The counter keeps its count and update method on the view. Both the pointer click and the named keyboard action call `add_one`.
The method changes the count and requests a redraw. A menu can also request an operation while the receiving view owns the update. [Counter source, lines 11–21 and 60–97](../../../../../backends/foundation_ui/examples/gpui/src/main.rs)

The owner said a receiver should declare a stable identifier and the sender should name it.
For example, a menu can send `Increment` to `left-counter` while `right-counter` has focus.
A shortcut for the focused counter can use focus to select `right-counter`, then name that target in the request.
The stable identifier names the same logical receiver across redraws and focus changes.

Upstream GPUI can dispatch through the current focus or through the focus handle of a specific rendered element.
Code with an entity handle can update that entity directly.
The standalone example has one counter. It does not demonstrate a registry of stable receiver names or addressed menu commands. [Specific focus handle](https://github.com/zed-industries/zed/blob/46375fbf64574f01dc08fd2d2998aa7bbb7f0377/crates/gpui/src/window.rs#L650-L659) · [Focused window route](https://github.com/zed-industries/zed/blob/46375fbf64574f01dc08fd2d2998aa7bbb7f0377/crates/gpui/src/window.rs#L2920-L2934)

The cookbook Hello view creates an input entity once. It reads the current name during rendering and derives the visible greeting from that value.
The input comes from `gpui-component`. The cookbook uses `gpui-pre`, while the counter pins GPUI from Zed. [Hello input](https://github.com/BriteSnow/rust-gpui-cookbook/blob/5c4a833bf4b6ce5ccaa133d3976dd739f73e1b26/src/view/minis/hello/hello_mini_view.rs#L11-L32) · [Cookbook dependencies](https://github.com/BriteSnow/rust-gpui-cookbook/blob/5c4a833bf4b6ce5ccaa133d3976dd739f73e1b26/Cargo.toml#L21-L29)

For the greeting story, enter Sam after submitting an empty form. The form needs current text and the state that controls the red border.
A valid submit displays the server greeting in the modal. The cookbook shows input ownership. The counter shows one operation shared by different inputs.
Neither example verifies the empty-input rule, the server response, or the modal. The story defines those results.

[Related feature](../features/01-validate-and-submit-a-greeting.md)
