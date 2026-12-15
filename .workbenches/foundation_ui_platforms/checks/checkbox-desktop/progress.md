# Desktop Checkbox verification

The macOS arm64 desktop integration target passes all 14 tests.
The new test verifies the mixed Checkbox, a checked activation, and the locked Checkbox.
The two previous Switch tests also pass.

Before the desktop change, the frame test fails because the parser rejects the Checkbox node.
The runtime accepts the frame after the desktop change.

The graphical role and action compile in the desktop host.
The host shows only authored node text. The accessibility name stays on the control.
Against the Explorer dark canvas, the focus border has a 7.47:1 contrast.
The checked fill has a 3.27:1 contrast against that canvas.
The white mark has a 5.09:1 contrast against the dark checked fill.
A live display still needs to verify the accessible state, pointer and keyboard behavior, and speech.

See the [check](check.md) and [implementation notes](learnings.md).
