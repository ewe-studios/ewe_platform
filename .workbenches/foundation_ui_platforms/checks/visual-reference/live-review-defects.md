# Live Desktop Review Defect Checklist Against GPUI Kit

## Glossary

- **Cascading Style Sheets (`CSS`)**: Style-sheet syntax used for font-family stacks and styling rules.
- **Central Processing Unit (`CPU`)**: Main processor that runs desktop application frames and event loops.
- **Chinese, Japanese, and Korean (`CJK`)**: East Asian script locales that affect fallback font selection.
- **Component Explorer (`Explorer`)**: Native desktop showcase binary (`component_explorer --desktop`) that renders Foundation User Interface (`UI`) panels.
- **Frames Per Second (`FPS`)**: Count of rendered desktop or browser frames per second.
- **Megabytes (`MB`)**: Memory unit equal to one million bytes.
- **Operating System (`OS`)**: Host operating system such as macOS, Linux, or Windows.
- **Pixel Difference Percentage (`DiffPct`)**: Share of compared pixels whose colors differ from the GPUI Kit (`gpui-kit`) reference image.
- **Resident Set Size (`RSS`)**: Physical memory held in Random Access Memory by a running process.
- **Right-to-Left (`RTL`)**: Text and layout direction that places trailing controls on the physical left edge.
- **Scalable Vector Graphics (`SVG`)**: Vector icon and artwork format rendered on screen.
- **Simplified Technical English (`STE`)**: Controlled writing standard that uses short active sentences with one idea per sentence.
- **Structural Similarity Index Measure (`SSIM`)**: Image similarity score where `1.000` means an exact match.
- **User Interface (`UI`)**: Visual controls, inputs, overlays, and layouts shown in the desktop window.
- **Web Open Font Format (`WOFF` / `WOFF2`)**: Compressed web font formats decoded by the font pipeline.
- **WebAssembly (`WASM`)**: Browser execution target used alongside native desktop targets.

## Summary

This document tracks every live inspection defect found in `component_explorer --desktop` against `gpui-kit`.
It links `60` new GitHub issues (`#2981` through `#3040`) and groups them with existing open sibling issues.
The remediation waves assign non-overlapping file ownership so workers can fix defects in parallel.

## Systemic Issues (Severity: High)

