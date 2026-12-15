# Desktop Select acceptance review

This check records the native Select outcomes for [issue 2494](https://github.com/ewe-studios/ewe_platform/issues/2494).
Local and signed Server use the same [scenarios], [steps] and [protocol].
The [desktop driver] collects the visible options and reads their checked states and the trigger's enabled state.

[scenarios]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/select/spec.rs
[steps]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/select/dsl.rs
[protocol]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/select/protocol.rs
[desktop driver]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/select/infra/drivers/desktop.rs
[panel source]: ../../../../backends/foundation_ui/examples/component_explorer/src/panels/settings_samples.rs

## Scenario inventory

Each row runs in both delivery modes. The observations below are the expected results.

| Case | Change | Observation | Product support |
| --- | --- | --- | --- |
| A search shows only matching fruit | Corrected | The popup stays open. Every visible option appears in the result. Only Pear remains. | Apple and Pear appear in the panel source. |
| My choice stays visible after confirmation | Corrected setup | Pear starts unchecked. Confirmation closes the popup. The trigger shows Pear. | The fruit picker handles confirmation. |
| My confirmed fruit is selected when I reopen the list | Added | The popup opens and marks only Pear as checked. | The fruit picker renders checked state from its saved value. |
| A locked choice stays closed | Corrected | The trigger is disabled before and after activation. The list remains closed and the trigger still shows Apple. | The locked fixture is missing. |
| A country can be cleared | Retained | The trigger shows the country placeholder and the summary says there is no country. | The country fixture is missing. |
| Search keeps the country group | Corrected | The popup stays open. Its only visible group is C and its only visible result is Canada. | The country fixture is missing. |
| The fruit menu has room for long names | Retained | The popup opens with the Watermelon row wider than the trigger. | The long result is missing. |
| The interface title and summary follow my choice | Retained | The title and the summary show UI: Iced. | The interface fixture is missing. |
| The short list shows the saved choice | Corrected | The list opens with GPUI as its only checked row. | The compact fixture is missing. |
| The language choice keeps its title | Corrected setup | A search finds Rust. Confirmation closes the popup and the trigger shows Language: Rust. | The language fixture is missing. |
| An empty list explains why I cannot choose | Retained | The popup shows No Data. | The empty fixture is missing. |
| My phone number survives a region change | Retained | The trigger shows JP and the phone field keeps the number entered in setup. | The region fixture is missing. |
| Locking choices keeps my saved country | Corrected | The trigger is disabled before and after activation. The list stays closed and the trigger still shows Argentina (AR). | The country fixture and lock control are missing. |
| A larger choice keeps my country | Retained | The trigger is taller and its value stays Argentina (AR). | The country fixture and size control are missing. |
| Reset restores my country | Corrected setup | Reset restores Argentina (AR) after setup clears the value. | The country fixture is missing. |

## Host evidence

| Host | Local | Signed Server |
| --- | --- | --- |
| macOS | Compile check in progress. Live input not run. | Compile check in progress. Live input not run. |
| Linux on Dark Tower | Fruit search and confirmation pass. | Search times out waiting for an updated result. Confirmation setup loses the visible window. Both cases reach Select after navigation. |
| Windows | Native delivery result pending. | Native delivery result pending. |

The Dark Tower target compiles without the Select recursion warning.
Dark Tower ran four selected cases before the final poll interval adjustment. Two Local cases passed and two signed Server cases failed.
The run log is `~/EweStore/foundation_ui/desktop-observer.6pmhP3/select-final.log`.
The driver polls at the standard desktop form interval.
It compares keys in the observation's ordered map.
A search that leaves the same keys gives no completion signal. These search cases start with options the query must remove.
[Issue 2508](https://github.com/ewe-studios/ewe_platform/issues/2508) tracks both signed timeouts. The cause remains open.

Run the compile check from the assigned checkout with its configured Cargo storage.

```sh
cargo check --locked -p component_explorer --features desktop-acceptance --test controls_spec
```

List case names without starting native input.

```sh
cargo test --locked -p component_explorer --features desktop-acceptance --test controls_spec -- controls::select --list
```

The inventory expects 15 cases in each desktop delivery mode.
Live execution requires a host environment for native window inspection and input.

## Controlled comparisons on macOS

A temporary Rust test harness used the current shared steps.
It provided one set of valid measurements and three controlled wrong measurements.
All four comparisons passed.

| Controlled measurement | Result |
| --- | --- |
| GPUI checked, the locked trigger disabled, and Pear the only search result | The three assertions accept the measurements. |
| Iced checked while GPUI remains visible | The selected-row assertion rejects the wrong choice. |
| The locked trigger reports enabled after the attempt | The disabled-state assertion rejects the trigger. |
| Pear and unexpected Guava both appear in the results | The complete-result assertion rejects the extra row. |

A separate temporary harness passed one check against the desktop driver's data conversion.
It supplied Pear, Guava, a group heading and a disabled trigger.
The driver kept both radio options with their native states and read the heading and trigger separately.

These comparisons use supplied measurements.
Native host behavior still needs a run on each applicable host.

## Open product outcomes

The current [panel source] contains the Apple and Pear picker.
[Issue 2506](https://github.com/ewe-studios/ewe_platform/issues/2506) tracks the missing examples.
It also covers the visible accepted change count required to check dispatch after disabled activation.
The [Select story](../../stories/15-select/STORY.md) defines the agreed behavior.
