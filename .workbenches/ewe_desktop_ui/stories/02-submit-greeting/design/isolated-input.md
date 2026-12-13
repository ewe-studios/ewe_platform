# Isolated input for acceptance tests

Draft for owner review.

As a developer, I can continue typing and moving my pointer while workers test separate applications.

A test session reserves a window or device for one worker.
Its virtual pointer stores a position relative to that window.
Keyboard focus identifies the control that receives text.
The worker keeps its own selected control and pointer position.

## Design

The test changes the background form while the developer keeps the foreground window.

```mermaid
sequenceDiagram
    participant User as Developer
    participant Editor as Foreground editor
    participant Driver as Test session
    participant App as Background form
    User->>Editor: Type in the editor
    Driver->>App: Press Submit in the reserved window
    App-->>Driver: Show the empty field error
    Driver->>App: Enter a name and press Submit
    App-->>Driver: Show the greeting
    User->>Editor: Continue typing
```

[Expected form states](greeting-form.png) show the empty field, validation error, correction, and greeting.
Capture the target window or simulator only.
Record the worker pointer position separately from the application image.

## Implementation order

1. Write a failing isolation test with a foreground editor fixture and two background application windows.
2. Add a session to the shared Rust test drivers. Reserve the target before launch or input.
3. Verify the target owner, window identity, and named control before each action.
4. Route each action through the host driver. Return a typed error when isolation fails.
5. Release the reservation on completion, cancellation, or failure. Check that a new session can acquire it.
6. Run all existing host scenarios and the isolation checks. Record results by host and revision.

## Host responsibilities

| Component | Responsibility |
| --- | --- |
| `foundation_gpui` | Bind inspection and input to one process and window. Route presses and text through the same session. |
| `foundation_ui_native` | Start test windows without activation. Reserve devices and pass the session to shared host drivers. |
| `mobile/ios/Sources/EweMacOSObservations` | Remove window activation, raising, and system-wide clicks from the isolated path. Verify background event delivery with the real renderer. |
| `mobile/ios/Sources/EweIOSObservations` | Use XCTest for named controls in the selected simulator. Keep the simulator window in the background. |
| `mobile/android` | Provide test helpers for named controls in the selected application. Verify the package before input. |
| `foundation_mobile` | Validate mobile observations against the session target. Report a missing control or a mismatched application. |
| `foundation_browser` | Keep browser input within the assigned headless browser context. |

Use the current device drivers for mobile transport. Give each concurrent worker a separate simulator or emulator.
Use isolated Linux displays and Windows sessions on Dark Tower.
Keep normal application launch behavior outside the test configuration.

## Verification

```gherkin
Scenario: Two workers use different windows while I type
  Given the editor has keyboard focus
  And each worker reserves a different background greeting window
  When each worker enters a different name and submits the form
  Then each window shows only its own greeting
  And the editor receives only my text
  And the editor retains focus throughout the run
  And the system pointer follows only my movements

Scenario: A worker loses its target
  Given a worker reserves a test window
  When the window closes before the next click
  Then the driver reports a missing target
  And no other window receives the click
```

Monitor pointer movement and focus during launch, input, capture, and shutdown.
Test target replacement, competing reservations, denied permissions, and unsupported background input.
Reject each unsafe action before dispatch. Never retry with a global click or foreground activation.
Verify actual pointer events for pointer scenarios. Record accessibility actions separately.
Test the same isolation rules on each mobile host with separate device sessions.
Add unit tests for target validation and integration tests for each operating system boundary.

## First technical check

Prove that the native Mac renderer receives a background click and text through public system interfaces.
Check window activation during startup separately from event delivery.
If the renderer requires foreground input, report the failed check and review the alternative with the owner.
