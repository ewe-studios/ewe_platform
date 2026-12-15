# What each story delivers

Start with a story. Open its catalog for the required behavior, rules, source lines and checks.
Each Base module owns a behavior or service. A Component module supplies controls, parts or integration code.
Several controls can use the same behavior. Implement shared behavior once. Reuse it in each host.

## Read a catalog

| Column | Meaning |
| --- | --- |
| Layer | Base and Component rows define work. Panel and Example rows show how to check it. |
| Module | Use the exact source name to find the owner. The same name can occur in different layers. |
| Deliverable | Provide this capability through the existing Foundation libraries or a native host control. |
| Source | Open the checkout-relative file at the line after `#L`. Use the revision below. |
| Behavior | Read the interaction or state change that the reference demonstrates. |
| Rule | Apply the stated constraint when Foundation implements the behavior. |
| Validation | Arrange the example, perform the action and check the observable result. |

The lists assign 81 Base modules and 86 Component modules to primary stories.
They also assign 83 Story panels and 45 Base examples. A demo can combine several controls.
Keep internal helpers private. A showcase, test utility or operating system adapter does not require a separate public widget.
For public types and parts, follow the two inventories below. Use the [handoff](handoff.md) for test results and gaps.

## Source reference

Use the local checkout and revision in [the workbench](WORKBENCH.md).
Read `crates/story/src/gallery.rs` for the 83 panel registrations. Append `Story` to the names below.
Read `crates/base/examples/showcase/components/mod.rs` for the 45 Base examples.
Use the [control inventory](../ewe_desktop_ui/research/gpui-kit-components.md) and [Base inventory](../ewe_desktop_ui/research/gpui-kit-base.md) for source paths.

## [Read in my language](stories/01-read-in-my-language/STORY.md)

[Component and Base catalog with source lines and checks](stories/01-read-in-my-language/catalog.md)

- Base modules include `a11y_disabled`, `actions`, `animation`, `async_util`, `component_traits`, `element_ext`, `event`, `global_state`, `layout_direction`, `macos_accessibility`, `measure`, `motion`, `observe`, `reduce_motion`, `root`, `state_style`, `styled`, `text`, `theme`, `theme_tokens`, `test_support`.
- Component modules include `component_traits`, `element_ext`, `global_state`, `inspector`, `label`, `live_region`, `root`, `sizing`, `styled`, `text`, `theme`.

- Story panels include Label, LayoutDirection, LiveRegion, ThemeColors.
- Base examples include text_view.

## [Change a setting](stories/02-choose/STORY.md)

[Component and Base catalog with source lines and checks](stories/02-choose/catalog.md)

- Base modules include `button`, `checkbox`, `combobox`, `radio`, `radio_group`, `select`, `slider`, `switch`, `toggle`, `toggle_group`, `toolbar`, `value_mapping`.
- Component modules include `button`, `checkbox`, `combobox`, `command`, `kbd`, `menu`, `native_menu`, `radio`, `searchable_list`, `select`, `setting`, `slider`, `switch`, `toolbar`.

- Story panels include Button, Checkbox, Combobox, Command, DropdownButton, Kbd, Menu, NativeMenu, Radio, Select, Settings, Slider, Switch, Toggle, Toolbar.
- Base examples include button, checkbox, combobox, radio, radio_group, select, slider, switch, toggle, toggle_group, toolbar.

## [Correct a value](stories/03-enter/STORY.md)

[Component and Base catalog with source lines and checks](stories/03-enter/catalog.md)

- Base modules include `calendar`, `color_picker`, `date_picker`, `input`, `number_input`, `otp_input`, `questionnaire`, `time_field`.
- Component modules include `color_picker`, `form`, `input`, `questionnaire`, `rating`, `speech`, `stepper`, `time`.

- Story panels include Calendar, ColorPicker, DatePicker, Form, Input, InputGroup, NumberInput, OtpInput, Questionnaire, Rating, Speech, Stepper, Textarea, TimeField.
- Base examples include calendar, color_picker, date_picker, input, number_input, otp_input, textarea, time_field.

## [Return to my workspace](stories/04-navigate/STORY.md)

[Component and Base catalog with source lines and checks](stories/04-navigate/catalog.md)

- Base modules include `accordion`, `collapsible`, `dock`, `grid_layout`, `link`, `nav_stack`, `resizable`, `tabs`.
- Component modules include `title_bar`, `window_border`, `accordion`, `breadcrumb`, `collapsible`, `dock`, `grid_layout`, `group_box`, `link`, `resizable`, `separator`, `sidebar`, `status_bar`, `tab`.

- Story panels include Accordion, Breadcrumb, Collapsible, Dock, GridLayout, GroupBox, Resizable, Separator, Shell, Sidebar, StatusBar, Tabs, Welcome.
- Base examples include accordion, collapsible, dock, grid_layout, link, nav_stack, resizable, tabs.

## [Find a row in a long list](stories/05-inspect/STORY.md)

[Component and Base catalog with source lines and checks](stories/05-inspect/catalog.md)

- Base modules include `auto_scroll`, `index_path`, `list_settings`, `overscroll`, `pagination`, `scroll_bounce`, `scrollable_mask`, `scrollbar`, `table`, `tree`, `virtual_list`.
- Component modules include `index_path`, `virtual_list`, `empty`, `list`, `pagination`, `scroll`, `table`, `tree`.

