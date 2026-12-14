# Desktop Settings and Forms findings

## Check both desktop container placement paths

The first Radio test fails because the portable frame has no desktop Radio node.
The typed Radio node preserves the option name, current state, and selection value.
Select, Combobox, Command, and Toolbar also need a container rule.
Both initial child mounting and later named placement use the same rule.

## Retain the values supported by each host

Desktop uses the extended wire vocabulary. Native mobile keeps version 15.
The JavaScript (JS) vocabulary must match the Rust node and property tables.
The full wire test covers both the previous versions and the new entries.

## Keep input state and action eligibility together

A disabled field keeps its value and label. The desktop host skips its focus and edit handlers.
A mixed macOS Checkbox requires numeric accessibility value 2. The adapter otherwise maps it to a true Boolean.
A cancelled speech attempt releases its identity. A later result can only commit for the active attempt.


## Keep Slider steps on the configured grid

The maximum can be between two step points. Subtraction from that maximum can skip a valid point.
Find the previous grid point from the lower bound. For a step of three, ten moves down to nine.
Keep pointer previews separate from the accepted value. Release submits one changed value.

## Keep the numeric value independent of the track position

A logarithmic track changes the distance between values. It does not change the step in value units.
Measure one track for both endpoints. Select the closer enabled thumb before drag and keep that thumb until release.

## Keep focus within the active control

The picker uses the trigger action to open or close. It does not make a local copy of application state.
Radio groups skip disabled options and keep one tab stop. The toolbar uses its own axis and reading direction.
The old focus belongs to the old frame. Capture it before a pushed frame removes a focused picker item.

## Preserve ranges on older desktop clients

Version 16 supports each slider endpoint. Use a stack to keep the children when it receives a version 17 range.
