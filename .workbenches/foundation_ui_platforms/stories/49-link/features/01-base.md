# Link · Base behavior

## Context

The headless contract lets a caller follow an available link and leave unavailable links inactive. The base reference defines behavior before the themed component presents it.

## Scenarios

```gherkin
Feature: Link Base behavior

  Rule: The user can route an enabled link once

    Scenario: Route an enabled link once
      Given Documentation points to /docs
      When I activate it with Enter
      Then the opener receives /docs once
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Route an enabled link once | The opener receives /docs once. |

## Scope

Own the state and emitted effects needed to route an enabled link once. The themed component owns drawing and focus appearance.

## Laws

L1. Activation resolves the configured destination once.

## Invariants

I1. A disabled link never calls the opener.

## Verification

Drive the state through its public contract. Read the result and count emitted effects where the case specifies a count. See the [proposed plan](../plans/01-base.md).
