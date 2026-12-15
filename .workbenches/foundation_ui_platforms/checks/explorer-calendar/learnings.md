# Explorer Calendar findings

The reference selects one date in its three-month example. The extra months are in one horizontal scroll area.
The disabled matcher uses Sunday as weekday zero. The local calendar date count starts on Monday.
Translate the local count before applying the three blocked weekdays.
Keep DatePicker range state separate from the Calendar examples.

Cargo spent most of the baseline build time checking modification times on the shared target.
The translation build watches its full package directory. See [issue 2257](https://github.com/ewe-studios/ewe_platform/issues/2257).
