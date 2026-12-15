# Browse individual components and complete stories

## Correct existing tests first

**Status** — The owner sets the order. The revised plan awaits approval.
This section replaces the earlier order for test and component changes.
A scenario describes one result a person can observe.
A driver operates the application and returns observations. A fixture owns the driver and its test data.
A headless test runs without a visible window.

The diagram shows the order for corrections and implementation.

```mermaid
flowchart LR
  A[Map every existing test] --> B[Correct test evidence]
  B --> C[Check failures and coverage]
  C --> D{Independent review}
  D -->|Test gap| B
  D -->|Tests prove the agreed outcomes| E[Implement missing component behavior]
  E --> F[Repeat the same checks]
```

### One story per component

The owner assigns all components to `backends/foundation_ui/`.
Each public component has one story with its own features, examples, plans and evidence.
A composite component uses other components through their public interfaces.
A workflow story links the components that a person uses together. It describes only the additional outcome.
Keep the eight existing user stories as workflow records. Preserve their examples and links during the transition.
The 84 demonstrations help locate examples. Do not use that count to determine the number of components.

The diagram shows how NumberInput reuses two controls.

```mermaid
flowchart TD
  N[NumberInput] -->|Edits the value| T[TextInput]
  N -->|Increases or decreases the value| B[Button]
  W[Correct a value] -->|Uses| N
```

See the [NumberInput story](../../components/number_input/STORY.md) and its [reference](../../../design/explorer-review/reference/light/49-numberinput.jpg).
The story owns step sizes, limits and recovery. It links to the controls that supply editing and activation.
The Explorer demonstrates the public components. It must not implement a replacement control.

| Owner | Location |
| --- | --- |
| Component story | `.workbenches/foundation_ui_platforms/stories/components/<component>/STORY.md` |
| Features and plans | Sibling `features/` and `plans/` folders inside the component story |
| Component code | `backends/foundation_ui/src/components/<component>/mod.rs` and its child modules |
| Component acceptance | `backends/foundation_ui/tests/acceptance/<component>/mod.rs` and shared scenarios for its features |
| Isolated rules | `backends/foundation_ui/tests/units/<component>/mod.rs` |
| Boundary checks | `backends/foundation_ui/tests/integration/<component>/mod.rs` |
| Shared host support | `backends/foundation_ui/tests/infra/` |

Assign one component folder and its test folders to one worker in the same worktree.
Give one worker exclusive ownership of shared module lists, target registrations and files that currently contain multiple controls.
Extract each existing control once. Preserve public imports. Never keep both `<component>.rs` and `<component>/mod.rs` for one module.
Review child contracts before assigning dependent implementation. Independent components can proceed together.
Map existing tests before changing components. Preserve the test-first order below.
Keep one source for component scenarios. Explorer workflows reuse public controls and check only the combined result.

### One scenario per user outcome

Classify each assertion by what it proves. Split mixed tests before moving them.
A test target tells the build tool what to run. It does not define the test category.
The six existing entry points below describe the inventory. They do not require six acceptance suites.

| Category | Location in the owning crate | Example |
| --- | --- | --- |
| Acceptance | `tests/acceptance/` | A disabled button rejects activation. The displayed count stays at zero. |
| Integration | `tests/integration/` | The desktop renderer maps disabled state to the correct painted background at each scale. |
| Unit | `tests/units/` | The decimal formatter converts `-2345.00` to `-2,345.00` and rejects invalid input. |

Keep shared test support in `tests/infra/`. A fixture creates one driver and owns its lifetime.
A driver translates a user action into host input. It returns observations without deciding the expected result.
The domain language defines the steps, test values and expectations once.

The same specification uses each applicable driver.

```mermaid
flowchart TD
  S[Shared scenario] --> L[Shared steps and expectations]
  L --> P[Typed actions and observations]
  P --> H[Headless desktop driver]
  P --> D[Native desktop driver]
  P --> A[Android driver]
  P --> I[Apple mobile driver]
  P --> W[Browser driver]
```

