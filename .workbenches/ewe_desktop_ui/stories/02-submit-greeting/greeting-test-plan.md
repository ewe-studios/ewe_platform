# Greeting form implementation plan

Status. Approved by the owner on 2026-12-12.

The owner instruction approves this plan and its design:

> spawn a worker to go finish the acceptance test, hello shows the right approach now, update the relevant ewe_ui skills as well and lets have a worker complete that part

Implementation follows the Hello acceptance pattern.
One Cargo target has the desktop, web, iOS, and Android host modules.
The desktop and web cases run on this machine.
The iPhone simulator and Android emulator cases need their prepared fixtures.
The Dark Tower cases need a Windows and Linux desktop host.

[Submit a greeting](STORY.md) defines the outcome.
[Validate and submit a greeting](features/01-validate-and-submit-a-greeting.md) defines the four scenarios.

## Proposed change for review

The original approval covers the greeting form. The [isolated input design](design/isolated-input.md) awaits separate approval.
Apply this change to the shared test drivers for Hello, Greeting, and future host tests.
Use the existing form states below to verify input in a background window.

## Design

![The open form, red border, corrected input, and greeting modal](design/greeting-form.png)

The form uses the lavender surface and plum text from Hello.
The name field is empty on open. Its label and border identify the field above Submit.
An empty submission changes the border to red. Keyboard text restores the neutral border.
The modal shows the exact server greeting. Its Close button restores access to the form.
On narrow screens, the form and modal fit within the available width.
Each host keeps its own window and keyboard controls. [Design preview](design/greeting-form.html)

## Shared application

Put the consumer fixture under `backends/foundation_ui_native/tests/acceptance/greeting/`.
Use one Rust view and one action registry for the service that every host opens.
Serve the negotiated index and action route with the existing Foundation user interface (UI) protocols.
Use the remote action entry point for desktop. Use the server screen entry points on mobile.
Use a fresh application and service for each acceptance case.

Use the existing named `TextInput`, `SubmitButton`, `Overlay`, and `Modal` controls.
Route Submit to the enabled sibling text field in the named form.
Pass the field's current text with the submission. The service owns validation and greeting text.
Use a named update for the border so the field retains focus and keyboard text.
Show or close the greeting in a separate named region. Keep the field mounted behind the modal.
Use stable identifiers for the field, submit button, modal, and greeting text.

```mermaid
sequenceDiagram
  actor User
  participant Host as Rendering host
  participant Service as Greeting service
  User->>Host: Click Submit with empty input
  Host->>Service: Submit current field value
  Service-->>Host: Mark the field with a red border
  User->>Host: Enter text using the keyboard
  Host->>Service: Report the changed value
  Service-->>Host: Restore the neutral border
  User->>Host: Click Submit with the entered value
  Host->>Service: Submit current field value
  Service-->>Host: Open the modal with the greeting
```

The host sends input events. The service returns updates to named parts of the view.

## Framework changes

| Scope | Change |
| --- | --- |
| Shared rendering | Reuse named placement for the modal. Add a named property update if the existing placement cannot preserve the field. |
| Shared controls | Extend the single-field submit behavior from a bottom sheet to a named form. Preserve the existing bottom-sheet cases. |
| Desktop | Add text input, keyboard text events, overlay and modal rendering, and border utilities to the production GPUI window. GPUI is Zed's Rust UI framework. |
| Desktop service | Reuse `run_remote_action` and its action transport. Keep network reads off the window thread. |
| Web and mobile | Reuse the runtime action bridge, native text field, and modal. Map the border style on each host. |
| Test support | Use the [platform inspection plan](../../../foundation_ui_platforms/runtime-catalog.md#platform-inspection-in-foundation_ui) for input, border samples and modal observations. |

Retain the current field value until the user changes it or the application replaces the form.
Keep concurrent edit replies from changing the value or the result of a later submission.
On web, deliver the edit when the keyboard changes the input value.
Keep all application-specific colors and strings in the fixture theme and views.
Keep generic input, event routing, rendering, and observations in their existing libraries.

## Executable specification

Put the acceptance entry point in `mod.rs` with the registered Cargo target `greeting_spec`.
Use `ewe_specs` asynchronous fixtures. Register the same four scenario methods for desktop, web, iOS, and Android.
The domain-specific language (DSL) sends one operation for each Gherkin action and checks the observable results.
The driver starts the host, enters text, clicks the controls, and returns visible observations.
The DSL owns expected input, relative positions, colors, and greeting content.
Use the observations from the current operation. The driver does not wait for a specified expected color or string.

| Scenario method | Observation |
| --- | --- |
| `open_the_greeting_form` | Read the empty field and confirm that its bottom is above the submit button. |
| `submit_an_empty_input` | Observe the red painted border or computed browser border after submission. |
| `correct_the_empty_input` | Observe the neutral border and the exact value entered by keyboard. |
| `submit_the_entered_value` | Observe the exact greeting in the visible modal after submission. |

Use `desktop`, `web`, `ios`, and `android` as the Cargo test module names.
Extend the scenario check to map an approved scenario to each required host without changing the Gherkin steps.
Require the expected tests to pass on all hosts. Preserve the host, revision, tests, and captures in the workbench evidence.

## Check order

1. Review the plan and design with the owner before implementation.
2. Register the specification and check that each scenario fails when its feature is absent.
3. Build the shared form and exercise its actions through the real service route.
4. Verify existing bottom-sheet behaviour and Hello on affected hosts.
5. Run the greeting cases in Chromium, on the iPhone simulator, on Android, and in a real desktop window.
6. Compare captures with the reference at standard and narrow widths.
7. Run scenario parity, Rust formatting, lint, and the workbench document check.
