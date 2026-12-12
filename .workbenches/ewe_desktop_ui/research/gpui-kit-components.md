---
status: draft
review: source-findings-confirmed
---

# GPUI Kit Component inventory

[Return to the study](gpui-kit.md) · [Base inventory](gpui-kit-base.md).

Which styled controls can Ewe evaluate, and what behavior must its hosts supply?
This note studies the local checkout at revision `e4017e99e9bf629be9122f70dd29906b9c702b71` on 2026-12-13.
It records source inspection. It contains no build or host test result from this study.

## Find a control

- [Controls and choices](#controls-and-choices)
- [Layout and navigation](#layout-and-navigation)
- [Feedback and content](#feedback-and-content)
- [Data and editors](#data-and-editors)
- [Window services and shared support](#window-services-and-shared-support)
- [Story examples and private support](#story-examples-and-private-support)
- [Platform evidence](#platform-evidence)
- [Coverage and source checks](#coverage-and-source-checks)
- [Declaration index](#declaration-index)

`gpui-component` is the styled layer of GPUI Kit, a Rust graphical user interface toolkit.
A widget draws application content or receives user input. The terms below describe the source counts. A subpart is an element that belongs to a larger widget.
A delegate supplies data or behavior through a trait. A re-export gives an existing definition a public path.
A feature gate includes code only for the selected build conditions.

The family tables show the usual entry points. A Story is a demonstration in the Kit sample application.
A related Story can show the family within another control. A dash means this inventory has no direct Story link.
Private support rows describe implementation names. Check the linked source for visibility.
The declaration index gives exact names and locations, including internal declarations.


## Controls and choices

| Family | Controls, parts, and related types | Behavior and ownership | Story evidence |
| --- | --- | --- | --- |
| [`button`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/button/mod.rs) | `Button`, `ButtonGroup`, `DropdownButton`, `Toggle`, `ToggleGroup` | Button variants are Default, Primary, Secondary, Danger, Info, Success, Warning, Ghost, Link, Text, and Custom. Toggle uses Ghost or Outline. | [Button](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/button_story.rs) · [DropdownButton](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/dropdown_button_story.rs) · [Toggle](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/toggle_story.rs) |
| [`checkbox`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/checkbox.rs) | `Checkbox` | The caller owns the checked value. The change callback requests the next value. | [Checkbox](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/checkbox_story.rs) |
| [`radio`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/radio.rs) | `Radio`, `RadioGroup` | Provide choices, a selected value, and a change handler. | [Radio](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/radio_story.rs) |
| [`switch`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/switch.rs) | `Switch` | Show a controlled Boolean value through a themed track and thumb. | [Switch](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/switch_story.rs) |
| [`input`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/input/mod.rs) | `Input`, `Textarea`, `Editor`, `NumberInput`, `OtpInput`, `InputGroup` | The first three use Base InputState, TextareaState, and EditorState. Number input requests a step. One-time password (OTP) input renders separate cells. | [Input](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/input_story.rs) · [Textarea](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/textarea_story.rs) · [Editor](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/editor_story.rs) · [NumberInput](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/number_input_story.rs) · [OtpInput](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/otp_input_story.rs) · [InputGroup](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/input_group_story.rs) |
| [`select`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/select.rs) | `Select`, `SelectState`, `SelectEvent` | Use SearchableListDelegate. SelectEvent::Confirm carries the optional selected value. | [Select](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/select_story.rs) |
| [`combobox`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/combobox.rs) | `Combobox`, `ComboboxState`, `ComboboxEvent`, `ComboboxChange`, `ComboboxTriggerContext` | ComboboxEvent::Change carries selected values on each toggle. Confirm carries them when the popup closes. The trigger context supports custom presentation. | [Combobox](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/combobox_story.rs) |
| [`searchable_list`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/searchable_list.rs) | `SearchableListItemElement`, `SearchableListState`, `SearchableListDelegate`, `SearchableListItem`, `SearchableListChange`, `SearchableVec`, `SearchableGroup` | Data and search support for Select and Combobox. Item presentation is an element. The delegate supplies entries, filtering, and selection. | [Select](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/select_story.rs) · [Combobox](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/combobox_story.rs) |
| [`color_picker`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/color_picker.rs) | `ColorPicker`, `ColorSelect`, `ColorPickerState`, `ColorPickerEvent` | The picker adds the trigger and styled color controls over Base state and events. | [ColorPicker](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/color_picker_story.rs) |
| [`slider`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/slider.rs) | `Slider`, `SliderState`, `SliderEvent`, `SliderValue`, `SliderScale` | Add themed track, indicator, and thumb around the Base slider. | [Slider](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/slider_story.rs) |
| [`rating`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/rating.rs) | `Rating` | Show a rating with pointer selection and optional read-only presentation. | [Rating](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/rating_story.rs) |
| [`form`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/form/mod.rs) | `Form`, `Field`, `FieldBuilder` | Group field labels, descriptions, and controls. Supply application validation separately. | [Form](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/form_story.rs) |
| [`label`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/label.rs) | `Label`, `HighlightsMatch` | Display text with optional match highlighting. | [Label](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/label_story.rs) |
| [`kbd`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/kbd.rs) | `Kbd` | Present key names and shortcut combinations. | [Kbd](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/kbd_story.rs) |
| [`questionnaire`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/questionnaire/mod.rs) | `Questionnaire`, `QuestionnaireProgress`, `QuestionnaireItem`, `QuestionnaireChoices`, `QuestionnaireChoice`, `QuestionnaireChoiceDescription`, `QuestionnaireInput`, `QuestionnaireError`, `QuestionnaireActions` | Style the Base question model, errors, progress, choices, and actions. The Base exports include question state and events. | [Questionnaire](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/questionnaire_story.rs) |
| [`setting`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/setting/mod.rs) | `Settings`, `SettingsState`, `SettingPage`, `SettingGroup`, `SettingSection`, `SettingItem`, `SettingField`, `SettingFieldElement` | Use field types and adapter closures to connect control values to application settings. NumberFieldOptions configures numeric presentation. | [Settings](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/settings_story.rs) |
| [`time`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/time/mod.rs) | `Calendar`, `DatePicker`, `DatePickerState`, `DatePickerEvent`, `DateRangePreset`, `DateRangePresetValue`, `TimeField` | The private time module re-exports three public root modules. Calendar and time field wrap Base parts. Date selection supports a date or a range. | [Calendar](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/calendar_story.rs) · [DatePicker](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/date_picker_story.rs) · [TimeField](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/time_field_story.rs) |

## Layout and navigation

| Family | Controls, parts, and related types | Behavior and ownership | Story evidence |
| --- | --- | --- | --- |
| [`accordion`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/accordion.rs) | `Accordion`, `AccordionItem` | An item provides a title and content. The accordion manages expansion and can allow multiple open items. | [Accordion](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/accordion_story.rs) |
| [`collapsible`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/collapsible.rs) | `Collapsible` | Style disclosure of child content around Base behavior. | [Collapsible](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/collapsible_story.rs) |
| [`carousel`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/carousel/mod.rs) | `Carousel`, `CarouselContent`, `CarouselItem`, `CarouselPrevious`, `CarouselNext`, `CarouselPagination`, `CarouselPaginationItem`, `CarouselState`, `CarouselEvent` | The content measures slide positions. CarouselEvent::Change reports the selected index. Supply slide content and controls. | [Carousel](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/carousel_story.rs) |
| [`breadcrumb`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/breadcrumb.rs) | `Breadcrumb`, `BreadcrumbItem` | Present a path with separators and clickable items. | [Breadcrumb](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/breadcrumb_story.rs) |
| [`link`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/link.rs) | `Link` | Style click and keyboard activation. The caller supplies handling. | [Marker](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/marker_story.rs) |
| [`pagination`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/pagination.rs) | `Pagination` | Expose page and page count. The callback requests a target page. | [Pagination](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/pagination_story.rs) |
| [`stepper`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/stepper/mod.rs) | `Stepper`, `StepperItem` | Display steps with current status and optional step activation. | [Stepper](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/stepper_story.rs) |
| [`tab`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/tab/mod.rs) | `Tab`, `TabBar`, `TabVariant` | The bar displays and changes the active index. Variants are Tab, Outline, Pill, Segmented, Underline, and Folder. | [Tabs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/tabs_story.rs) |
| [`dock`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/dock/mod.rs) | `Panel`, `PanelView`, `PanelHandle`, `PanelStyle`, `TitleStyle`, `PanelControl`, `DockSkin`, `DragPanelPreview`, `DockToggleEvent` | Supply a panel renderer and title controls. Base owns dock layout and state. Component also exposes BasePanel and BasePanelView aliases. | [Dock](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/dock_story.rs) |
| [`grid_layout`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/grid_layout.rs) | `GridLayout`, `GridItem`, `GridArea`, `GridLayoutState`, `GridLayoutEvent` | Forward Base grid behavior with Component presentation support. | [GridLayout](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/grid_layout_story.rs) |
| [`resizable`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/resizable.rs) | `ResizablePanel`, `ResizablePanelGroup`, `ResizableState`, `ResizablePanelEvent` | Group panels on either axis. A separate helper sets handle appearance. | [Resizable](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/resizable_story.rs) |
| [`scroll`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/scroll/mod.rs) | `Scrollable`, `ScrollableElement` | Add a styled scrolling wrapper. Re-export Base scrollbar and scroll helpers. | [Scrollbar](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/scrollbar_story.rs) |
| [`sidebar`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/sidebar/mod.rs) | `Sidebar`, `SidebarHeader`, `SidebarFooter`, `SidebarGroup`, `SidebarItem`, `SidebarMenu`, `SidebarMenuItem`, `SidebarCollapsible`, `SidebarToggleButton` | Compose the sidebar and its menu, headings, and collapse controls. | [Sidebar](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/sidebar_story.rs) |
| [`toolbar`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/toolbar.rs) | `Toolbar`, `ToolbarGroup` | Compose groups of actions in a toolbar. | [Toolbar](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/toolbar_story.rs) |
| [`group_box`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/group_box.rs) | `GroupBox`, `GroupBoxVariant`, `GroupBoxVariants` | Title a content group and choose a themed appearance. | [GroupBox](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/group_box_story.rs) |
| [`separator`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/separator.rs) | `Separator`, `SeparatorStyle` | Draw a divider with selected style and orientation. | [Separator](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/separator_story.rs) |
| [`status_bar`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/status_bar.rs) | `StatusBar` | Compose a status strip from child elements. | [StatusBar](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/status_bar_story.rs) |
| [`virtual_list`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/virtual_list.rs) | `VirtualList`, `VirtualListScrollHandle`, `h_virtual_list`, `v_virtual_list` | The root exposes the list and two axis constructors. A scroll handle tracks the viewport. | [VirtualList](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/virtual_list_story.rs) |
| [`title_bar`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/title_bar.rs) | `TitleBar` | Provide a window title area. Window controls and drag depend on the host. | [Shell](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/shell_story.rs) |
| [`window_border`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/window_border.rs) | `WindowBorder`, `window_border`, `window_corner_radii`, `window_paddings` | Provide client window edges and platform insets. The root exports the names. | — |

## Feedback and content

| Family | Controls, parts, and related types | Behavior and ownership | Story evidence |
| --- | --- | --- | --- |
| [`alert`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/alert.rs) | `Alert`, `AlertVariant` | Choose Default, Info, Success, Warning, or Error. The caller sets visibility and can supply a close handler. | [Alert](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/alert_story.rs) |
| [`dialog`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/dialog/mod.rs) | `Dialog`, `AlertDialog`, `DialogHeader`, `DialogTitle`, `DialogDescription`, `DialogContent`, `DialogFooter`, `DialogFooterButton`, `DialogButtonProps`, `DialogAction`, `DialogClose`, `DialogId`, `DialogEntrance` | Build styled modal parts and confirm or cancel actions. Window extensions open and close dialogs. | [Dialog](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/dialog_story.rs) · [AlertDialog](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/alert_dialog_story.rs) |
| [`sheet`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/sheet.rs) | `Sheet`, `SheetSettings` | Mount a side sheet through WindowExt. Settings configure sheet presentation. | [Sheet](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/sheet_story.rs) |
| [`popover`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/popover.rs) | `Popover` | Attach an overlay to a trigger and provide content. | [Popover](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/popover_story.rs) |
| [`hover_card`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/hover_card.rs) | `HoverCard` | Show anchored information. Use the mobile tap path on iOS and Android. | [HoverCard](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/hover_card_story.rs) |
| [`tooltip`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/tooltip.rs) | `Tooltip` | Display short help using the Base tooltip overlay. ComponentTooltip is an internal helper. | [Tooltip](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/tooltip_story.rs) |
| [`notification`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/notification.rs) | `Notification`, `NotificationType`, `NotificationDelivery`, `NotificationSettings`, `NotificationList` | Choose InApp, System, or InAppAndSystem delivery. NotificationList renders the in-app list. | [Notification](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/notification_story.rs) |
| [`live_region`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/live_region.rs) | `LiveRegion` | Publish an accessibility announcement through the available GPUI path. | [LiveRegion](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/live_region_story.rs) |
| [`progress`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/progress/mod.rs) | `Progress`, `ProgressCircle` | Show linear or circular progress. | [Progress](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/progress_story.rs) |
| [`shimmer`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/shimmer.rs) | `ShimmerText`, `ShimmerStyle`, `ShimmerSpread` | Animate a highlight over text. Style and spread configure the effect. | [Shimmer](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/shimmer_story.rs) |
| [`skeleton`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/skeleton.rs) | `Skeleton` | Show a themed placeholder while content loads. | [Skeleton](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/skeleton_story.rs) |
| [`spinner`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/spinner.rs) | `Spinner` | Draw an animated busy indicator. | [Spinner](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/spinner_story.rs) |
| [`empty`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/empty.rs) | `Empty`, `EmptyHeader`, `EmptyMedia`, `EmptyMediaVariant`, `EmptyTitle`, `EmptyDescription`, `EmptyContent` | Compose empty content with optional media and actions. | [Empty](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/empty_story.rs) |
| [`avatar`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/avatar/mod.rs) | `Avatar`, `AvatarGroup` | Show an image or fallback. A group combines avatar children. | [Avatar](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/avatar_story.rs) |
| [`badge`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/badge.rs) | `Badge` | Attach compact status or count content to a child. | [Badge](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/badge_story.rs) |
| [`tag`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/tag.rs) | `Tag`, `TagVariant` | Show a compact themed label. | [Tag](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/tag_story.rs) |
| [`marker`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/marker.rs) | `Marker`, `MarkerVariant`, `MarkerLoadingStyle`, `MarkerAlignment`, `MarkerIcon`, `MarkerContent` | Display an icon and content marker with an optional busy appearance. | [Marker](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/marker_story.rs) |
| [`icon`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/icon.rs) | `Icon`, `IconName`, `IconNameExt`, `icon_named` | The private module supplies the root Icon. Icon names use Kit assets. The macro comes from Component Macros. | [Icon](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/icon_story.rs) |
| [`attachment`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/attachment.rs) | `Attachment`, `AttachmentStatus`, `AttachmentMedia`, `AttachmentContent`, `AttachmentTitle`, `AttachmentDescription`, `AttachmentActions`, `AttachmentGroup` | Compose file metadata, preview, status, and actions. The application provides the file and handlers. | [Attachment](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/attachment_story.rs) |
| [`bubble`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/bubble.rs) | `Bubble`, `BubbleVariant`, `BubbleContent`, `BubbleGroup`, `BubbleReactions`, `BubbleReactionSide` | Compose message content and reaction placement. | [Bubble](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/bubble_story.rs) |
| [`message`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/message.rs) | `Message`, `MessageAlignment`, `MessageGroup`, `MessageAvatar`, `MessageHeader`, `MessageContent`, `MessageFooter` | Compose a message and control its alignment and related parts. | [Message](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/message_story.rs) |
| [`message_scroller`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/message_scroller.rs) | `MessageScroller`, `MessageScrollerState` | Track anchored scrolling and message additions. | [MessageScroller](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/message_scroller_story.rs) |
| [`description_list`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/description_list.rs) | `DescriptionList`, `DescriptionItem`, `DescriptionText` | Display label and value pairs. | [DescriptionList](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/description_list_story.rs) |
| [`clipboard`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/clipboard.rs) | `Clipboard` | Copy supplied content and display feedback. | [Clipboard](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/clipboard_story.rs) |
| [`speech`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/speech/mod.rs) | `SpeechButton`, `SpeechIndicator`, `SpeechWaveform`, `SpeechState`, `SpeechStatus`, `SpeechEvent`, `SpeechRecognizer`, `SpeechSink`, `AudioInput`, `AudioSink`, `AudioFormat`, `RecognitionSession`, `SpeechError`, `Microphone`, `SystemRecognizer`, `SpeechLocale` | UI parts and provider traits exist separately from optional native capture and system recognition. See platform evidence. | [Speech](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/speech_story.rs) |

## Data and editors

| Family | Controls, parts, and related types | Behavior and ownership | Story evidence |
| --- | --- | --- | --- |
| [`list`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/list/mod.rs) | `List`, `ListState`, `ListEvent`, `ListDelegate`, `ListItem`, `ListSeparatorItem`, `ListSettings` | The delegate supplies rows and interaction. ListEvent carries Select, Confirm, and Cancel. Base provides ListSettings. | [List](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/list_story.rs) |
| [`tree`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/tree.rs) | `Tree`, `TreeState`, `TreeEvent`, `TreeEntry`, `TreeItem` | Style the Base tree. Re-export entry, item, tree state, and event types. | [Tree](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/tree_story.rs) |
| [`table`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/table/mod.rs) | `Table`, `TableHeader`, `TableBody`, `TableFooter`, `TableRow`, `TableHead`, `TableCell`, `TableCaption`, `DataTable`, `TableState`, `TableEvent`, `TableDelegate`, `TableSelection`, `TableVisibleRange`, `Column`, `ColumnGroup`, `ColumnFixed`, `ColumnSort` | The semantic rows and the delegate-driven virtualized data table are different entry points. The delegate supplies rendering and data behavior. | [Table](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/table_story.rs) · [DataTable](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/data_table_story.rs) |
| [`chart`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/chart/mod.rs) | `AreaChart`, `BarChart`, `CandlestickChart`, `LineChart`, `PieChart`, `RadarChart`, `RadarLabel`, `SankeyChart`, `SankeyLabel` | Seven chart renderers share Base plot support. Two label types configure chart presentation. | [Chart](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/chart_story/chart_story.rs) |
| [`plot`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/plot/mod.rs) | `CrossLine`, `CrossLineAxis`, `Dot`, `Tooltip`, `IntoPlot` | Re-export Base drawing and scales. Component adds tooltip and marker helpers. IntoPlot is a macro re-export. | [Chart](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/chart_story/chart_story.rs) |
| [`text`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/text/mod.rs) | `Text`, `TextView`, `TextViewStyle`, `TextViewPlugin`, `FrontmatterPlugin` | Wrap Base document features with Component text style. Public compatibility types bridge existing caller code. | [Editor](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/editor_story.rs) · [Message](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/message_story.rs) |
| [`diff`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/diff/mod.rs) | `Diff`, `DiffState`, `DiffEvent`, `DiffMode`, `DiffFile`, `DiffFileStatus`, `DiffConflict`, `DiffConflictResolution`, `DiffParseOptions`, `DiffParseError`, `DiffDecoration`, `DiffInlineUnit` | Render parsed differences in Split or Unified mode. State tracks selection and presentation. Classes cover annotations, positions, conflicts, and gutter marks. | [Diff](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/diff_story.rs) · [EditorDiff](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/editor_diff_story.rs) |
| [`highlighter`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/highlighter/mod.rs) | `SyntaxHighlighter`, `Language`, `LanguageConfig`, `GrammarConfig`, `LanguageRegistry`, `HighlightTheme` | Use tree-sitter or the fallback module selected at build time. The no-tree-sitter module exposes compatibility types. | [Editor](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/editor_story.rs) · [EditorDiff](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/editor_diff_story.rs) |
| [`history`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/history.rs) | `History`, `UndoHistory` | Forward Base navigation history and undo behavior. | — |

## Window services and shared support

| Family | Controls, parts, and related types | Behavior and ownership | Story evidence |
| --- | --- | --- | --- |
| [`command`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/command/mod.rs) | `Command`, `CommandState`, `CommandItem`, `CommandGroup`, `CommandEntry` | Build a searchable command palette. Entries hold actions and optional groups. | [Command](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/command_story.rs) |
| [`menu`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/menu/mod.rs) | `AppMenuBar`, `ContextMenu`, `ContextMenuExt`, `ContextMenuState`, `ShowContextMenu`, `DropdownMenu`, `PopupMenu`, `PopupMenuItem` | Provide menu presentation, placement, and state. ShowContextMenu is an action. | [Menu](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/menu_story.rs) · [DropdownButton](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/dropdown_button_story.rs) |
| [`native_menu`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/native_menu/mod.rs) | `NativeMenu` | Use system menus on macOS and Windows. Other builds render the styled popup fallback. | [NativeMenu](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/native_menu_story.rs) |
| [`theme`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/theme/mod.rs) | `Theme`, `ThemeMode`, `ThemeRegistry`, `ThemeSet`, `ThemeConfig`, `ThemeToken`, `ThemeColor`, `MotionTokens`, `SemanticThemeConfig` | Manage palettes, semantic tokens, and theme choices. Re-export shared mode and token infrastructure where the root specifies it. | [ThemeColors](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/theme_story/color_theme_story.rs) · [LayoutDirection](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/layout_direction_story.rs) |
| [`sizing`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/sizing.rs) | `Size`, `Sizable`, `StyleSized` | The private module defines the types. The styled module forwards them through the root. | — |
| [`styled`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/styled.rs) | `ThemeStyled`, `StyledExt`, `h_flex`, `v_flex` | Expose theme helpers and forwarded Base style builders. | — |
| [`global_state`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/global_state.rs) | `GlobalState` | Store Component application state. | — |
| [`root`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/root.rs) | `Root` | Expose Base Root and register Component window plugins during init. | — |
| [`window_ext`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/window_ext.rs) | `WindowExt` | Extend a window with Component dialogs, sheets, notifications, and related queries. | [Dialog](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/dialog_story.rs) · [Sheet](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/sheet_story.rs) · [Notification](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/notification_story.rs) |
| [`beyond_window`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/beyond_window.rs) | `ExtendBeyondWindow` | The crate-visible trait enables placement with gpui-fast where the platform allows it. Base provides the public setting. | — |
| [`component_traits`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/component_traits.rs) | `Collapsible`, `Disableable`, `Selectable` | Forward interaction traits from Base. The styled module forwards those traits through the root. | — |
| [`element_ext`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/element_ext.rs) | `ChildElement`, `AnyChildElement` | Expose wrappers for composing child elements. | — |
| [`index_path`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/index_path.rs) | `IndexPath` | Expose a row and section coordinate at the crate root. | [List](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/list_story.rs) |
| [`touch_selection`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/touch_selection/mod.rs) | — | Private touch selection display and edit menu support. Input forwards the supported Base controls. | [Input](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/input_story.rs) · [Textarea](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/textarea_story.rs) |
| [`inspector`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/inspector.rs) | `DivInspector` | Expose the inspector only with inspector support or debug assertions. | — |
| [`actions`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/lib.rs) | — | The crate-visible module forwards Base key and action types. Use Base for access from outside Component. | — |

## Story examples and private support

| Family | Controls, parts, and related types | Behavior and ownership | Story evidence |
| --- | --- | --- | --- |
| [`image`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/image_story.rs) | `img` | ImageStory calls the engine image primitive through the Kit facade. It loads a remote Scalable Vector Graphics (SVG) asset. | [Image](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/image_story.rs) |
| [`shell`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/shell_story.rs) | — | ShellStory demonstrates host shell composition. The registry excludes it from WebAssembly builds. | [Shell](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/shell_story.rs) |
| [`welcome`](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/welcome_story.rs) | — | WelcomeStory supplies Story application content. | [Welcome](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/stories/welcome_story.rs) |

## Platform evidence

| Host or concern | Source finding and integration effect | Evidence |
| --- | --- | --- |
| Native desktop | The Story application and desktop jobs cover macOS, Linux, and Windows. NativeMenu selects AppKit on macOS and Win32 on Windows. Other targets use a drawn popup. | [Desktop matrix](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/.github/workflows/ci.yml#L144-L149) · [NativeMenu branches](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/native_menu/mod.rs#L211-L237) |
| Browser | The website builds the Story application for WebAssembly (Wasm). The workflow checks Kit with gpui-fast and separately checks Component with tree-sitter languages. Registry coverage and a compile check give different evidence from a test of each widget. | [Build workflow](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/.github/workflows/release-website.yml) · [Wasm checks](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/.github/workflows/ci.yml#L298-L338) |
| iOS and Android | The mobile guide reports limited chat validation. It names TextView, Button, Menu, Popover, Scrollbar, Input, Textarea, and text selection. The Swift embedding example uses a separate pinned dependency set. The guide leaves broader mobile controls and layouts unverified. | [Mobile scope](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/website/docs/mobile.md) · [Facade target gates](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/kit/src/lib.rs) |
| Touch and accessibility | HoverCard provides a tap path on mobile. Base suppresses its tooltip overlay there. A native host can own selection handles for Input and Textarea. Check named labels, focus, input, and touch in each host. | [Hover card source](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/base/src/hover_card.rs) · [Tooltip source](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/base/src/tooltip.rs) · [Mobile input behavior](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/website/docs/mobile.md#design-for-mobile) |
| Speech and highlighting | Microphone and the system recognizer exports require speech and non-Wasm. The recognizer factory selects its system path on macOS and Windows. The highlighter favors tree-sitter when enabled. Without it, Syntect is optional. | [Speech gates](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/speech/mod.rs) · [Highlight gates](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/highlighter/mod.rs) |
| Renderer integration | These widgets use GPUI element, window, focus, and text types. Ewe can study composition and events independently of adoption. Test native actions, browser semantics, and mobile bridges through Ewe's named controls. | [Engine selection](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/Cargo.toml#L17-L51) · [Initialization](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/lib.rs#L128-L154) |

## Coverage and source checks

The root declares 71 public and 15 private file modules. The crate-visible inline `actions` module is separate.
The tables cover all 86 file modules and all 83 panel registrations. One registration, ShellStory, is native-only.
The source scan finds 378 plain public type declarations across Component files. It finds 273 structs, 71 enums, 28 traits, 6 aliases.
These are declaration counts. They include conditional alternatives and declarations in private files. Re-exports have no separate definition count.
The package description says 60+ components. A Story registration, a declaration, a render part, and a complete widget count different things.
[Root declarations and export paths](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/lib.rs#L8-L126) · [Component manifest](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/Cargo.toml) · [Story registry](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/gallery.rs#L64-L152)

Run from the local GPUI Kit checkout. Use the same revision for the citation links.

```sh
cd /Volumes/MacSSD/GitSources/src.Rust/src.gpui/gpui-kit
git rev-parse HEAD
rg --count '^pub mod [a-z0-9_]+;' crates/component/src/lib.rs
rg --count '^mod [a-z0-9_]+;' crates/component/src/lib.rs
rg -I -o '^pub (struct|enum|trait|type)' crates/component/src | sort | uniq -c
rg --count 'StoryContainer::panel::<' crates/story/src/gallery.rs
```

Check `pub use` in the family module and in the root before using a symbol. An unqualified `pub` inside a private file does not establish a public path.
For example, ButtonIcon and ButtonIconVariant return only through a crate-visible re-export. Table exposes its state and delegate through public re-exports.
Select and Combobox share SearchableListDelegate. Input forwards the Base InputState, InputEvent, and text storage types.
Time exposes calendar, date_picker, and time_field at the root. Plot forwards Base geometry. History forwards Base history types.
[Button boundary](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/button/mod.rs#L1-L11) · [Table exports](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/table/mod.rs#L1-L14) · [Input exports](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/input/mod.rs#L24-L69) · [Root exports](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/lib.rs#L101-L126)

## Terms

- Graphical user interface (GUI) means the interactive visual surface of the application.
- WebAssembly (Wasm) is a portable binary format used by the browser host.
- Scalable Vector Graphics (SVG) is an image format that stores shapes.
- One-time password (OTP) is a temporary authentication code.

## Declaration index

Bold names have a same-file implementation of Render, RenderOnce, or Element that the source scan can read on one line.
The marker does not count complete widgets. It can include subparts and internal views.
Declarations can omit bounds and aliases in this display. Each link leads to the definitions for that file.

<details>
<summary>accordion</summary>

| Source file | Declared types |
| --- | --- |
| [accordion.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/accordion.rs#L22) | **`Accordion`**, **`AccordionItem`** |

</details>

<details>
<summary>alert</summary>

| Source file | Declared types |
| --- | --- |
| [alert.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/alert.rs#L19) | `AlertVariant`, **`Alert`** |

</details>

<details>
<summary>attachment</summary>

| Source file | Declared types |
| --- | --- |
| [attachment.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/attachment.rs#L32) | `AttachmentStatus`, **`Attachment`**, **`AttachmentMedia`**, **`AttachmentContent`**, **`AttachmentTitle`**, **`AttachmentDescription`**, **`AttachmentActions`**, **`AttachmentGroup`** |

</details>

<details>
<summary>avatar</summary>

| Source file | Declared types |
| --- | --- |
| [avatar/avatar.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/avatar/avatar.rs#L18) | **`Avatar`** |
| [avatar/avatar_group.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/avatar/avatar_group.rs#L11) | **`AvatarGroup`** |

</details>

<details>
<summary>badge</summary>

| Source file | Declared types |
| --- | --- |
| [badge.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/badge.rs#L32) | **`Badge`** |

</details>

<details>
<summary>breadcrumb</summary>

| Source file | Declared types |
| --- | --- |
| [breadcrumb.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/breadcrumb.rs#L14) | **`Breadcrumb`**, **`BreadcrumbItem`** |

</details>

<details>
<summary>bubble</summary>

| Source file | Declared types |
| --- | --- |
| [bubble.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/bubble.rs#L13) | `BubbleVariant`, `BubbleReactionSide`, **`Bubble`**, **`BubbleContent`**, **`BubbleGroup`**, **`BubbleReactions`** |

</details>

<details>
<summary>button</summary>

| Source file | Declared types |
| --- | --- |
| [button/button.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/button/button.rs#L26) | `ButtonRounded`, `ButtonCustomVariant`, `ButtonVariants`, `ButtonVariant`, **`Button`** |
| [button/button_group.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/button/button_group.rs#L16) | **`ButtonGroup`** |
| [button/button_icon.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/button/button_icon.rs#L7) | **`ButtonIcon`**, **`ButtonIconVariant`** |
| [button/dropdown_button.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/button/dropdown_button.rs#L27) | **`DropdownButton`** |
| [button/toggle.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/button/toggle.rs#L19) | `ToggleVariant`, `ToggleVariants`, **`Toggle`**, **`ToggleGroup`** |

</details>

<details>
<summary>carousel</summary>

| Source file | Declared types |
| --- | --- |
| [carousel/carousel.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/carousel/carousel.rs#L28) | **`Carousel`**, **`CarouselContent`**, **`CarouselItem`**, **`CarouselPrevious`**, **`CarouselNext`**, **`CarouselPagination`**, **`CarouselPaginationItem`** |
| [carousel/state.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/carousel/state.rs#L15) | `CarouselEvent`, `CarouselState` |

</details>

<details>
<summary>chart</summary>

| Source file | Declared types |
| --- | --- |
| [chart/area_chart.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/chart/area_chart.rs#L26) | `AreaChart` |
| [chart/bar_chart.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/chart/bar_chart.rs#L38) | `BarChart` |
| [chart/candlestick_chart.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/chart/candlestick_chart.rs#L25) | `CandlestickChart` |
| [chart/line_chart.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/chart/line_chart.rs#L26) | `LineChart` |
| [chart/pie_chart.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/chart/pie_chart.rs#L54) | `PieChart` |
| [chart/radar_chart.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/chart/radar_chart.rs#L37) | `RadarLabel`, `RadarChart` |
| [chart/sankey_chart.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/chart/sankey_chart.rs#L74) | `SankeyLabel`, `SankeyChart` |

</details>

<details>
<summary>checkbox</summary>

| Source file | Declared types |
| --- | --- |
| [checkbox.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/checkbox.rs#L23) | **`Checkbox`** |

</details>

<details>
<summary>clipboard</summary>

| Source file | Declared types |
| --- | --- |
| [clipboard.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/clipboard.rs#L16) | **`Clipboard`** |

</details>

<details>
<summary>collapsible</summary>

| Source file | Declared types |
| --- | --- |
| [collapsible.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/collapsible.rs#L11) | **`Collapsible`** |

</details>

<details>
<summary>color_picker</summary>

| Source file | Declared types |
| --- | --- |
| [color_picker.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/color_picker.rs#L55) | **`ColorPicker`**, **`ColorSelect`** |

</details>

<details>
<summary>combobox</summary>

| Source file | Declared types |
| --- | --- |
| [combobox.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/combobox.rs#L37) | `ComboboxTriggerContext`, `ComboboxChange`, **`ComboboxState`**, `ComboboxEvent`, **`Combobox`** |

</details>

<details>
<summary>command</summary>

| Source file | Declared types |
| --- | --- |
| [command/command.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/command/command.rs#L64) | **`Command`** |
| [command/item.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/command/item.rs#L9) | `CommandItem`, `CommandGroup`, `CommandEntry` |
| [command/state.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/command/state.rs#L158) | **`CommandState`** |

</details>

<details>
<summary>description_list</summary>

| Source file | Declared types |
| --- | --- |
| [description_list.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/description_list.rs#L11) | **`DescriptionList`**, `DescriptionItem`, **`DescriptionText`** |

</details>

<details>
<summary>dialog</summary>

| Source file | Declared types |
| --- | --- |
| [dialog/alert_dialog.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/dialog/alert_dialog.rs#L67) | **`AlertDialog`** |
| [dialog/content.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/dialog/content.rs#L9) | **`DialogContent`** |
| [dialog/description.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/dialog/description.rs#L18) | **`DialogDescription`** |
| [dialog/dialog.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/dialog/dialog.rs#L48) | `DialogButtonProps`, **`Dialog`** |
| [dialog/entrance.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/dialog/entrance.rs#L14) | `DialogEntrance` |
| [dialog/footer.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/dialog/footer.rs#L25) | **`DialogFooter`**, `DialogFooterButton`, **`DialogClose`**, **`DialogAction`** |
| [dialog/header.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/dialog/header.rs#L17) | **`DialogHeader`** |
| [dialog/mod.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/dialog/mod.rs#L27) | `DialogId` |
| [dialog/title.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/dialog/title.rs#L11) | **`DialogTitle`** |

</details>

<details>
<summary>diff</summary>

| Source file | Declared types |
| --- | --- |
| [diff/conflict.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/diff/conflict.rs#L15) | `DiffConflictResolution`, `DiffConflict` |
| [diff/decoration.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/diff/decoration.rs#L15) | `DiffDecoration`, `DiffSpanHighlight`, `DiffGutterMarker` |
| [diff/document.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/diff/document.rs#L12) | `DiffSide`, `DiffLinePosition`, `DiffTextPosition`, `DiffLineRange`, `DiffFileStatus`, `DiffFile` |
| [diff/mod.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/diff/mod.rs#L105) | `DiffMode`, `DiffHoverHighlight`, `DiffHunkSeparator`, `DiffChangeIndicator`, `DiffAnnotation`, **`Diff`** |
| [diff/parser.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/diff/parser.rs#L9) | `DiffParseError`, `DiffParseOptions` |
| [diff/presentation.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/diff/presentation.rs#L16) | `DiffInlineUnit` |
| [diff/state.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/diff/state.rs#L81) | `DiffEvent`, `DiffState` |

</details>

<details>
<summary>dock</summary>

| Source file | Declared types |
| --- | --- |
| [dock/mod.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/dock/mod.rs#L70) | `DockToggleEvent`, `DockSkin` |
| [dock/panel.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/dock/panel.rs#L31) | `PanelStyle`, `TitleStyle`, `PanelControl`, `Panel`, `PanelView`, `PanelHandle` |
| [dock/tab_panel.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/dock/tab_panel.rs#L74) | **`DragPanelPreview`** |

</details>

<details>
<summary>element_ext</summary>

| Source file | Declared types |
| --- | --- |
| [element_ext.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/element_ext.rs#L14) | `ChildElement`, `AnyChildElement` |

</details>

<details>
<summary>empty</summary>

| Source file | Declared types |
| --- | --- |
| [empty.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/empty.rs#L14) | **`Empty`**, **`EmptyHeader`**, `EmptyMediaVariant`, **`EmptyMedia`**, **`EmptyTitle`**, **`EmptyDescription`**, **`EmptyContent`** |

</details>

<details>
<summary>form</summary>

| Source file | Declared types |
| --- | --- |
| [form/field.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/form/field.rs#L36) | **`FieldBuilder`**, **`Field`** |
| [form/form.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/form/form.rs#L15) | **`Form`** |

</details>

<details>
<summary>group_box</summary>

| Source file | Declared types |
| --- | --- |
| [group_box.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/group_box.rs#L11) | `GroupBoxVariant`, `GroupBoxVariants`, **`GroupBox`** |

</details>

<details>
<summary>highlighter</summary>

| Source file | Declared types |
| --- | --- |
| [highlighter/highlighter.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/highlighter/highlighter.rs#L346) | `SyntaxHighlighter` |
| [highlighter/languages.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/highlighter/languages.rs#L6) | `Language` |
| [highlighter/registry.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/highlighter/registry.rs#L63) | `LanguageConfig`, `GrammarConfig`, `SyntaxColors`, `FontStyle`, `FontWeightContent`, `ThemeStyle`, `StatusColors`, `HighlightThemeStyle`, `HighlightTheme`, `LanguageParserFactory`, `LanguageRegistry` |
| [highlighter/wasm_stub.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/highlighter/wasm_stub.rs#L14) | `SyntaxHighlighter`, `Language`, `LanguageConfig`, `GrammarConfig`, `FontStyle`, `FontWeightContent`, `ThemeStyle`, `SyntaxColors`, `StatusColors`, `HighlightThemeStyle`, `HighlightTheme`, `LanguageRegistry` |

</details>

<details>
<summary>hover_card</summary>

| Source file | Declared types |
| --- | --- |
| [hover_card.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/hover_card.rs#L19) | **`HoverCard`** |

</details>

<details>
<summary>icon</summary>

| Source file | Declared types |
| --- | --- |
| [icon.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/icon.rs#L67) | `IconNameExt`, **`Icon`** |

</details>

<details>
<summary>input</summary>

| Source file | Declared types |
| --- | --- |
| [input/content_type.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/input/content_type.rs#L7) | `InputContentType` |
| [input/editor.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/input/editor.rs#L18) | **`Editor`** |
| [input/group.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/input/group.rs#L37) | **`InputGroup`**, `InputGroupAddonAlignment`, **`InputGroupAddon`**, `InputGroupInput`, `InputGroupTextarea`, `InputGroupControl`, **`InputGroupButton`**, **`InputGroupText`** |
| [input/gutter_style.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/input/gutter_style.rs#L14) | `GutterStyle` |
| [input/input.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/input/input.rs#L224) | **`Input`** |
| [input/mod.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/input/mod.rs#L23) | `Tree` |
| [input/number_input.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/input/number_input.rs#L21) | **`NumberInput`** |
| [input/otp_input.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/input/otp_input.rs#L22) | **`OtpInput`** |
| [input/popovers/code_action_menu.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/input/popovers/code_action_menu.rs#L142) | **`CodeActionMenu`** |
| [input/popovers/completion_menu.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/input/popovers/completion_menu.rs#L221) | **`CompletionMenu`** |
| [input/popovers/diagnostic_popover.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/input/popovers/diagnostic_popover.rs#L15) | **`DiagnosticPopover`** |
| [input/popovers/hover_popover.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/input/popovers/hover_popover.rs#L18) | **`HoverPopover`** |
| [input/state.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/input/state.rs#L18) | `AnyInputState` |
| [input/textarea.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/input/textarea.rs#L14) | **`Textarea`** |
| [input/token.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/input/token.rs#L15) | **`InputToken`** |

</details>

<details>
<summary>inspector</summary>

| Source file | Declared types |
| --- | --- |
| [inspector.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/inspector.rs#L73) | **`DivInspector`** |

</details>

<details>
<summary>kbd</summary>

| Source file | Declared types |
| --- | --- |
| [kbd.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/kbd.rs#L13) | **`Kbd`** |

</details>

<details>
<summary>label</summary>

| Source file | Declared types |
| --- | --- |
| [label.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/label.rs#L18) | `HighlightsMatch`, **`Label`** |

</details>

<details>
<summary>link</summary>

| Source file | Declared types |
| --- | --- |
| [link.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/link.rs#L12) | **`Link`** |

</details>

<details>
<summary>list</summary>

| Source file | Declared types |
| --- | --- |
| [list/delegate.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/list/delegate.rs#L13) | `ListDelegate` |
| [list/list.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/list/list.rs#L47) | `ListEvent`, **`ListState`**, **`List`** |
| [list/list_item.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/list/list_item.rs#L27) | **`ListItem`** |
| [list/loading.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/list/loading.rs#L6) | **`Loading`** |
| [list/separator_item.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/list/separator_item.rs#L6) | **`ListSeparatorItem`** |

</details>

<details>
<summary>live_region</summary>

| Source file | Declared types |
| --- | --- |
| [live_region.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/live_region.rs#L40) | **`LiveRegion`** |

</details>

<details>
<summary>marker</summary>

| Source file | Declared types |
| --- | --- |
| [marker.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/marker.rs#L16) | `MarkerVariant`, `MarkerLoadingStyle`, `MarkerAlignment`, **`Marker`**, **`MarkerIcon`**, **`MarkerContent`** |

</details>

<details>
<summary>menu</summary>

| Source file | Declared types |
| --- | --- |
| [menu/app_menu_bar.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/menu/app_menu_bar.rs#L28) | **`AppMenuBar`** |
| [menu/context_menu.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/menu/context_menu.rs#L60) | `ContextMenuExt`, **`ContextMenu`**, `ContextMenuState` |
| [menu/dropdown_menu.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/menu/dropdown_menu.rs#L12) | `DropdownMenu`, **`DropdownMenuPopover`** |
| [menu/popup_menu.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/menu/popup_menu.rs#L46) | `PopupMenuItem`, **`PopupMenu`** |

</details>

<details>
<summary>message</summary>

| Source file | Declared types |
| --- | --- |
| [message.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/message.rs#L12) | `MessageAlignment`, **`MessageGroup`**, **`Message`**, **`MessageAvatar`**, **`MessageHeader`**, **`MessageContent`**, **`MessageFooter`** |

</details>

<details>
<summary>message_scroller</summary>

| Source file | Declared types |
| --- | --- |
| [message_scroller.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/message_scroller.rs#L23) | `MessageScrollerState`, **`MessageScroller`** |

</details>

<details>
<summary>native_menu</summary>

| Source file | Declared types |
| --- | --- |
| [native_menu/mod.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/native_menu/mod.rs#L72) | `NativeMenu` |

</details>

<details>
<summary>notification</summary>

| Source file | Declared types |
| --- | --- |
| [notification.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/notification.rs#L38) | `NotificationType`, `NotificationDelivery`, **`Notification`**, `NotificationSettings`, **`NotificationList`** |

</details>

<details>
<summary>pagination</summary>

| Source file | Declared types |
| --- | --- |
| [pagination.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/pagination.rs#L42) | **`Pagination`** |

</details>

<details>
<summary>plot</summary>

| Source file | Declared types |
| --- | --- |
| [plot/tooltip.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/plot/tooltip.rs#L18) | `CrossLineAxis`, **`CrossLine`**, **`Dot`**, **`Tooltip`** |

</details>

<details>
<summary>popover</summary>

| Source file | Declared types |
| --- | --- |
| [popover.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/popover.rs#L111) | **`Popover`** |

</details>

<details>
<summary>progress</summary>

| Source file | Declared types |
| --- | --- |
| [progress/progress.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/progress/progress.rs#L15) | **`Progress`** |
| [progress/progress_circle.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/progress/progress_circle.rs#L17) | **`ProgressCircle`** |

</details>

<details>
<summary>questionnaire</summary>

| Source file | Declared types |
| --- | --- |
| [questionnaire/components.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/questionnaire/components.rs#L301) | **`Questionnaire`**, **`QuestionnaireProgress`**, **`QuestionnaireItem`**, **`QuestionnaireChoices`**, **`QuestionnaireChoice`**, **`QuestionnaireChoiceDescription`**, **`QuestionnaireInput`**, **`QuestionnaireError`**, **`QuestionnaireActions`** |

</details>

<details>
<summary>radio</summary>

| Source file | Declared types |
| --- | --- |
| [radio.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/radio.rs#L23) | **`Radio`**, **`RadioGroup`** |

</details>

<details>
<summary>rating</summary>

| Source file | Declared types |
| --- | --- |
| [rating.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/rating.rs#L15) | **`Rating`** |

</details>

<details>
<summary>scroll</summary>

| Source file | Declared types |
| --- | --- |
| [scroll/scrollable.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/scroll/scrollable.rs#L16) | `ScrollableElement`, **`Scrollable`** |

</details>

<details>
<summary>searchable_list</summary>

| Source file | Declared types |
| --- | --- |
| [searchable_list/change.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/searchable_list/change.rs#L8) | `SearchableListChange` |
| [searchable_list/delegate.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/searchable_list/delegate.rs#L8) | `SearchableListItem`, `SearchableListDelegate` |
| [searchable_list/item.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/searchable_list/item.rs#L20) | **`SearchableListItemElement`** |
| [searchable_list/state.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/searchable_list/state.rs#L109) | `SearchableListState` |
| [searchable_list/vec.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/searchable_list/vec.rs#L76) | `SearchableVec`, `SearchableGroup` |

</details>

<details>
<summary>select</summary>

| Source file | Declared types |
| --- | --- |
| [select.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/select.rs#L43) | **`Caret`**, `SelectEvent`, **`SelectState`**, **`Select`** |

</details>

<details>
<summary>separator</summary>

| Source file | Declared types |
| --- | --- |
| [separator.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/separator.rs#L9) | `SeparatorStyle`, **`Separator`** |

</details>

<details>
<summary>setting</summary>

| Source file | Declared types |
| --- | --- |
| [setting/fields/element.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/setting/fields/element.rs#L9) | `SettingFieldElement` |
| [setting/fields/mod.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/setting/fields/mod.rs#L62) | `SettingFieldType`, `SettingField`, `AnySettingField` |
| [setting/fields/number.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/setting/fields/number.rs#L18) | `NumberFieldOptions` |
| [setting/group.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/setting/group.rs#L18) | `SettingGroup` |
| [setting/item.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/setting/item.rs#L53) | `SettingItem` |
| [setting/page.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/setting/page.rs#L27) | `SettingPage` |
| [setting/settings.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/setting/settings.rs#L39) | **`Settings`**, `SettingSection`, `SettingsState`, `RenderOptions`, `SelectIndex` |

</details>

<details>
<summary>sheet</summary>

| Source file | Declared types |
| --- | --- |
| [sheet.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/sheet.rs#L44) | `SheetSettings`, **`Sheet`** |

</details>

<details>
<summary>shimmer</summary>

| Source file | Declared types |
| --- | --- |
| [shimmer.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/shimmer.rs#L22) | `ShimmerSpread`, `ShimmerStyle`, **`ShimmerText`** |

</details>

<details>
<summary>sidebar</summary>

| Source file | Declared types |
| --- | --- |
| [sidebar/footer.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/sidebar/footer.rs#L11) | **`SidebarFooter`** |
| [sidebar/group.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/sidebar/group.rs#L13) | `SidebarGroup` |
| [sidebar/header.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/sidebar/header.rs#L12) | **`SidebarHeader`** |
| [sidebar/menu.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/sidebar/menu.rs#L287) | `SidebarMenu`, `SidebarMenuItem` |
| [sidebar/mod.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/sidebar/mod.rs#L56) | `SidebarCollapsible`, `SidebarItem`, **`Sidebar`**, **`SidebarToggleButton`** |

</details>

<details>
<summary>sizing</summary>

| Source file | Declared types |
| --- | --- |
| [sizing.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/sizing.rs#L6) | `Size`, `Sizable`, `StyleSized` |

</details>

<details>
<summary>skeleton</summary>

| Source file | Declared types |
| --- | --- |
| [skeleton.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/skeleton.rs#L10) | **`Skeleton`** |

</details>

<details>
<summary>slider</summary>

| Source file | Declared types |
| --- | --- |
| [slider.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/slider.rs#L102) | **`Slider`** |

</details>

<details>
<summary>speech</summary>

| Source file | Declared types |
| --- | --- |
| [speech/button.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/speech/button.rs#L28) | **`SpeechButton`** |
| [speech/indicator.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/speech/indicator.rs#L60) | **`SpeechIndicator`** |
| [speech/microphone.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/speech/microphone.rs#L23) | `Microphone` |
| [speech/recognizer.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/speech/recognizer.rs#L12) | `AudioFormat`, `SpeechError`, `SpeechRecognizer`, `RecognitionSession`, `SpeechSink`, `AudioInput`, `AudioSink` |
| [speech/state.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/speech/state.rs#L15) | `SpeechStatus`, `SpeechEvent`, `SpeechState` |
| [speech/system/mod.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/speech/system/mod.rs#L36) | `SystemRecognizer`, `SpeechLocale` |
| [speech/waveform.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/speech/waveform.rs#L67) | **`SpeechWaveform`** |

</details>

<details>
<summary>spinner</summary>

| Source file | Declared types |
| --- | --- |
| [spinner.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/spinner.rs#L10) | **`Spinner`** |

</details>

<details>
<summary>status_bar</summary>

| Source file | Declared types |
| --- | --- |
| [status_bar.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/status_bar.rs#L33) | **`StatusBar`** |

</details>

<details>
<summary>stepper</summary>

| Source file | Declared types |
| --- | --- |
| [stepper/item.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/stepper/item.rs#L15) | **`StepperItem`** |
| [stepper/stepper.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/stepper/stepper.rs#L15) | **`Stepper`** |

</details>

<details>
<summary>styled</summary>

| Source file | Declared types |
| --- | --- |
| [styled.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/styled.rs#L131) | `ThemeStyled` |

</details>

<details>
<summary>switch</summary>

| Source file | Declared types |
| --- | --- |
| [switch.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/switch.rs#L17) | **`Switch`** |

</details>

<details>
<summary>tab</summary>

| Source file | Declared types |
| --- | --- |
| [tab/tab.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/tab/tab.rs#L56) | `TabVariant`, **`Tab`** |
| [tab/tab_bar.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/tab/tab_bar.rs#L52) | **`TabBar`** |

</details>

<details>
<summary>table</summary>

| Source file | Declared types |
| --- | --- |
| [table/column.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/table/column.rs#L10) | `Column`, `ColumnGroup`, `ColumnFixed`, `ColumnSort` |
| [table/data_table.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/table/data_table.rs#L101) | **`DataTable`** |
| [table/delegate.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/table/delegate.rs#L16) | `TableDelegate` |
| [table/state.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/table/state.rs#L77) | `TableSelection`, `TableEvent`, `TableVisibleRange`, **`TableState`** |
| [table/table.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/table/table.rs#L42) | **`Table`**, **`TableHeader`**, **`TableBody`**, **`TableFooter`**, **`TableRow`**, **`TableHead`**, **`TableCell`**, **`TableCaption`** |

</details>

<details>
<summary>tag</summary>

| Source file | Declared types |
| --- | --- |
| [tag.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/tag.rs#L9) | `TagVariant`, **`Tag`** |

</details>

<details>
<summary>text</summary>

| Source file | Declared types |
| --- | --- |
| [text/compat.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/text/compat.rs#L40) | **`TextView`**, `TextViewLayoutState`, `TextViewPrepaintState`, `TextViewPlugin`, **`Text`** |
| [text/frontmatter.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/text/frontmatter.rs#L39) | `FrontmatterPlugin` |
| [text/style.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/text/style.rs#L13) | `TextViewStyle` |

</details>

<details>
<summary>theme</summary>

| Source file | Declared types |
| --- | --- |
| [theme/color.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/theme/color.rs#L20) | `Colorize`, `ColorName` |
| [theme/mod.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/theme/mod.rs#L44) | `ActiveTheme`, `Theme`, `ThemeMode` |
| [theme/motion.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/theme/motion.rs#L9) | `MotionTokens` |
| [theme/registry.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/theme/registry.rs#L78) | `ThemeLoadError`, `ThemeRegistry` |
| [theme/schema.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/theme/schema.rs#L25) | `ThemeSet`, `ThemeConfig`, `SemanticThemeConfig`, `SemanticThemeConfigFile`, `SemanticColorConfig`, `SemanticRadiusConfig`, `SemanticSpacingConfig`, `SemanticTextStyleConfig`, `SemanticTypographyConfig`, `SemanticShadowConfig`, `ThemeConfigColors` |
| [theme/theme_color.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/theme/theme_color.rs#L12) | `ThemeToken`, `ThemeColor` |

</details>

<details>
<summary>time</summary>

| Source file | Declared types |
| --- | --- |
| [time/calendar.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/time/calendar.rs#L38) | **`Calendar`** |
| [time/date_picker.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/time/date_picker.rs#L41) | `DatePickerEvent`, `DateTime`, `DateRangePresetValue`, `DateRangePreset`, **`DatePickerState`**, **`DatePicker`** |
| [time/time_field.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/time/time_field.rs#L43) | **`TimeField`** |

</details>

<details>
<summary>title_bar</summary>

| Source file | Declared types |
| --- | --- |
| [title_bar.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/title_bar.rs#L48) | **`TitleBar`** |

</details>

<details>
<summary>toolbar</summary>

| Source file | Declared types |
| --- | --- |
| [toolbar.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/toolbar.rs#L45) | **`ToolbarGroup`**, **`Toolbar`** |

</details>

<details>
<summary>tooltip</summary>

| Source file | Declared types |
| --- | --- |
| [tooltip.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/tooltip.rs#L40) | **`Tooltip`** |

</details>

<details>
<summary>tree</summary>

| Source file | Declared types |
| --- | --- |
| [tree.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/tree.rs#L32) | **`Tree`** |

</details>

<details>
<summary>window_border</summary>

| Source file | Declared types |
| --- | --- |
| [window_border.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/window_border.rs#L52) | **`WindowBorder`** |

</details>

<details>
<summary>window_ext</summary>

| Source file | Declared types |
| --- | --- |
| [window_ext.rs](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/window_ext.rs#L13) | `WindowExt` |

</details>
