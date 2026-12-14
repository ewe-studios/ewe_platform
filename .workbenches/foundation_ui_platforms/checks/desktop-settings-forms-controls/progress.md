# Desktop Settings and Forms controls

The first headless macOS baseline runs all 29 reference keys. Ten keys pass, and 19 require implementation.
Six Forms keys and three menu keys move to their own registered desktop suites.
The final Settings and Forms suite runs 16 tests for the 20 keys in this check. All pass, with zero ignored.

| Reference key | Verified headless behavior |
| --- | --- |
| Button | Save exposes its named action. Locked Cancel has no action. |
| Checkbox | Mixed, checked, and unchecked values pass through the native core. |
| Combobox | A query filters the list. A disabled match has no selection action. |
| Command | The trigger opens and closes. A named command dispatches its value. |
| Form | Submit updates the named email value and keeps the other field. |
| Input | The named field keeps its value and submit action. |
| InputGroup | The locked field keeps its draft. Its field and addon actions stay inactive. |
| Kbd | The named hint keeps the literal plus key and the host modifier. |
| NumberInput | A named step reaches the upper bound. Another increase has no action. |
| Radio | Express becomes selected. The current and locked options have no selection action. |
| Rating | One new rating replaces the previous value. A locked rating keeps its value. |
| Select | A named choice sets the trigger value and closes the list. A locked trigger stays inactive. |
| Settings | Reset returns the named setting to its initial value. |
| Slider | The linear range snaps a requested value. A locked slider and its upper bound suppress changes. |
| Speech | Permission denial, cancellation, and stale results are checked with an injected recognizer. A final result commits once. |
| Stepper | The named step stays selected across layout axes. A locked step has no action. |
| Switch | The named action requests the inverse of its committed value. |
| Textarea | The draft keeps newlines. Enter follows the configured edit or submit rule. |
| Toggle | The action reports pressed and released values in sequence. |
| Toolbar | The named command dispatches its value. A locked item has no action. |

All 99 wire integration tests pass. The generated bindings pass the drift check.
Vocabulary version 16 appends the desktop control kinds and properties. The mobile native capability stays at version 15.

The macOS Checkbox renderer supplies numeric value 2 when its state is mixed.
Live macOS accessibility verification remains open. [Issue #2344](https://github.com/ewe-studios/ewe_platform/issues/2344)

Disabled desktop text fields keep their value. They have no editing handlers or automatic focus.
The locked InputGroup test covers the desktop frame and inactive actions. [Issue #2350](https://github.com/ewe-studios/ewe_platform/issues/2350)

## Remaining host behavior

Live assistive roles and speech remain open. The Speech test uses a controlled recognizer without a microphone.
Picker Escape and focus restoration, Radio group focus movement, and Toolbar arrow navigation remain open.
The Slider renderer previews pointer movement and submits one distinct value on release.
A range has two named endpoints on separate native tracks. The headless checks enforce their order.
Live pointer verification, a shared two-thumb track, and nonlinear scales remain open.

[Check steps](check.md) · [Findings](learnings.md) · [Slider follow-up](slider-follow-up.md)
