# Foundation GPUI

The optional `inspection` feature defines requests and measurements for native desktop window inspection.

Use `inspection::DesktopApplication::launch` to start a desktop application under inspection.
Pass the named elements and optional capture path to `DesktopApplication::inspect`.
The method returns the shared Foundation Inspect window facts.
Keep the window identifier to select the same window in a later request.

Use `inspection::WindowInspector` for one running desktop fixture.
It launches the process and owns a temporary capture directory.
It finds or selects a window, reads named text, measures bounds, captures a PNG, samples a pixel, and presses or types input.
The arguments are element selectors, timeouts, capture paths, and values.
`foundation_ui_native::test_infrastructure::desktop::DesktopApplication` delegates to the same inspector.

On Linux, call `inspection::linux::observe` with the process identifier of a running window.
Run the application and the observer in the same accessibility and display session.
The inspector uses the Assistive Technology Service Provider Interface (AT-SPI) over D-Bus.

- On X11, the inspector uses `xprop` to select a window and ImageMagick to capture it.
- On Wayland, the inspector uses Sway to select a window and `grim` to capture its visible client area.

The inspector checks requested element identifiers, roles, text, and bounds.
It can write a Portable Network Graphics (PNG) screenshot and verify specific pixel colors.
