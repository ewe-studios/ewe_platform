---
status: approved
approved: true
approved-by: user
approval-quote: "ok, approving research and stories, lets commit nad sign, then lets write the tests for the executable specification"
session-id: 01a20c97-a390-7911-819a-b54cd6877fce
approval-time: 2026-12-08T15:13:08.595Z
content-sha256: 3f3c2c3ebe9959047547dbb626ec897f958f4d4e0da6c1da84434d668f653f3c
---

# What the GPUI cookbook and counter taught us

Which ideas from the Zed user interface framework (GPUI) counter and cookbook should guide the Ewe desktop work?

This note records the earlier exploration.

## 1. A view can own its behavior

In the counter, `add_one` changes the count and requests a redraw. The pointer click and the keyboard action both call it.
A menu can request an operation. The receiving view owns the update, so a reader can find the behavior in one place.
[Counter source, lines 17–21 and 81–97](../../../backends/foundation_ui/examples/gpui/src/main.rs) · [Action and form evidence](../stories/02-submit-greeting/research/01-view-actions-and-form-state.md)

## 2. Switching screens can preserve their state

The cookbook root creates Hello and Chat once. It keeps a handle to each screen and selects which one to display.
Type Ada in Hello, switch to Chat, then return. Hello still has the same input. The framework can draw that screen again.
The owner described this as the start of a view manager. A view manager would keep screen state available as users move between screens.
[Root construction and rendering](https://github.com/BriteSnow/rust-gpui-cookbook/blob/5c4a833bf4b6ce5ccaa133d3976dd739f73e1b26/src/view/root_view.rs#L12-L44) · [Hello input](https://github.com/BriteSnow/rust-gpui-cookbook/blob/5c4a833bf4b6ce5ccaa133d3976dd739f73e1b26/src/view/minis/hello/hello_mini_view.rs#L11-L32)

## 3. The receiver declares its identity and the sender names its target

The owner specified that a receiver declares a stable identifier. It names that receiver across redraws and focus changes.
Each command names the operation and its target. This also applies when focus or another mechanism selects the receiver.

Suppose two counters declare `left-counter` and `right-counter`. A menu can send `Increment` to `left-counter` while `right-counter` has focus.
A shortcut for the focused counter uses focus to choose `right-counter`. It then sends `Increment` with `right-counter` as the target.
Focus answers which receiver to choose. The target identifier answers which receiver should handle the command.

GPUI supports dispatch through current focus or through a specific rendered element's focus handle.
Code with an entity handle can update that instance. These mechanisms provide evidence for delivery paths. The example has only one counter.
[Specific element dispatch](https://github.com/zed-industries/zed/blob/46375fbf64574f01dc08fd2d2998aa7bbb7f0377/crates/gpui/src/window.rs#L649-L659) · [Focused dispatch](https://github.com/zed-industries/zed/blob/46375fbf64574f01dc08fd2d2998aa7bbb7f0377/crates/gpui/src/window.rs#L2920-L2934)

In the cookbook, a chat row reports the selected chat to its parent. The parent owns the selection that both panes display.
The gallery applies that lesson when a thumbnail reports which image the user chose. [Child selection evidence](../stories/03-browse-image-gallery/research/01-child-selection.md)

## 4. One place should explain the complete theme update

The cookbook preferences change the mode. The theme code installs the new colors.
It calls preferences again to restore the text size and refresh the windows. The theme button and shortcut call the same preference operation.

The owner proposed a central theme manager that the root can use.
If I enlarge the text and select light mode, one operation should explain why the colors change and the larger text stays.
Application ownership and root ownership are both open. [Preference update](https://github.com/BriteSnow/rust-gpui-cookbook/blob/5c4a833bf4b6ce5ccaa133d3976dd739f73e1b26/src/global/ui_prefs_state.rs#L52-L60) · [Theme application](https://github.com/BriteSnow/rust-gpui-cookbook/blob/5c4a833bf4b6ce5ccaa133d3976dd739f73e1b26/src/theme/colors/theme_colors.rs#L42-L55) · [Retained view and appearance evidence](../stories/01-render-hello/research/02-retained-views-and-appearance.md)

## 5. Zoom and icons show which choices belong to the application

The cookbook chooses the zoom keys and step size. GPUI scales dimensions that use relative units.
On the first increase, the base size goes from 20 to 24 pixels. The Hello input limit goes from 175 to 210 pixels by calculation.
The fixed-width theme button stays at 22 pixels. The icon file supplies the shape, the button chooses the moon or sun, and the theme supplies the color.
The earlier session records the cookbook launch. The size figures come from its source.
[Zoom bindings](https://github.com/BriteSnow/rust-gpui-cookbook/blob/5c4a833bf4b6ce5ccaa133d3976dd739f73e1b26/src/action/zoom.rs#L6-L25) · [Hello input width](https://github.com/BriteSnow/rust-gpui-cookbook/blob/5c4a833bf4b6ce5ccaa133d3976dd739f73e1b26/src/view/minis/hello/hello_mini_view.rs#L59-L69) · [Theme icon](https://github.com/BriteSnow/rust-gpui-cookbook/blob/5c4a833bf4b6ce5ccaa133d3976dd739f73e1b26/src/view/title_view.rs#L74-L101)

## RenderPlatform decision

The owner specified that one view type can define `web()` and use that presentation on all three platform groups.
The default `mobile()` and `desktop()` methods each call `web()`. The author can override either one independently.
The native core supplies the receiving platform and the wrapper selects the method. Each presentation can use the same actions.

The view manager, menu delivery design, and central theme manager remain design ideas.
The direct GPUI counter verifies a native window and input on macOS. The shared Foundation view still needs its own proof.
[Direct GPUI window evidence](../stories/01-render-hello/research/01-direct-gpui-window.md) · [Shared view feature](../stories/01-render-hello/features/01-display-shared-text.md)

## Discussion record

The local transcript `codex-session-01a253e1-4701-7891-b9e3-ba7a23da756b.md` records the five lessons at lines 10055–10065.
Lines 10076–10087 record the owner's correction and the two-counter example.
The `RenderPlatform` discussion precedes the five lessons at lines 10004–10041.
