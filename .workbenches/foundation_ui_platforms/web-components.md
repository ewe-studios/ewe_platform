# Reuse the web components across the platform stories

The [ownership decision](WORKBENCH.md#component-ownership) puts all component definitions and platform adapters under `foundation_ui`.
The `foundation_ui::web` adapter supplies the browser implementation.
The source links show the behavior to preserve or repair.
Share typed values and named actions through the existing Foundation view and wire libraries. Let each host manage focus and gestures.
Use the [goal](GOAL.md), [component and Base catalog](catalog.md), and [release checks](RELEASE.md) to decide what still needs evidence.

## Terms

- HyperText Markup Language (HTML) describes document elements and their content.
- Document Object Model (DOM) means the browser objects for those elements.
- Cascading Style Sheets (CSS) control how those elements appear.
- Accessible Rich Internet Applications (ARIA) attributes describe accessible names, roles and state.
- WebAssembly (Wasm) runs compiled Rust in the browser. A wire frame carries a typed view or its updates.
- A signal reports changes to a value. A slot holds content supplied by the caller.

## What to reuse from each library

The local [Kit Base](../ewe_desktop_ui/research/gpui-kit-base.md) separates interaction from the [styled controls](../ewe_desktop_ui/research/gpui-kit-components.md).
Both libraries use GPUI, the desktop rendering framework. Apply the separation to Foundation. Keep desktop types in its adapter.

| Control | Kit reference | Foundation behavior to retain | Shared rule |
| --- | --- | --- | --- |
| [Switch](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/02-choose/catalog.md) | Base requests a change. The styled switch draws the track and thumb. | Preserve the browser form name and value. Use the existing named change action. | Accept one changed value when enabled. Reject locked requests and repeated values. |
| [Number input](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/03-enter/catalog.md) | Base steps with decimal precision and stops at the bounds. | Retain editable text, keyboard input and native form submission. | Keep invalid draft text separate from the accepted number. Validate grouping and range before submission. |
| [Dialog](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/07-interrupt/catalog.md) | Base distinguishes dismissal reasons. The styled layer tracks the opener. | Use the browser dialog and its accessible title and description. | Keep cancel and confirm distinct. Restore focus without taking it from a newer target. |

### Questions and answers

**Who commits the value?** The application owns the accepted value. Shared rules validate a requested change.
The adapter presents the result. It also keeps local focus, selection and gestures.

**Does `foundation_ui` replace `foundation_ui_native`?** No. The component library builds on the existing Foundation runtimes.
Applications keep their existing entry points in `foundation_ui_native`.

**What does the host own?** Each host starts its application and delivers events.
The [host paths](WORKBENCH.md#current-host-paths) include local browser actions and server rendering as well as native frames.
The component library owns control behavior and its platform presentation.

**Can the shared layer use the current browser signals directly?** The existing switch requires a browser receiver and specific signal types.
Keep those connections in the web adapter so that other hosts can use the same rules.

See the [runtime catalog](runtime-catalog.md) for the browser entry points and the checks before moving a control.

## Keep the boundary between shared views and the browser

Keep the [functions, configuration, signals and slots](../../backends/foundation_ui/docs/conventions.md) that existing browser callers use.
Keep established CSS selectors when adapting a component. The [component catalog](../../backends/foundation_ui/docs/catalog.md) documents the browser contract.
Use [Foundation `Html` and authored text](../../backends/foundation_ui_traits/src/lib.rs), [view actions and named placement](../../backends/foundation_ui_runtime/src/view/mod.rs), and the [wire vocabulary](../../backends/foundation_ui_wire/src/vocab/web.rs) where they already express the behavior.
Share application state, stable identities, validation results and action values when they have the same meaning on each host.
The [native package](../../backends/foundation_ui_native/Cargo.toml) already uses the wire and runtime crates. The browser component crate depends on its own [browser receiver and signals](../../backends/foundation_ui/Cargo.toml).

Keep DOM focus, keyboard traversal, gestures, decoration, measurement and scrolling in browser code.
Use GPUI on desktop, SwiftUI or UIKit on Apple devices, and Compose or platform controls on Android.
[Desktop](../../backends/foundation_ui_native/src/desktop/host.rs#L779), [Apple](../../mobile/ios/Sources/EweUI/Host.swift#L98) and [Android](../../mobile/android/ui/src/main/kotlin/ewe/ui/compose/EweScreen.kt#L357) already render typed controls and containers.
The [behavior matrix](../../backends/foundation_ui/behaviours.toml) registers four shared wire behaviors and seven browser behaviors.
The [Apple bindings](../../mobile/ios/Sources/EweUI/Behaviours.swift) and [Android bindings](../../mobile/android/ui/src/main/kotlin/ewe/ui/compose/behaviours/BehaviourRegistry.kt) can reuse their shared identifiers.
All 13 component entries in the matrix say `native = false`. Registration establishes the binding. Each host also needs behavior tests.

```mermaid
flowchart LR
    A[Application state and named actions] --> V[Foundation view and typed frame]
    V --> W[Browser component and host behavior]
    V --> N[Native renderer and platform controls]
    W --> A
    N --> A
```

The hosts share the action contract. Each host presents the control and reports the accepted input.

## Components by story

The table covers all [web modules and exports](../../backends/foundation_ui/src/web/mod.rs).
Each component module also exports its listed configuration, state or slots. The behavior section covers its browser markers.

| Story | Module and public control | Reuse and change | Current evidence |
| --- | --- | --- | --- |
| [01](stories/01-read-in-my-language/STORY.md), [02](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/02-choose/STORY.md), [03](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/03-enter/STORY.md), [06](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/06-understand/STORY.md), [07](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/07-interrupt/STORY.md), [08](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/08-edit/STORY.md) | [`button`](../../backends/foundation_ui/src/web/button.rs), `button_with_click`, `ButtonConfig`, `ButtonSlots` | Keep native button markup, slot content and disabled and loading states. Adapt visible labels and accessible names to carry authored text. Reuse typed buttons for portable actions. | [Rust button tests](../../backends/foundation_ui/tests/components_tests.rs#L1525) check markup, state changes and callback binding. |
| 02, [05](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/05-inspect/STORY.md) | [`checkbox`](../../backends/foundation_ui/src/web/checkbox.rs), `checkbox_group`, `parent_check_state`, `CheckState`, `CheckboxConfig`, `CheckboxSlots`, `CheckboxGroupConfig` | Keep the native input and styling contract. Reuse the selection rule for a group with mixed state. Check group disabling and actual mixed state in each host before sharing the presentation. | [Rust checkbox tests](../../backends/foundation_ui/tests/components_tests.rs#L419) check signal reflection and group state calculation. |
| 02 | [`switch`](../../backends/foundation_ui/src/web/switch.rs), `SwitchConfig` | Keep the native browser input and its form value. Adapt the committed state and named action through the portable switch. Repair read-only behavior. | [Rust component test](../../backends/foundation_ui/tests/components_tests.rs#L388) checks the rendered state. The [Chrome story test](checks/chrome-switch/check.md) exercises the separate portable control. |
| 02 | [`toggle`](../../backends/foundation_ui/src/web/toggle.rs), `ToggleConfig`, `ToggleSlots` | Keep the pressed button and its accessible state. Use a portable pressed action where a host already provides that state. | [Rust toggle test](../../backends/foundation_ui/tests/components_tests.rs#L77) checks state updates. |
| 02 | [`toggle_group`](../../backends/foundation_ui/src/web/toggle_group.rs), `Orientation`, `ToggleGroupConfig`, `ToggleGroupItem` | Keep the keyed item list and single or multiple selection. Adapt shared selection to stable application keys. | [Rust toggle group test](../../backends/foundation_ui/tests/components_tests.rs#L600) checks item roles and the traversal marker. |
| 02 | [`radio`](../../backends/foundation_ui/src/web/radio.rs), `radio_group`, `RadioGroupConfig`, `RadioItem` | Keep named inputs and the browser focus traversal. Share the selected key and let native groups manage input. | [Rust radio state](../../backends/foundation_ui/tests/components_tests.rs#L495) and [traversal wiring](../../backends/foundation_ui/tests/components_tests.rs#L633). |
| 01, 02, [04](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/04-navigate/STORY.md) | [`menu`](../../backends/foundation_ui/src/web/menu.rs), `context_menu`, `menubar`, `MenuAction`, `MenuEntry`, `MenuConfig`, `ItemConfig`, `RadioEntry`, `CONTEXT_MENU_JS` | Keep existing browser menu rendering. Adapt commands to authored messages and named actions. Use host menus for native applications. | Rust checks [menu roles](../../backends/foundation_ui/tests/components_tests.rs#L787), [menu bar](../../backends/foundation_ui/tests/components_tests.rs#L1641), and [context menu](../../backends/foundation_ui/tests/components_tests.rs#L1693). |
| 02, 04 | [`toolbar`](../../backends/foundation_ui/src/web/toolbar.rs), `ToolbarConfig` | Keep the web command group and its focus traversal. Reuse command definitions in host toolbars. | [Rust toolbar test](../../backends/foundation_ui/tests/components_tests.rs#L835) checks composite item markers. |
| 02, 03, 05 | [`pickers`](../../backends/foundation_ui/src/web/pickers.rs), `select`, `combobox`, `autocomplete`, `PickItem`, `SelectConfig`, `SELECT_ALIGN_JS` | Keep typed item values, form-value conversion, option rendering and filtering. Adapt stable selection keys and split visible translated labels from submitted values. | Rust checks [select structure and form values](../../backends/foundation_ui/tests/components_tests.rs#L859), [filtering and autocomplete](../../backends/foundation_ui/tests/components_tests.rs#L1748). |
| 02 | [`slider`](../../backends/foundation_ui/src/web/slider.rs), `SliderConfig` | Keep range state, percentage styling and pointer dragging. Reuse range values and action limits. Prefer host range input where it supplies the required semantics. | Rust checks [range markup](../../backends/foundation_ui/tests/components_tests.rs#L1010) and [drag wiring](../../backends/foundation_ui/tests/components_tests.rs#L1160). |
| 01, 03, 08 | [`input`](../../backends/foundation_ui/src/web/input.rs), `fieldset`, `form`, `InputConfig`, `FieldsetConfig`, `FieldsetSlots`, `FormConfig` | Keep text input, grouping and submission. Adapt the browser wrapper to a field with a stable name, an authored error message and retained text. Connect the server errors. | Rust checks [input state](../../backends/foundation_ui/tests/components_tests.rs#L1051) and [group and submit markup](../../backends/foundation_ui/tests/components_tests.rs#L1850). |
| 03, 08 | [`field_state`](../../backends/foundation_ui/src/web/field_state.rs), `field`, `FieldConfig`, `FieldSlots`, `FieldState`, `FieldBinding`, `ValidationMode`, `Validator` | Keep browser field lifecycle and callbacks. Share validation results. Adapt the label, errors and focus to a stable target through named updates. | [Rust field test](../../backends/foundation_ui/tests/components_tests.rs#L122) sends input and blur events through a wired field. |
| 01, 03 | [`number_field`](../../backends/foundation_ui/src/web/number_field.rs), `NumberFieldConfig`, `NUMBER_FIELD_JS` | Keep the visual field and step control. Rewrite the value handling to keep invalid text and apply the configured range policy before changing the committed value. | [Rust number tests](../../backends/foundation_ui/tests/components_tests.rs#L1086) check the spinbutton and script contract. |
| 03 | [`otp_field`](../../backends/foundation_ui/src/web/otp_field.rs), `OtpConfig` | Keep segmented code entry on the web where needed. Reuse the string value. Let each host handle paste, code autofill and focus. | [Rust code field test](../../backends/foundation_ui/tests/components_tests.rs#L1247) checks cell markup and the aggregate value. |
| 04 | [`accordion`](../../backends/foundation_ui/src/web/accordion.rs), `AccordionConfig`, `AccordionItem` | Keep keyed disclosure state and labelled panels. Share the selected key when the application owns it. | [Rust accordion test](../../backends/foundation_ui/tests/components_tests.rs#L1323) checks open state and ARIA relations. |
| 04 | [`collapsible`](../../backends/foundation_ui/src/web/collapsible.rs), `CollapsibleConfig`, `CollapsibleSlots` | Keep trigger and panel state. Retain the browser measurement and transition. | [Rust disclosure test](../../backends/foundation_ui/tests/components_tests.rs#L1273) checks expanded and hidden state. |
| 01, 04 | [`tabs`](../../backends/foundation_ui/src/web/tabs.rs), `TabsConfig`, `TabDef` | Keep keyed panels and selected state. Adapt target names, last focused child and an overflow list. Fix Space in manual mode. | [Rust tabs test](../../backends/foundation_ui/tests/components_tests.rs#L1371) checks state and automatic activation markup. [Issue 1450](https://github.com/ewe-studios/ewe_platform/issues/1450) records the live browser gap. |
| 04 | [`separator`](../../backends/foundation_ui/src/web/separator.rs), `SeparatorConfig`, `Orientation` | Keep the static browser divider and its decorative mode. Native hosts draw their own divider. | [Rust separator test](../../backends/foundation_ui/tests/components_tests.rs#L59) checks roles and orientation. |
| 04 | [`nav_menu`](../../backends/foundation_ui/src/web/nav_menu.rs), `navigation_menu`, `NavItem`, `NavMenuConfig`, `NAV_MENU_JS` | Keep browser links and linked panels. Share route identity and adapt state restore at the workspace level. | [Rust navigation menu test](../../backends/foundation_ui/tests/components_tests.rs#L932) checks the navigation markup and links. |
| 01, 04 | [`floating_nav`](../../backends/foundation_ui/src/web/floating_nav.rs), `FloatingNavConfig` | Keep the browser toolbar as a shell utility. Adapt hardcoded command labels before using it in the language story. | The crate suite has no direct test for the toolbar or its scroll behavior. |
| 01, 04 | [`remote_page`](../../backends/foundation_ui/src/web/remote_page.rs), `RemotePageConfig` | Keep the browser page and toolbar as a shell utility. Implement workspace state and translation in the application path. | The crate suite has no direct test for this utility. |
| 05, 07, 08 | [`surfaces`](../../backends/foundation_ui/src/web/surfaces.rs), `scroll_area`, `ScrollAreaConfig`, `skeleton`, `SkeletonShape` | Keep the scroll container and loading placeholder. Add a keyed list owner for selection, data updates and row restoration. | [Rust surface test](../../backends/foundation_ui/tests/components_tests.rs#L1029) checks markup. |
| 01, 06, 08 | [`avatar`](../../backends/foundation_ui/src/web/avatar.rs), `AvatarConfig`, `AvatarSlots`, `ImageLoadingStatus` | Keep browser image state and fallback slots. Reuse the pattern for image descriptions. Add selection and navigation for an image sequence. | [Rust avatar tests](../../backends/foundation_ui/tests/components_tests.rs#L1444) cover missing source, load state and delay styles. |
| 01, 07 | [`dialog`](../../backends/foundation_ui/src/web/dialog.rs), `dialog`, `alert_dialog`, `drawer`, `drawer_with_snap`, `DrawerSide`, `DialogConfig`, `DialogSlots` | Keep native browser dialog presentation and title and description slots. Adapt dismissal, named opener restoration and the draft-preserving action to the story. | Rust checks [dialog state and names](../../backends/foundation_ui/tests/components_tests.rs#L200) and [drawer snap wiring](../../backends/foundation_ui/tests/components_tests.rs#L1180). |
| 01, 02, 04, 07 | [`popover`](../../backends/foundation_ui/src/web/popover.rs), `popover`, `tooltip`, `preview_card`, `HoverConfig`, `PopoverConfig`, `PopoverSlots` | Keep the anchored browser surfaces. Adapt essential content to direct focus or touch. Keep target names stable and use explicit dismiss actions. | Rust checks [popover wiring](../../backends/foundation_ui/tests/components_tests.rs#L246) and [hover and tooltip markup](../../backends/foundation_ui/tests/components_tests.rs#L299). |
| 06, 07 | [`progress`](../../backends/foundation_ui/src/web/progress.rs), `progress`, `meter`, `ProgressConfig` | Keep status and styling. Share the approved value bounds. Check that the announced value follows the same range as the visible bar. | Rust checks [progress state](../../backends/foundation_ui/tests/components_tests.rs#L982) and [meter](../../backends/foundation_ui/tests/components_tests.rs#L1920). |
| 01, 07, 08 | [`toast`](../../backends/foundation_ui/src/web/toast.rs), `Toast`, `ToastManager`, `toast_viewport` | Keep the live region and status surface. Repair the manager's duplicate key behavior. Share a stable event identity and test one announcement per event. | Rust checks [list changes](../../backends/foundation_ui/tests/components_tests.rs#L358) and [swipe wiring](../../backends/foundation_ui/tests/components_tests.rs#L1223). |
| 02, 04, 07 | [`positioning`](../../backends/foundation_ui/src/web/positioning.rs), `PlacementSide`, `PlacementAlign`, `CollisionBehavior`, `PositionConfig` | Keep the browser configuration for anchored surfaces. Share logical placement intent when both hosts need it. Each host measures its own window. | Rust checks [placement and collision contract](../../backends/foundation_ui/tests/components_tests.rs#L575) and [style properties](../../backends/foundation_ui/tests/components_tests.rs#L710). |
| 01, 02, 03, 04, 05, 07 | [`behaviour`](../../backends/foundation_ui/src/web/behaviour.rs) and [`machinery`](../../backends/foundation_ui/src/web/machinery/mod.rs), `Behaviour`, `BehaviourWire`, `COMPONENT_BEHAVIOURS`, `behaviour_script`, `scoped_script` | Keep typed behavior names and scoped cleanup. Move browser implementation ownership to the runtime as described below. | [Rust matrix and marker tests](../../backends/foundation_ui/tests/behaviour_matrix_tests.rs) and [Node mock document tests](../../backends/foundation_ui/integration/test/components-behaviors.test.js). |

## Browser behaviors

The [JavaScript registry](../../backends/foundation_wasm_jsruntime/runtimes/foundation-ui-behaviours.js#L711) installs each named binding and disposes it with the view.
The [frame runtime](../../backends/foundation_wasm_jsruntime/runtimes/foundation-ui-frames.js#L468) and [first-document markers](../../backends/foundation_wasm_jsruntime/runtimes/foundation-ui-behaviours.js#L779) use that registry.
Keep the registry and share its typed names. Remove duplicate script bodies after tests exercise the runtime behavior.
The named Rust [marker constructor](../../backends/foundation_ui/src/web/behaviour.rs#L81) currently discards its script body argument.
Migrate each anonymous `scoped_script` only when the owning component needs equivalent full-view and update behavior.
Keep the existing public markers during migration. Keep declared `BEHAVIOURS` and the matrix aligned.
The script and attribute constants in each machinery module describe its browser contract. Keep the public names during the transition.

| Stories | Machinery module and entry points | Reuse and coverage |
| --- | --- | --- |
| 02, 04 | [`composite`](../../backends/foundation_ui/src/web/machinery/composite.rs), `composite_behavior` | Keep browser arrow traversal and typeahead. Node checks orientation, disabled items, Home, End and move-and-select with a mock document. |
| 07 | [`dialog`](../../backends/foundation_ui/src/web/machinery/dialog.rs), `dialog_behavior` | Keep native browser dialog synchronization. Share its typed identifier. Rust checks marker wiring. |
| 02, 07 | [`dismiss`](../../backends/foundation_ui/src/web/machinery/dismiss.rs), `dismiss_behavior` | Share the named dismissal intent. Node checks Escape, outside presses, reason and opt-outs with a mock document. |
| 07 | [`focus_trap`](../../backends/foundation_ui/src/web/machinery/focus_trap.rs), `focus_trap_behavior` | Keep the browser fallback for a modal popover. Rust checks the marker and script text. |
| 02, 07 | [`gestures`](../../backends/foundation_ui/src/web/machinery/gestures.rs), `slider_drag_behavior`, `swipe_behavior`, `snap_behavior` | Keep gestures on the host. Rust checks the marker modes. Runtime Node tests check that modes bind separately. |
| 02, 07 | [`hover`](../../backends/foundation_ui/src/web/machinery/hover.rs), `hover_behavior` | Keep pointer delay and safe movement across a gap. Rust checks script text. |
| 02, 05 | [`listbox`](../../backends/foundation_ui/src/web/machinery/listbox.rs), `listbox_behavior` | Keep listbox keyboard movement for picker options. Rust checks component wiring. Add stable collection selection in the application. |
| 04 | [`measure`](../../backends/foundation_ui/src/web/machinery/measure.rs), `panel_size_behavior`, `tab_indicator_behavior` | Keep measurements in the browser. Rust checks markers attached to the disclosure and tabs. |
| 02, 04, 07 | [`position`](../../backends/foundation_ui/src/web/machinery/position.rs), `position_behavior` | Keep viewport bounds and collision handling in the host. Rust checks attribute and script contracts. |
| 02, 07 | [`scroll_lock`](../../backends/foundation_ui/src/web/machinery/scroll_lock.rs), `scroll_lock_behavior` | Share the typed identifier. Keep browser page locking and disposal in the runtime. Rust checks script text and marker wiring. |
| 01, 02, 04, 07 | [`transition`](../../backends/foundation_ui/src/web/machinery/transition.rs), `transition_behavior` | Share the typed identifier. Let each host respect its motion preference. Rust checks marker and transition attribute contracts. |

## One migration for the setting switch

1. Keep the current web `switch` for forms. It binds `checked` to a signal and preserves the submitted field name and value.
2. Use the portable `Toggle` for Product updates. Its application state owns `enabled` and `checked`.
3. Give the control one stable `id` and an authored accessible name. Bind one named change action.
4. Render one focusable input. The [wire vocabulary](../../backends/foundation_ui_wire/src/vocab/web.rs#L48) already maps it to a checkbox with the switch role.
5. Adapt the browser thumb and state selectors around that control. Let the [desktop renderer](../../backends/foundation_ui_native/src/desktop/host.rs#L999) and mobile hosts render their own controls.
6. Apply the named update only after the application accepts the Boolean value. Count accepted changes and keep focus on the same target.

The [Rust fixture](../../backends/foundation_ui_native/tests/acceptance/choose/mod.rs#L30) already binds the named action and applies the update.
The [Chrome case](../../backends/foundation_ui_native/tests/acceptance/choose/chrome.rs#L250) checks keyboard and touch input, focus, accessibility state and a disabled switch.
Reuse the fixture for browser-local Rust and server delivery. Add assistive activation and speech checks for the web and each native host.
Keep the existing standalone checkbox form behavior. Verify `CheckState::Indeterminate` on a separate mixed-state control.

## Work that the stories still need

| Story | Existing web advantage | Next work and acceptance |
| --- | --- | --- |
| [01 Read in my language](stories/01-read-in-my-language/features/01-command.md) | Browser controls already have names or label slots. The renderer resolves authored messages in [frames](../../backends/foundation_ui_runtime/tests/view_language_tests.rs) and the [first document](../../backends/foundation_ui_http/tests/media_html_tests.rs#L236). | Adapt legacy receiver updates and plain string labels. Switch a focused command from File to Fichier. Retain selection and literal file text. Check direction, speech and action count. |
| [02 Change a setting](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/02-choose/features/01-outcome.md) | Use the tested portable switch for the story. Keep standalone checkbox, radio, toolbar, slider and picker affordances for related catalog entries. | Complete browser-local Rust and host checks. Confirm read-only mutation guards and announcement with [2159](https://github.com/ewe-studios/ewe_platform/issues/2159). |
| [03 Correct a value](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/03-enter/features/01-outcome.md) | Keep input, fieldset, field and numeric controls. Their existing markup saves the initial browser form work. | `form` [discards its error signal](../../backends/foundation_ui/src/web/input.rs#L178). `number_field` [parses into a number](../../backends/foundation_ui/src/web/number_field.rs#L217) and leaves its range flag unused. Keep both draft strings, announce the associated error and submit once after correction. [2160](https://github.com/ewe-studios/ewe_platform/issues/2160) · [2161](https://github.com/ewe-studios/ewe_platform/issues/2161). |
| [04 Return to my workspace](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/04-navigate/features/01-outcome.md) | Tabs already link stable values to panels. Accordion and collapsible reuse the same open and close pattern. | Keep one tab per document. Restore the last focused child. Add overflow access and verify Space activation. [1450](https://github.com/ewe-studios/ewe_platform/issues/1450). |
| [05 Find a row in a long list](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/05-inspect/features/01-outcome.md) | The crate supplies a scroll container, an options listbox and selection patterns. These can support scrolling and keyboard input. | Add the data list with stable row keys, a render range, an empty state and lookup of the selected row after insertion. Check selection and next-row movement in the actual browser. |
| [06 Browse visual information](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/06-understand/features/01-outcome.md) | The avatar shows image load and error state, with a fallback slot. Reuse it as a pattern for accessible image state. | Add image-sequence selection and navigation. Keep access to the description when the image fails and allow movement to the next and previous items. |
| [07 Dismiss a dialog](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/07-interrupt/features/01-outcome.md) | Use native browser dialog focus and cancellation, the dismissal binding, and the toast live region. | Bind cancel and confirm to separate named actions and retain the draft. Restore the opener. `ToastManager::add` [appends repeated identifiers](../../backends/foundation_ui/src/web/toast.rs#L90). Deliver one cancellation status and verify one announcement. [2162](https://github.com/ewe-studios/ewe_platform/issues/2162). |
| [08 Recover a message](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/08-edit/features/01-outcome.md) | Input supports draft text. Buttons, progress and toast can present retry, removal and results. | Add shared attachment state keyed by item and attempt. Discard late completion for a removed item. Add the message and attachment parts, and verify draft preservation. |

## Test evidence

On macOS, `cargo test --locked -p foundation_ui --features web` passes 53 component tests and three matrix tests. Two documentation tests are ignored.
The component tests inspect `Html`, receiver operations, state and marker contracts. Several tests check strings in scripts.
The matrix tests compare declared capabilities and placement. The 15 component Node tests simulate a document.
The adjacent runtime tests exercise frame application, disposal, actions and protocol behavior.
The [Node command](../../.github/workflows/check.yaml#L338) passes 206 cases on macOS. One legacy test skips because its fixture is absent.
[Issue 2156](https://github.com/ewe-studios/ewe_platform/issues/2156) tracks the corrected imports for both suites.

The headless Chrome setting check exercises the real browser, server document and server frame, with keyboard and touch.
The other component checks do not establish browser focus, screen reader speech or native interaction.
Use the [handoff](handoff.md) to track the full views, named updates and host cases that remain open.
