# Dock — Base

## Context

Compare the ordered groups, active panels and sizes before and after each operation.



<!-- story-kit-preview-start -->
[![Light theme. Save layout and Options, Explorer and Search, Editor, Preview, Outline, Terminal and Problems](../../../design/explorer-review/reference/light/25-dock.jpg)](../../../design/explorer-review/reference/light/25-dock.jpg)

Kit reference image. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Verbs (actions)

- Select, move, split and resize panels. Save and restore the layout.

## Scope

Exercise the stated operation and compare state or geometry in a headless fixture.

## Laws

- Preview returns beside Editor.

## Invariants

- Restoring a layout uses the saved arrangement.
- Each panel belongs to one group. Lock layout prevents relocation.
- Editor cannot close. Other panels can close in removable groups.

## Scenarios

```gherkin
Rule: Preview returns beside Editor

  Scenario: Preview returns beside Editor
    Given The saved layout has Preview beside Editor and the current layout has Preview elsewhere
    When I restore the saved layout
    Then Preview returns beside Editor
```



## Verification

Use the [proposed plan](../plans/01-base.md) and the [source evidence](../research/01-source.md).
