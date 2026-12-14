# Desktop panel input results

The first macOS headless run failed all four panel checks. The final integration run passes all 43 tests.
The final run has zero ignored tests.

| Panel | Verified desktop behavior |
| --- | --- |
| Input | Ten raw digits reach the application. The phone field and readout display punctuation. Extra input stops at the limit. Backspace removes one digit. |
| InputGroup | Select all moves focus to the named field. Typing replaces its draft. Disabled Search sends zero actions. |
| Command | The results stay 320 pixels high. No match shows a French message. Escape closes the picker and restores trigger focus. |
| Combobox | A disabled matching choice stays under its French group label. A pointer click sends zero actions. |

The tests use the catalog resolver for the phone label, empty result message, and group label.
They measure the simulated desktop and inspect its accessibility output.

## Explorer proofs still to verify

- Mount the four exact panel examples in the Explorer and run their named controls.
- Check Button busy behavior, parent Checkbox mixed state, and single and multiple Toggle groups.
- Check literal plus, minus, and Escape hints in Kbd.
- Activate Toolbar Bold and then use a picker within the same toolbar.
- Verify that moving the Form label keeps the Email name, Bio, and birthday values.

See [the reproducible check](check.md) and [issue #2385](https://github.com/ewe-studios/ewe_platform/issues/2385).