Use one scenario definition, one set of steps and one protocol per behavior across hosts.
Put only host registration, input, observation and setup in host files.
Use a pointer click or a touch gesture for the same activation when the input method does not change the outcome.
Keep keyboard access and hover as explicit scenarios where the input method matters.
Record missing capabilities. Never count a simulated result as a native device result.
Select Local or signed Server delivery in the fixture. Keep delivery and host choices outside the scenario.
Keep the [reference images](../../../design/component-explorer.md#test-correction-references) with the shared outcomes. Do not copy them into driver folders.

### Split the current checks

| Existing check | Shared acceptance evidence | Separate evidence |
| --- | --- | --- |
| Button in `desktop_review_details.rs` | Disabled actions leave the count unchanged. Save enables Finish. | Desktop integration checks scaled paint bounds and background mapping. |
| Share in `owned_outcomes.rs` | The dialog shows the file size. Cancel closes it. Focus returns to the opener. | Each driver reads the actual dialog and focus. |
| Switch in `integration/settings.rs` | One change updates the displayed state once. A locked switch rejects input. | Integration checks duplicate request handling, node identity and action registration. |
| Input in `integration/panels/input.rs` | A person sees the agreed formatted value. | Unit tests check formatting rules. Integration tests recover the format from rendered field properties. |

Keep a visible requirement in acceptance even when a driver needs measurements to verify it.
For example, check that Next remains visible and usable. Keep the renderer calculation separate.
Review each existing assertion against the agreed examples. Do not add new behavior during migration.
Record the old assertion, category, replacement path, applicable hosts and evidence before retiring a duplicate.
Keep host entry points only where the platform needs them. Do not copy scenario bodies into those entry points.
Use the standard test runner. Run each applicable scenario independently for each driver and delivery mode.

### Ten assignments

Use the existing shared checkout. Run up to three workers together. Give each shared file one editor.
Use the [reference sheet](../../../design/component-explorer.md#test-correction-references) and the [coverage list](../../../checks/explorer-coverage/README.md).
The seven control workers own their respective Foundation component stories and test folders. Map the current Explorer checks to these owners.
The final three workers cover all remaining Explorer tests and shared files.

| Worker | Scope and required evidence |
| --- | --- |
| 1. Select | Read every visible result. Check the actual selection, title, summary, disabled state and rejected changes. |
| 2. Alert | Establish the initial state. Check zero dismissals before the first action. Compare restored spacing with the original. |
| 3. Tag | Read the full ordered list. Check shapes and styles independently of element names. |
| 4. Keyboard hints | Check labels, grouping, order and distinct placement. Keep literal labels separate from key combinations. |
| 5. Pagination | Check the selected page, boundaries, disabled actions and count for each activation. |
| 6. Rating | Check the selected value, accessible state and count. Keep visual fill evidence separate. |
| 7. Tooltip | Cover hover, focus, timing and dismissal from the agreed examples. Button replacement alone cannot prove a tooltip. |
| 8. Earlier acceptance tests | Map every remaining acceptance case, including desktop, browser, Android and Apple mobile tests. Replace custom scenario dispatch with standard registration. |
| 9. Headless and integration tests | Split mixed tests by assertion. Move isolated rules to unit tests and boundary checks to integration tests. Route user outcomes to their shared owners. |
| 10. Shared test support | Own fixtures, drivers, test entry points, build settings and job registration. Run one case per isolated display at a time. |

### Correction and verification

1. Map every existing test to its target, agreed example, expected outcome, host and delivery mode.
2. Inventory `acceptance`, `integration`, `desktop_acceptance`, `desktop_headless`, `controls_spec` and the Apple mobile test target.
   Include Foundation component tests, shared tests and existing host checks. Identify duplicate assertions across these sources.
3. Keep each old check until its replacement proves the same outcome. Record every retained, moved or replaced case.
4. Use the [workbench steps](../../../WORKBENCH.md#existing-and-new-acceptance-tests). Compare the Hello and Greeting examples.
5. Check the starting state in Given. Perform the action once in When. Check each retained observation separately in Then.
6. Keep expected values in the domain language. Let the driver return typed observations without predicting the result.
7. Use fresh data for each case. Keep host setup outside scenarios. Never repeat an action during polling.
8. Check each corrected test against a controlled wrong result. Confirm that the check fails for the intended reason.
9. Run Local and signed Server cases separately. Compare discovery with the inventory. Report missing hosts and unsupported observations.
10. Use Dark Tower for Linux and Windows. Use the Mac for Apple tests. Record platform, command, counts, failures and evidence.
11. Review [job coverage](https://github.com/ewe-studios/ewe_platform/issues/2493), [Select](https://github.com/ewe-studios/ewe_platform/issues/2494) and [Alert and Tag](https://github.com/ewe-studios/ewe_platform/issues/2495).
12. Require independent review of the complete inventory. Separate setup failures, test defects and genuine product failures.
13. Keep component work on hold while any test correction remains open. Preserve agreed behavior and report disputed examples.
14. Freeze the reviewed specifications. Implement each missing behavior against its failing example. Repeat the checks without weakening expectations.

Use the existing desktop design. Keep visual comparisons separate from behavior checks.
Earlier layout approval does not approve this test revision.

## Desktop layout proposal for 15 December 2026

The owner puts desktop component behavior first. Defer layout, web, mobile and theme work until the desktop components pass acceptance.

The owner approves this revision for desktop and web on 15 December 2026.

Compare the [interactive proposal](../../../design/gallery/desktop-review-proposal.html) with the saved Switch examples in [light](../../../design/explorer-review/reference/light/73-switch.jpg) and [dark](../../../design/explorer-review/reference/dark/73-switch.jpg) themes.
The [desktop preview](../../../design/gallery/desktop-review-proposal.png) shows the proposed gallery at 1320 by 1000 pixels.
The proposal uses nine component samples and three story cases. It does not replace the application.

1. Keep Components and Stories visible. Give each section its own search and scroll position.
2. Group 84 component names by category. Let people open an example directly from the sidebar.
3. Keep rounded preview cards. Give the title and arrow one target. Keep preview controls independent.
4. Place the name, purpose and example controls above each detail. Give each variant a heading and a separate preview.
5. Group 28 cases by the eight user outcomes. Show each task, expected result and current state.
6. Use one main scroll area. Scroll the sidebar separately. Collapse the sidebar when the page becomes narrow.
7. Preserve the selection, draft, search, scroll position and keyboard focus on return.

Before implementation, write acceptance tests for both sections and both delivery modes.
Check keyboard and pointer navigation at widths of 640 and 1320 pixels.
Check that long labels wrap and large controls stay inside their previews.
Check both themes and both reading directions. Keep the same public controls on desktop and web.

### Component behavior and themes

First complete the approved layout and interactions. Keep new Explorer styles in the application theme.
Do not add Explorer colors or fonts to shared controls.
After that, check each public control without a visual theme.
A headless control provides state, actions, keyboard behavior and accessibility without a specific visual style.
Move existing fixed styles out of the control logic. Keep default styles available as a separate theme.
Let an application select a theme and override individual styles without changing control code.
Document a small example that changes the style of one control.
Run the same behavior tests without a theme, with the default theme and with a custom theme.
Check focus, disabled states, selection, error messages and readable labels in both visual themes.

## Previous approved design

The owner approves this plan, the revised layouts and implementation on 14 December 2026.
The [interactive gallery revision](01-outcome-gallery.md) receives approval on 14 December 2026. The original approval covers the two sections and their demonstrations.
It extends the [Explorer plan](../../../plans/component-explorer.md) and uses the [navigation feature](../features/01-outcome.md).
Review the [screen layouts](../../../design/component-explorer.md#two-catalog-sections) and [complete panel list](../../../source-map.md#explorer-reference-update).

## Terms

- A panel is one named demonstration that a person can open directly.
- A case is one workflow with an observable outcome.
- Local mode runs actions on the device. Server mode sends actions to the host.
- A host runs the application on a browser, desktop or mobile device.

## Design

Components offers 84 panels. Stories keeps all 28 cases in eight groups.
Each section keeps its own search text, selected item, scroll position and last focused control.
The same public Foundation control serves both paths.

```mermaid
flowchart LR
    A[Explorer] --> B[Components]
    A --> C[Stories]
    B --> D[Panel and variants]
    C --> E[Workflow case]
    D --> F[Public Foundation control]
    E --> F
    F --> G[Host interaction]
    G --> H[Named update to the active view]
```

## Build sequence after approval

1. Keep the existing language and switch verification order in the shared plan.
2. Add separate section selectors in the Explorer catalog. Preserve existing case names and direct links.
3. Give each panel a stable name, translated title, group, related story, initial state and supported hosts.
4. Use the panel names in the source map as reference keys. Keep translated labels separate.
5. Implement Checkbox and its related Settings workflow first to verify independent state and navigation.
6. Implement remaining panels by group. Use each linked catalog row for its behavior and validation.
7. For Reveal Tab Focus, use a scrollable form with 14 fields. Exercise Tab and Shift+Tab in both directions.
8. Add missing behavior to the public library or host adapter before exposing the panel. Avoid example-only controls.
9. Update the launch guide and preserve the shared acceptance driver for direct entry and user navigation.

For each panel, list applicable sizes, styles, content variants, states, inputs and expected results before coding.
Show the actual sample, current value, last action and reset control where applicable.
For static content, check appearance and accessible reading order. Explain any inapplicable input or state.
For unsupported host operations, explain the limit and record the gap. Never count an unavailable operation as a pass.

## Acceptance examples

```gherkin
Feature: Browse controls and workflows independently

  Scenario: Return to a component after a workflow
    Given I search for "check" in Components and open Checkbox
    And I select Notes and leave Photos clear
    When I open the related setting story and turn on Product updates
    And I return to Checkbox
    Then All files shows and announces a mixed state
    And Notes stays selected and Photos stays clear
    And Back restores the search and focus on Checkbox

  Scenario: Apply a mixed selection
    Given only Notes is selected
    When I activate All files
    Then both files show as selected
    And All files exposes its checked state
    And the control accepts exactly one activation

  Scenario: Keep keyboard focus visible
    Given the 14 fields extend beyond the visible area
    When I press Tab through the fields and Shift+Tab back
    Then each focused field stays in view after each step
    And focus follows the field order in each direction

  Scenario: Preserve existing workflow links
    Given I open an existing case by its original name
    Then Stories opens that case with its original initial state
    And the original acceptance checks still pass
```

## Evidence and completion

Compare the set of registered panel keys with the 84 names in the source map. Reject duplicates, missing names and extra names.
Check all 28 workflow cases independently. A panel does not replace a case.
Record results for each panel, variant, host and delivery mode with the revision and capture path.
Run on browser, Apple desktop, Linux with X11 and Wayland, Windows, Android and Apple mobile hosts.
Check each supported pointer, touch, keyboard and screen reader action with the real control.
Verify the accessible name, role, value, focus, change count and announcements as applicable.
Check large text, light and dark appearance, both reading directions, and state after reset and return.
Use the [capture checklist](../../../design/component-explorer.md#capture-checklist) and the [release rules](../../../RELEASE.md).
Report failed, blocked and unsupported results separately. Publish coverage counts only from verified results.

## Desktop acceptance tests first

The owner sets this order on 15 December 2026. It replaces the earlier delivery order.
The approved designs and the [84 reference entries](../../../source-map.md#explorer-reference-update) stay in scope.
An acceptance test checks the result that a person expects from a public control.
A headless test runs without a visible application window.

### Phase 1. Test and implement each desktop control

1. Read the reference demonstration and its catalog row. List the applicable variants, states, inputs and expected results.
2. Write one shared acceptance scenario. Run it through the headless driver using public controls and named actions.
3. Run the test before implementation. Verify that the missing behavior causes the failure.
4. For existing behavior, confirm that the test detects an incorrect result. Keep working code intact.
5. Implement the public control and any required desktop support. Run the acceptance test and related regression tests.
6. Record the command, initial result, final result, platform, test path and remaining gaps for each reference entry.
7. Review and deliver each verified change. Repeat for the next entry.

Check observable state, action count, disabled behavior, focus, keyboard input and accessibility data where applicable.
Check content order and accessible descriptions for static content. A markup check alone cannot prove interaction.
Test local and server actions where applicable. Record missing desktop support as a gap.
Use the same checks on macOS, Linux and Windows. Keep separate results for each platform.
Keep visual checks, screenshots, Explorer launches, new stories and mobile work on hold during this phase.

### Example

```gherkin
Feature: Choose an available delivery option
  Scenario: A locked option preserves the selection
    Given I select Express
    And Pickup is unavailable
    When I try to select Pickup
    Then Express remains the only selected option
    And the group reports no additional change
```

### Phase 2. Write the stories

Start after all reference entries pass the applicable desktop acceptance tests.
Build the individual demonstrations from the tested controls. Complete the 28 cases in eight groups.
Preserve the existing names, direct links and initial states. Test search, filters, navigation and return behavior.

### Phase 3. Review and stabilize the desktop Explorer

Use one review window. Compare every panel and story with the approved designs and reference behavior.
Check visual states, text sizes, themes, layout direction and scroll boundaries. Verify interactions on each desktop platform.
Add a regression test for each defect where possible. Fix each defect and repeat the affected checks.

### Phase 4. Improve and adapt

Review improvements after desktop stabilization. Use Material Design for Android and the Apple Human Interface Guidelines for iOS.
Keep the same user outcomes. Adapt layout, navigation and input to each platform.

### Phase 2 task brief

Use the [approved cards](../../../design/component-explorer.md) for both sections.
Keep the [84 component keys](../../../source-map.md#explorer-reference-update) separate from the 28 case routes.
An active panel is a registered demonstration with a working preview, a detail view and a verified outcome.

| Group | Component keys | Case routes | Responsibility |
| --- | ---: | ---: | --- |
| Settings and Forms | 29 | 6 | Panel registry, search and category selection |
| Language, Navigation and Visual information | 27 | 13 | Desktop host, preview targets, return navigation and bundled assets |
| Collections, Dialogs and Messages | 28 | 9 | Story cards, case routing and sample file dialog |

1. Compare the active registry to the reference keys. Fail on a missing, duplicate or extra key.
2. Use separate public control state for each demonstration. Preserve the six existing panel links.
3. Give each family a registration function and typed state. Keep one central lookup for filters and detail routes.
4. Give preview targets unique names. Update all related names when the preview uses a prefix.
5. Use the same state for a preview and its detail view. Keep each workflow draft independent.
6. Open each detail through its card. Exercise the catalog outcome, reset the state and return to the same card.
7. Repeat the checks for each case route. Check the search text, selected group, focus and scroll position on return.
8. Verify local and server actions with the simulated desktop host before opening the review window.

Keep demonstration data local. Use the [approved sharing plan](../../07-interrupt/plans/01-outcome-share.md). Send no files or invitations.
The separate manual gallery on port 54682 stays offline.

### Desktop coverage task brief for issue 2435

Keep the [gallery design](../../../design/component-explorer.md) and the [form outcomes](../../03-enter/features/01-outcome.md).
Use the [coverage checklist](../../../checks/explorer-coverage/README.md) to track each reference example.
Keep the 28 application cases separate from the component demonstrations.
An action in one panel does not verify all examples in that panel.

Start with [Calendar](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/calendar_story.rs#L40-L86).
Keep the existing two-month example and the separate date picker range test.
Use the same public control and the same day, month and focus styles for each example.
Compare the Calendar detail with the [approved wide and narrow gallery layouts](../../../design/component-explorer.md#two-catalog-sections).
The baseline shows the existing two-month Calendar detail at each window size. Local baseline captures follow.

- 1320 × 1000 pixels. [Prior Calendar capture](../../../design/explorer-review/baseline/Calendar-1320x1000-dark.png)
- 640 × 760 pixels. [Prior Calendar capture](../../../design/explorer-review/baseline/Calendar-640x760-dark.png)

| Example | Acceptance check |
| --- | --- |
| Single month | Show one month. Select a day with the keyboard and pointer. Check the selected date and focus. |
| Multiple months | Show three consecutive months in one row. Scroll a narrow view horizontally. Select a date in the last month. |
| Disabled dates | Disable the reference weekdays each week. Reject activation on two different weeks. Accept a nearby available date. |

1. Write failing desktop acceptance tests for these outcomes in both delivery modes.
2. Keep each selection independent. Use named targets and expose the selected and disabled states to assistive technology.
3. Reset each example. Retain the search, scroll position and focus on return to the gallery.
4. Record the tests and the remaining gaps before changing any checklist status.
5. Keep visual review separate from the automated behavior checks.

### Desktop component details

The owner approves this layout on 15 December 2026. Start with Calendar.
Keep the rounded gallery cards and both catalog tabs. Keep the eight workflow groups.
Use the reference application only for comparison. Use Foundation controls for all examples.

The native GPUI Kit Story application shows these examples at revision `18cbaf6b`.
The local captures show the navigation and the example layouts. Open the [desktop capture review](../../../design/explorer-review/README.md) for current comparisons.

- [Calendar sections](../../../design/explorer-review/baseline/reference/02-calendar.jpg)
- [Button groups](../../../design/explorer-review/baseline/reference/03-button.jpg)
- [Button groups after scrolling](../../../design/explorer-review/baseline/reference/04-button-scrolled.jpg)
- [Chart grid](../../../design/explorer-review/baseline/reference/06-chart.jpg)

1. Keep a searchable component list on the left when space permits. Mark the current component.
2. Keep the title and short description visible when the examples scroll.
3. Keep navigation accessible in narrow windows. Preserve the gallery search, focus and scroll position on return.
4. Show each example with a heading, a short explanation and a thin border. Center compact controls.
5. Show Single month, Multiple months and Disabled dates in order. Keep the two-month travel example below them.
6. Use plain centered dates with clear focus, selection and disabled states. Aim for 32-point spacing and 248-point months.
7. Scroll only the three-month row horizontally. Keep the page scroll vertical.
8. Keep selections and reset actions separate. Keep the date picker range test.
9. Test geometry, keyboard access, scrolling and pointer actions in both modes without opening a Foundation window.
10. Open only the reference application for visual checks. Keep pixel comparison separate from measured behavior.

Check the wide and narrow sizes above. Verify that the last example remains reachable.
Track month and year navigation separately under [issue 2435](https://github.com/ewe-studios/ewe_platform/issues/2435).

### Desktop review corrections

Use the [approved detail layout and comparison images](../../../design/explorer-review/README.md).
Keep the [eight outcomes](../../../WORKBENCH.md) and the existing application behavior.
Use the [wide](../../../design/explorer-review/foundation/1320x1000-light/) and [narrow](../../../design/explorer-review/foundation/640x760-light/) captures as baselines.

| Issue | Baseline | Required result |
| --- | --- | --- |
| 2444 and 2449 | Calendar and Input | Keep horizontal wheel input separate. Show the selected sidebar row. |
| 2445 | Rating, Pagination and GridLayout | Keep the final label and action inside the panel. Keep each control reachable. |
| 2446 | EditorDiff | Separate the original and modified text. Identify each side. |
| 2447 | Quantity correction | Use the accepted quantity range in the preview and detail. Keep the other values during correction. |
| 2450 | Button | Distinguish disabled controls. Reject activation until the action becomes available. |
| 2451 | All 28 workflows | Use the same return label for the same destination. Restore the correct gallery. |
| 2452 | Badge | Keep the pin clear of the text. Keep the pin visible in each theme. |

1. Reproduce each open defect through the desktop test host.
2. Check both Local and signed Server actions. Include keyboard, pointer and accessible states where applicable.
3. Check the changed layouts at both widths and in both themes without opening a Foundation window.
4. Record the tests and captures with the corresponding issues. Keep unrelated variant gaps open.

### Continue the reference examples after the desktop corrections

Use the [Calendar checklist](../../../checks/explorer-coverage/03-forms.md#calendar) and [Button checklist](../../../checks/explorer-coverage/02-settings.md#button).
Keep the [Calendar layout](../../../design/explorer-review/baseline/reference/02-calendar.jpg).
Follow the Button examples [at the top](../../../design/explorer-review/baseline/reference/03-button.jpg) and [after scrolling](../../../design/explorer-review/baseline/reference/04-button-scrolled.jpg).

1. Verify that users can browse months without losing the selected day.
2. Check month and year selection in single-month examples. Keep the three-month row together.
3. Check the travel selection after returning to the gallery. Preserve the independent date picker.
4. Verify the ten Button variants and nine outline choices. Check each action and each disabled state.
5. Follow the remaining Button section checks. Keep the existing save workflow reachable.
6. Use both delivery modes. Compare both widths and themes without opening the Foundation application on screen.
7. Record the results against the individual checklist entries. Do not count a route as a complete panel.

The [desktop correction record](../../../checks/desktop-review-corrections/progress.md) links the passing tests and captures.

### Extend desktop coverage in parallel

Use the existing [detail design](../../../design/explorer-review/README.md) and the [Chart reference](../../../design/explorer-review/baseline/reference/06-chart.jpg).
Compare each panel with its current captures below.

| Checklist | Required behavior | Current captures |
| --- | --- | --- |
| [Checkbox](../../../checks/explorer-coverage/02-settings.md#checkbox) | Check mixed selection, labels and disabled controls. | [Wide](../../../design/explorer-review/foundation/1320x1000-light/components/Checkbox.png) · [Narrow](../../../design/explorer-review/foundation/640x760-light/components/Checkbox.png) |
| [Tabs](../../../checks/explorer-coverage/04-navigation.md#tabs) | Check eight styles and examples, overflow, disabled tabs and focus. | [Wide](../../../design/explorer-review/foundation/1320x1000-light/components/Tabs.png) · [Narrow](../../../design/explorer-review/foundation/640x760-light/components/Tabs.png) |
| [Tree](../../../checks/explorer-coverage/05-collections.md#tree) | Check folder expansion, file selection, context actions and collapse. | [Wide](../../../design/explorer-review/foundation/1320x1000-light/components/Tree.png) · [Narrow](../../../design/explorer-review/foundation/640x760-light/components/Tree.png) |
| [Chart](../../../checks/explorer-coverage/06-visuals.md#chart) | Check eight groups, bar signs, radar series and summary updates. | [Wide](../../../design/explorer-review/foundation/1320x1000-light/components/Chart.png) · [Narrow](../../../design/explorer-review/foundation/640x760-light/components/Chart.png) |
| [Dialog](../../../checks/explorer-coverage/07-dialogs.md#dialog) | Check nine examples, scrolling, draft retention and focus after dismissal. | [Wide](../../../design/explorer-review/foundation/1320x1000-light/components/Dialog.png) · [Narrow](../../../design/explorer-review/foundation/640x760-light/components/Dialog.png) |

1. Write a failing acceptance test for each missing behavior before changing its implementation.
2. Use public controls. Test pointer, keyboard and accessible states in local and signed server modes.
3. Verify both widths and themes without opening a window. Record evidence for each checklist item.

### Continue the desktop checklist

Check the pinned source before writing tests. Use the same acceptance rules as the preceding panels.
Keep each uncovered reference example open until the matching checks pass.

| Checklist | Expected outcome | Current captures |
| --- | --- | --- |
| [Switch](../../../checks/explorer-coverage/02-settings.md#switch) | Verify one change per activation and no action for locked switches. | [Wide](../../../design/explorer-review/foundation/1320x1000-light/components/Switch.png) · [Narrow](../../../design/explorer-review/foundation/640x760-light/components/Switch.png) |
| [DatePicker](../../../checks/explorer-coverage/03-forms.md#datepicker) | Verify partial ranges and valid completion without changing other dates. | [Wide](../../../design/explorer-review/foundation/1320x1000-light/components/DatePicker.png) · [Narrow](../../../design/explorer-review/foundation/640x760-light/components/DatePicker.png) |
| [Sidebar](../../../checks/explorer-coverage/04-navigation.md#sidebar) | Keep nested routes and breadcrumbs after collapse and return. | [Wide](../../../design/explorer-review/foundation/1320x1000-light/components/Sidebar.png) · [Narrow](../../../design/explorer-review/foundation/640x760-light/components/Sidebar.png) |
| [DataTable](../../../checks/explorer-coverage/05-collections.md#datatable) | Retain selection by key after sorting and append each batch once. | [Wide](../../../design/explorer-review/foundation/1320x1000-light/components/DataTable.png) · [Narrow](../../../design/explorer-review/foundation/640x760-light/components/DataTable.png) |
| [Image](../../../checks/explorer-coverage/06-visuals.md#image) | Keep the description after failure and verify next and previous actions. | [Wide](../../../design/explorer-review/foundation/1320x1000-light/components/Image.png) · [Narrow](../../../design/explorer-review/foundation/640x760-light/components/Image.png) |
| [Popover](../../../checks/explorer-coverage/07-dialogs.md#popover) | Check boundary placement and return focus after dismissal. | [Wide](../../../design/explorer-review/foundation/1320x1000-light/components/Popover.png) · [Narrow](../../../design/explorer-review/foundation/640x760-light/components/Popover.png) |
| [Radio](../../../checks/explorer-coverage/02-settings.md#radio) | Preserve Express selection after disabled Pickup. Check focus return. | [Wide](../../../design/explorer-review/foundation/1320x1000-light/components/Radio.png) · [Narrow](../../../design/explorer-review/foundation/640x760-light/components/Radio.png) |
| [Badge](../../../checks/explorer-coverage/06-visuals.md#badge) | Check counts 3 and 103, capped values and the numberless dot. | [Wide](../../../design/explorer-review/foundation/1320x1000-light/components/Badge.png) · [Narrow](../../../design/explorer-review/foundation/640x760-light/components/Badge.png) |
| [Slider](../../../checks/explorer-coverage/02-settings.md#slider) | Check each value mapping, range, keyboard step and locked state. | [Wide](../../../design/explorer-review/foundation/1320x1000-light/components/Slider.png) · [Narrow](../../../design/explorer-review/foundation/640x760-light/components/Slider.png) |
| [NumberInput](../../../checks/explorer-coverage/03-forms.md#numberinput) | Check valid edits, step limits, suffixes and disabled inputs. | [Wide](../../../design/explorer-review/foundation/1320x1000-light/components/NumberInput.png) · [Narrow](../../../design/explorer-review/foundation/640x760-light/components/NumberInput.png) |
| [Toggle](../../../checks/explorer-coverage/02-settings.md#toggle) | Check exclusive Day and Week and independent Bold and Italic. | [Wide](../../../design/explorer-review/foundation/1320x1000-light/components/Toggle.png) · [Narrow](../../../design/explorer-review/foundation/640x760-light/components/Toggle.png) |
| [Stepper](../../../checks/explorer-coverage/03-forms.md#stepper) | Keep the current step when orientation changes. | [Wide](../../../design/explorer-review/foundation/1320x1000-light/components/Stepper.png) · [Narrow](../../../design/explorer-review/foundation/640x760-light/components/Stepper.png) |
| [Avatar](../../../checks/explorer-coverage/06-visuals.md#avatar) | Check image removal, initials and group overflow. | [Wide](../../../design/explorer-review/foundation/1320x1000-light/components/Avatar.png) · [Narrow](../../../design/explorer-review/foundation/640x760-light/components/Avatar.png) |
| [Progress](../../../checks/explorer-coverage/07-dialogs.md#progress) | Check linear and radial progress and cancellation. | [Wide](../../../design/explorer-review/foundation/1320x1000-light/components/Progress.png) · [Narrow](../../../design/explorer-review/foundation/640x760-light/components/Progress.png) |
| [Select](../../../checks/explorer-coverage/02-settings.md#select) | Filter fruit, show the confirmed choice and keep locked choices closed. | [Wide](../../../design/explorer-review/foundation/1320x1000-light/components/Select.png) · [Narrow](../../../design/explorer-review/foundation/640x760-light/components/Select.png) |
| [Rating](../../../checks/explorer-coverage/03-forms.md#rating) | Show the new rating and preserve a locked rating. | [Wide](../../../design/explorer-review/foundation/1320x1000-light/components/Rating.png) · [Narrow](../../../design/explorer-review/foundation/640x760-light/components/Rating.png) |
| [Pagination](../../../checks/explorer-coverage/05-collections.md#pagination) | Change pages once and keep page four on a disabled action. | [Wide](../../../design/explorer-review/foundation/1320x1000-light/components/Pagination.png) · [Narrow](../../../design/explorer-review/foundation/640x760-light/components/Pagination.png) |
| [Tag](../../../checks/explorer-coverage/06-visuals.md#tag) | Expose the same Danger text in filled and outline tags. | [Wide](../../../design/explorer-review/foundation/1320x1000-light/components/Tag.png) · [Narrow](../../../design/explorer-review/foundation/640x760-light/components/Tag.png) |
| [Alert](../../../checks/explorer-coverage/07-dialogs.md#alert) | Dismiss a banner once. | [Wide](../../../design/explorer-review/foundation/1320x1000-light/components/Alert.png) · [Narrow](../../../design/explorer-review/foundation/640x760-light/components/Alert.png) |
| [Tooltip](../../../checks/explorer-coverage/07-dialogs.md#tooltip) | Close the tip when its trigger disappears and retain keyboard access. | [Wide](../../../design/explorer-review/foundation/1320x1000-light/components/Tooltip.png) · [Narrow](../../../design/explorer-review/foundation/640x760-light/components/Tooltip.png) |
| [Kbd](../../../checks/explorer-coverage/02-settings.md#kbd) | Distinguish plus, minus and Escape shortcuts. | [Wide](../../../design/explorer-review/foundation/1320x1000-light/components/Kbd.png) · [Narrow](../../../design/explorer-review/foundation/640x760-light/components/Kbd.png) |
