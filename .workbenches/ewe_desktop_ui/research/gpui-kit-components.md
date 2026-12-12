---
status: draft
review: pending-owner-discussion
---

# GPUI Kit Component inventory

[Return to the study](gpui-kit.md) · [Base capabilities](gpui-kit-base.md).

Which controls does Kit supply with a default design?
This inventory covers all 71 public modules and 15 private file modules at the `gpui-component` crate root.
The inline crate-visible `actions` module forwards Base action types.
The source is revision `e4017e99e9bf629be9122f70dd29906b9c702b71`, read on 2026-12-12.
Each module name identifies a source file or directory under the singular `crates/component/src`.
[Module declarations and re-exports](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/lib.rs#L8-L126).

- [Controls and choices](#controls-and-choices)
- [Layout and navigation](#layout-and-navigation)
- [Feedback and content](#feedback-and-content)
- [Data and editors](#data-and-editors)
- [Window services and shared support](#window-services-and-shared-support)

## Controls and choices

| Module | Components or behavior |
| --- | --- |
| `button`, `checkbox`, `radio`, `switch` | Button variants, button group, dropdown button, icon and toggle support, checkbox, radio group, and switch. |
| `input` | Input, textarea, editor, number input, one-time password input, input group, tokens, search, and editor overlays. |
| `select`, `combobox`, `searchable_list` | Choice popup, searchable combined input and choice, list delegates and state, grouped choices, and vector sources. |
| `color_picker`, `slider`, `rating` | Color chooser, slider control, and rating input. |
| `form`, `label`, `kbd` | Form layout, fields and helpers, text labels, and keyboard shortcut display. |
| `questionnaire`, `setting` | Single or multiple choice questions and settings pages, groups, sections, and typed field presentations. |
| `time` | Re-exports calendar, date picker, and time field modules. |

[Button exports](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/button/mod.rs) · [Input exports](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/input/mod.rs#L28-L69) · [Settings exports](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/setting/mod.rs).

## Layout and navigation

| Module | Components or behavior |
| --- | --- |
| `accordion`, `collapsible`, `carousel` | Disclosure panels and a carousel with content, item, previous, next, and pagination parts. |
| `breadcrumb`, `link`, `pagination`, `stepper`, `tab` | Path links, navigation link, page controls, step indicators and triggers, tabs and tab bar. |
| `dock`, `grid_layout`, `resizable` | Dock area and panel presentation, grid, and resizable panels with custom handle appearance. |
| `scroll`, `sidebar`, `toolbar` | Scrollable elements and scrollbars, sidebar groups and menus, and grouped toolbar controls. |
| `group_box`, `separator`, `status_bar` | Grouped content, visual dividers, and a status area. |
| `virtual_list`, `title_bar`, `window_border` | Variable-size virtual list, title bar, and client window border with corner and inset helpers. |

[Carousel parts](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/carousel/mod.rs#L1-L26) · [Dock styles and exports](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/dock/mod.rs#L34-L72) · [Window and list exports](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/lib.rs#L116-L126).

## Feedback and content

| Module | Components or behavior |
| --- | --- |
| `alert`, `dialog`, `sheet` | Alert banners, normal and alert dialogs, dialog header, footer and content, and side sheets. |
| `popover`, `hover_card`, `tooltip`, `notification`, `live_region` | Anchored popups, hover details, tooltips, application or system notifications, and accessibility announcements. |
| `progress`, `shimmer`, `skeleton`, `spinner`, `empty` | Progress bar and circle, animated text highlight, placeholders, busy indicators, and empty states. |
| `avatar`, `badge`, `tag`, `marker`, `icon` | Avatar and group, labels and badges, markers with optional content, and icon views and names. |
| `attachment`, `bubble`, `message`, `message_scroller` | Attachment preview, status and actions, message bubbles and reactions, message groups, and anchored chat scrolling. |
| `description_list`, `clipboard`, `speech` | Label and value pairs, copy controls, speech button, indicator, waveform, and recognizer state and provider. |

[Dialog parts](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/dialog/mod.rs#L11-L19) · [Speech exports and conditions](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/speech/mod.rs#L18-L55).

## Data and editors

| Module | Components or behavior |
| --- | --- |
| `list`, `tree`, `table` | List delegates, rows and separators, tree navigation, semantic table parts, and a stateful data table with column and selection behavior. |
| `chart`, `plot` | Area, bar, candlestick, line, pie, radar and Sankey charts, with plotting and tooltip support. |
| `text`, `diff`, `highlighter` | Styled rich text and front matter, source diff presentation with selection and conflict support, and syntax highlighting interfaces. |
| `history` | History support that re-exports Base behavior. |

The data table accepts a delegate for row and column behavior and exposes table state and events.
Highlighting uses tree-sitter when enabled. With tree-sitter off, the crate exposes compatibility types and can use Syntect for highlighting.
With both features off, the input highlighter factory supplies no highlighter.
[Table exports](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/table/mod.rs#L1-L14) · [Chart exports](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/chart/mod.rs#L1-L15) · [Diff exports](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/diff/mod.rs#L14-L21) · [Highlighter selection](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/highlighter/mod.rs#L11-L48).

## Window services and shared support

| Module | Components or behavior |
| --- | --- |
| `command`, `menu`, `native_menu` | Command palette with searchable items, menu bar, context, dropdown and popup menus, and platform-native menus with a drawn fallback. |
| `theme`, `styled`, `sizing` | Theme schema, registry, colors, fonts, motion, component sizing, and styling extensions. |
| `global_state`, `root`, `window_ext`, `beyond_window` | Application and window support, the Base root plugin, window helpers, and the popup setting. |
| `component_traits`, `element_ext`, `index_path`, `touch_selection`, `inspector` | Control and element traits, row paths, touch selection handles and edit menu, and a debug or feature-enabled inspector. |

Styled widgets can wrap Base primitives and install their own size, variants, tokens, and presentation.
For example, `Button` holds a Base button. `Checkbox` holds a Base checkbox and lets the owner commit change requests.
Other subsystems, such as charts and the carousel, have Component-specific presentation and behavior.
[Button composition](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/button/button.rs#L201-L273) · [Checkbox composition and change](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/checkbox.rs#L20-L136) · [Component checks](https://github.com/longbridge/gpui-kit/tree/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/tests).
