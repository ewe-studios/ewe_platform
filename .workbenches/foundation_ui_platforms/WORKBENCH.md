---
workbench: foundation_ui_platforms
created: 2026-12-13
status: active
stack: [rust, swift, kotlin, javascript]
---

# Foundation user interfaces across platforms

[Foundation runtime catalog](runtime-catalog.md) · Find the package that owns each operation and the checks for each delivery path.

## Explorer design

[Approved desktop layout](design/component-explorer.md#approved-desktop-and-web-layout) · [Interactive prototype](design/gallery/desktop-review-proposal.html) · [Preview](design/gallery/desktop-review-proposal.png)

Use the prototype for navigation and page layout. Each gallery feature shows the original Kit images for its examples.

## Read the Kit stories

Start with [Story 01](stories/01-read-in-my-language/STORY.md) for internationalization.
Every other [numbered story](#order) owns the three features of one component.
A headless control supplies behavior without a theme. A theme supplies visual choices.
Use the [source assignments](source-map.md) to find the owner of a shared module or example.

| Feature | Responsibility |
| --- | --- |
| 01 Base | State, actions, limits, accessibility and failure behavior |
| 02 Styled component | Theme, layout, named parts and composition with public controls |
| 03 Story | Observable outcomes from Kit demonstrations across applicable hosts |

A composite control reuses its children. For example, NumberInput uses TextInput and two Button instances.
Keep each expected result in one scenario. The host driver supplies input and returns observations.
A written scenario gives the requirement. Host execution supplies separate evidence.

The diagram shows the feature order inside one story.

```mermaid
flowchart LR
  A[Component story] --> B[Base behavior]
  B --> C[Themed component]
  C --> D[Gallery acceptance]
  D --> E[Checks on applicable hosts]
```

Use the [writing plan](tasks/01-component-stories/task.md), [test plan](plans/component-explorer.md) and [reference images](design/explorer-review/README.md).
The [example review](checks/explorer-coverage/README.md) records individual variations and open questions.

Read the [golden set review index](golden-set.md) for the feature differences, gallery cases and live observations.

## Visual standard

Use only the [Kit reference images](design/explorer-review/reference/) to define the target appearance.
The [visual reference check](checks/visual-reference/check.md) verifies the source files for each component.
Run `python3 -B checks/visual-reference/check.py --story 02-button` from this workbench for Button.
Each story links its own visual check after the written coverage check.
A shared example proves only the part it shows. Record missing themes, states and sizes explicitly.
Compare the implementation with the Kit example. Never use a Foundation capture as the expected result.
An image checksum verifies file identity. A person must still compare the rendered result with the reference.

## Purpose

[Give people the same application outcomes on each platform](GOAL.md).
The owner approves the component plans and implementation on 15 December 2026.
Correct the existing tests before changing product behavior. Use the [test plan](plans/component-explorer.md#correct-existing-tests-first).
The [golden set](golden-set.md) links each story to its three feature documents and gallery examples.
Read each rule and its scenarios in the feature. Use the checks to verify the result.
The [specification lock](spec-lock.json) covers 118 stories, 354 feature documents, 118 image lists and two asset inventories.
Run the [golden set check](checks/golden-set/check.md) and [lock check](checks/06-spec-lock/check.md) before delivery.
The lock protects the written expectations. It does not establish that the application passes.

## Terms

- User interface (UI) means the controls and content that people use.
- GPUI is the Rust window and rendering library for desktop applications.
- Internationalization (i18n) lets applications use different languages and local conventions.
- A host presents a view and reports actions. A primitive describes one basic operation.
- A component combines primitives into a control. A named target identifies a control across updates.

## Inputs

Read the local Kit checkout at `/Volumes/MacSSD/GitSources/src.Rust/src.gpui/gpui-kit`.
Use revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d` for the three Kit story layers.
The earlier eight workflow inventories use revision `e4017e99e9bf629be9122f70dd29906b9c702b71`.
The current source adds the Base focus helper and its gallery example.
Use the [study](../ewe_desktop_ui/research/gpui-kit.md), [Base](../ewe_desktop_ui/research/gpui-kit-base.md),
[Components](../ewe_desktop_ui/research/gpui-kit-components.md) and [language study](../ewe_desktop_ui/research/gpui-kit-i18n.md).
Read each demonstration before assigning an outcome. A demonstration supplies examples. A host test supplies evidence.

## Design

### Component ownership

`foundation_ui` is the cross-platform component library for web, desktop, iOS and Android.
It builds on the existing Foundation runtimes for rendering, state and named actions.
`foundation_ui_native` remains a separate package and keeps all its current responsibilities.
The component refactor leaves its application entry points and delivery paths intact.
`foundation_ui` owns the shared rules and the web implementation.
Existing browser controls use `foundation_ui::web` with the `web` feature.
Use `foundation_ui::components` with the `components` feature for named application actions.
The [web component review](web-components.md) describes the current code and the platform boundaries.

| Target owner | Responsibility |
| --- | --- |
| `foundation_ui/shared/ui_base` | Define component states, allowed transitions, validation, named actions and accessibility requirements. |
| `foundation_ui/web` | Adapt the existing browser components. Preserve form submission, keyboard handling and styling hooks. |
| `foundation_ui/gpui` | Map controls to desktop elements and manage focus, pointer and keyboard interaction. |
| `foundation_ui/ios` | Map controls to Apple components and accessibility services. |
| `foundation_ui/android` | Map controls to Android components and accessibility services. |
| Application hosting | Keep local and server delivery for the browser, desktop, iOS and Android. Reuse the same views and named actions. |

The [platform inspection plan](runtime-catalog.md#platform-inspection-in-foundation_ui) places each adapter inside its `foundation_ui` platform module.
The GPUI core absorbs `foundation_gpui`. Keep `foundation_browser`, `foundation_testbed` and `foundation_inspect` independent.
Extend the [native libraries and tools](runtime-catalog.md#native-libraries-and-tools) for device capabilities.

### Current host paths

The [application guide](../../backends/foundation_ui_native/README.md) covers all four platforms.
The [shared runtime](../../backends/foundation_ui_runtime/src/view/platform.rs) dispatches the view for each platform.
Mobile and desktop can reuse its web method. The selected host determines how to present the result.

| Path | Current responsibility |
| --- | --- |
| Desktop, iOS and Android | [NativeCore](../../backends/foundation_ui_native/src/core.rs) selects one of these three platforms and delivers frames. |
| Browser with local actions | The [browser application](../../backends/foundation_ui_native/examples/ui_todo/src/web.rs) uses `foundation_wasm_ui::actions::LocalApp`. |
| Server delivery | The [Hello server](../../backends/foundation_ui_native/tests/acceptance/hello/app/server.rs) uses `foundation_ui_http` to serve a browser document or a native frame. |

Keep all three paths during the refactor. Use the existing hosts to verify each component.

These paths identify responsibilities. The migration plan must specify which packages compile the adapters.
Keep browser receivers, desktop window types and mobile framework types outside the shared rules.
Reuse the existing rendering context, wire format and action registry.
Keep dependencies one way. The component library must not import the native host that consumes it.

### Rendering and actions

```mermaid
flowchart TD
    A[Application state and named actions] --> B[Foundation primitives and components]
    B --> C[Resolve author messages in one language]
    C --> D[Verified view or named update]
    D --> W[Browser controls]
    D --> I[Apple controls]
    D --> K[Android controls]
    D --> G[Desktop GPUI controls]
    W & I & K & G --> E[Structured action]
    E --> A
```

Each host renders the same named state and returns one action for each accepted input.

Keep the committed value in the application. Keep focus, composition and transient gestures on the host.
Use browser elements, SwiftUI or UIKit, Android Compose or platform controls, and desktop GPUI.
Prefer the native capability that supplies the required semantics. Document missing behavior and test any substitute.
Keep Kit types out of shared libraries. Check existing Foundation capabilities before adding a type.

## Order

01. [Read in my language](stories/01-read-in-my-language/STORY.md)

### Controls

- 02 · [Button](stories/02-button/STORY.md)
- 03 · [ButtonGroup](stories/03-button-group/STORY.md)
- 04 · [DropdownButton](stories/04-dropdown-button/STORY.md)
- 05 · [Toggle](stories/05-toggle/STORY.md)
- 06 · [ToggleGroup](stories/06-toggle-group/STORY.md)
- 07 · [Checkbox](stories/07-checkbox/STORY.md)
- 08 · [Radio](stories/08-radio/STORY.md)
- 09 · [RadioGroup](stories/09-radio-group/STORY.md)
- 10 · [Switch](stories/10-switch/STORY.md)
- 11 · [Slider](stories/11-slider/STORY.md)
- 12 · [Rating](stories/12-rating/STORY.md)
- 13 · [Stepper](stories/13-stepper/STORY.md)
- 14 · [Pagination](stories/14-pagination/STORY.md)
- 15 · [Select](stories/15-select/STORY.md)
- 16 · [Combobox](stories/16-combobox/STORY.md)
- 17 · [Command](stories/17-command/STORY.md)
- 18 · [Kbd](stories/18-kbd/STORY.md)
- 19 · [Menu](stories/19-menu/STORY.md)
- 20 · [AppMenuBar](stories/20-app-menu-bar/STORY.md)
- 21 · [ContextMenu](stories/21-context-menu/STORY.md)
- 22 · [PopupMenu](stories/22-popup-menu/STORY.md)
- 23 · [NativeMenu](stories/23-native-menu/STORY.md)
- 24 · [Toolbar](stories/24-toolbar/STORY.md)
- 25 · [ToolbarGroup](stories/25-toolbar-group/STORY.md)
- 26 · [Settings](stories/26-settings/STORY.md)
- 27 · [SearchableList](stories/27-searchable-list/STORY.md)

### Forms

- 28 · [Input](stories/28-input/STORY.md)
- 29 · [Textarea](stories/29-textarea/STORY.md)
- 30 · [InputGroup](stories/30-input-group/STORY.md)
- 31 · [NumberInput](stories/31-number-input/STORY.md)
- 32 · [OtpInput](stories/32-otp-input/STORY.md)
- 33 · [Editor](stories/33-editor/STORY.md)
- 34 · [EditorDiff](stories/34-editor-diff/STORY.md)
- 35 · [Form](stories/35-form/STORY.md)
- 36 · [Questionnaire](stories/36-questionnaire/STORY.md)
- 37 · [Calendar](stories/37-calendar/STORY.md)
- 38 · [DatePicker](stories/38-date-picker/STORY.md)
- 39 · [TimeField](stories/39-time-field/STORY.md)
- 40 · [ColorPicker](stories/40-color-picker/STORY.md)
- 41 · [ColorSelect](stories/41-color-select/STORY.md)
- 42 · [Speech](stories/42-speech/STORY.md)
- 43 · [SpeechButton](stories/43-speech-button/STORY.md)
- 44 · [SpeechIndicator](stories/44-speech-indicator/STORY.md)
- 45 · [SpeechWaveform](stories/45-speech-waveform/STORY.md)
- 46 · [Clipboard](stories/46-clipboard/STORY.md)
- 47 · [Label](stories/47-label/STORY.md)
- 48 · [Text](stories/48-text/STORY.md)
- 49 · [Link](stories/49-link/STORY.md)
- 50 · [DescriptionList](stories/50-description-list/STORY.md)
- 51 · [LiveRegion](stories/51-live-region/STORY.md)

### Layout

- 52 · [Accordion](stories/52-accordion/STORY.md)
- 53 · [Breadcrumb](stories/53-breadcrumb/STORY.md)
- 54 · [Collapsible](stories/54-collapsible/STORY.md)
- 55 · [Dock](stories/55-dock/STORY.md)
- 56 · [GridLayout](stories/56-grid-layout/STORY.md)
- 57 · [GroupBox](stories/57-group-box/STORY.md)
- 58 · [LayoutDirection](stories/58-layout-direction/STORY.md)
- 59 · [List](stories/59-list/STORY.md)
- 60 · [VirtualList](stories/60-virtual-list/STORY.md)
- 61 · [Resizable](stories/61-resizable/STORY.md)
- 62 · [RevealTabFocus](stories/62-reveal-tab-focus/STORY.md)
- 63 · [Scrollbar](stories/63-scrollbar/STORY.md)
- 64 · [Separator](stories/64-separator/STORY.md)
- 65 · [Sidebar](stories/65-sidebar/STORY.md)
- 66 · [StatusBar](stories/66-status-bar/STORY.md)
- 67 · [Table](stories/67-table/STORY.md)
- 68 · [DataTable](stories/68-data-table/STORY.md)
- 69 · [Tabs](stories/69-tabs/STORY.md)
- 70 · [Tree](stories/70-tree/STORY.md)
- 71 · [TitleBar](stories/71-title-bar/STORY.md)
- 72 · [WindowBorder](stories/72-window-border/STORY.md)
- 73 · [NavigationStack](stories/73-navigation-stack/STORY.md)
- 74 · [Scroll](stories/74-scroll/STORY.md)

### Feedback

- 75 · [Alert](stories/75-alert/STORY.md)
- 76 · [AlertDialog](stories/76-alert-dialog/STORY.md)
- 77 · [Attachment](stories/77-attachment/STORY.md)
- 78 · [Bubble](stories/78-bubble/STORY.md)
- 79 · [Dialog](stories/79-dialog/STORY.md)
- 80 · [Diff](stories/80-diff/STORY.md)
- 81 · [HoverCard](stories/81-hover-card/STORY.md)
- 82 · [Message](stories/82-message/STORY.md)
- 83 · [MessageScroller](stories/83-message-scroller/STORY.md)
- 84 · [Notification](stories/84-notification/STORY.md)
- 85 · [Popover](stories/85-popover/STORY.md)
- 86 · [Progress](stories/86-progress/STORY.md)
- 87 · [Sheet](stories/87-sheet/STORY.md)
- 88 · [Shimmer](stories/88-shimmer/STORY.md)
- 89 · [Skeleton](stories/89-skeleton/STORY.md)
- 90 · [Spinner](stories/90-spinner/STORY.md)
- 91 · [Tooltip](stories/91-tooltip/STORY.md)
- 92 · [Empty](stories/92-empty/STORY.md)
- 93 · [Popup](stories/93-popup/STORY.md)
- 94 · [Toast](stories/94-toast/STORY.md)
- 95 · [History](stories/95-history/STORY.md)
- 96 · [Highlighter](stories/96-highlighter/STORY.md)
- 97 · [TouchSelection](stories/97-touch-selection/STORY.md)

### Media

- 98 · [Welcome](stories/98-welcome/STORY.md)
- 99 · [Avatar](stories/99-avatar/STORY.md)
- 100 · [Badge](stories/100-badge/STORY.md)
- 101 · [Carousel](stories/101-carousel/STORY.md)
- 102 · [Chart](stories/102-chart/STORY.md)
- 103 · [Icon](stories/103-icon/STORY.md)
- 104 · [Image](stories/104-image/STORY.md)
- 105 · [Marker](stories/105-marker/STORY.md)
- 106 · [Tag](stories/106-tag/STORY.md)
- 107 · [ThemeColors](stories/107-theme-colors/STORY.md)
- 108 · [Shell](stories/108-shell/STORY.md)
- 109 · [Plot](stories/109-plot/STORY.md)
- 110 · [AreaChart](stories/110-area-chart/STORY.md)
- 111 · [BarChart](stories/111-bar-chart/STORY.md)
- 112 · [LineChart](stories/112-line-chart/STORY.md)
- 113 · [PieChart](stories/113-pie-chart/STORY.md)
- 114 · [RadarChart](stories/114-radar-chart/STORY.md)
- 115 · [CandlestickChart](stories/115-candlestick-chart/STORY.md)
- 116 · [SankeyChart](stories/116-sankey-chart/STORY.md)
- 117 · [Inspector](stories/117-inspector/STORY.md)
- 118 · [Root](stories/118-root/STORY.md)
- 119 · [AvatarGroup](stories/119-avatar-group/STORY.md)

## Skills

Paths start in the ewe-skills package's `skills/` directory.

| Skill | Path | Use when |
| --- | --- | --- |
| lets-begin | `letsbegin/SKILL.md` | Start or resume a workbench. |
| lets-begin-story | `letsbegin/story/SKILL.md` | Discuss and write a story. |
| spec-by-example | `letsbegin/story/spec-by-example/SKILL.md` | Write a story and its features. |
| Rust Testing Excellence | `rust/testing/SKILL.md` | Write Rust tests. |
| Code Verification | `systemic-verification/code-verification/SKILL.md` | Verify a change before a commit. |

Use `letsbegin/guides/interface-acceptance-plan.md` to agree on workloads, performance budgets and evidence.
Use `letsbegin/guides/acceptance-test-infrastructure.md` to separate scenarios from host operations.

### Existing and new acceptance tests

The owner puts corrections to all existing Explorer tests before component implementation.
Use specification by example for existing and new acceptance tests.
Use the Rust testing guide for Rust tests.
Review the [correction plan](plans/component-explorer.md#correct-existing-tests-first) before changes.

1. Write one short scenario for each observable outcome. Cover unsuccessful actions separately.
2. Use the [Hello suite](../../backends/foundation_ui_native/tests/acceptance/hello/) as the Rust example for `tests/acceptance/`.
3. Call only the domain-specific language (DSL) from the scenario. Name values by their role.
4. Check the starting state in Given. Perform the action once in When and retain its result.
5. In Then, check that result against an independent expectation. Do not repeat the action.
6. Share common steps. Let the DSL resolve aliases, choose defaults, order actions and check each claim.
7. Keep selectors, frames, coordinates and key presses in a typed protocol driver. Return observations to the DSL.
8. Keep shared infrastructure under `tests/infra/`. Each fixture owns one driver and isolates its test data.
9. Register each delivery mode outside the scenario. Exercise the real application.
10. Check the visible result. A stored identifier alone does not prove that the user sees the right label.

### Run the same scenarios on each host

Use the [test classification](plans/component-explorer.md#one-scenario-per-user-outcome).
Share each acceptance scenario across applicable hosts. Treat the headless desktop as a driver.
Separate isolated rules and integration contracts from user outcomes.

Use the standard Cargo test harness for each new acceptance target. Do not add a custom main function.
Cargo must discover each scenario as an individual test.
Keep each component's scenarios in `spec.rs`, shared steps in `dsl.rs` and typed operations and observations in `protocol.rs`.
Keep host imports and generated test registrations in `desktop.rs`, `web.rs`, `ios.rs` and `android.rs`.
Each host supplies a real driver and fixture for the same scenario definitions.
Report missing drivers explicitly. Never substitute a desktop result for another host.
Local and signed server delivery describe how the application receives updates. They do not identify different platforms.

Desktop remains the current priority. Record other hosts as pending.

## Verification

Run the [story coverage check](checks/story-coverage/check.md) to verify the story records and local source coverage.
Use the [desktop inspection check](checks/gpui-inspection/check.md) to verify the optional observer and the native fixture exports.
Use the [browser Turso check](checks/browser-turso/check.md) to verify private database queries and reopen behavior.
Write one Rust specification per outcome. Run every scenario through each host in local and server modes.
Keep technical setup in the drivers. Use role, accessible name, state, focus and action counts as observations.
Verify both themes, text direction, scaling and assistive input. Record missing host evidence explicitly.
Use isolated graphical sessions. Never take control of the owner's pointer.
See [release conditions](RELEASE.md), [progress](progress.md), [findings](learnings.md) and the [delivery handoff](handoff.md).
