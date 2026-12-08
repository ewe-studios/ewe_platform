# Submit a greeting

## Product goals

[Share user interfaces across platforms](../../GOAL.md#what-we-want).

## Context

The server renders a text input above a submit button.
A modal is a dialog that appears over the current view.

## Owner's outcome

As a user, I want to see when my input is empty and get a greeting after I enter text.

## Start

The server-rendered view shows an empty text input above the button.

## Behaviours

- Clicking the button with an empty input shows a red border around the input.
- Typing a value with the keyboard clears the red border and enables valid submission.
- Clicking the button with that value opens a modal with the exact text `hello stranger, {value}`.

## Examples

### Example - Correct an empty input and submit a greeting

I click the button with the input empty. Its border turns red. I type `Sam` with the keyboard. The red border clears. I click the button and see `hello stranger, Sam` in a modal.

#### Narratives

1. I see an empty input above the button.
2. I click the button and see a red border around the input.
3. I type `Sam` and see the red border clear.
4. I click the button and see `hello stranger, Sam` in a modal.

#### Activities

- Check the input and correct the empty value.
- Submit the value and read the greeting.

## Entities and aggregates

The greeting form contains the input, button, and validation state. The modal displays the submitted value in the greeting.

## Acceptance scenarios

Run each scenario on web, mobile, and desktop.

```gherkin
Feature: Submit a greeting

  Scenario: Show the server-rendered input above the button
    Given the server supplies the greeting form
    When I open the form
    Then I see the text input above the submit button

  Scenario: Mark an empty input
    Given the input is empty
    When I click the submit button
    Then the input has a red border

  Scenario: Clear the error on keyboard input
    Given the empty input has a red border
    When I type "Sam" with the keyboard
    Then the red border clears
    And the form accepts submission with the value "Sam"

  Scenario: Show the submitted greeting
    Given I type "Sam" in the input with the keyboard
    When I click the submit button
    Then a modal displays exactly "hello stranger, Sam"
```

## End

The user sees a modal with the greeting for the entered value.

## Checks

| Order | Check | Trigger | Purpose |
| --- | --- | --- | --- |
| 01 | Framework tests | after-feature | Exercise server rendering, the click and keyboard events, and the view updates. |
| 02 | Consumer demonstration | after-story | Observe the input position, red border, keyboard correction, and modal on web, mobile, and desktop. |

## Authority and boundaries

The framework crates own reusable rendering and event tests in their `tests/` directories.
A separate consumer example owns the greeting form and its exact text. The target checks are pending.
