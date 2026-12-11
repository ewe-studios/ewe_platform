# Foundation GPUI

The optional `inspection` feature defines requests and measurements for native desktop window inspection.

On Linux, call `inspection::linux::observe` with the process identifier of a running window.
Run the application and the observer in the same accessibility and display session.
The inspector uses the Assistive Technology Service Provider Interface (AT-SPI) over D-Bus.

- On X11, the inspector uses `xprop` to select a window and ImageMagick to capture it.
- On Wayland, the inspector uses Sway to select a window and `grim` to capture its visible client area.

The inspector checks requested element identifiers, roles, text, and bounds.
It can write a Portable Network Graphics (PNG) screenshot and verify specific pixel colors.
