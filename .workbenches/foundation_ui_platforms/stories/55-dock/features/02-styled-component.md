# Dock — Styled component

## Context

Check the rendered layout and state.

## Verbs (actions)

- Collapse the bottom dock.

## Scope

Render the stated variant and compare the named visual result in both themes.

## Laws

- The content retracts and the bottom tab strip stays available.

## Invariants

- PanelBottomOpen replaces PanelBottom when the bottom dock closes.
- Clearing Collapsed bottom tab bar hides the strip. Reopening restores the active body.
- Turning off Split divider lines keeps both widths and the resize action.

## Scenarios

```gherkin
Rule: The content retracts and the bottom tab strip stays available

  Scenario: The content retracts and the bottom tab strip stays available
    Given The bottom dock contains Terminal and Problems
    When I collapse the bottom dock
    Then The content retracts and the bottom tab strip stays available
```

Compare the [light image and measurements](../checks/04-acceptance/visuals.md). No dark Dock image is available.

## Verification

Use the [proposed plan](../plans/02-styled-component.md) and the [source evidence](../research/01-source.md).

- [Kit visual references](../research/01-source.md#reference-images)
