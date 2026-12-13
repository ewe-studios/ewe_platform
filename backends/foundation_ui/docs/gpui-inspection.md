# Inspect a desktop window

Enable `gpui-inspection` on `foundation_ui` to inspect a desktop fixture.
Import `WindowInspector` from `foundation_ui::gpui::inspection`.

Pass the application command to `WindowInspector::launch`.
Find a window with a named element. Retain the returned window identifier for later requests.
Use the same inspector to read named text, measure bounds, send input or capture the window.
The inspector owns the capture directory and application process. Await `shutdown` at the end of the test.

Use `DesktopApplication::inspect` when the test needs the shared window facts from `foundation_inspect`.
Existing native tests can use `foundation_ui_native::infrastructure::testing::desktop` for fixture and server setup.

## Platform observers

Use a graphical session on each host. Run any test that sends input in a session reserved for the test.

| Host | Observer | Prerequisites |
| --- | --- | --- |
| macOS | [Apple observer](../../../mobile/ios/Sources/EweDesktopObserver/main.swift) and [window library](../../../mobile/ios/Sources/EweMacOSObservations/Observations.swift) | Install the Swift compiler. Give the test launcher Accessibility and Screen Recording access. |
| Windows | [PowerShell observer](../src/gpui/inspection/process/windows_observe.ps1) | Run Windows PowerShell (`powershell.exe`) in an interactive desktop session. The observer uses Windows User Interface (UI) Automation. |
| Linux with X11 | [Linux observer](../src/gpui/inspection/linux.rs) and [input helper](../src/gpui/inspection/process/linux_observe.py) | Run the observer and application on the same D-Bus and display session. Install the Assistive Technology Service Provider Interface (AT-SPI), `xprop` and ImageMagick. |
| Linux with Wayland | [Linux observer](../src/gpui/inspection/linux.rs) and [input helper](../src/gpui/inspection/process/linux_observe.py) | Run the observer and application on the same D-Bus and display session. Install AT-SPI, Sway and `grim`. |

For Linux input tests, also install the Python accessibility bindings and `xdotool` for X11 or `wtype` for Wayland.
Use `foundation_ui::gpui::inspection::linux::observe` to inspect an existing Linux process.

## Check the shared runner

Build the native inspection test from the workspace. This checks the public desktop exports.

```sh
cargo test --locked -p foundation_ui_native --features window-inspection-tests,hello-desktop-only --test inspection_spec --no-run
```

Use the [Gallery acceptance plan](../../../.workbenches/ewe_desktop_ui/stories/03-browse-image-gallery/plans/01-show-and-browse-the-gallery.md) for live window tests in local and server modes.
On Linux, `ci/run-desktop-linux.sh` starts an isolated display and the accessibility services. Use one run for X11 and one for Wayland.
The inspector can record text, bounds and Portable Network Graphics (PNG) captures for the selected window.
See the [native test guide](../../foundation_ui_native/docs/usage/testing.md) for fixture setup.
