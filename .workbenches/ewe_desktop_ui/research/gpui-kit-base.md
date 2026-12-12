---
status: draft
review: pending-owner-discussion
---

# GPUI Kit Base capabilities

[Return to the study](gpui-kit.md).

Which GPUI behaviors can Ewe reuse with its own desktop style?
This inventory covers all 80 top-level module declarations in `gpui-base` at revision
`e4017e99e9bf629be9122f70dd29906b9c702b71`, read on 2026-12-12.
A module name in the tables identifies a source file or a directory under `crates/base/src`.
The root source lists the exported Rust interface and the feature conditions.
[Module declarations](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/base/src/lib.rs#L16-L97) · [Exports](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/base/src/lib.rs#L99-L284).

- [Controls and state](#controls-and-state)
- [Window behavior](#window-behavior)
- [Layout and large data sets](#layout-and-large-data-sets)
- [Text](#text)
- [Style and motion](#style-and-motion)
- [Utilities and checks](#utilities-and-checks)

## Controls and state

Base controls compose with GPUI builders. The caller supplies children, colors, padding, and other visual styles.
A controlled value belongs to the caller. A callback requests a change, and the caller passes the value back at render time.
Base applies state styles such as selected, checked, or focused after the base style. It applies the disabled style last.
[Button behavior](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/base/src/button.rs#L23-L189) · [Controlled state and style order](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/base/README.md#L101-L194).

| Modules | Capability |
| --- | --- |
| `button`, `link` | Pointer and keyboard activation, focus and disabled state. The link caller supplies the navigation handler. |
| `checkbox`, `radio`, `radio_group`, `switch`, `toggle`, `toggle_group` | Controlled choice, tri-state checkbox indicator, radio grouping, switch track and thumb, and toggle grouping. |
| `select`, `combobox`, `color_picker` | Selection and popup behavior. Color picker state includes a swatch and channel sliders. |
| `calendar`, `date_picker`, `time_field` | Date or range selection with calendar matching rules. Time field edits segments with a configurable hour cycle and precision. |
| `number_input`, `otp_input`, `slider`, `value_mapping` | Numeric stepping, one-time password entry, one or two slider values, linear and logarithmic scaling, and value conversion. |
| `accordion`, `collapsible`, `tabs`, `toolbar` | Disclosure controls and parts, tab selection and focus, and toolbar group semantics. |
| `avatar`, `progress`, `pagination`, `questionnaire` | Image fallback, progress tracks and indicators, page navigation, and question choice state with keyboard controls. |
| `table`, `tree` | Semantic table parts and a tree with expansion, selection, entry state, and events. |

## Window behavior

`init` installs global Base configuration and key bindings. Window content can sit inside a `Root` entity.
Base registers plugin factories on the application. Each new root creates window-owned plugin entities.
A plugin can prepare, style, and decorate a surface. It can supply a window overlay.
[Initialization](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/base/src/lib.rs#L253-L284) · [Root lifecycle](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/base/src/root.rs#L74-L202).

| Modules | Capability |
| --- | --- |
| `root`, `global_state`, `actions` | Root and plugin registration, deferred popup state, and shared GPUI action types. |
| `dialog`, `alert_dialog`, `focus_trap` | Compound dialog parts, modal state, dismissal reasons, confirm and cancel, focus isolation, and focus restoration. |
| `popover`, `popup`, `positioner`, `beyond_window` | Anchored overlay state, placement and alignment, popup priority, and an application setting for beyond-window popups. |
| `hover_card`, `sheet`, `tooltip`, `toast` | Hover popups, sheet behavior, positioned tooltips, and a measured toast stack with timed lifetimes. |
| `nav_stack` | A page stack with push, pop, forward, and replace operations with navigation state, events, and motion. |
| `a11y_disabled`, `macos_accessibility`, `component_traits`, `event` | Disabled accessibility support, a macOS hit-test forwarder, control and focus traits, pointer helpers, and ongoing scroll observation. |

## Layout and large data sets

| Modules | Capability |
| --- | --- |
| `virtual_list`, `list_settings`, `index_path` | Variable-size vertical or horizontal virtualization, scroll handles, list defaults, and section or item coordinates. |
| `scrollbar`, `scrollable_mask`, `scroll_bounce`, `auto_scroll`, `overscroll` | Scroll handles, axis, placement, visibility and styles, edge masks, horizontal scroll claims, bounce, and drag-edge scrolling. |
| `resizable`, `grid_layout` | Resizable panel groups and control handles, grid areas, updates, and draggable layout handles. |
| `dock` | Workspace panel registry, tab groups, split layout tree, persisted layout state, and drag or drop. Applications supply panel renderers. |
| `plot` | Plot elements, axes and labels, grid, scales, shapes, cached paths, pointer hover, and plot motion. Includes band, linear, ordinal, and point scales. |

Related source shows the split between docking data, drag behavior, and renderer. The plots module exposes the drawing and scale interfaces.
[Dock exports](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/base/src/dock/mod.rs#L173-L202) · [Plot exports](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/base/src/plot/mod.rs#L10-L107).

## Text

| Modules | Capability |
| --- | --- |
| `input` | One editing engine with separate single-line `Input`, multi-line `Textarea`, and code `Editor` states. Provides rope text storage, masking, cursor and selection, undo, clipboard, spelling, input methods, and inline tokens. |
| `input` editor support | Line wrapping, folding, gutter, spacing, indent guides, search, diagnostics, highlighting, and language hooks. Language Server Protocol (LSP) interfaces cover completion, hover, code actions, definitions, colors, inlay hints, and semantic tokens. |
| `text` | Rich text, Markdown and Hypertext Markup Language (HTML), inline objects and custom rendering, document selection, range highlights, hit tests, task events, and streamed text effects. Rich text can retain selection across style and layout changes. |
| `text` editor host | An external editor supplies a keyed block tree and styles. Kit returns painted geometry for hit testing, the caret, and input method bounds. The host owns document revisions, editing behavior, and accessibility. |
| `selectable_text`, `text_boundary`, `text_selection`, `touch_selection` | Selectable text and text boundary logic. Window-scoped selection supports ranges, projected positions, copy content, and touch handles. |

[Input exports and editor hooks](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/base/src/input/mod.rs#L88-L149) · [Rich text exports](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/base/src/text/mod.rs#L1-L58) · [Editor host interface](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/base/src/text/editor_host.rs#L1-L22).

## Style and motion

| Modules | Capability |
| --- | --- |
| `theme`, `theme_tokens`, `state_style`, `styled` | Theme appearance, semantic colors, spacing, radius, typography and shadow. Includes style refinement, accessibility role overrides, and flex helpers. |
| `layout_direction`, `geometry` | Logical direction and positioning, geometry extensions, placement and edge types. Right-to-left layout is independent from translated strings. |
| `motion`, `animation`, `reduce_motion` | Value transitions, spring, interpolated keyframes, sampled timing, presence, reveal, sequence, and stagger. Includes legacy fade, slide and size effects, plus system preference and override hooks. |

Base reads system reduced motion on macOS, Windows, and Linux. The caller can set an explicit preference.
[Motion exports](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/base/src/motion.rs#L1-L36) · [System reduced motion](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/base/src/reduce_motion.rs#L65-L116).

## Utilities and checks

| Modules | Capability |
| --- | --- |
| `history`, `undo_history` | Back and forward navigation history and grouped undo or redo transactions. |
| `async_util`, `element_ext`, `measure` | Internal async support, post-layout or prepaint hooks, and opt-in duration logging. |
| `observe`, `test_support` | Conditional element and text observation. Test helpers record layout, selection, and rendered elements for assertions. |

The source also includes Base tests for text geometry, selection focus, post-layout hooks, and paragraph identity.
The test support module requires its feature. Decimal arithmetic and inspector support are separate options.
The desktop engine is a dependency of the Base controls. Base behavior reaches its caller through GPUI types.
[Base features](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/base/Cargo.toml#L27-L47) · [Tests](https://github.com/longbridge/gpui-kit/tree/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/base/tests).