- Story panels include DataTable, Empty, List, Pagination, Scrollbar, Table, Tree, VirtualList.
- Base examples include pagination, scrollbar, table, tree, virtual_list.

## [Browse visual information](stories/06-understand/STORY.md)

[Component and Base catalog with source lines and checks](stories/06-understand/catalog.md)

- Base modules include `avatar`, `geometry`, `plot`.
- Component modules include `icon`, `avatar`, `badge`, `carousel`, `chart`, `description_list`, `marker`, `plot`, `tag`.

- Story panels include Avatar, Badge, Carousel, Chart, DescriptionList, Icon, Image, Marker, Tag.
- Base examples include avatar.

## [Dismiss a dialog](stories/07-interrupt/STORY.md)

[Component and Base catalog with source lines and checks](stories/07-interrupt/catalog.md)

- Base modules include `alert_dialog`, `beyond_window`, `dialog`, `focus_trap`, `hover_card`, `popover`, `popup`, `positioner`, `progress`, `sheet`, `toast`, `tooltip`.
- Component modules include `beyond_window`, `window_ext`, `alert`, `dialog`, `hover_card`, `notification`, `popover`, `progress`, `sheet`, `shimmer`, `skeleton`, `spinner`, `tooltip`.

- Story panels include Alert, AlertDialog, Dialog, HoverCard, Notification, Popover, Progress, Sheet, Shimmer, Skeleton, Spinner, Tooltip.
- Base examples include alert_dialog, dialog, hover_card, popover, popup, progress, sheet, toast, tooltip.

## [Recover a message](stories/08-edit/STORY.md)

[Component and Base catalog with source lines and checks](stories/08-edit/catalog.md)

- Base modules include `history`, `selectable_text`, `text_boundary`, `text_selection`, `touch_selection`, `undo_history`.
- Component modules include `touch_selection`, `attachment`, `bubble`, `clipboard`, `diff`, `highlighter`, `history`, `message`, `message_scroller`.

- Story panels include Attachment, Bubble, Clipboard, Diff, EditorDiff, Editor, Message, MessageScroller.
- Base examples include editor, text_selection.

## Explorer reference update

The original lists above use the workbench revision. This comparison adds the scope for the [Explorer plan](stories/04-navigate/plans/01-outcome-explorer.md).
The [new registry](https://github.com/longbridge/gpui-kit/blob/8a76aa0874f3e4c43236b024b63a66df1a17d5da/crates/story/src/gallery.rs) defines 84 distinct panels.
The browser build excludes Shell. Keep the entry visible with its platform limit.

| Inventory | Original | New |
| --- | ---: | ---: |
| Base modules | 81 | 82 |
| Component modules | 86 | 86 |
| Panels | 83 | 84 |
| Base examples | 45 | 45 |

The [new Base behavior](https://github.com/longbridge/gpui-kit/blob/8a76aa0874f3e4c43236b024b63a66df1a17d5da/crates/base/src/reveal_tab_focus.rs) keeps the focused control visible during keyboard navigation.
The [new demonstration](https://github.com/longbridge/gpui-kit/blob/8a76aa0874f3e4c43236b024b63a66df1a17d5da/crates/story/src/stories/reveal_tab_focus_story.rs) uses 14 fields.
The proposed primary group is Navigation. Use the original story catalogs for the other 83 behavior checks.

Each name below identifies one demonstration. The group numbers link to the story catalogs. They do not indicate implementation status.

| Group | Count | Panel names |
| --- | ---: | --- |
| [01](stories/01-read-in-my-language/catalog.md) | 4 | Label, LayoutDirection, LiveRegion, ThemeColors |
| [02](stories/02-choose/catalog.md) | 15 | Button, Checkbox, Combobox, Command, DropdownButton, Kbd, Menu, NativeMenu, Radio, Select, Settings, Slider, Switch, Toggle, Toolbar |
| [03](stories/03-enter/catalog.md) | 14 | Calendar, ColorPicker, DatePicker, Form, Input, InputGroup, NumberInput, OtpInput, Questionnaire, Rating, Speech, Stepper, Textarea, TimeField |
| [04](stories/04-navigate/catalog.md) | 14 | Accordion, Breadcrumb, Collapsible, Dock, GridLayout, GroupBox, Resizable, Separator, Shell, Sidebar, StatusBar, Tabs, Welcome, RevealTabFocus |
| [05](stories/05-inspect/catalog.md) | 8 | DataTable, Empty, List, Pagination, Scrollbar, Table, Tree, VirtualList |
| [06](stories/06-understand/catalog.md) | 9 | Avatar, Badge, Carousel, Chart, DescriptionList, Icon, Image, Marker, Tag |
| [07](stories/07-interrupt/catalog.md) | 12 | Alert, AlertDialog, Dialog, HoverCard, Notification, Popover, Progress, Sheet, Shimmer, Skeleton, Spinner, Tooltip |
| [08](stories/08-edit/catalog.md) | 8 | Attachment, Bubble, Clipboard, Diff, EditorDiff, Editor, Message, MessageScroller |
