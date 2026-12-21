# Component and Base catalog

This record describes the earlier eight workflows. Use the [numbered stories](WORKBENCH.md#order) for current work.

[Workbench](WORKBENCH.md) · [Source map](source-map.md) · [Web component review](web-components.md) · [Test evidence](handoff.md)

Use the [runtime catalog](runtime-catalog.md) to trace each control from its definition to the host and back.

Find the component or shared behavior below. Open the story heading to see its source, required behavior, rules and validation.
The Component column in the workbench lists module names. The tables below list the controls and parts each module supplies.
The workbench assigns each shared function to one primary story. Other stories reuse it.
This catalog defines scope. It does not claim that every host already supplies each item.

Use the local GPUI Kit revision in the [workbench](WORKBENCH.md). GPUI is the desktop rendering library.

## Component Explorer implementation

| Story | Shared application code | Still open |
| --- | --- | --- |
| [Read in my language](stories/01-read-in-my-language/evidence.md) | Named language views and live updates | See the host evidence for the remaining checks. |
| [Change a setting](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/02-choose/evidence.md) | Switch, locked states and named changes | Other settings controls, live native checks and speech. |
| [Correct a value](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/03-enter/evidence.md) | TextInput, locale-aware number parsing and quantity feedback | Other form controls, native keyboards and accessible error association. |
| [Return to my workspace](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/04-navigate/evidence.md) | Tab, selected key, overflow menu and browser resizing | Native resizing, roving focus and prior content focus. |
| [Find a row](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/05-inspect/evidence.md) | Bounded rows, stable selection and a named page replacement | Continuous scroll and live native navigation. |
| [Browse visual information](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/06-understand/evidence.md) | Picture, carousel positions, chart descriptions and unavailable images | Packaged mobile asset loading and native pager behavior. |
| [Dismiss a dialog](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/07-interrupt/evidence.md) | Dialog, preserved draft and terminal task report | Independent completion, native focus restoration and speech. |
| [Recover a message](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/08-edit/evidence.md) | Attachment attempt tracking, removal and held completion | File pickers, full view recovery and live native checks. |

The cases render from the shared application registry. Existing browser compatibility controls remain available to their callers.

## [01 Read in my language](stories/01-read-in-my-language/catalog.md)

### Components and parts

| Module | What to produce or reuse |
| --- | --- |
| `component_traits` | Component forwarding of selected, disabled and collapsed contracts |
| `element_ext` | Child element adapter and Base element extensions |
| `global_state` | Component setup for the shared host state |
| `inspector` | Development-only element and style inspector |
| `label` | Styled Label, secondary text, match highlights and masked presentation |
| `live_region` | Styled live status with polite and assertive modes |
| `root` | Styled window services over the Base root |
| `sizing` | Named Size options and sizing traits |
| `styled` | Theme style builders, focus rings and Base style forwarding |
| `text` | Themed TextView wrappers, compatibility, front matter and code highlighting |
| `theme` | Theme registry, palettes, configuration, semantic values and motion settings |

### Base functionality

| Module | What to produce or reuse |
| --- | --- |
| `a11y_disabled` | Internal disabled accessibility adapter and builder extension |
| `actions` | Internal confirmation, cancellation and directional selection vocabulary |
| `animation` | Internal easing, value interpolation and effect transition helpers |
| `async_util` | Internal asynchronous sender, receiver and unbounded channel adapter |
| `component_traits` | Shared selected, disabled, focus-ring and collapsed state contracts |
| `element_ext` | Internal selection scope, containment, selection retention and prepaint observation |
| `event` | Internal scroll-axis and double-click adapters |
| `global_state` | Host state for touch, selection, text and table context, menus and deferred popovers |
| `layout_direction` | Language direction and logical layout helpers |
| `macos_accessibility` | Desktop AppKit accessibility hit-test bridge |
| `measure` | Internal duration measurement and trace adapter |
| `motion` | Internal transition, keyframe, spring, presence, reveal, sequence and stagger sampling |
| `observe` | Internal opt-in element and text observation extensions |
| `reduce_motion` | Host policy for system, reduce and allow preferences |
| `root` | Host root container, plugin lifecycle and focus dispatch |
| `state_style` | Internal state style builder and merge policy |
| `styled` | Internal flex, shadow, font helpers and semantic role override |
| `text` | Plain and rich text model, document view, style, parsing, selection and range data |
| `theme` | Internal light or dark appearance and scrollbar, plot and resize style groups |
| `theme_tokens` | Shared semantic color, radius, spacing, text, typography and shadow tokens |
| `test_support` | Feature-gated host snapshots and lookup by named scope |

## [02 Change a setting](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/02-choose/catalog.md)

### Components and parts

| Module | What to produce or reuse |
| --- | --- |
| `button` | Button, ButtonGroup, DropdownButton, Toggle and ToggleGroup |
| `checkbox` | Styled Checkbox with label, icon, mixed state, size and tooltip |
| `combobox` | Single and multiple Combobox, state, trigger context, change and confirm events |
| `command` | Searchable Command palette, state, items, groups and entry slots |
| `kbd` | Styled Kbd key and shortcut hints |
| `menu` | AppMenuBar, ContextMenu, dropdown extension, PopupMenu and PopupMenuItem |
| `native_menu` | NativeMenu with action rows, checked items, icons, separators and submenus |
| `radio` | Styled Radio and horizontal or vertical RadioGroup |
| `searchable_list` | Shared searchable item and delegate, list state, change, vector, group and item element |
| `select` | Styled Select, state, confirm event, search aliases and caret |
| `setting` | Settings, SettingsState, sections, pages, groups, items and field adapters |
| `slider` | Styled Slider with orientation, reversed presentation and Base value and scale types |
| `switch` | Styled Switch with label side, size, track, thumb, color and tooltip |
| `toolbar` | Styled Toolbar and labeled ToolbarGroup |

### Base functionality

| Module | What to produce or reuse |
| --- | --- |
| `button` | Controlled Button behavior and ButtonStyles |
| `checkbox` | Checkbox, CheckboxState, CheckboxIndicator and their style builders |
| `combobox` | Controlled combobox root and popup interaction |
| `radio` | Radio behavior and RadioStyles |
| `radio_group` | RadioGroup container and internal focus registry |
| `select` | Select trigger and popup coordination |
| `slider` | Slider, SliderState, SliderValue, SliderEvent, track, indicator and thumb |
| `switch` | Switch, track, thumb and their state style builders |
| `toggle` | Toggle behavior and pressed or disabled style builder |
| `toggle_group` | ToggleGroup semantic root and orientation |
| `toolbar` | Toolbar, ToolbarGroup and contained arrow navigation |
| `value_mapping` | Internal linear, logarithmic and paired custom mapping |

## [03 Correct a value](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/03-enter/catalog.md)

### Components and parts

| Module | What to produce or reuse |
| --- | --- |
| `color_picker` | Styled ColorPicker and ColorSelect with palette, featured colors, swatches, channel controls and hexadecimal field |
| `form` | Horizontal and vertical Form layouts and Field parts for labels, required markers, descriptions and errors |
| `input` | Input, Textarea, NumberInput, OtpInput and InputGroup with named addons, buttons and text |
| `questionnaire` | Questionnaire root, progress, item, choices, descriptions, freeform input, error and action slots |
| `rating` | Named star buttons, hover preview, selection and disabled display |
| `speech` | Speech button, indicator, waveform, state, recognizer and audio input interfaces |
| `stepper` | Horizontal and vertical Stepper, StepperItem and step trigger |
| `time` | Calendar, DatePicker and DatePickerState, date and range values, range presets and styled TimeField |

### Base functionality

| Module | What to produce or reuse |
| --- | --- |
| `calendar` | Calendar root, item slots, single and range dates, disabled matchers and state |
| `color_picker` | Color state, open root, swatch, channel sliders and hexadecimal parser |
| `date_picker` | Controlled open root with focus, confirm and cancel |
| `input` | Shared text engine, frame, single-line and multiline modes, selection, undo, masks and inline tokens |
| `number_input` | Spin button root, text slot, step rules and increment and decrement actions |
| `otp_input` | One-time code root, fixed-length state, masked state and completion event |
| `questionnaire` | Item schema, choices, free text, answers, validation, shortcuts and submission state |
| `time_field` | Segmented time root, state, segments, precision, hour cycle and change event |

## [04 Return to my workspace](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/04-navigate/catalog.md)

### Components and parts

| Module | What to produce or reuse |
| --- | --- |
| `title_bar` | Desktop title bar, window action buttons and content slot |
| `window_border` | Desktop frame, rounded corners, shadow, insets and resize hit zones |
| `accordion` | Styled Accordion and AccordionItem with controlled single or multiple expansion |
| `breadcrumb` | Breadcrumb landmark, path items, labels, click handlers and direction-aware separators |
| `collapsible` | Styled disclosure wrapper with optional keyed motion and content |
| `dock` | DockSkin, styled panel and tab renderers, drag preview, toggle and close controls |
| `grid_layout` | Styled grid builder, resize grip, drop placeholder and focus or selection ring |
| `group_box` | GroupBox title, content and footer with default, filled and outlined styles |
| `link` | Styled Link with destination, callback, underline, hover, pressed and disabled appearance |
| `resizable` | Styled horizontal and vertical panel builders and resize handle |
| `separator` | Horizontal and vertical solid or dashed line with optional label |
| `sidebar` | Sidebar, header, footer, groups, menu and nested items, collapse toggle and collapse modes |
| `status_bar` | StatusBar with start, center and end content slots |
| `tab` | TabBar and Tab with default, outline, pill, segmented, underline and folder styles, context and overflow menus |

### Base functionality

| Module | What to produce or reuse |
| --- | --- |
| `accordion` | Accordion root, item, heading, trigger and panel with optional retained mounting |
| `collapsible` | Controlled disclosure region, caller-owned trigger and optional reveal progress |
| `dock` | DockArea, named panel registry, split tree, tab groups, side and bottom placement, layout state and drag targets |
| `grid_layout` | GridLayout, GridItem, GridArea, edit state, drag handle and change event |
| `link` | Semantic Link with target data, injected navigation, focus and disabled state |
| `nav_stack` | NavStack, page renderer, history, push, pop, forward, replace and transition state |
| `resizable` | Horizontal and vertical groups, panel size state, bounds, fixed or flexible panels and standalone handle |
| `tabs` | Tab and Tabs root with controlled selection, manual activation and managed focus |

## [05 Find a row in a long list](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/05-inspect/catalog.md)

### Components and parts

| Module | What to produce or reuse |
| --- | --- |
| `index_path` | Public reference to the shared IndexPath coordinates |
| `virtual_list` | Public VirtualList and scroll handle with vertical and horizontal constructors |
| `empty` | Empty root, header, media, title, description and action content slots |
| `list` | List, ListState, ListDelegate, ListItem and separator with search, loading, sections and selection |
| `pagination` | Styled page buttons, current page, previous and next buttons, compact control and ellipsis menu |
| `scroll` | ScrollableElement, Scrollable and themed scrollbar overlay with horizontal, vertical and combined variants |
| `table` | Styled Table header, body, footer, row, head, cell and caption. DataTable, TableState, TableDelegate and column configuration. |
| `tree` | Styled Tree with ListItem rows, context menu, scrollbar and bounce option |

### Base functionality

| Module | What to produce or reuse |
| --- | --- |
| `auto_scroll` | Internal drag edge scrolling and tick state |
| `index_path` | Section, row and column coordinates with row comparison |
| `list_settings` | Shared list appearance setting for active highlight |
| `overscroll` | Internal edge displacement and release state shared by scroll areas and inputs |
| `pagination` | Pagination root, controlled state, page items and ellipsis spans |
| `scroll_bounce` | ScrollBounce viewport wrapper, gesture ownership and motion settings |
| `scrollable_mask` | ScrollableMask, wheel axis routing, horizontal claim and rounded viewport cover |
| `scrollbar` | Scrollbar, scroll handle, axis, placement, visibility modes and track and thumb styles |
| `table` | Semantic Table, sections, row, column headers, cells and caption |
| `tree` | Tree root, item, flattened entry, expansion, selection and events |
| `virtual_list` | Vertical and horizontal variable-size viewport, visible-range renderer and scroll handle |

## [06 Browse visual information](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/06-understand/catalog.md)

### Components and parts

| Module | What to produce or reuse |
| --- | --- |
| `icon` | Icon with named, asset path and inline data sources, plus size, color and transform. |
| `avatar` | Styled Avatar and AvatarGroup with picture, initials, placeholder and group overflow. |
| `badge` | Count, dot and icon badge over caller content. |
| `carousel` | Carousel, content, items, previous and next controls, pagination and CarouselState with its Change event. |
| `chart` | Area, bar, candlestick, line, pie, radar and Sankey charts. |
| `description_list` | DescriptionList, DescriptionItem, DescriptionText and separators. |
| `marker` | Marker, MarkerIcon and MarkerContent with plain, separator and border variants. |
| `plot` | Styled plot crosshair lines, dots and data tooltip. |
| `tag` | Tag with filled or outlined style, shape, six semantic variants and custom colors. |

### Base functionality

| Module | What to produce or reuse |
| --- | --- |
| `avatar` | Unstyled avatar root, image slot and fallback slot. |
| `geometry` | Shared placements, sides, axis checks, length conversion and serializable edges. |
| `plot` | Shared plot element, scales, shapes, axes, grids, labels, path cache and hover state. |

## [07 Dismiss a dialog](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/07-interrupt/catalog.md)

### Components and parts

| Module | What to produce or reuse |
| --- | --- |
| `beyond_window` | Internal adapter for styled deferred popup surfaces. |
| `window_ext` | Window extension for sheet, dialog and alert dialog lifecycle and notifications. |
| `alert` | Inline alert with title, rich message, icon, variants and optional close action. |
| `dialog` | Styled Dialog and AlertDialog with header, title, description, content, footer, close, action, entrance and button settings. |
| `hover_card` | Styled HoverCard with trigger, content, placement, timing and bounded body. |
| `notification` | Notification, settings and list with severity, title, detail, actions, identity and delivery choice. |
| `popover` | Styled Popover with custom trigger, controlled state, placement and scrollable content. |
| `progress` | Linear Progress and radial ProgressCircle with value, color, label and loading variants. |
| `sheet` | Themed Sheet and SheetSettings with edge placement, title, footer and dismissal controls. |
| `shimmer` | ShimmerText and reusable ShimmerStyle with width, color, direction, timing and one-shot options. |
| `skeleton` | Sized skeleton blocks with primary and secondary tones. |
| `spinner` | Indeterminate spinner with glyph, color, size and easing options. |
| `tooltip` | Styled text or element tooltip with placement, timing and optional shortcut hint. |

### Base functionality

| Module | What to produce or reuse |
| --- | --- |
| `alert_dialog` | Unstyled alert dialog, trigger, backdrop, popup, title, description, cancel and action parts. |
| `beyond_window` | Internal deferred layer adapter and application opt-out for desktop bounds. |
| `dialog` | Modal root, handle, trigger, backdrop, popup, title, description and close part. |
| `focus_trap` | Internal focus trap element, container and active-trap query. |
| `hover_card` | Unstyled trigger, card body and hover state with open and close delays. |
| `popover` | Unstyled popover, trigger, content and controlled open state. |
| `popup` | Unstyled anchored popup layer, content and anchor resolution. |
| `positioner` | Internal side and corner placement, alignment, boundary and resolved position. |
| `progress` | Progress root, track, indicator and accessible value state. |
| `sheet` | Unstyled sheet surface, overlay, close request and focus trap. |
| `toast` | Unstyled ToastManager, ToastStack and Toast with keyed state and transition status. |
| `tooltip` | Unstyled tooltip, defaults, requests, shared overlay, transitions and positioner. |

## [08 Recover a message](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/08-edit/catalog.md)

### Components and parts

| Module | What to produce or reuse |
| --- | --- |
| `touch_selection` | Internal styled touch handles, edit menu and window selection overlay for input and text views. |
| `attachment` | Attachment card, media, content, title, description, actions and scrolling group. |
| `bubble` | Bubble surface, content, group and reactions with logical alignment. Includes filled, secondary, muted, tinted, outline, ghost and destructive variants. |
| `clipboard` | Named copy button with fixed or live value, confirmation glyph and copy callback. |
| `diff` | Read-only virtualized Diff, DiffState, patch parser, file and line ranges, selections, decorations and conflict controls. |
| `highlighter` | SyntaxHighlighter, input adapter, language registry, themes and diagnostic styles. |
| `history` | Compatibility exports for History and UndoHistory. |
| `message` | MessageGroup, Message, avatar, header, content and footer with logical alignment. |
| `message_scroller` | Virtual message viewport, scroll state, tail following, row measurement and jump button. |

### Base functionality

| Module | What to produce or reuse |
| --- | --- |
| `history` | Generic forward and back history with a current entry, replacement and a size limit. |
| `selectable_text` | Unstyled selectable text run with optional shared handle, reading order, range style and reveal. |
| `text_boundary` | Internal word and line boundary rules for selection and cursor operations. |
| `text_selection` | Window selection layer, handles, scopes, registrations, endpoints, runs, projection and selection events. |
| `touch_selection` | Shared touch selection snapshot, endpoint geometry, visibility, drag state and handle shape. |
| `undo_history` | Grouped edit transactions with undo, redo, recording control, timed groups and a size limit. |