| Issue | Area | Primary Files | Defect Summary |
| --- | --- | --- | --- |
| [#2981](https://github.com/ewe-studios/ewe_platform/issues/2981) | `Input`, `InputGroup`, `Forms` | `components/text_input.rs`, `fields.rs`, `forms.rs`, `panels/input/`, `panels/forms_samples/`, `host/form_input.rs` | Broken interactions, field behavior, and visuals (`28-input` `84.4%`, `30-input-group` `5.3%`, `35-form` `6.7%`). Complements `#2977`. |
| [#2982](https://github.com/ewe-studios/ewe_platform/issues/2982) | Global `Icon` | `components/visuals.rs`, `empty.rs`, `editor/mod.rs`, `editor_diff/mod.rs`, `icon_gallery.rs`, `host/decorations.rs`, `host/visual.rs` | Broken icon alignment, wrong proportions, and missing glyphs across `Empty`, `Icon`, `Editor`, `EditorDiff`, and other views (`103-icon` `6.3%`). |
| [#2983](https://github.com/ewe-studios/ewe_platform/issues/2983) | `List` and `VirtualList` | `host/viewport.rs`, `host/layout_input.rs`, `host.rs`, `collections/list.rs`, `collections/virtual_list.rs` | Visible list flicker during desktop scrolling plus `60-virtual-list` (`24.8%`) and `59-list` (`7.3%`) layout mismatches. |
| [#2984](https://github.com/ewe-studios/ewe_platform/issues/2984) | Headless Component Theme Audit | `backends/foundation_ui/src/components/`, `stories/explorer/native-theme.json`, `stories/explorer/panels/` | Core components embed `explorer-*` or `kit-*` classes instead of staying headless and themeable by user themes. |
| [#2985](https://github.com/ewe-studios/ewe_platform/issues/2985) | `Image` and `related_story` | `components/picture.rs`, `panels/image.rs`, `panels/mod.rs`, `explorer/catalog.rs`, `explorer/document.rs` | `104-image` (`88.2%`) renders a local icon and bar chart, and `related_story` links point to unrelated panels. |
| [#3002](https://github.com/ewe-studios/ewe_platform/issues/3002) | `Dropdown` and `Picker` Modes | `components/menus.rs`, `pickers.rs`, `pickers/`, `fields/date_picker.rs`, `color_select.rs`, `host/popup.rs` | `Dropdown`, `DropdownButton`, `Select`, `Combobox`, `DatePicker`, and `ColorPicker` need both `gpui-kit` built-in parity and native host support. |
| [#3005](https://github.com/ewe-studios/ewe_platform/issues/3005) | Systemic Animations and Motion | `foundation_ui_native/src/desktop/host/`, `foundation_ui/src/components/`, `native-theme.json`, `desktop_visual_compare.rs` | Interactive and overlay controls snap instantaneously with zero motion instead of matching `gpui-kit` transitions and motion strips. |

## Component Parity Issues

| Issue | Component | Severity | Primary Files | Defect Summary |
| --- | --- | --- | --- | --- |
| [#2986](https://github.com/ewe-studios/ewe_platform/issues/2986) | `Dialog` | `severity: high` | `components/dialog.rs`, `panels/dialog.rs`, `panels/dialog/share.rs`, `host.rs` | `79-dialog` (`91.4%` light, `96.2%` dark) uses a legacy stage and wrong modal geometry. |
| [#2987](https://github.com/ewe-studios/ewe_platform/issues/2987) | `Diff` | `severity: high` | `components/diff/mod.rs`, `diff/context.rs`, `panels/messages/diff_gallery.rs`, `host/comparison.rs` | `80-diff` (`12.1%`) lacks interactions, events, states, buttons, and text selection. Complements `#2928`, `#2938`, `#2944`, `#2946`. |
| [#2988](https://github.com/ewe-studios/ewe_platform/issues/2988) | `Dock` | `severity: high` | `components/dock.rs`, `panels/navigation_samples/dock.rs`, `host/search.rs` | `55-dock` (`4.8%`) diverges on `SearchBar`, dropdowns, pane controls, and borders. |
| [#2989](https://github.com/ewe-studios/ewe_platform/issues/2989) | `Editor` and `EditorDiff` | `severity: high` | `components/editor/mod.rs`, `editor_diff/mod.rs`, `host/code_editor.rs`, `host/editor_input.rs`, `host/selectable_text.rs` | `33-editor` (`6.7%`) and `34-editor-diff` (`17.9%`) fail on views, interactions, selection, hover, and fold markers. Complements `#2948`. |
| [#2991](https://github.com/ewe-studios/ewe_platform/issues/2991) | `Empty` | `severity: medium` | `components/collections/empty.rs`, `panels/collections/empty_gallery.rs` | `92-empty` (`5.5%`) has wrong text alignment, missing icons, extra heading, and dark button fill. |
| [#2990](https://github.com/ewe-studios/ewe_platform/issues/2990) | `GridLayout` | `severity: high` | `components/navigation.rs`, `panels/navigation_samples/grid_layout.rs` | `56-grid-layout` (`9.3%`) diverges on grid layout, toolbar framing, and card splits. |
| [#2992](https://github.com/ewe-studios/ewe_platform/issues/2992) | `GroupBox` | `severity: high` | `components/navigation.rs`, `panels/navigation_samples/group_box.rs` | `57-group-box` (`12.2%`) diverges on `Filled` surface color, borders, and layout. |
| [#2993](https://github.com/ewe-studios/ewe_platform/issues/2993) | `HoverCard` | `severity: medium` | `components/overlays.rs`, `panels/hover_card_gallery.rs`, `host/overlay_input.rs` | `81-hover-card` (`7.5%`) needs hover animation timing fixes and full element parity. Complements `#2975`. |
| [#2994](https://github.com/ewe-studios/ewe_platform/issues/2994) | `Kbd` | `severity: medium` | `components/kbd/mod.rs`, `panels/settings_samples.rs`, `native-theme.json` | `18-kbd` (`2.0%`) keycap pill widths, padding, and border contrast differ from `gpui-kit`. Complements `#2978`. |
| [#2995](https://github.com/ewe-studios/ewe_platform/issues/2995) | `Label` | `severity: high` | `components/language.rs`, `panels/language_samples/label_gallery.rs`, `host/rich_label.rs` | `47-label` (`5.1%`) requires a full rewrite of `Label` and its gallery panel. |
| [#2996](https://github.com/ewe-studios/ewe_platform/issues/2996) | `LayoutDirection` | `severity: medium` | `components/language.rs`, `panels/language_samples/layout_direction_gallery.rs` | `58-layout-direction` (`5.9%`) needs `RTL` `Arabic Form` slider, button, and control polish. |
| [#2997](https://github.com/ewe-studios/ewe_platform/issues/2997) | `LiveRegion` | `severity: high` | `components/language.rs`, `panels/language_samples/live_region_gallery.rs`, `host/live.rs` | `51-live-region` (`2.1%`) needs a full fix for politeness announcements and card layout. |
| [#2998](https://github.com/ewe-studios/ewe_platform/issues/2998) | `Marker` | `severity: medium` | `components/visuals.rs`, `panels/visual_information/marker_gallery.rs`, `native-theme.json` | `105-marker` (`6.3%`) diverges on rule wrapping, center alignment, and spinner glyph stroke thickness. |
| [#2999](https://github.com/ewe-studios/ewe_platform/issues/2999) | `Menu` | `severity: high` | `components/menus.rs`, `panels/settings_samples/menu/view.rs`, `host.rs`, `host/menu_input.rs` | `19-menu` (`3.1%`) omits `popover_shadow` on standard, context, and submenu panes, and uses inset separators. |
| [#3000](https://github.com/ewe-studios/ewe_platform/issues/3000) | `Message` | `severity: high` | `components/messages.rs`, `panels/messages/message_gallery.rs`, `host/layout_input.rs` | `82-message` (`6.5%` light, `13.2%` dark) folds and wraps text prematurely instead of flowing until necessary. |
| [#3001](https://github.com/ewe-studios/ewe_platform/issues/3001) | `MessageScroller` | `severity: high` | `components/messages.rs`, `panels/messages/message_scroller_gallery.rs`, `host/scrollbar.rs` | `83-message-scroller` (`6.5%`) diverges from `gpui-kit` on visuals, structure, interactions, and an unwanted visible scrollbar. |
| [#3004](https://github.com/ewe-studios/ewe_platform/issues/3004) | `Notification` | `severity: high` | `components/overlays.rs`, `panels/notification_gallery.rs`, `host/toast_stack.rs`, `native-theme.json` | `84-notification` (`7.9%`) lacks entrance and exit popup animation, and all elements inside `Notification` are misaligned. |
| [#3006](https://github.com/ewe-studios/ewe_platform/issues/3006) | `Notification` `SystemOnly` | `severity: high` | `host/toast_stack.rs`, `host.rs`, `components/overlays.rs`, `panels/notification_gallery.rs` | `SystemOnly` mode does not request `OS` notification authorization on first click or deliver native `OS` notifications. Linked to `#3004`. |
| [#3007](https://github.com/ewe-studios/ewe_platform/issues/3007) | `NumberInput` | `severity: high` | `components/fields.rs`, `panels/forms_samples/numbers.rs`, `native-theme.json` | `31-number-input` does not match `gpui-kit` in visuals, behavior, animations, or component composition. |
| [#3008](https://github.com/ewe-studios/ewe_platform/issues/3008) | `OtpInput` | `severity: high` | `components/fields.rs`, `panels/forms_samples/otp_input_gallery.rs`, `native-theme.json` | `32-otp-input` has bad text alignment and parity failures across all areas. |
| [#3009](https://github.com/ewe-studios/ewe_platform/issues/3009) | `Pagination` | `severity: high` | `components/collections.rs`, `panels/collections/pages.rs`, `native-theme.json` | `11-pagination` / `14-pagination` fails `gpui-kit` parity across visuals, layout, interactions, and transitions. |
| [#3010](https://github.com/ewe-studios/ewe_platform/issues/3010) | `Popover` | `severity: high` | `components/overlays.rs`, `panels/overlays.rs`, `host/popup.rs`, `native-theme.json` | `77-popover` / `85-popover` fails `gpui-kit` parity across visuals, positioning, outside-click dismissal, and animations. Complements `#2975`. |
| [#3011](https://github.com/ewe-studios/ewe_platform/issues/3011) | `Progress` | `severity: high` | `components/visuals.rs`, `panels/overlays.rs`, `host/progress.rs`, `native-theme.json` | `86-progress` fails `gpui-kit` parity across visuals, determinate/indeterminate animation, and layout. |
| [#3012](https://github.com/ewe-studios/ewe_platform/issues/3012) | `Questionnaire` | `severity: high` | `components/fields/questionnaire.rs`, `panels/forms_samples/questionnaire_gallery.rs`, `native-theme.json` | `36-questionnaire` fails `gpui-kit` parity across all areas and needs full rework. |
| [#3013](https://github.com/ewe-studios/ewe_platform/issues/3013) | `Radio` | `severity: high` | `components/choices.rs`, `panels/forms_samples.rs`, `native-theme.json` | `07-radio` / `08-radio` fails `gpui-kit` parity across visuals, alignment, spring animation, and interactions. |
| [#3014](https://github.com/ewe-studios/ewe_platform/issues/3014) | `Scrollbar` | `severity: high` | `components/collections/scrollbar.rs`, `panels/collections/scrollbar_gallery.rs`, `host/scrollbar.rs` | `63-scrollbar` shows constantly instead of auto-hiding with fade-in and fade-out motion during scroll. |
| [#3015](https://github.com/ewe-studios/ewe_platform/issues/3015) | `Select` | `severity: high` | `components/pickers/select.rs`, `panels/settings_samples/select.rs`, `host/popup.rs` | `15-select` fails `gpui-kit` parity across visuals, dropdown popup, dual built-in/native modes (`#3002`), and interactions. |
| [#3016](https://github.com/ewe-studios/ewe_platform/issues/3016) | `Settings` | `severity: high` | `components/`, `panels/settings_samples/settings_gallery.rs`, `explorer/settings.rs` | `26-settings` needs full parity rework and extraction of reusable headless `Settings` primitives into `foundation_ui::components` (`#2984`). |
| [#3017](https://github.com/ewe-studios/ewe_platform/issues/3017) | Overlay `Panel` and `Sheet` | `severity: high` | `components/overlays.rs`, `panels/sheet_examples.rs`, `host.rs`, `host/popup.rs` | Add reusable headless overlay `Panel` primitive (`Wave 0`) for `Popover`/`Sheet`, and rework `87-sheet` (`4.2%`) to match `gpui-kit`. |
| [#3018](https://github.com/ewe-studios/ewe_platform/issues/3018) | `Shell` | `severity: high` | `components/navigation/shell.rs`, `panels/navigation_samples/shell_gallery.rs`, `native-theme.json` | `108-shell` (`16.2%`) overflows and leaks elements and keeps Explorer copy inside `components/` (`#2984`). |
| [#3019](https://github.com/ewe-studios/ewe_platform/issues/3019) | `Shimmer` | `severity: high` | `components/visuals.rs`, `panels/shimmer_examples.rs`, `native-theme.json` | `88-shimmer` (`6.6%`) needs `gpui-kit` `2000` millisecond linear glyph-mask sweep (`spread 0.3`) as default while keeping current style as an option. |
| [#3020](https://github.com/ewe-studios/ewe_platform/issues/3020) | `Sidebar` | `severity: high` | `components/navigation.rs`, `panels/navigation_samples.rs`, `native-theme.json` | `65-sidebar` (`77.8%`) does not match `gpui-kit` and needs full visual, layout, and behavior rework. |
| [#3021](https://github.com/ewe-studios/ewe_platform/issues/3021) | `Skeleton` | `severity: high` | `components/visuals.rs`, `panels/skeleton_examples.rs`, `native-theme.json` | `89-skeleton` (`1.9%`) needs animation polish so pulse timing, easing, and visuals match `gpui-kit`. |
| [#3022](https://github.com/ewe-studios/ewe_platform/issues/3022) | `Slider` | `severity: high` | `components/slider.rs`, `panels/settings_samples/sliders.rs`, `host/slider.rs` | `10-slider` / `11-slider` (`93.8%`) needs full rework across track, thumb, range, marks, tooltips, drag/keyboard interactions, and visuals. |
| [#3023](https://github.com/ewe-studios/ewe_platform/issues/3023) | `Speech` | `severity: high` | `components/speech.rs`, `panels/forms_samples/speech_gallery.rs`, `native-theme.json` | `42-speech` (`3.3%`) needs full rework, interactions, and waveform/indicator animations across all `gpui-kit` samples. |
| [#3024](https://github.com/ewe-studios/ewe_platform/issues/3024) | `Spinner` | `severity: high` | `components/visuals.rs`, `panels/spinner_examples.rs`, `host/decorations.rs` | `90-spinner` (`4.3%`) lacks `gpui-kit` animation depth and easing and needs full variant and motion parity. |
| [#3025](https://github.com/ewe-studios/ewe_platform/issues/3025) | `StatusBar` | `severity: high` | `components/navigation/status_bar.rs`, `panels/navigation_samples/status_bar_gallery.rs`, `native-theme.json` | `66-status-bar` (`6.4%`) needs full rework across layout, alignment, icons, interactions, and styling. |
| [#3027](https://github.com/ewe-studios/ewe_platform/issues/3027) | `Tabs` | `severity: high` | `components/tab.rs`, `panels/tabs.rs`, `native-theme.json` | `68-tabs` / `69-tabs` (`81.3%`) needs full rework across visuals, tab strips, overflow, interactions, and animations. |
| [#3028](https://github.com/ewe-studios/ewe_platform/issues/3028) | `Tag` | `severity: high` | `components/visuals.rs`, `panels/tag_examples.rs`, `native-theme.json` | `09-tag` / `106-tag` (`8.6%`) needs full rework across color tints, wrapping, variants, and interactions. |
| [#3029](https://github.com/ewe-studios/ewe_platform/issues/3029) | `Textarea` | `severity: high` | `components/text_input.rs`, `panels/forms_samples/textarea_gallery.rs`, `native-theme.json` | `29-textarea` (`9.2%`) needs full rework across height, wrapping modes, toolbar padding, selection, and interactions. |
| [#3030](https://github.com/ewe-studios/ewe_platform/issues/3030) | `ThemeColors` | `severity: high` | `components/language.rs`, `panels/language_samples/theme_colors_gallery.rs`, `native-theme.json` | `107-theme-colors` (`19.9%`) needs full rework across token tree borders, checkerboard pitch, and swatch layout. |
| [#3031](https://github.com/ewe-studios/ewe_platform/issues/3031) | `Toggle` | `severity: high` | `components/button.rs`, `components/choices.rs`, `panels/button/gallery.rs`, `native-theme.json` | `03-toggle` / `05-toggle` (`90.2%`) needs full rework across fills, inline bars, groups, and interactions. |
| [#3032](https://github.com/ewe-studios/ewe_platform/issues/3032) | `Switch` | `severity: high` | `components/switch.rs`, `panels/switch.rs`, `native-theme.json` | `06-switch` / `10-switch` (`79.4%` light, `96.9%` dark) needs full rework including `spring_move` thumb animation. |
| [#3033](https://github.com/ewe-studios/ewe_platform/issues/3033) | `Stepper` | `severity: high` | `components/choices.rs`, `components/navigation.rs`, `panels/forms_samples.rs`, `native-theme.json` | `13-stepper` (`92.5%`) renders radio controls instead of numbered circular steps and needs full rework. |
| [#3034](https://github.com/ewe-studios/ewe_platform/issues/3034) | `Table` | `severity: high` | `components/collections.rs`, `panels/collections/table_gallery.rs`, `native-theme.json` | `67-table` (`9.7%`) needs narrow-width table and column layout parity polish against `gpui-kit`. Complements `#2933`, `#2940`. |
| [#3035](https://github.com/ewe-studios/ewe_platform/issues/3035) | `Toolbar` | `severity: high` | `components/toolbar.rs`, `panels/settings_samples/toolbar.rs`, `native-theme.json` | `24-toolbar` must compose headless `TextInput`, `Popover`, `Button`, and `Separator` (`#2984`), fix all visual/interaction defects, and match `gpui-kit` Dark mode one-to-one (surface, borders, toggle/button states, icons, inputs, dropdowns, separators). |
| [#3036](https://github.com/ewe-studios/ewe_platform/issues/3036) | `Tooltip` | `severity: high` | `components/overlays.rs`, `panels/tooltip_examples.rs`, `host/overlay_input.rs` | `91-tooltip` (`3.9%`) needs full rework across headless theming, animations, text alignment, interactions, effects, and proportions. |
| [#3037](https://github.com/ewe-studios/ewe_platform/issues/3037) | `Tree` | `severity: high` | `components/collections/tree.rs`, `panels/collections/tree.rs`, `native-theme.json` | `70-tree` (`4.2%`) needs full rework across text alignment, highlight, rendering, keyboard navigation, and interactions. |
| [#3038](https://github.com/ewe-studios/ewe_platform/issues/3038) | `VirtualList` | `severity: high` | `components/collections/virtual_list.rs`, `panels/collections/virtual_list_gallery.rs`, `host/viewport.rs` | `60-virtual-list` (`24.8%`) needs performance and rendering rework (slow rendering, scrollbar auto-hide/flash, parity). Linked to `#2983`, `#2971`. |
| [#3040](https://github.com/ewe-studios/ewe_platform/issues/3040) | `Explorer` Sidebar and Startup | `severity: high` | `explorer/catalog.rs`, `explorer/catalog/*.rs`, `native-theme.json`, `component_explorer/tests/` | Replace sidebar category/list layout with mutually exclusive vertical stacked `Components` (`TextInput::search` + alphabetical list) and `Categories` (nested stacked tabs) tabs, and remove the `Welcome` page so `Explorer` opens directly onto the component gallery like `gpui-kit`. |

## Platform Enhancements (Severity: Medium)

| Issue | Area | Primary Files | Scope Summary |
| --- | --- | --- | --- |
| [#3026](https://github.com/ewe-studios/ewe_platform/issues/3026) | Cross-Platform Font Rendering Pipeline | `foundation_ui/src/`, `foundation_ui_wire/src/`, `desktop/style.rs`, `desktop/host.rs` | Shared `CSS` font-stack resolver, `skrifa`/`wuff` (`WOFF`/`WOFF2` `WASM` guards), `unicode-properties` emoji clusters, `CJK` Latin monospace preservation, and optional custom `gpui::PlatformTextSystem`. |
| [#3039](https://github.com/ewe-studios/ewe_platform/issues/3039) | Cross-Platform Telemetry (`foundation_inspect` / `foundation_inspector`) | `backends/foundation_inspect/src/`, `foundation_inspector`, platform-owning crates | `foundation_inspect` owns `FPS`, render timing, `CPU`, and `RSS` gates; `foundation_inspector` provides inspection/telemetry tooling; each platform crate instruments capabilities with `tracing` and Rust profiling across desktop, web, iOS, and Android (`< 100` `MB`, target `<= 50` `MB`). Linked to `#2971`, `#3003`. |

## Related Open Sibling Issues (Already Tracked)

- `#2970`: `DataTable` stock sample fails to reverse sort on first click.
- `#2971`: `component_explorer --desktop` uses ~99% `CPU` while idle (paired with [#3003](https://github.com/ewe-studios/ewe_platform/issues/3003)).
- `#3003`: Capture per-component `CPU`, `RSS` memory, frame timing, and stack samples during `desktop_headless` and `desktop_visual_compare` UI testing (`severity: medium`).
- `#2972`: `Carousel` custom control tooltip does not match `gpui-kit`.
- `#2973`: Bar chart hover tooltip does not match `gpui-kit` styling and layout.
- `#2974`: Fix `Collapsible` visual and component mismatches against `gpui-kit`.
- `#2975`: Fix shared popup frame and `Combobox` open dropdown styling and dismissal.
- `#2976`: `ColorPicker` popup and closed gallery diverge from `gpui-kit`.
- `#2977`: Focused search and text inputs show no blinking caret on desktop.
- `#2978`: `Command` popup layout, styling, and `Kbd` pills diverge from `gpui-kit`.
- `#2979`: `DataTable` story diverges visually and structurally from `gpui-kit` `DataTable`.
- `#2980`: Rewrite `DatePicker` component and gallery to match `gpui-kit`.

## Parallel Remediation Waves

Run each wave in order to avoid merge conflicts on shared host and theme files.

### Wave 0: Host Runtime, Theme Boundary, and Shared Primitives

Assign one worker per isolated host module before component rewrites depend on them.

- [ ] **W0-A (`#2984`)**: Audit `backends/foundation_ui/src/components/` and define strict headless theme contracts.
- [ ] **W0-B (`#2982`)**: Fix global `Icon` alignment, proportions, and missing `SVG` assets (`host/decorations.rs`, `host/visual.rs`, `components/visuals.rs`, `icon_gallery.rs`).
- [ ] **W0-C (`#2983`)**: Eliminate `List` and `VirtualList` scroll flicker (`host/viewport.rs`, `host/layout_input.rs`, `collections/list.rs`, `collections/virtual_list.rs`).
- [ ] **W0-D (`#2975`, `#2977`, `#2971`, `#3002`, `#3003`, `#3005`, `#3017`)**: Land shared popup frame, reusable headless overlay `Panel` primitive (`#3017`), caret blink, idle `CPU` fixes, per-component `CPU`/`RSS`/frame/stack test telemetry, systemic `gpui-kit` transition and keyframe animation support, and built-in/native dropdown and picker architecture in `foundation_ui` and `foundation_ui_native`.
- [ ] **W0-E (`#3040`)**: Rework `Explorer` sidebar into mutually exclusive vertical stacked tabs (`Components` with `TextInput::search` + alphabetical list, and `Categories` with per-category stacked tabs) and remove the `Welcome` page so `Explorer` opens directly onto the component gallery like `gpui-kit`.

### Wave 1: Disjoint Component Parity Tracks (Run in Parallel)

Each track owns distinct component and panel files. Avoid editing `native-theme.json` directly when possible; place theme deltas in per-panel overrides or coordinate in Wave 3.

- [ ] **W1-Inputs (`#2981`, `#2980`, `#2976`, `#3007`, `#3008`, `#3012`, `#3013`, `#3022`, `#3023`, `#3029`, `#3031`, `#3032`, `#3033`)**: Fix `Input`, `InputGroup`, `Forms`, `DatePicker`, `ColorPicker`, `NumberInput`, `OtpInput`, `Questionnaire`, `Radio`, `Slider`, `Speech`, `Textarea`, `Toggle`, `Switch` (`spring_move`), and `Stepper`.
- [ ] **W1-Overlays (`#2986`, `#2993`, `#2994`, `#2999`, `#3004`, `#3006`, `#3010`, `#3011`, `#3017`, `#3035`, `#3036`, `#2978`, `#2974`)**: Rewrite `Dialog`, `Popover` (composing `Panel`), `Sheet` (`#3017`, composing `Panel`), `Progress`, `Toolbar` (composing `TextInput`, `Popover`, `Button`, `Separator`, plus 1-to-1 Dark mode parity), and `Tooltip`; fix `HoverCard` timing; align `Kbd`, `Menu`, `Notification` (animation, alignment, and `SystemOnly` `OS` permission/delivery), `Command`, and `Collapsible`.
- [ ] **W1-SettingsAndSelect (`#3015`, `#3016`)**: Rework `Select` (built-in/native modes per `#3002`) and `Settings`, and extract reusable headless `Settings` primitives into `foundation_ui::components` (`#2984`).
- [ ] **W1-CodeViews (`#2989`, `#2987`, `#3000`, `#3001`)**: Fix `Editor`, `EditorDiff`, `Diff`, `Message`, and `MessageScroller` (`messages/` panels) interactions, scrollbars, text flow, selection, hover, and fold markers.
- [ ] **W1-Dock (`#2988`)**: Fix `Dock`, `SearchBar`, and dock dropdowns (`components/dock.rs`, `panels/navigation_samples/dock.rs`).
- [ ] **W1-Navigation (`#2990`, `#2992`, `#3018`, `#3020`, `#3025`, `#3027`)**: Fix `GridLayout`, `GroupBox`, `Shell` (`108-shell`, moving Explorer copy out of `components/navigation/shell.rs`), `Sidebar` (`65-sidebar`), `StatusBar` (`66-status-bar`), and `Tabs` (`68-tabs`).
- [ ] **W1-CollectionsAndLinks (`#2985`, `#2991`, `#2998`, `#3009`, `#3014`, `#3019`, `#3021`, `#3024`, `#3028`, `#3034`, `#3037`, `#3038`, `#2979`, `#2970`, `#2972`, `#2973`)**: Fix `Image` gallery, `related_story` links, `Empty`, `Marker`, `Pagination`, `Scrollbar` (auto-hide and fade), `Shimmer` (`88-shimmer`), `Skeleton` (`89-skeleton`), `Spinner` (`90-spinner`), `Tag`, `Table`, `Tree`, `VirtualList` (performance/auto-hide/parity), `DataTable`, `Carousel`, and `BarChart`.
- [ ] **W1-ThemeColors (`#3030`)**: Rework `ThemeColors` (`107-theme-colors`), coordinating any shared `components/language.rs` edits with `Wave 2`.

### Wave 2: Language Components (Serialized on `components/language.rs`) and Platform Infrastructure

Assign one worker sequentially across the language issues (`#2995`, `#2997`, `#2996`) because all three share `components/language.rs`, and run `#3026` and `#3039` in parallel.

- [ ] **W2-1 (`#2995`)**: Rewrite `Label` (`language.rs`, `label_gallery.rs`, `host/rich_label.rs`).
- [ ] **W2-2 (`#2997`)**: Fix `LiveRegion` (`language.rs`, `live_region_gallery.rs`, `host/live.rs`).
- [ ] **W2-3 (`#2996`)**: Polish `LayoutDirection` (`language.rs`, `layout_direction_gallery.rs`).
- [ ] **W2-FontPipeline (`#3026`)**: Implement cross-platform `skrifa`/`wuff` font pipeline, emoji cluster splitting, shared `CSS` font-stack resolver, and optional custom `gpui::PlatformTextSystem`.
- [ ] **W2-Telemetry (`#3039`)**: Define `FPS`, render timing, `CPU`, and `RSS` memory rules, checks, and gates in `foundation_inspect`, provide telemetry tooling in `foundation_inspector`, and instrument each platform-owning crate (`tracing` and Rust profiling) across desktop, web, iOS, and Android (`< 100` `MB`, target `<= 50` `MB`, linked to `#2971` and `#3003`).

### Wave 3: Theme Integration and Final Visual Verification

- [ ] **W3-1**: Reconcile `stories/explorer/native-theme.json` entries across all landed tracks.
- [ ] **W3-2**: Confirm `backends/foundation_ui/src/components/` contains zero Explorer-specific styling or hardcoded theme colors (`#2984`).
- [ ] **W3-3**: Run live `component_explorer --desktop` review and `desktop_visual_compare` across all `84` light, `12` dark, and interactive captures.
