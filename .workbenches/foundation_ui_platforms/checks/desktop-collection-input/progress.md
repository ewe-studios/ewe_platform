# Desktop collection input

The first macOS simulated run reproduces three failures.
The first corrected run passes vertical drag, tree keyboard input, and table selection and sort.
The wide viewport first fails because its padded row takes the viewport width.
The horizontal correction moves the wide row on one axis and leaves fitting content fixed.

The final macOS simulated run passes all five input tests with zero ignored.
The six existing collection checks also pass.
Table loading keeps the active sort and selected key while it rejects a repeated key.

Physical input and live assistive technology remain separate checks.
Programmatic scrollbar positioning still uses the discrete model.
The current Tree selection action addresses visible entries. The DataTable load test uses a named application control.

[Check steps](check.md) · [Findings](learnings.md) · [Issue #2373](https://github.com/ewe-studios/ewe_platform/issues/2373)
