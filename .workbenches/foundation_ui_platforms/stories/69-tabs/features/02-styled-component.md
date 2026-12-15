# Tabs — Styled component

## Context

Check the rendered layout and state.

## Verbs (actions)

- Select Documents.

## Scope

Render the stated variant and compare the named visual result in both themes.

## Laws

- The underline moves to Documents.

## Invariants

- One enabled tab stays selected throughout a rejected activation.

## Scenarios

```gherkin
Rule: The underline moves to Documents

  Scenario: The underline moves to Documents
    Given An underline tab row displays Account and Documents
    When I select Documents
    Then The underline moves to Documents
```

## Verification

Use the [proposed plan](../plans/02-styled-component.md) and the [source evidence](../research/01-source.md).

- [Kit visual references](../research/01-source.md#reference-images)
