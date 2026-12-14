# Browse individual components and complete stories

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
