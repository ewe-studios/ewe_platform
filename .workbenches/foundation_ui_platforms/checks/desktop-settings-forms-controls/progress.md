# Desktop Settings and Forms controls

The first headless macOS baseline runs all 29 reference keys. Ten keys pass, and 19 require implementation.
Six Forms keys and three menu keys move to their own registered desktop suites.
On macOS, the desktop integration suite passes 25 tests for these 20 keys. It has zero ignored tests.

| Reference key | Verified headless behavior |
| --- | --- |
| Button | Save exposes its named action. Locked Cancel has no action. |
| Checkbox | Mixed, checked, and unchecked values pass through the native core. The simulated host exposes the checkbox role. |
| Combobox | A query filters the list. A disabled match has no selection action. Down opens. Escape and an external close restore trigger focus. |
| Command | The trigger opens and closes. A named command dispatches its value. |
| Form | Submit updates the named email value and keeps the other field. |
| Input | The named field keeps its value and submit action. |
| InputGroup | The locked field keeps its draft. Its field and addon actions stay inactive. |
| Kbd | The named hint keeps the literal plus key and the host modifier. |
| NumberInput | A named step reaches the upper bound. Another increase has no action. |
| Radio | Right selects Express and moves focus past locked Pickup. The selected option remains the tab stop. |
| Rating | One new rating replaces the previous value. A locked rating keeps its value. |
| Select | A named choice sets the trigger value and closes the list. A locked trigger stays inactive. |
| Settings | Reset returns the named setting to its initial value. |
| Slider | A logarithmic drag commits one value. The range exposes two named accessible thumbs on one track. |
| Speech | Permission denial, cancellation, and stale results are checked with an injected recognizer. A final result commits once. |
| Stepper | The named step stays selected across layout axes. A locked step has no action. |
| Switch | The named action requests the inverse of its committed value. |
| Textarea | The draft keeps newlines. Enter follows the configured edit or submit rule. |
| Toggle | The action reports pressed and released values in sequence. |
| Toolbar | Arrow keys move focus past a locked command. A search field keeps its editing keys. |

All 101 wire integration tests pass. The generated bindings pass the drift check.
Vocabulary version 17 adds a range slider node and a scale property. Version 16 uses a stack for the endpoints.
The mobile native capability stays at version 15.

The macOS Checkbox renderer supplies numeric value 2 when its state is mixed.
Live macOS accessibility verification remains open. [Issue #2344](https://github.com/ewe-studios/ewe_platform/issues/2344)

Disabled desktop text fields keep their value. They have no editing handlers or automatic focus.
The locked InputGroup test covers the desktop frame and inactive actions. [Issue #2350](https://github.com/ewe-studios/ewe_platform/issues/2350)

## Remaining host behavior

Live assistive technology and speech remain open. The Speech test uses a controlled recognizer without a microphone.
The simulated desktop checks use the host dispatcher and accessibility tree. Physical input remains unverified.
Vertical tracks and application-defined paired mappings remain outside this slider check.

[Check steps](check.md) · [Findings](learnings.md) · [Slider follow-up](slider-follow-up.md)
