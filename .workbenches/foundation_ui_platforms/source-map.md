# Kit source assignments

Use the [numbered stories](WORKBENCH.md#order) to read the features and checks.
Each row gives one primary story for a source name. Other stories can reuse the same source.
Supporting services share an owner with a control that uses them. The assignment does not imply a dedicated Kit panel.

## Explorer reference update

The [source revision](https://github.com/longbridge/gpui-kit/tree/18cbaf6b64be0cc9d06115526bec6abb172bd21d) includes the focus helper and its demonstration.
The Component count includes the inline actions module. Shell requires a desktop host.
Use the [mapping check](checks/story-coverage/check.md) to compare the source names and story targets.

## Base assignments

[82 entries](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/base/src/lib.rs)

| Layer | Source name | Primary story |
| --- | --- | --- |
| Base | `a11y_disabled` | [Button](stories/02-button/STORY.md) |
| Base | `accordion` | [Accordion](stories/52-accordion/STORY.md) |
| Base | `actions` | [Command](stories/17-command/STORY.md) |
| Base | `alert_dialog` | [AlertDialog](stories/76-alert-dialog/STORY.md) |
| Base | `animation` | [Shimmer](stories/88-shimmer/STORY.md) |
| Base | `async_util` | [Root](stories/118-root/STORY.md) |
| Base | `auto_scroll` | [Scroll](stories/74-scroll/STORY.md) |
| Base | `avatar` | [Avatar](stories/99-avatar/STORY.md) |
| Base | `beyond_window` | [Popover](stories/85-popover/STORY.md) |
| Base | `button` | [Button](stories/02-button/STORY.md) |
| Base | `calendar` | [Calendar](stories/37-calendar/STORY.md) |
| Base | `checkbox` | [Checkbox](stories/07-checkbox/STORY.md) |
| Base | `collapsible` | [Collapsible](stories/54-collapsible/STORY.md) |
| Base | `color_picker` | [ColorPicker](stories/40-color-picker/STORY.md) |
| Base | `combobox` | [Combobox](stories/16-combobox/STORY.md) |
| Base | `component_traits` | [Root](stories/118-root/STORY.md) |
| Base | `date_picker` | [DatePicker](stories/38-date-picker/STORY.md) |
| Base | `dialog` | [Dialog](stories/79-dialog/STORY.md) |
| Base | `dock` | [Dock](stories/55-dock/STORY.md) |
| Base | `element_ext` | [Root](stories/118-root/STORY.md) |
| Base | `event` | [Root](stories/118-root/STORY.md) |
| Base | `focus_trap` | [Dialog](stories/79-dialog/STORY.md) |
| Base | `geometry` | [Plot](stories/109-plot/STORY.md) |
| Base | `global_state` | [Root](stories/118-root/STORY.md) |
| Base | `grid_layout` | [GridLayout](stories/56-grid-layout/STORY.md) |
| Base | `history` | [History](stories/95-history/STORY.md) |
| Base | `hover_card` | [HoverCard](stories/81-hover-card/STORY.md) |
| Base | `index_path` | [List](stories/59-list/STORY.md) |
| Base | `input` | [Input](stories/28-input/STORY.md) |
| Base | `layout_direction` | [LayoutDirection](stories/58-layout-direction/STORY.md) |
| Base | `link` | [Link](stories/49-link/STORY.md) |
| Base | `list_settings` | [List](stories/59-list/STORY.md) |
| Base | `macos_accessibility` | [LiveRegion](stories/51-live-region/STORY.md) |
| Base | `measure` | [Root](stories/118-root/STORY.md) |
| Base | `motion` | [Shimmer](stories/88-shimmer/STORY.md) |
| Base | `nav_stack` | [NavigationStack](stories/73-navigation-stack/STORY.md) |
| Base | `number_input` | [NumberInput](stories/31-number-input/STORY.md) |
| Base | `observe` | [Root](stories/118-root/STORY.md) |
| Base | `otp_input` | [OtpInput](stories/32-otp-input/STORY.md) |
| Base | `overscroll` | [Scroll](stories/74-scroll/STORY.md) |
| Base | `pagination` | [Pagination](stories/14-pagination/STORY.md) |
| Base | `plot` | [Plot](stories/109-plot/STORY.md) |
| Base | `popover` | [Popover](stories/85-popover/STORY.md) |
| Base | `popup` | [Popup](stories/93-popup/STORY.md) |
| Base | `positioner` | [Popup](stories/93-popup/STORY.md) |
| Base | `progress` | [Progress](stories/86-progress/STORY.md) |
| Base | `questionnaire` | [Questionnaire](stories/36-questionnaire/STORY.md) |
| Base | `radio` | [Radio](stories/08-radio/STORY.md) |
| Base | `radio_group` | [RadioGroup](stories/09-radio-group/STORY.md) |
| Base | `reduce_motion` | [Shimmer](stories/88-shimmer/STORY.md) |
| Base | `resizable` | [Resizable](stories/61-resizable/STORY.md) |
| Base | `reveal_tab_focus` | [RevealTabFocus](stories/62-reveal-tab-focus/STORY.md) |
| Base | `root` | [Root](stories/118-root/STORY.md) |
| Base | `scroll_bounce` | [Scroll](stories/74-scroll/STORY.md) |
| Base | `scrollable_mask` | [Scroll](stories/74-scroll/STORY.md) |
| Base | `scrollbar` | [Scrollbar](stories/63-scrollbar/STORY.md) |
| Base | `select` | [Select](stories/15-select/STORY.md) |
| Base | `selectable_text` | [Text](stories/48-text/STORY.md) |
| Base | `sheet` | [Sheet](stories/87-sheet/STORY.md) |
| Base | `slider` | [Slider](stories/11-slider/STORY.md) |
| Base | `state_style` | [ThemeColors](stories/107-theme-colors/STORY.md) |
| Base | `styled` | [ThemeColors](stories/107-theme-colors/STORY.md) |
| Base | `switch` | [Switch](stories/10-switch/STORY.md) |
| Base | `table` | [Table](stories/67-table/STORY.md) |
| Base | `tabs` | [Tabs](stories/69-tabs/STORY.md) |
| Base | `text` | [Text](stories/48-text/STORY.md) |
| Base | `text_boundary` | [Text](stories/48-text/STORY.md) |
| Base | `text_selection` | [Text](stories/48-text/STORY.md) |
| Base | `theme` | [ThemeColors](stories/107-theme-colors/STORY.md) |
| Base | `theme_tokens` | [ThemeColors](stories/107-theme-colors/STORY.md) |
| Base | `time_field` | [TimeField](stories/39-time-field/STORY.md) |
| Base | `toast` | [Toast](stories/94-toast/STORY.md) |
| Base | `toggle` | [Toggle](stories/05-toggle/STORY.md) |
| Base | `toggle_group` | [ToggleGroup](stories/06-toggle-group/STORY.md) |
| Base | `toolbar` | [Toolbar](stories/24-toolbar/STORY.md) |
| Base | `tooltip` | [Tooltip](stories/91-tooltip/STORY.md) |
| Base | `touch_selection` | [TouchSelection](stories/97-touch-selection/STORY.md) |
| Base | `tree` | [Tree](stories/70-tree/STORY.md) |
| Base | `undo_history` | [History](stories/95-history/STORY.md) |
| Base | `value_mapping` | [Slider](stories/11-slider/STORY.md) |
| Base | `virtual_list` | [VirtualList](stories/60-virtual-list/STORY.md) |
| Base | `test_support` | [Root](stories/118-root/STORY.md) |

## Component assignments

[87 entries](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/lib.rs)

| Layer | Source name | Primary story |
| --- | --- | --- |
| Component | `beyond_window` | [Popover](stories/85-popover/STORY.md) |
| Component | `component_traits` | [Root](stories/118-root/STORY.md) |
| Component | `element_ext` | [Root](stories/118-root/STORY.md) |
| Component | `global_state` | [Root](stories/118-root/STORY.md) |
| Component | `icon` | [Icon](stories/103-icon/STORY.md) |
| Component | `index_path` | [List](stories/59-list/STORY.md) |
| Component | `inspector` | [Inspector](stories/117-inspector/STORY.md) |
| Component | `root` | [Root](stories/118-root/STORY.md) |
| Component | `sizing` | [Root](stories/118-root/STORY.md) |
| Component | `styled` | [ThemeColors](stories/107-theme-colors/STORY.md) |
| Component | `time` | [TimeField](stories/39-time-field/STORY.md) |
| Component | `title_bar` | [TitleBar](stories/71-title-bar/STORY.md) |
| Component | `touch_selection` | [TouchSelection](stories/97-touch-selection/STORY.md) |
| Component | `virtual_list` | [VirtualList](stories/60-virtual-list/STORY.md) |
| Component | `window_border` | [WindowBorder](stories/72-window-border/STORY.md) |
| Component | `window_ext` | [Root](stories/118-root/STORY.md) |
| Component | `actions` | [Command](stories/17-command/STORY.md) |
| Component | `accordion` | [Accordion](stories/52-accordion/STORY.md) |
| Component | `alert` | [Alert](stories/75-alert/STORY.md) |
| Component | `attachment` | [Attachment](stories/77-attachment/STORY.md) |
| Component | `avatar` | [Avatar](stories/99-avatar/STORY.md) |
| Component | `badge` | [Badge](stories/100-badge/STORY.md) |
| Component | `breadcrumb` | [Breadcrumb](stories/53-breadcrumb/STORY.md) |
| Component | `bubble` | [Bubble](stories/78-bubble/STORY.md) |
| Component | `button` | [Button](stories/02-button/STORY.md) |
| Component | `carousel` | [Carousel](stories/101-carousel/STORY.md) |
| Component | `chart` | [Chart](stories/102-chart/STORY.md) |
| Component | `checkbox` | [Checkbox](stories/07-checkbox/STORY.md) |
| Component | `clipboard` | [Clipboard](stories/46-clipboard/STORY.md) |
| Component | `collapsible` | [Collapsible](stories/54-collapsible/STORY.md) |
| Component | `color_picker` | [ColorPicker](stories/40-color-picker/STORY.md) |
| Component | `combobox` | [Combobox](stories/16-combobox/STORY.md) |
| Component | `command` | [Command](stories/17-command/STORY.md) |
| Component | `description_list` | [DescriptionList](stories/50-description-list/STORY.md) |
| Component | `dialog` | [Dialog](stories/79-dialog/STORY.md) |
| Component | `diff` | [Diff](stories/80-diff/STORY.md) |
| Component | `dock` | [Dock](stories/55-dock/STORY.md) |
| Component | `empty` | [Empty](stories/92-empty/STORY.md) |
| Component | `form` | [Form](stories/35-form/STORY.md) |
| Component | `grid_layout` | [GridLayout](stories/56-grid-layout/STORY.md) |
| Component | `group_box` | [GroupBox](stories/57-group-box/STORY.md) |
| Component | `highlighter` | [Highlighter](stories/96-highlighter/STORY.md) |
| Component | `history` | [History](stories/95-history/STORY.md) |
| Component | `hover_card` | [HoverCard](stories/81-hover-card/STORY.md) |
| Component | `input` | [Input](stories/28-input/STORY.md) |
| Component | `kbd` | [Kbd](stories/18-kbd/STORY.md) |
| Component | `label` | [Label](stories/47-label/STORY.md) |
| Component | `link` | [Link](stories/49-link/STORY.md) |
| Component | `list` | [List](stories/59-list/STORY.md) |
| Component | `live_region` | [LiveRegion](stories/51-live-region/STORY.md) |
| Component | `marker` | [Marker](stories/105-marker/STORY.md) |
| Component | `menu` | [Menu](stories/19-menu/STORY.md) |
| Component | `message` | [Message](stories/82-message/STORY.md) |
| Component | `message_scroller` | [MessageScroller](stories/83-message-scroller/STORY.md) |
| Component | `native_menu` | [NativeMenu](stories/23-native-menu/STORY.md) |
| Component | `notification` | [Notification](stories/84-notification/STORY.md) |
| Component | `pagination` | [Pagination](stories/14-pagination/STORY.md) |
| Component | `plot` | [Plot](stories/109-plot/STORY.md) |
| Component | `popover` | [Popover](stories/85-popover/STORY.md) |
| Component | `progress` | [Progress](stories/86-progress/STORY.md) |
| Component | `questionnaire` | [Questionnaire](stories/36-questionnaire/STORY.md) |
| Component | `radio` | [Radio](stories/08-radio/STORY.md) |
| Component | `rating` | [Rating](stories/12-rating/STORY.md) |
| Component | `resizable` | [Resizable](stories/61-resizable/STORY.md) |
| Component | `scroll` | [Scroll](stories/74-scroll/STORY.md) |
| Component | `searchable_list` | [SearchableList](stories/27-searchable-list/STORY.md) |
| Component | `select` | [Select](stories/15-select/STORY.md) |
| Component | `separator` | [Separator](stories/64-separator/STORY.md) |
| Component | `setting` | [Settings](stories/26-settings/STORY.md) |
| Component | `sheet` | [Sheet](stories/87-sheet/STORY.md) |
| Component | `shimmer` | [Shimmer](stories/88-shimmer/STORY.md) |
| Component | `sidebar` | [Sidebar](stories/65-sidebar/STORY.md) |
| Component | `skeleton` | [Skeleton](stories/89-skeleton/STORY.md) |
| Component | `slider` | [Slider](stories/11-slider/STORY.md) |
| Component | `speech` | [Speech](stories/42-speech/STORY.md) |
| Component | `spinner` | [Spinner](stories/90-spinner/STORY.md) |
| Component | `status_bar` | [StatusBar](stories/66-status-bar/STORY.md) |
| Component | `stepper` | [Stepper](stories/13-stepper/STORY.md) |
| Component | `switch` | [Switch](stories/10-switch/STORY.md) |
| Component | `tab` | [Tabs](stories/69-tabs/STORY.md) |
| Component | `table` | [Table](stories/67-table/STORY.md) |
| Component | `tag` | [Tag](stories/106-tag/STORY.md) |
| Component | `text` | [Text](stories/48-text/STORY.md) |
| Component | `theme` | [ThemeColors](stories/107-theme-colors/STORY.md) |
| Component | `toolbar` | [Toolbar](stories/24-toolbar/STORY.md) |
| Component | `tooltip` | [Tooltip](stories/91-tooltip/STORY.md) |
| Component | `tree` | [Tree](stories/70-tree/STORY.md) |

## Example assignments

[45 entries](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/base/examples/showcase/components/mod.rs)

| Layer | Source name | Primary story |
| --- | --- | --- |
| Example | `accordion` | [Accordion](stories/52-accordion/STORY.md) |
| Example | `alert_dialog` | [AlertDialog](stories/76-alert-dialog/STORY.md) |
| Example | `avatar` | [Avatar](stories/99-avatar/STORY.md) |
| Example | `button` | [Button](stories/02-button/STORY.md) |
| Example | `calendar` | [Calendar](stories/37-calendar/STORY.md) |
| Example | `checkbox` | [Checkbox](stories/07-checkbox/STORY.md) |
| Example | `collapsible` | [Collapsible](stories/54-collapsible/STORY.md) |
| Example | `color_picker` | [ColorPicker](stories/40-color-picker/STORY.md) |
| Example | `combobox` | [Combobox](stories/16-combobox/STORY.md) |
| Example | `date_picker` | [DatePicker](stories/38-date-picker/STORY.md) |
| Example | `dialog` | [Dialog](stories/79-dialog/STORY.md) |
| Example | `dock` | [Dock](stories/55-dock/STORY.md) |
| Example | `editor` | [Editor](stories/33-editor/STORY.md) |
| Example | `grid_layout` | [GridLayout](stories/56-grid-layout/STORY.md) |
| Example | `hover_card` | [HoverCard](stories/81-hover-card/STORY.md) |
| Example | `input` | [Input](stories/28-input/STORY.md) |
| Example | `link` | [Link](stories/49-link/STORY.md) |
| Example | `nav_stack` | [NavigationStack](stories/73-navigation-stack/STORY.md) |
| Example | `number_input` | [NumberInput](stories/31-number-input/STORY.md) |
| Example | `otp_input` | [OtpInput](stories/32-otp-input/STORY.md) |
| Example | `pagination` | [Pagination](stories/14-pagination/STORY.md) |
| Example | `popover` | [Popover](stories/85-popover/STORY.md) |
| Example | `popup` | [Popup](stories/93-popup/STORY.md) |
| Example | `progress` | [Progress](stories/86-progress/STORY.md) |
| Example | `radio` | [Radio](stories/08-radio/STORY.md) |
| Example | `radio_group` | [RadioGroup](stories/09-radio-group/STORY.md) |
| Example | `resizable` | [Resizable](stories/61-resizable/STORY.md) |
| Example | `scrollbar` | [Scrollbar](stories/63-scrollbar/STORY.md) |
| Example | `select` | [Select](stories/15-select/STORY.md) |
| Example | `sheet` | [Sheet](stories/87-sheet/STORY.md) |
| Example | `slider` | [Slider](stories/11-slider/STORY.md) |
| Example | `switch` | [Switch](stories/10-switch/STORY.md) |
| Example | `table` | [Table](stories/67-table/STORY.md) |
| Example | `tabs` | [Tabs](stories/69-tabs/STORY.md) |
| Example | `text_selection` | [Text](stories/48-text/STORY.md) |
| Example | `text_view` | [Text](stories/48-text/STORY.md) |
| Example | `textarea` | [Textarea](stories/29-textarea/STORY.md) |
| Example | `time_field` | [TimeField](stories/39-time-field/STORY.md) |
| Example | `toast` | [Toast](stories/94-toast/STORY.md) |
| Example | `toggle` | [Toggle](stories/05-toggle/STORY.md) |
| Example | `toggle_group` | [ToggleGroup](stories/06-toggle-group/STORY.md) |
| Example | `toolbar` | [Toolbar](stories/24-toolbar/STORY.md) |
| Example | `tooltip` | [Tooltip](stories/91-tooltip/STORY.md) |
| Example | `tree` | [Tree](stories/70-tree/STORY.md) |
| Example | `virtual_list` | [VirtualList](stories/60-virtual-list/STORY.md) |

## Gallery assignments

[84 entries](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs)

| Layer | Source name | Primary story |
| --- | --- | --- |
| Gallery | `Welcome` | [Welcome](stories/98-welcome/STORY.md) |
| Gallery | `Accordion` | [Accordion](stories/52-accordion/STORY.md) |
| Gallery | `Alert` | [Alert](stories/75-alert/STORY.md) |
| Gallery | `AlertDialog` | [AlertDialog](stories/76-alert-dialog/STORY.md) |
| Gallery | `Attachment` | [Attachment](stories/77-attachment/STORY.md) |
| Gallery | `Avatar` | [Avatar](stories/99-avatar/STORY.md) |
| Gallery | `Badge` | [Badge](stories/100-badge/STORY.md) |
| Gallery | `Breadcrumb` | [Breadcrumb](stories/53-breadcrumb/STORY.md) |
| Gallery | `Bubble` | [Bubble](stories/78-bubble/STORY.md) |
| Gallery | `Button` | [Button](stories/02-button/STORY.md) |
| Gallery | `Calendar` | [Calendar](stories/37-calendar/STORY.md) |
| Gallery | `Carousel` | [Carousel](stories/101-carousel/STORY.md) |
| Gallery | `Chart` | [Chart](stories/102-chart/STORY.md) |
| Gallery | `Checkbox` | [Checkbox](stories/07-checkbox/STORY.md) |
| Gallery | `Clipboard` | [Clipboard](stories/46-clipboard/STORY.md) |
| Gallery | `Collapsible` | [Collapsible](stories/54-collapsible/STORY.md) |
| Gallery | `ColorPicker` | [ColorPicker](stories/40-color-picker/STORY.md) |
| Gallery | `Combobox` | [Combobox](stories/16-combobox/STORY.md) |
| Gallery | `Command` | [Command](stories/17-command/STORY.md) |
| Gallery | `DataTable` | [DataTable](stories/68-data-table/STORY.md) |
| Gallery | `DatePicker` | [DatePicker](stories/38-date-picker/STORY.md) |
| Gallery | `DescriptionList` | [DescriptionList](stories/50-description-list/STORY.md) |
| Gallery | `Dialog` | [Dialog](stories/79-dialog/STORY.md) |
| Gallery | `Diff` | [Diff](stories/80-diff/STORY.md) |
| Gallery | `Dock` | [Dock](stories/55-dock/STORY.md) |
| Gallery | `DropdownButton` | [DropdownButton](stories/04-dropdown-button/STORY.md) |
| Gallery | `EditorDiff` | [EditorDiff](stories/34-editor-diff/STORY.md) |
| Gallery | `Editor` | [Editor](stories/33-editor/STORY.md) |
| Gallery | `Empty` | [Empty](stories/92-empty/STORY.md) |
| Gallery | `Form` | [Form](stories/35-form/STORY.md) |
| Gallery | `GridLayout` | [GridLayout](stories/56-grid-layout/STORY.md) |
| Gallery | `GroupBox` | [GroupBox](stories/57-group-box/STORY.md) |
| Gallery | `HoverCard` | [HoverCard](stories/81-hover-card/STORY.md) |
| Gallery | `Icon` | [Icon](stories/103-icon/STORY.md) |
| Gallery | `Image` | [Image](stories/104-image/STORY.md) |
| Gallery | `Input` | [Input](stories/28-input/STORY.md) |
| Gallery | `InputGroup` | [InputGroup](stories/30-input-group/STORY.md) |
| Gallery | `Kbd` | [Kbd](stories/18-kbd/STORY.md) |
| Gallery | `Label` | [Label](stories/47-label/STORY.md) |
| Gallery | `LayoutDirection` | [LayoutDirection](stories/58-layout-direction/STORY.md) |
| Gallery | `List` | [List](stories/59-list/STORY.md) |
| Gallery | `LiveRegion` | [LiveRegion](stories/51-live-region/STORY.md) |
| Gallery | `Menu` | [Menu](stories/19-menu/STORY.md) |
| Gallery | `Marker` | [Marker](stories/105-marker/STORY.md) |
| Gallery | `Message` | [Message](stories/82-message/STORY.md) |
| Gallery | `MessageScroller` | [MessageScroller](stories/83-message-scroller/STORY.md) |
| Gallery | `NativeMenu` | [NativeMenu](stories/23-native-menu/STORY.md) |
| Gallery | `Notification` | [Notification](stories/84-notification/STORY.md) |
| Gallery | `NumberInput` | [NumberInput](stories/31-number-input/STORY.md) |
| Gallery | `OtpInput` | [OtpInput](stories/32-otp-input/STORY.md) |
| Gallery | `Pagination` | [Pagination](stories/14-pagination/STORY.md) |
| Gallery | `Picker` | Native picker and system interactions |
| Gallery | `Popover` | [Popover](stories/85-popover/STORY.md) |
| Gallery | `Progress` | [Progress](stories/86-progress/STORY.md) |
| Gallery | `Questionnaire` | [Questionnaire](stories/36-questionnaire/STORY.md) |
| Gallery | `Radio` | [Radio](stories/08-radio/STORY.md) |
| Gallery | `Rating` | [Rating](stories/12-rating/STORY.md) |
| Gallery | `Resizable` | [Resizable](stories/61-resizable/STORY.md) |
| Gallery | `RevealTabFocus` | [RevealTabFocus](stories/62-reveal-tab-focus/STORY.md) |
| Gallery | `Scrollbar` | [Scrollbar](stories/63-scrollbar/STORY.md) |
| Gallery | `Select` | [Select](stories/15-select/STORY.md) |
| Gallery | `Separator` | [Separator](stories/64-separator/STORY.md) |
| Gallery | `Settings` | [Settings](stories/26-settings/STORY.md) |
| Gallery | `Shell` | [Shell](stories/108-shell/STORY.md) |
| Gallery | `Sheet` | [Sheet](stories/87-sheet/STORY.md) |
| Gallery | `Shimmer` | [Shimmer](stories/88-shimmer/STORY.md) |
| Gallery | `Sidebar` | [Sidebar](stories/65-sidebar/STORY.md) |
| Gallery | `Skeleton` | [Skeleton](stories/89-skeleton/STORY.md) |
| Gallery | `Slider` | [Slider](stories/11-slider/STORY.md) |
| Gallery | `Speech` | [Speech](stories/42-speech/STORY.md) |
| Gallery | `Spinner` | [Spinner](stories/90-spinner/STORY.md) |
| Gallery | `StatusBar` | [StatusBar](stories/66-status-bar/STORY.md) |
| Gallery | `Stepper` | [Stepper](stories/13-stepper/STORY.md) |
| Gallery | `Switch` | [Switch](stories/10-switch/STORY.md) |
| Gallery | `Table` | [Table](stories/67-table/STORY.md) |
| Gallery | `Tabs` | [Tabs](stories/69-tabs/STORY.md) |
| Gallery | `Tag` | [Tag](stories/106-tag/STORY.md) |
| Gallery | `Textarea` | [Textarea](stories/29-textarea/STORY.md) |
| Gallery | `ThemeColors` | [ThemeColors](stories/107-theme-colors/STORY.md) |
| Gallery | `TimeField` | [TimeField](stories/39-time-field/STORY.md) |
| Gallery | `Toggle` | [Toggle](stories/05-toggle/STORY.md) |
| Gallery | `Toolbar` | [Toolbar](stories/24-toolbar/STORY.md) |
| Gallery | `Tooltip` | [Tooltip](stories/91-tooltip/STORY.md) |
| Gallery | `Tree` | [Tree](stories/70-tree/STORY.md) |
| Gallery | `VirtualList` | [VirtualList](stories/60-virtual-list/STORY.md) |
