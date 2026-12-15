# Android Checkbox verification

The Android core suite passes all 25 tests on macOS arm64 with the pinned Java tools.
The Compose unit suite passes all nine tests with the pinned Android software development kit (SDK).

The new tests check the mixed flag in both frame encodings.
They also check mixed-state rendering, stable names, and locked and duplicate requests.
A separate test verifies that failure and cancellation release the pending change.
The Switch checks pass.
The tests start no Android device. The live Explorer check still needs a device session.

See the [check](check.md) and the [implementation notes](learnings.md).
