# Build one Foundation component at a time

The owner approves the component plans and implementation on 15 December 2026.
Preserve [Story 01](../stories/01-read-in-my-language/STORY.md). Replace the other stories with [numbered component stories](../WORKBENCH.md#order).
The [assignment plan](../tasks/01-component-stories/task.md) divides complete components among five workers in one worktree.
Use the [source map](../source-map.md) to trace Base, Component, showcase and gallery entries.

## Visual acceptance

Use the [Kit images](../design/explorer-review/reference/) as the only visual standard.
Start with the visual reference check in the component story. Verify the files before comparing the rendered control.
Keep the same example, state, theme and scale for the comparison. Report unavailable views separately.
Review the visible parts, sizes, spacing, colors, text, focus and disabled states where the source shows them.
Record the Kit filename and the observed differences. A Foundation screenshot cannot define the expected result.
Use the [full reference check](../checks/visual-reference/check.md) before accepting the visual record.

## Check the specification golden set

The owner approves the visual verification changes on 19 December 2026.

The golden set contains the expected actions, visible results and reference artwork for each component.
Use the [source assignments](../source-map.md) to distinguish 84 gallery pages from 34 shared examples.
Use the [approved feature lock](../spec-lock.json) to identify changes since approval.
The owner requests completion without another approval step on 19 December 2026.
Use the earlier [feature lock](https://github.com/ewe-studios/ewe_platform/blob/06dc95a0f3d112dab0e826914fb9d334de40cb9f/.workbenches/foundation_ui_platforms/spec-lock.json) for comparison.
Keep the approved application outcomes when a Kit example uses a different action or result.

The diagram shows which evidence each review needs.

```mermaid
flowchart TD
    Story[Component story] --> Features[Base, styled component and gallery]
    Features --> Lock[Compare with approved features]
    Features --> Example[Check each action and visible result]
    Example --> Live[Repeat the interaction in Kit]
    Example --> Art[Check the assigned images and icons]
    Lock --> Review[Owner review]
    Live --> Review
    Art --> Review
```

### Reference assets

- Keep all 138 [light](../design/explorer-review/reference/light/) and [dark](../design/explorer-review/reference/dark/) captures in their current assignments.
- Check the 41 [state captures](../design/explorer-review/reference/states/) separately. Each capture needs its own dimensions, checksum and story links.
- Check the [light picker](../stories/98-welcome/features/images/palette.jpg), [dark preview](../stories/98-welcome/features/images/palette-dark.jpg) and [restored theme](../stories/98-welcome/features/images/theme-restored.jpg) in Welcome and DataTable.
- Keep the four detail images in Button, Icon, Accordion and Breadcrumb separate from the required gallery captions.
- Check the 87 [Kit icons](../design/kit-icons/README.md) against the source revision. A checksum identifies the exact file contents.
- For example, compare the [vertical Carousel](../design/explorer-review/reference/states/kit-carousel-vertical.png) with the [initial page](../design/explorer-review/reference/light/12-carousel.jpg).
- Use the [Editor completion window](../design/explorer-review/reference/states/kit-editor-completions.png) only for the completion example.

### Where to find an example

Read the [Settings story](../stories/26-settings/STORY.md) for the user outcome.
Compare the [styled control](../stories/26-settings/features/02-styled-component.md) with the original Kit images.
Read the [gallery scenarios](../stories/26-settings/features/03-story.md#scenarios) for the expected results.
Use the [check](../stories/26-settings/checks/04-acceptance/check.md) for the steps to collect evidence.

Keep each rule and its examples in the same numbered feature document.
Show the assigned Kit views beside the story outcome and the visual requirements.
Identify shared pages. State when no capture shows the requested state.
Use the base preview only to identify the component. Check its behavior without a renderer.

### Acceptance

1. Check each component story, its three features, plans, source notes and assigned images.
2. Compile each gallery example. Record the number of cases after the compiler expands each example table.
3. Keep the shared examples with their parent pages. Identify the section that shows each shared component.
4. Reject missing, changed, duplicate or incorrectly assigned assets. Reject links outside the approved Kit sources.
5. Test these failures with temporary copies. Keep the original files unchanged.
6. Record each live action, initial state, result and supporting capture. Mark each unobserved action as open.
7. Compare each changed requirement with the earlier lock. Record the differences and link the applicable examples.
8. Compile the additional application and gallery cases. Check their setup, actions, observations and unique names.
9. Commit the feature documents and cases before creating the lock. Include the asset inventories that identify the reference images.
10. Verify every lock entry against its Git object, working file and commit history. Repeat this check after publication.

### Headless verification

Run the document checks without a desktop. Use the pinned Kit source when checking component assignments.
For Kit interactions, use the test platform and a renderer that draws into memory.
Use the same compiler for Kit and its graphics dependencies. Enable test support in the build.
Compare the visible cards before and after each key. Check focus and pointer targets separately.
For example, [Vertical Carousel](../stories/101-carousel/checks/04-acceptance/visuals.md#vertical-archive-geometry) shows two cards. The story clips both arrow buttons.
Use a native window only for checks that require actual operating system input or focus.
Keep the [Date Picker application](../stories/38-date-picker/features/01-base.md#scenarios) separate from the [Kit gallery](../stories/38-date-picker/features/03-story.md#scenarios).

The owner starts implementation after the golden set review. A passing document check cannot establish live behavior.

### First implementation checks

Restore catalog route checks and the Button icon tests in the assigned worktree.
Check the [gallery routes](../stories/98-welcome/features/03-story.md#scenarios) and [Button examples](../stories/02-button/features/03-story.md#scenarios) against the locked outcomes.
Compare the [Button icons](../design/explorer-review/reference/light/10-button-page2.jpg) with the [expected measurements](../stories/02-button/checks/04-acceptance/visuals.md).
Keep desktop state outside suspended test futures. Preserve each artwork and action assertion.
Review failures independently before changing the component. Keep unrelated local edits separate.

## Component structure

Each numbered story owns three feature files. Each feature has a matching plan.
Keep the source evidence in the story research folder. Each story owns its checks.

| Feature | Scope | Evidence |
| --- | --- | --- |
| 01 Base | Headless state and behavior | Initial state, action, result and rejection where applicable |
| 02 Styled component | Theme, layout and public parts | Appearance and behavior of the same control across applicable surfaces |
| 03 Story | Demonstration in the application | Observable acceptance results from the examples |

The diagram shows how the component and its examples share one owner.

```mermaid
flowchart LR
  S[Component story] --> B[Base behavior]
  S --> C[Styled component]
  S --> G[Gallery example]
  B --> C --> G
  G --> D[Shared acceptance scenarios]
```

Use `backends/foundation_ui/src/components/<component>/mod.rs` and a matching folder under each applicable test category.
One worker owns these files. One editor handles shared registrations and files that contain several controls.
Composite controls reuse public children. NumberInput uses TextInput for editing and Button for each step.
The [NumberInput story](../stories/31-number-input/STORY.md) owns numeric limits and step behavior.
Keep shared infrastructure in the Foundation library. The Explorer uses the public controls.
See the [design evidence](../design/component-explorer.md) and [reference review](../design/explorer-review/README.md).
Gallery registration proves source coverage only. It cannot prove that a host runs an example correctly.

## Correct existing tests first

The owner approves this order on 15 December 2026.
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

## One scenario per user outcome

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
Keep the [reference images](../design/component-explorer.md#test-correction-references) with the shared outcomes. Do not copy them into driver folders.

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

### Correction and verification

1. Map every existing test to its target, agreed example, expected outcome, host and delivery mode.
2. Inventory `acceptance`, `integration`, `desktop_acceptance`, `desktop_headless`, `controls_spec` and the Apple mobile test target.
   Include Foundation component tests, shared tests and existing host checks. Identify duplicate assertions across these sources.
3. Keep each old check until its replacement proves the same outcome. Record every retained, moved or replaced case.
4. Use the [workbench steps](../WORKBENCH.md#existing-and-new-acceptance-tests). Compare the Hello and Greeting examples.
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

Use the [approved desktop prototype](../design/gallery/desktop-review-proposal.html) for the Explorer layout.
Use the Kit references for the controls inside the examples.

![Foundation header, category sidebar and interactive cards](../design/gallery/desktop-review-proposal.png)

### Responsive desktop navigation

[Issue 2662](https://github.com/ewe-studios/ewe_platform/issues/2662) tracks the hidden sidebar.
Use the prototype layout at 1,320 points. Keep the sidebar visible above 840 points.
At 840 points or less, open the sidebar from the header menu. Close it after a selection or dismissal.
Preserve the search query and the current section. Keep the page usable when the sidebar closes.
Test both sides of the width change. Check Local and Server delivery separately.
Keep visual comparisons separate from behavior checks.
Keep the visual review separate from the test correction results.

## Historical design evidence

The [earlier Explorer design](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/04-navigate/plans/01-outcome-explorer.md) preserves earlier layouts and screenshots.

## Terms

- User interface (UI) means the controls that a person sees and operates.
- GPUI is the Rust desktop rendering library.
- WebAssembly (Wasm) runs compiled Rust in a browser.
- A case defines an initial state, an interaction and an observable outcome.
- A named action identifies a request to change application state.

## Structure

Create the unpublished workspace package `component_explorer` at `backends/foundation_ui/examples/component_explorer/`.
Keep the existing desktop example separate. Use one application on desktop, mobile and web.
Only the example imports the public components and the application host together.
Keep application hosting and test drivers out of the component library.

The application and tests exercise the same public controls.

```mermaid
flowchart TD
  A[Person or acceptance driver] --> B[Catalog and case screen]
  B --> C[Public foundation_ui component]
  C --> D[Named view and action]
  D --> E[Desktop or mobile host]
  D --> F[Browser host]
  E --> G[Committed application state]
  F --> G
  G --> B
```

1. Register each working case with a stable name, group, label, initial state and view.
2. Let a person select a case. Let a test open the same case by name.
3. Reuse the Choose switch state and named action. Use the public switch and its `accessibility_label`.
4. Show the accepted action count and committed value. Provide a reset action scoped to the current case.
5. Use the existing native mobile starter, desktop host and shared browser preparation. Keep platform entry points small.
6. Keep signal handles and browser receivers outside public controls. Use Rust for case logic and acceptance tests.
7. Place shared driver operations in the existing testing libraries. Keep expected outcomes in the example.
8. Add a case and behavior checks with each control. Link the case and host evidence from the catalog.
9. Exercise base behavior through its consuming control. Add direct tests for transitions, identity and invalid inputs.
10. Prioritize Gallery buttons, menus, thumbnail scrolling, image alternatives and notifications after the switch.
11. Keep Gallery acceptance separate. Reuse the public components there and check the complete image workflow.

## First cases

```gherkin
Scenario: Change one preference
  Given Product updates is off and Locked preference is on
  When I activate Product updates
  Then Product updates is on
  And the application accepts exactly one change
  And Locked preference stays on
  And the updated control keeps its accessible name and focus

Scenario: Try a locked preference
  Given Locked preference is on and disabled
  When I attempt to activate Locked preference
  Then the value stays on
  And the application accepts no changes

Scenario: Return to the initial state
  Given I change Product updates
  When I reset the example
  Then both switches show their initial state
  And the accepted change count is zero
```

## Verification

- Launch the language cases first. Record each language change and named update in the [story evidence](../stories/01-read-in-my-language/evidence.md).
- When Story 02 resumes, capture the initial, changed, locked and reset states on the iOS simulator.
- Exercise pointer, keyboard, touch and accessibility activation where the host supports them.
- Verify the visible control, accessible role, name, state, focus and action counts before and after a named update.
- Repeat with local and server delivery. Test full views, language changes, light and dark themes, and reduced motion.
- Report results separately for browser, macOS, Linux X11, Linux Wayland, Windows, iOS and Android.
- Use headless browser automation by default. Keep visible mode configurable. Leave the physical pointer alone.
- Measure first usable render, input to visible change, processor time and memory over repeated changes.
- Record unavailable hosts and missing checks. Do not count builds, event tests or browser checks as native interaction.
- Keep a launch guide and per-case test commands with the example. Verify the parent package excludes the example.
