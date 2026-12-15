# Change a setting evidence

[Story](STORY.md) · [Scenarios](features/01-outcome.md) · [Technical plan](plans/01-outcome.md) · [Component Explorer guide](../../../../backends/foundation_ui/examples/component_explorer/README.md#open-a-settings-case)

The public `Switch` emits a named Foundation control with an accessible label and a checked value.
The Explorer holds the committed value and the number of accepted changes.
A locked switch has no change binding. The action also leaves a locked value unchanged.
The desktop host forwards signed action state. Each Server document has its own settings.

## Shared application checks

| Case | Result on macOS |
| --- | --- |
| Product updates is on | The Desktop, iOS and Android frame contracts commit one change. A repeated value leaves the count at one. |
| Product updates stays off | A locked toggle remains off. The locked-on comparison remains on. Both cases keep zero accepted changes. |
| The control keeps its identity | The next frame updates the same named control. Reset clears the count. Leaving and opening the view again invalidates the old control. |
| The Server document owns its changes | The registered action rejects another document's control and altered signed state. Each document commits and resets its own value. |

Run `cargo test --locked -p component_explorer --test integration` from the repository root.
The suite passes 15 checks, including 10 language checks.
With `--features desktop`, 16 pass. The extra check uses the desktop renderer and sends two signed change requests.

## Host evidence

| Host | Local | Server | Remaining evidence |
| --- | --- | --- | --- |
| Browser | Headless Chromium passes enabled, locked, reset and French navigation. | Headless Chromium passes the same cases and two-tab isolation. | Assistive activation, spoken state and appearance in both themes. |
| macOS | Shared frame contract passes. | The desktop renderer accepts and forwards signed state in a frame-only check. | Live renderer, touch or pointer, keyboard, accessible value and speech. |
| Linux X11 | Native window passed enabled, locked off, locked on, and reset. | Same cases passed with a signed Server document. | Assistive input, speech and both themes. |
| Linux Wayland | Native window passed enabled, locked off, locked on, and reset. | Same cases passed with a signed Server document. | Assistive input, speech and both themes. |
| Windows | Open. | Open. | Isolated native window and assistive input. |
| iOS | Shared frame contract passes. | Open. | Live SwiftUI Toggle, keyboard or assistive input and speech. |
| Android | Shared frame contract passes. | Open. | Live Compose Switch, keyboard or assistive input and speech. |

The catalog lists enabled, locked-off, and locked-on cases.
French, Japanese and Arabic copy is in the Explorer catalog.
The combined Explorer run passes both Switch checks. An earlier Local run completed its assertions before Chromium exited with status 2. [Issue #2272](https://github.com/ewe-studios/ewe_platform/issues/2272)

Repeat the live checks in both themes before release. The current Chromium checks include French navigation.

## Catalog coverage

The shared Switch and its desktop presentation are implemented.
The remaining [mapped controls](catalog.md) need shared application components or explicit platform capability evidence.
Existing web compatibility components remain available for browser callers.
