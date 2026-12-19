# Feature: Icon — Base

## Context

This example tracks the action name and glyph. Observe the result without a window or theme.

<!-- story-kit-preview-start -->
[![Six Kit Icon sections](../../../design/explorer-review/reference/light/34-icon.jpg)](../../../design/explorer-review/reference/light/34-icon.jpg)

Kit reference image. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Identify a command by its symbol

  Rule: A symbol change preserves the command name

    Scenario: B1 — I replace the symbol
      Given the Search command has an inline symbol
      When I replace the symbol
      Then the command retains its Search name

    Scenario: B2 — I read the command without its symbol
      Given Search has a name and a symbol
      When I read the command without its symbol
      Then the name still identifies Search
```

## Verbs (actions)

| Behaviour | Trigger | Effect |
| --- | --- | --- |
| B1 | I replace the symbol | the command retains its Search name |
| B2 | I read the command without its symbol | the name still identifies Search |

## Scope

The headless behavior owns the result without drawing it. The caller owns the source values.

## Laws

L1. A symbol change preserves the command name.

## Invariants

I1. A symbol change preserves the command name.
I2. Repeating an observation leaves the action name and glyph unchanged.

## Verification

Run each scenario with independent data. Compare the returned values and the original input after each action.
Check every stated result. A reviewer compares the observations with the [source index](../research/01-source.md).
The [coverage check](../checks/01-coverage/check.md) verifies the records only.

## Code layout

See the [proposed plan](../plans/01-base.md) for the test and production boundaries.

## Implementation

Implementation requires owner approval. [Return to the story](../STORY.md).

Keep symbol replacement and removal in the base fixture. Neither operation adds a gallery command.
