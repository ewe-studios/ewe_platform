# Checkbox browser verification

## Completed

- Both shared Checkbox tests pass on macOS with the `components` feature.
- Both shared Button tests pass on the same macOS test executable.
- Runtime generation updates four browser scripts. The generated executable accepts all four with `--check`.

- The source browser tests pass 45 of 45 cases on macOS with Node.js.
- The frame test checks `input[type=checkbox]`, the accessible name, mixed state, checked state, and disabled state.
- The action test checks Boolean values and rejects a disabled request.

## In progress

- Run the Component Explorer Chromium checks in local and server modes.
- Record browser and accessibility results after the runtime bundle is generated.

## Next

1. Run the two catalog acceptance tests with Chromium.
2. Check the accessible checked state for All files after selecting Notes.
3. Record the result and any screenshot path here.
