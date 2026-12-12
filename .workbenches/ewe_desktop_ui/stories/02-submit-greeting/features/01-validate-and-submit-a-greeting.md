---
acceptance-source: backends/foundation_ui_native/tests/acceptance/greeting/mod.rs
acceptance-package: foundation_ui_native
acceptance-target: greeting_spec
---

# Feature: Validate and submit a greeting

## Context

I open the greeting form and enter text with the keyboard.
I read my greeting in a modal over the form.
See [Submit a greeting](../STORY.md).

## Scenarios

```gherkin
Feature: Validate and submit a greeting

  Rule: The form opens with an empty text input above the submit button

    Scenario Outline: Open the greeting form
      When I open the form
      Then I see an empty text input above the submit button

      Examples:
        | host    |
        | desktop |
        | web     |
        | iOS     |
        | Android |

  Rule: Submitting an empty input marks it with a red border

    Scenario Outline: Submit an empty input
      Given I see the empty text input
      When I click the submit button
      Then I see a red border around the input

      Examples:
        | host    |
        | desktop |
        | web     |
        | iOS     |
        | Android |

  Rule: Entering a value with the keyboard clears the red border and allows submission

    Scenario Outline: Correct the empty input
      Given I see a red border around the empty input
      When I enter a nonempty value with the keyboard
      Then the red border clears
      And the value is ready to submit

      Examples:
        | host    |
        | desktop |
        | web     |
        | iOS     |
        | Android |

  Rule: Submitting a value opens a modal with the exact greeting for that value

    Scenario Outline: Submit the entered value
      Given I entered a nonempty value with the keyboard
      When I click the submit button
      Then I see a modal with exactly "hello stranger, {value}", with my entered text in place of {value}

      Examples:
        | host    |
        | desktop |
        | web     |
        | iOS     |
        | Android |
```

## Verbs (actions)

| Action | Trigger | Observable result |
| --- | --- | --- |
| Open the form | I open the greeting view. | I see the empty input above the submit button. |
| Submit empty input | I click the button with the input empty. | The input shows a red border. |
| Enter a value | I enter text with the keyboard after an empty submission. | The border clears and I can submit the text. |
| Submit a value | I click the button after entering text. | The modal shows the greeting for that text. |

## Scope

The consumer example owns the form, its validation state, and the greeting text.
The framework owns shared rendering, event delivery, and view updates.

## Laws

| Law | Kind | Statement |
| --- | --- | --- |
| L1 | Layout | The form opens with an empty text input above the submit button. |
| L2 | Validation | Submitting an empty input marks it with a red border. |
| L3 | Correction | Entering a value with the keyboard clears the red border and allows submission. |
| L4 | Format | Submitting a value opens a modal with the exact greeting for that value. |

## Invariants

| Invariant | Statement |
| --- | --- |
| I1 | The text input is above the submit button when the form is visible. |
| I2 | A submitted greeting uses the exact format `hello stranger, {value}`, with the submitted text in place of `{value}`. |

## Verification

### Deterministic checks

- Formal proof is not applicable to the observed rendering and input results. The executable specification checks the laws.
- Run [scenario parity](../../../checks/03-scenario-parity/check.md) after the Rust source and its Cargo test target have registrations. Expect one pass per scenario.
- Run the [Rust stack checks](../../../checks/10-stack-rust/check.md) after the scenario tests have a registered target.

### Agentic checks

Open the server-supplied form on web, mobile, and desktop. Observe the empty input above the submit button.
Submit the empty input, enter text with the keyboard, and submit again.
Observe the red border, its removal, and the exact greeting in the modal.

## Code layout

| Item | Location |
| --- | --- |
| Greeting form and its state | `backends/foundation_ui_native/tests/acceptance/greeting/app/application.rs` |
| Shared rendering and event tests | The framework crates' `tests/` and `integration/test/` directories. |
| Rust executable specification and its protocol drivers | `backends/foundation_ui_native/tests/acceptance/greeting/` |

## Executable specification

The Rust executable specification must exercise the scenario actions through a protocol driver in `tests/`.
Each scenario needs its own `ewe_specs` test and a mapping to the test name that Cargo reports.
The target must cover the same outcomes on all four rendering hosts.

| Scenario | Rust test |
| --- | --- |
| Open the greeting form [desktop] | `desktop::desktop::open_the_greeting_form` |
| Open the greeting form [web] | `web::web::open_the_greeting_form` |
| Open the greeting form [iOS] | `ios::ios::open_the_greeting_form` |
| Open the greeting form [Android] | `android::android::open_the_greeting_form` |
| Submit an empty input [desktop] | `desktop::desktop::submit_an_empty_input` |
| Submit an empty input [web] | `web::web::submit_an_empty_input` |
| Submit an empty input [iOS] | `ios::ios::submit_an_empty_input` |
| Submit an empty input [Android] | `android::android::submit_an_empty_input` |
| Correct the empty input [desktop] | `desktop::desktop::correct_the_empty_input` |
| Correct the empty input [web] | `web::web::correct_the_empty_input` |
| Correct the empty input [iOS] | `ios::ios::correct_the_empty_input` |
| Correct the empty input [Android] | `android::android::correct_the_empty_input` |
| Submit the entered value [desktop] | `desktop::desktop::submit_the_entered_value` |
| Submit the entered value [web] | `web::web::submit_the_entered_value` |
| Submit the entered value [iOS] | `ios::ios::submit_the_entered_value` |
| Submit the entered value [Android] | `android::android::submit_the_entered_value` |

The `greeting_spec` target registers the four scenario methods for each host module.
The `greeting-acceptance` feature selects every host available on this system.
The `greeting-desktop-only` feature selects only the desktop, including when both features are active.
That feature needs an iPhone simulator or an Android emulator and their prepared fixtures.
The desktop and web modules run on this machine.

## Research

- [View actions and form state](../research/01-view-actions-and-form-state.md)
