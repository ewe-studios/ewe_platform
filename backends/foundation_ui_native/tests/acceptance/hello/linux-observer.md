# Observe Hello on Linux

Run both desktop Hello scenarios in an X11 session and a Wayland session.
The Rust observer uses the Assistive Technology Service Provider Interface (AT-SPI) through D-Bus.
On Ubuntu, install `at-spi2-core` and `dbus-x11`.

## Prepare the display

- For X11, start a window manager that publishes the client list. Openbox works with the X virtual framebuffer (Xvfb).
  Install `x11-utils` for `xprop`. Install ImageMagick for window capture.
  Set `DISPLAY` and `XDG_SESSION_TYPE=x11`. Clear `WAYLAND_DISPLAY`.
- For Wayland, use a Sway session with `swaymsg` and `grim`.
  Set `SWAYSOCK`, `WAYLAND_DISPLAY`, and `XDG_SESSION_TYPE=wayland`.
  Keep the test window visible on its workspace. The observer captures the client area reported by the compositor.

Run the following commands in one D-Bus session with the display ready.
Enable accessibility before launching the application.

```sh
gdbus call --session \
  --dest org.a11y.Bus \
  --object-path /org/a11y/bus \
  --method org.freedesktop.DBus.Properties.Set \
  org.a11y.Status IsEnabled '<true>'

cargo test --locked --profile uat -p foundation_ui_native \
  --features hello-desktop-only --test hello_spec -- \
  --test-threads=1 --nocapture

cargo test --locked --profile uat -p foundation_ui_native \
  --features window-inspection-tests,hello-desktop-only --test inspection_spec -- \
  --test-threads=1 --nocapture
```

Set `EWE_DESKTOP_HELLO_SCREENSHOT` to a new path for the local capture.
Set `EWE_HELLO_SERVER_CAPTURES` to an existing output directory for the remote captures.
Use different output paths for the two display sessions.

The observer selects the accessibility window by process ID and title.
It matches that window to an X11 resource identifier or a Sway container identifier.
The remote scenario retains that identifier from startup artwork through its streamed update.
The observer reads the labels and bounds from the same accessibility window in both display sessions.

[AT-SPI element identifiers](https://gnome.pages.gitlab.gnome.org/gtk/atspi2/method.Accessible.get_accessible_id.html) · [AT-SPI window bounds](https://gnome.pages.gitlab.gnome.org/gtk/atspi2/libatspi/method.Component.get_extents.html)

## Verification status

The observer passes a live native toolkit fixture on both X11 and Sway.
It captures the startup artwork and reads both named labels and their bounds.
It follows the update in the original window and rejects a different window identifier.
The first hosted GPUI run finds the named labels and captures the remote startup artwork.
The labels expose no text because the renderer sets their label and omits their displayed value.
The renderer now supplies both fields. The local case checks the text and bounds of the named label.
Both Hello cases pass on X11 and Wayland at `f7ec3f4c2`.
Each display session saves four captures. The initial and updated captures differ only in the lower greeting area.
[Desktop label issue](https://github.com/ewe-studios/ewe_platform/issues/1817) · [Hosted Linux check](https://github.com/ewe-studios/ewe_platform/actions/runs/48469470422/job/148892144250) · [Window captures](https://github.com/ewe-studios/ewe_platform/actions/runs/48469470422/artifacts/16366027088)
