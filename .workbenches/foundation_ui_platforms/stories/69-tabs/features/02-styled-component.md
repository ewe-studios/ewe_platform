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

## Layout checks

Compare the [eight measured sections](../checks/04-acceptance/visuals.md).
Check active and disabled styles separately. Check long captions at 60px and Unlimited.
Only the light theme has a matching reference.
