# Try a component before opening its full example

The owner requests rounded cards with previews, names and short descriptions. The owner confirms both preview interaction and full demonstrations.
The owner approves implementation on 14 December 2026 with “yes proposed is better, use it”. It extends the [Explorer plan](01-outcome-explorer.md) and the [navigation feature](../features/01-outcome.md).
Compare the [current capture and proposed layouts](../../../design/component-explorer.md#interactive-gallery-proposal).

## Scope

A preview is a small working example inside a card. A detail view shows the complete demonstration.
Use the same card layout on the Components and Stories tabs. Preserve all 28 cases and their direct links.
The [Stories tab revision](#stories-tab) documents the scope clarification. The earlier approval covers Components.
Use the same [84 reference names](../../../source-map.md#explorer-reference-update). Show a card only when its panel works.
Keep the application on its existing host. Preserve the separate running previews.

## Structure

The preview and full example use the same public control and panel state.

```mermaid
flowchart LR
    A[Search and category] --> B[Visible cards]
    B --> C[Preview control]
    C --> D[Panel state]
    B --> E[Detail link]
    E --> F[Full example]
    D --> F
    F --> D
    F --> G[Back]
    G --> B
```

1. Extend each registered panel with a translated description, category and preview renderer.
2. Keep the card controls and detail link separate. Never nest an input inside a button or link.
3. Give preview actions distinct element names. Route them to the same state changes as the full example.
4. Keep state separate for each panel and each story. A change in Checkbox cannot change Switch.
5. Preserve preview values through filtering and navigation. Reset affects only the active example.
6. Restore the search, category, selected card, visible position and link focus after Back.
7. Use the existing named host operations. Extend the shared framework when a host lacks a required operation.
8. Apply the design through the shared Foundation controls and host styles. Keep platform code out of the example.

## Layout rules

Use three columns at the desktop design width and four when space permits. Use two at intermediate widths and one on phones.
Check four columns at 1600 logical pixels, three at 1320, two at 900 and one at 390.
Keep a single result at a readable width. Leave room for the next card without drawing empty cards.
Place the live sample on a lightly tinted background. Use a clear title and one short sentence below it.
Allow the preview to grow with text size. Keep each touch target at least 44 logical units wide and high.
Support keyboard navigation, touch, pointer and screen readers. Show focus and state without relying on color alone.
Avoid automatic playback, external requests and file changes when a preview appears. Use local sample data.

## Acceptance examples

```gherkin
Feature: Try a control and open its full example

  Scenario: Change a value without navigating
    Given I see Checkbox and Switch in Components
    When I select Notes in the Checkbox preview
    Then All files shows a mixed state
    And I remain in the gallery
    And Switch keeps its original value

  Scenario: Carry the preview into the full example
    Given I search for "check" and select Notes in the preview
    When I open the Checkbox detail link
    Then Notes stays selected and Photos stays clear
    When I select All files and go back
    Then both files stay selected in the preview
    And the search still shows "check"
    And the Checkbox detail link has focus and stays in view

  Scenario: Return to the same place in a filtered gallery
    Given I filter by Settings on a phone
    And I scroll past the first card
    And I record the vertical position of the Switch card
    When I open Switch and go back
    Then Settings stays selected
    And the Switch card returns to the recorded vertical position
    And its detail link has focus

  Scenario: Separate keyboard actions
    Given the preview checkbox has focus
    When I press Space
    Then the value changes once and the gallery stays open
    When I move to the detail link and press Enter
    Then the full example opens once
```

## Verification

Start with Checkbox and Switch together. Check independent state, disabled actions, loading, empty results and recovery after clearing filters.
Repeat in Local mode on the device and Server mode with remote actions.
Use the [original host checks](01-outcome-explorer.md#evidence-and-completion). Run the existing workflow tests and compare all registered names.
Capture wide and narrow screens in both themes. Check long labels, enlarged text and both reading directions.
Record each host, revision, mode, dimensions, active control and result. Keep mockups separate from live captures.
Measure first usable render and activation delay with one card and with the full available set.

## Stories tab

The owner requests the same display on the Stories tab. The owner approves this layout and its implementation on 14 December 2026.
Compare the [Stories designs](../../../design/component-explorer.md#stories-tab) with the existing Components gallery.
Change the tab content only. Keep each case screen, route, initial state and acceptance criteria intact.

1. Use the same header, section underline, search, category filter, page padding and responsive grid.
2. Render one card per registered case. Keep the eight story groups and the existing translated names.
3. Show the case starting state in the tinted preview area. Use the same public controls as the case.
4. Use a short sentence to explain the outcome. Keep the title, description and arrow in one named action.
5. Choose the correct action for each case. The preview must never submit a form or change a saved draft.
6. Keep preview interaction separate from launching the case. Open the original case with its usual initial state.
7. Restore the Stories tab, search query, category, scroll position and keyboard focus on return.
8. Share the layout across browser, desktop and mobile hosts. Preserve the independent Components filters.

Each row shows the sample content for the corresponding cards.

| Story | Cards | Preview |
| --- | ---: | --- |
| Language | 7 | A translated command, unchanged file name, file list or photo counter |
| Settings | 3 | Product updates in the available, locked off and locked on states |
| Forms | 3 | A quantity field with a range, a correction or trailing text |
| Workspaces | 3 | A selected tab, overflow menu or narrow tab bar |
| Collections | 3 | A selected row, an empty list or an inserted row |
| Visual information | 3 | An image, its description or its recovery state |
| Dialogs | 3 | A draft, an interruption or a status announcement |
| Messages | 3 | A draft and its attachment in the relevant retry or removal state |

### Stories acceptance

```gherkin
Feature: Find a case on the Stories tab

  Scenario: Review the starting state
    Given I select Stories and filter by Settings
    Then I see three cards with different switch states
    And each card shows its name, purpose and arrow
    And the locked switches stay locked

  Scenario: Open the intended case
    Given I select Stories and find a quantity correction
    When I click the visible arrow
    Then the existing quantity correction case opens once
    When I return to Stories
    Then the search and scroll position remain
    And focus returns to that card
```

Compare the 28 card actions with the registered case names. Check each arrow with real pointer or touch input.
Test each title and description separately. Verify keyboard activation and the accessible name of each link.
Check the same viewport widths, text sizes, themes and reading directions as Components.
Keep before and after captures for both tabs. Report each host separately.
