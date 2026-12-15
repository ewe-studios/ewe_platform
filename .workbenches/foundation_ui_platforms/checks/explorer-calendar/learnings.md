# Explorer Calendar findings

The reference selects one date in its three-month example. The extra months are in one horizontal scroll area.
The disabled matcher uses Sunday as weekday zero. The local calendar date count starts on Monday.
Translate the local count before applying the three blocked weekdays.
Keep DatePicker range state separate from the Calendar examples.

Cargo spent most of the baseline build time checking modification times on the shared target.
The translation build watches its full package directory. See [issue 2257](https://github.com/ewe-studios/ewe_platform/issues/2257).

The first inline mount failed because a section wrapper and its sample used the same name.
Give the wrapper and public Calendar separate names. Keep each date name stable for input and focus.

The horizontal scrollbar wrapper uses the month's intrinsic width inside a centered column.
A separate track caps the wrapper to the available width. The three months keep their width.
Use a wheel event to reach each section. The main detail scroll view does not require a tracked handle.

GPUI maps the other wheel axis into a single-axis scroll view by default.
Both nested scroll views can move on one gesture. The April date then leaves the visible page.
An axis-only style keeps the gestures separate. See [issue 2444](https://github.com/ewe-studios/ewe_platform/issues/2444).

The compact card originally showed only the first four dates of March.
A later travel date could stay selected in detail but disappear from the returned card.
Display a short run of dates that contains the selected day.

The first picker run selected January but lost keyboard focus.
The named Back control kept its focus marker before the sample in the desktop tree.
The desktop host now compares all marked controls before and after the update.
It can find the new marker on the month or year selector.
