# StatusBar — Base

## Context

Check the state or output without rendering a window.



<!-- story-kit-preview-start -->
[![Light theme. Editor, Application, Alignment](../../../design/explorer-review/reference/light/71-statusbar.jpg)](../../../design/explorer-review/reference/light/71-statusbar.jpg)

Kit reference image. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Verbs (actions)

- Activate the line and column control.

## Scope

Exercise the stated operation and compare state or geometry in a headless fixture.

## Laws

- Its handler receives one invocation.

## Invariants

- Start and end items remain in their assigned regions.

## Scenarios

```gherkin
Rule: Its handler receives one invocation

  Scenario: Its handler receives one invocation
    Given The line and column action has one handler
    When I activate the line and column control
    Then Its handler receives one invocation
```



<a id="scenario-reference-1"></a>

### Passive labels and placement – Static labels stay passive and pinned items define the available space

```gherkin
Rule: Static labels stay passive and pinned items define the available space

  Scenario: Read a passive value
    Given Connected has no command
    When I click Connected
    Then the handler receives zero calls

  Scenario: Use the available space
    Given Left and Right have different widths
    When I add a center caption
    Then its midpoint splits the space between the pinned groups
```

## Verification

Use the [proposed plan](../plans/01-base.md) and the [source evidence](../research/01-source.md).

## Passive labels and placement

Only command items dispatch actions. Preserve order in each pinned group.

[See the scenarios for Static labels stay passive and pinned items define the available space](#scenario-reference-1).
