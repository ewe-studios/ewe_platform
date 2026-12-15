# Desktop cancel action progress

The desktop frame decoder now accepts a tap binding for a CancelButton.
The regression checks that a modal mounts with the named cancel action and its value.

- Linux on Dark Tower passes all six desktop frame tests.
- The isolated Linux source fixture uses base `3001a995657b` and the exact changed decoder and test files.
- The macOS test fails before the fix because the decoder rejects the action binding.
- The macOS full desktop frame suite passes all six tests after the fix.
