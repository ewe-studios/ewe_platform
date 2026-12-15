# Apple Checkbox notes

The Apple column decoder needs a Boolean case for the mixed flag.
A flag value outside zero or one produces a frame error.

The native Toggle presents a mixed state when its sources include selected and clear values.
The Apple host preserves the name and sends one checked value for each accepted change.
[Apple issue #2332](https://github.com/ewe-studios/ewe_platform/issues/2332)
