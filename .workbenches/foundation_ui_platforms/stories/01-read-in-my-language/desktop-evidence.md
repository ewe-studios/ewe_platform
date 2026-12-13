# Story 01 desktop evidence

The [desktop acceptance target](../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/desktop.rs) opens a native GPUI window in each mode.
GPUI is the desktop user interface library. It owns the window, focus and keyboard dispatch.

The test invokes registered actions inside the test process. It sends Enter to the owned window.
The operating system accessibility observer reads controls by name. Its request contains no input steps.
The test path opens the window without a request to activate the application.
It sends no global mouse or keyboard events.

Local mode uses the in-process action registry.
Server mode opens the production Explorer application on a fixture loopback address.
It uses the native framing handshake over Hypertext Transfer Protocol (HTTP).
The test starts and stops its own server.

## Run the target

Use the assigned checkout, the configured Cargo storage and an isolated graphical session.
On Linux, start a separate X11 server with Xvfb or a separate Wayland compositor with Sway.
Start an accessibility session for that display.
Use the guarded procedure below for macOS.
On Windows, use a signed-in interactive console session.

```sh
EWE_EXPLORER_DESKTOP_MODE=local cargo test --locked --profile uat \
  -p component_explorer --no-default-features --features desktop-acceptance --test desktop_acceptance
EWE_EXPLORER_DESKTOP_MODE=server cargo test --locked --profile uat \
  -p component_explorer --no-default-features --features desktop-acceptance --test desktop_acceptance
```

Set `$env:EWE_EXPLORER_DESKTOP_MODE = 'local'` in PowerShell before the first Windows command.
Set the value to `'server'` before the second command.

## Desktop results

The initial native run rejects portable heading, scroll and padding data.
The desktop renderer fix allows the catalog and case views to mount. [Issue #2263](https://github.com/ewe-studios/ewe_platform/issues/2263)

| Display | Local | Server |
| --- | --- | --- |
| X11, isolated Xvfb and Openbox | Pass | Pass |
| Wayland, isolated Sway and software rendering | Pass | Pass |
| macOS, nonactivating AppKit panel | Pass | Pass |
| macOS, normal application window | Open | Open |
| Windows interactive console | No verified guest session | No verified guest session |

The four Linux runs and both macOS panel runs cover all seven cases. They include English, French and Arabic accessible command names.
The tests check the GPUI focus handle after the list and language changes. Enter opens the menu once.
The accessibility service reports the Japanese count and selected photo, private filenames and the French fallback.

The concurrent-list case applies the list update and language change in sequence.
It verifies retained state. Two operations that overlap still require separate evidence.
The accessibility bounds show the command move from x=20 to x=1361 on X11.
On Wayland, it moves from x=20 to x=1359.
Both modes return the command to x=20 when English is restored.
The tests measure position within an isolated display with a width of 1440 pixels.

The tests read the accessible name. Spoken output requires a screen reader.
The GPUI adapter has no per-element accessibility language setter. [Issue #2267](https://github.com/ewe-studios/ewe_platform/issues/2267)

### macOS panel

The normal macOS window attempt activated the test process. The guard stopped that process.
Normal application window coverage stays open. [Issue #2269](https://github.com/ewe-studios/ewe_platform/issues/2269)

The guarded path uses an AppKit accessory application and a nonactivating panel.
The read-only observer matches the panel at layer 101 by process, bounds and unique window identity.
The guard observes the foreground application and physical input until the process exits.
It stops the owned process if either changes.
Each run requires an explicit scenario completion message and a successful exit.

Build the same test with `--no-run`. Use its printed executable path with the guard.
The guard sets `EWE_EXPLORER_MAC_PANEL=1` and selects Local or Server mode.
The acceptance runner rejects macOS launch without this explicit panel flag.

```sh
python3 .gallery-acceptance.local/explorer-desktop/mac-proof.py "$test_executable" local
python3 .gallery-acceptance.local/explorer-desktop/mac-proof.py "$test_executable" server
```

Both modes measured the current command at x=997 in English, x=2438 in Arabic and x=997 after restoring English.
The foreground process stayed at 13475 throughout both runs. The guard detected no physical input change.
The logs are `mac-local-focus.log`, `mac-local-acceptance.log`, `mac-server-focus.log` and `mac-server-acceptance.log`.

### Native test logs

The local log directory is `.gallery-acceptance.local/explorer-desktop/`.
The four Linux run logs are `tower-x11-local-final.log`, `tower-x11-server-final.log`, `tower-wayland-local-final.log` and `tower-wayland-server-final.log`.

## Frame compatibility

The separate `desktop_language` test starts no window.
It decodes the same view with the current vocabulary and vocabulary 13.
The older frame keeps the headings, scroll, padding and private name after the language properties are filtered.

```sh
cargo test --locked --profile uat -p foundation_ui_native \
  --no-default-features --features desktop --test desktop_language
```

Dark Tower passes the single frame test. Its log is `tower-frame-final.log`.
