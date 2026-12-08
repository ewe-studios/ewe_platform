---
status: approved
approved: true
approved-by: user
approval-quote: "ok, approving research and stories, lets commit nad sign, then lets write the tests for the executable specification"
session-id: 01a20c97-a390-7911-819a-b54cd6877fce
approval-time: 2026-12-08T15:13:08.595Z
content-sha256: 1d4e8e26ce98b57ebaf091fee5c4e26093775f11939a2f8a67d90876c0647ef9
---

# Retained views and appearance

Recovered from the owner discussion.

What should a desktop application retain when its screen changes, and where should it apply appearance changes?

An entity is a handle to state that GPUI manages. The cookbook root creates Hello and Chat once and retains their entities.
Each render includes the active entity. If I enter Ada, switch to Chat, and return, the same input state is available.
The owner called this the start of a view manager. The source shows two retained fields and a choice during rendering.
This pattern preserves state across screen switches. The selected screen can still redraw. [Root view, lines 12–44](https://github.com/BriteSnow/rust-gpui-cookbook/blob/5c4a833bf4b6ce5ccaa133d3976dd739f73e1b26/src/view/root_view.rs#L12-L44) · [Hello input entity, lines 11–29](https://github.com/BriteSnow/rust-gpui-cookbook/blob/5c4a833bf4b6ce5ccaa133d3976dd739f73e1b26/src/view/minis/hello/hello_mini_view.rs#L11-L29)

The cookbook sets the color mode in preferences. The color scheme code updates the component theme and installs application colors.
It then calls preferences to restore the selected text size and refresh windows.
The title button and the keyboard handler both call `UiPrefsState::toggle_color_mode`.
The keyboard path dispatches a named GPUI action. The button calls the preference method directly. [Preference code, lines 52–60 and 93–98](https://github.com/BriteSnow/rust-gpui-cookbook/blob/5c4a833bf4b6ce5ccaa133d3976dd739f73e1b26/src/global/ui_prefs_state.rs#L52-L60) · [Apply size and refresh](https://github.com/BriteSnow/rust-gpui-cookbook/blob/5c4a833bf4b6ce5ccaa133d3976dd739f73e1b26/src/global/ui_prefs_state.rs#L93-L98) · [Color update](https://github.com/BriteSnow/rust-gpui-cookbook/blob/5c4a833bf4b6ce5ccaa133d3976dd739f73e1b26/src/theme/colors/theme_colors.rs#L42-L55) · [Keyboard handler](https://github.com/BriteSnow/rust-gpui-cookbook/blob/5c4a833bf4b6ce5ccaa133d3976dd739f73e1b26/src/action/color_mode.rs#L4-L9) · [Title button](https://github.com/BriteSnow/rust-gpui-cookbook/blob/5c4a833bf4b6ce5ccaa133d3976dd739f73e1b26/src/view/title_view.rs#L74-L101)

The owner proposed a central theme manager the root can use. If I enlarge the text and select light mode, one operation should explain both results.
The application can share the manager across windows. A root can own it if each window needs its own appearance.
Ownership remains open. The cookbook also contains a disabled title bar in the root. Follow the active `TitleView` when tracing behavior. [Disabled title bar](https://github.com/BriteSnow/rust-gpui-cookbook/blob/5c4a833bf4b6ce5ccaa133d3976dd739f73e1b26/src/view/root_view.rs#L65-L70) · [Active title view](https://github.com/BriteSnow/rust-gpui-cookbook/blob/5c4a833bf4b6ce5ccaa133d3976dd739f73e1b26/src/view/title_view.rs#L36-L60)

The cookbook chooses zoom shortcuts and raises the base size from 20 to 24 pixels on the first increase.
GPUI scales relative dimensions against that size. The Hello input limit grows from 175 to 210 pixels by calculation.
The theme button uses a fixed width of 22 pixels. The embedded icon file supplies the shape, the button chooses the icon, and the theme supplies its color. [Zoom bindings](https://github.com/BriteSnow/rust-gpui-cookbook/blob/5c4a833bf4b6ce5ccaa133d3976dd739f73e1b26/src/action/zoom.rs#L6-L25) · [Size preferences](https://github.com/BriteSnow/rust-gpui-cookbook/blob/5c4a833bf4b6ce5ccaa133d3976dd739f73e1b26/src/global/ui_prefs_state.rs#L5-L11) · [Relative input width](https://github.com/BriteSnow/rust-gpui-cookbook/blob/5c4a833bf4b6ce5ccaa133d3976dd739f73e1b26/src/view/minis/hello/hello_mini_view.rs#L59-L69) · [Fixed button width](https://github.com/BriteSnow/rust-gpui-cookbook/blob/5c4a833bf4b6ce5ccaa133d3976dd739f73e1b26/src/view/title_view.rs#L9-L15) · [Icon assets](https://github.com/BriteSnow/rust-gpui-cookbook/blob/5c4a833bf4b6ce5ccaa133d3976dd739f73e1b26/src/assets/app_icon_registry.rs#L28-L38) · [Icon choice and color](https://github.com/BriteSnow/rust-gpui-cookbook/blob/5c4a833bf4b6ce5ccaa133d3976dd739f73e1b26/src/view/title_view.rs#L74-L101)

The earlier session records a macOS launch of the cookbook with nightly Rust. The sizes above come from source, without a measured zoom or theme result.
The retained screen and appearance examples inform how we read the shared Hello view. They add no view manager or appearance requirement to this feature.

[Related feature](../features/01-display-shared-text.md)
