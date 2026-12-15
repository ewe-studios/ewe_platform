---
workbench: foundation_ui_platforms
created: 2026-12-13
status: active
stack: [rust, swift, kotlin, javascript]
---

# Foundation user interfaces across platforms

[Foundation runtime catalog](runtime-catalog.md) · Find the package that owns each operation and the checks for each delivery path.

## Component and Base catalog

The [component explorer plan](plans/component-explorer.md) defines one application for the shared control cases.
The [navigation feature](stories/04-navigate/features/01-outcome.md) keeps the selected view and focus.
The owner approves the [two sections](stories/04-navigate/plans/01-outcome-explorer.md) and [84 demonstrations](source-map.md#explorer-reference-update) for implementation on 14 December 2026.

[Explorer coverage checklist](checks/explorer-coverage/README.md) · Track every panel, reference variant, and workflow case.

[Explorer desktop capture review](design/explorer-review/README.md) · Compare current Foundation captures with the GPUI Kit reference.

[Full component list with named parts](catalog.md) · [Source map](source-map.md) · [Web component review](web-components.md) · [Verification status](handoff.md)

Open a story number for its rules, source lines and validation steps. The columns list the exact Kit module names.
One module can supply several controls. For example, `button` supplies Button, ButtonGroup, DropdownButton, Toggle and ToggleGroup.

| Story | Components | Base layer |
| --- | --- | --- |
| [01 Read in my language](stories/01-read-in-my-language/catalog.md) | `component_traits`, `element_ext`, `global_state`, `inspector`, `label`, `live_region`, `root`, `sizing`, `styled`, `text`, `theme` | `a11y_disabled`, `actions`, `animation`, `async_util`, `component_traits`, `element_ext`, `event`, `global_state`, `layout_direction`, `macos_accessibility`, `measure`, `motion`, `observe`, `reduce_motion`, `root`, `state_style`, `styled`, `text`, `theme`, `theme_tokens`, `test_support` |
| [02 Change a setting](stories/02-choose/catalog.md) | `button`, `checkbox`, `combobox`, `command`, `kbd`, `menu`, `native_menu`, `radio`, `searchable_list`, `select`, `setting`, `slider`, `switch`, `toolbar` | `button`, `checkbox`, `combobox`, `radio`, `radio_group`, `select`, `slider`, `switch`, `toggle`, `toggle_group`, `toolbar`, `value_mapping` |
| [03 Correct a value](stories/03-enter/catalog.md) | `color_picker`, `form`, `input`, `questionnaire`, `rating`, `speech`, `stepper`, `time` | `calendar`, `color_picker`, `date_picker`, `input`, `number_input`, `otp_input`, `questionnaire`, `time_field` |
| [04 Return to my workspace](stories/04-navigate/catalog.md) | `title_bar`, `window_border`, `accordion`, `breadcrumb`, `collapsible`, `dock`, `grid_layout`, `group_box`, `link`, `resizable`, `separator`, `sidebar`, `status_bar`, `tab` | `accordion`, `collapsible`, `dock`, `grid_layout`, `link`, `nav_stack`, `resizable`, `tabs` |
| [05 Find a row in a long list](stories/05-inspect/catalog.md) | `index_path`, `virtual_list`, `empty`, `list`, `pagination`, `scroll`, `table`, `tree` | `auto_scroll`, `index_path`, `list_settings`, `overscroll`, `pagination`, `scroll_bounce`, `scrollable_mask`, `scrollbar`, `table`, `tree`, `virtual_list` |
| [06 Browse visual information](stories/06-understand/catalog.md) | `icon`, `avatar`, `badge`, `carousel`, `chart`, `description_list`, `marker`, `plot`, `tag` | `avatar`, `geometry`, `plot` |
| [07 Dismiss a dialog](stories/07-interrupt/catalog.md) | `beyond_window`, `window_ext`, `alert`, `dialog`, `hover_card`, `notification`, `popover`, `progress`, `sheet`, `shimmer`, `skeleton`, `spinner`, `tooltip` | `alert_dialog`, `beyond_window`, `dialog`, `focus_trap`, `hover_card`, `popover`, `popup`, `positioner`, `progress`, `sheet`, `toast`, `tooltip` |
| [08 Recover a message](stories/08-edit/catalog.md) | `touch_selection`, `attachment`, `bubble`, `clipboard`, `diff`, `highlighter`, `history`, `message`, `message_scroller` | `history`, `selectable_text`, `text_boundary`, `text_selection`, `touch_selection`, `undo_history` |

## Purpose

[Give people the same application outcomes on each platform](GOAL.md).
The owner approves the plan and implementation on 13 December 2026.
The owner requests a separate worktree and an independent review without tools.
Approval covers the work. Each result still needs evidence.

## Terms

- User interface (UI) means the controls and content that people use.
- GPUI is the Rust window and rendering library for desktop applications.
- Internationalization (i18n) lets applications use different languages and local conventions.
- A host presents a view and reports actions. A primitive describes one basic operation.
- A component combines primitives into a control. A named target identifies a control across updates.

## Inputs

Read the local Kit checkout at `/Volumes/MacSSD/GitSources/src.Rust/src.gpui/gpui-kit`.
Use revision `e4017e99e9bf629be9122f70dd29906b9c702b71`.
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

## Component stories

Use [one story per component](stories/04-navigate/plans/01-outcome-explorer.md#one-story-per-component).
Each component owns all its features. Composite controls reuse the public components from their child stories.
See [NumberInput](stories/components/number_input/STORY.md) for a composite example.
Keep component code and tests in `backends/foundation_ui/`. Assign one component folder per worker in the shared checkout.

## Order

The [delivery index](source-map.md) maps the original modules to the eight workflows below. Component stories own individual control behavior.
Read the story catalog before changing a control. It pairs each rule with source evidence and a validation step.
The feature files describe the user outcomes. The plans describe implementation. The handoff records actual results.

| Step | User outcome | First evidence |
| --- | --- | --- |
| 01 | [Read in my language](stories/01-read-in-my-language/STORY.md) | Change a command while the file name stays intact |
| 02 | [Change a setting](stories/02-choose/STORY.md) | Activate once and keep a disabled choice unchanged |
| 03 | [Correct a value](stories/03-enter/STORY.md) | Keep entered values during correction |
| 04 | [Return to my workspace](stories/04-navigate/STORY.md) | Restore the selected view and focus |
| 05 | [Find a row in a long list](stories/05-inspect/STORY.md) | Follow a selection across pages |
| 06 | [Browse visual information](stories/06-understand/STORY.md) | Read an alternative when content fails |
| 07 | [Dismiss a dialog](stories/07-interrupt/STORY.md) | Return focus after dismissal |
| 08 | [Recover a message](stories/08-edit/STORY.md) | Recover a draft and retry a failed attachment |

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
Review the [correction plan](stories/04-navigate/plans/01-outcome-explorer.md#correct-existing-tests-first) before changes.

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

Use the [test classification](stories/04-navigate/plans/01-outcome-explorer.md#one-scenario-per-user-outcome).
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

Run the [offline source map check](checks/source-map/check.md) to verify the story records and local source coverage.
Use the [desktop inspection check](checks/gpui-inspection/check.md) to verify the optional observer and the native fixture exports.
Use the [browser Turso check](checks/browser-turso/check.md) to verify private database queries and reopen behavior.
Write one Rust specification per outcome. Run every scenario through each host in local and server modes.
Keep technical setup in the drivers. Use role, accessible name, state, focus and action counts as observations.
Verify both themes, text direction, scaling and assistive input. Record missing host evidence explicitly.
Use isolated graphical sessions. Never take control of the owner's pointer.
See [release conditions](RELEASE.md), [progress](progress.md), [findings](learnings.md) and the [delivery handoff](handoff.md).
