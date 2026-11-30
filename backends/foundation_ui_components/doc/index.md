# Accessible browser components

[Crate README](../README.md)

Use this crate to build controls with keyboard and accessibility behavior. Supply styles in your application.
The component functions return a tree that the browser runtime mounts. The application owns its data and decisions.

## Start building

- [Build and run a note form](getting-started/index.md#create-the-application) covers the Rust entry point, field, submit action, and browser page.
- [Add keyboard tabs](usage/index.md#add-keyboard-tabs) shows how focus and selection change.
- [Connect a control to state](usage/index.md#connect-a-control-to-state) explains config, slots, signals, and callbacks.
- [Choose a button](usage/index.md#choose-a-submit-button-or-a-local-action) shows when to submit a form or handle a click.

## Choose a component family

| Need | Functions | Start here |
| --- | --- | --- |
| Basic controls and display | `button`, `toggle`, `toggle_group`, `separator`, `avatar` | [Button API](../src/button.rs), [toggle API](../src/toggle.rs) |
| Select one or more options | `switch`, `checkbox`, `checkbox_group`, `radio_group` | [Checkbox API](../src/checkbox.rs), [radio API](../src/radio.rs) |
| Show one part of a view | `collapsible`, `accordion`, `tabs` | [Keyboard tabs](usage/index.md#add-keyboard-tabs), [accordion API](../src/accordion.rs) |
| Show an overlay or message | `dialog`, `alert_dialog`, `drawer`, `drawer_with_snap`, `popover`, `tooltip`, `preview_card`, `toast_viewport` | [Dialog API](../src/dialog.rs), [popover API](../src/popover.rs), [toast API](../src/toast.rs) |
| Group commands and links | `menu`, `context_menu`, `menubar`, `navigation_menu`, `toolbar` | [Menu API](../src/menu.rs), [navigation API](../src/nav_menu.rs) |
| Pick or look up a value | `select`, `combobox`, `autocomplete` | [Picker API](../src/pickers.rs) |
| Read values and submit a form | `field`, `input`, `fieldset`, `form`, `number_field`, `otp_field` | [Note form](getting-started/index.md#mount-a-labeled-field), [number field API](../src/number_field.rs) |
| Show progress, a range, or loading | `progress`, `meter`, `slider`, `scroll_area`, `skeleton` | [Progress API](../src/progress.rs), [surfaces API](../src/surfaces.rs) |
| Compose navigation and remote content | `floating_nav`, `remote_page` | [Floating navigation API](../src/floating_nav.rs), [remote page API](../src/remote_page.rs) |

See the [public exports](../src/lib.rs) for all functions and their configuration types.
