# Android Checkbox notes

The Android decoder uses the property name table for scalar and columnar updates.
The column decoder also needs the Boolean flag in its own type list.

The mixed flag takes precedence over the checked flag.
The native control displays the mixed state and requests a checked value after activation.
The action dispatcher suppresses a duplicate request while the first reply is pending.
[Android issue #2331](https://github.com/ewe-studios/ewe_platform/issues/2331)
