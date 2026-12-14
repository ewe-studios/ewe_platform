# Desktop cancel action findings

The desktop frame decoder accepted the CancelButton node.
Its action table rejected the tap binding before the dialog could mount.
The decoder now registers that tap in the same way as other named buttons.
The desktop frame test checks both the action reference and the event value.

[Issue #2347](https://github.com/ewe-studios/ewe_platform/issues/2347)
