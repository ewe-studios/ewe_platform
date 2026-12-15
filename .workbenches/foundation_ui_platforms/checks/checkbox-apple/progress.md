# Apple Checkbox verification

The macOS arm64 Swift renderer suite passes all 12 tests.
The tests cover the mixed flag, named identity, checked activation, and the previous Switch behavior.
The renderer layout test includes Checkbox and builds its native macOS Toggle.

The iPhone simulator build compiles the Swift user interface on arm64.
The dedicated iPhone simulator loads the Stories catalog from the isolated Explorer server.
Live Checkbox interaction and screen reader speech remain open.

See the [check](check.md) and [implementation notes](learnings.md).
