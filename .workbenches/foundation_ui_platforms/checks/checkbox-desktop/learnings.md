# Desktop Checkbox notes

The Rust template macro and the runtime lowerer each recognize shared control names.
Update both lists when a control can appear in an authored template.

The template macro also checks the type of literal Boolean properties.
The mixed flag uses the same literal rules as the checked flag.
[Template issue #2326](https://github.com/ewe-studios/ewe_platform/issues/2326)

The desktop host uses the focused control for keyboard activation.
Pointer and assistive activation send the same named action.
The mixed state requests a checked value. The locked state offers no change action.
