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

## Run both modes in continuous integration

Continuous integration (CI) registers the Explorer target as a desktop test.
The test starts each mode in a separate process. It requires an exit code of zero and a success receipt for each mode.
Set `EWE_EXPLORER_DESKTOP_TIMEOUT_SECONDS` to change the 90-second limit per mode.
If a child exceeds its limit, the parent stops that child and fails the check.

Use `EWE_EXPLORER_DESKTOP_MODE=all` on an isolated Linux display or an isolated Windows console.
GitHub-hosted runners select both modes automatically. A hosted macOS runner uses the nonactivating panel.
A local macOS run still requires the guarded, single-mode procedure below.

After the candidate reaches the branch on GitHub, select only the Explorer package.

```sh
gh workflow run check.yaml --ref feature/ui-gallery-foundations -f packages=component_explorer
```

The existing workflow runs the selected package on the supported hosts.
The Windows shard uses Windows Server 2025, Microsoft Visual C++ (MSVC), and the pinned Rust toolchain.
The desktop test uses the GPUI Direct3D 11 renderer and reads named controls through Windows UI Automation.
[Prior Windows desktop run on the same runner image](https://github.com/ewe-studios/ewe_platform/actions/runs/48476010394/job/148918928870)

The registered command passes on both Linux displays. Each result includes both success receipts.
The worktree logs are `.gallery-acceptance.local/explorer-desktop/tower-ci-package-{x11,wayland}.log`.
Strict Clippy passes for the Explorer target. The process probe verifies a missing receipt, an error exit, and timeout cleanup.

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
| Windows Server 2025, GitHub-hosted | Pass at registration revision | Pass at registration revision |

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

## Mounted property updates

The first Local replay rejects the language update because the desktop parser expects a placement.
Server mode passes because that path continues to send placements.
[Issue #2284](https://github.com/ewe-studios/ewe_platform/issues/2284)

The decoder now applies placements, text updates, and property updates in frame order.
It accepts scalar and columnar rows, and ignores an update whose node is absent from its original scope.
It rejects an invalid frame before it replaces the current view.
The three windowless tests pass. They cover mixed rows, stale handles, rollback, and vocabulary 13.

With mounted updates enabled, both modes pass in isolated X11 and Wayland and in guarded macOS panels.
The native accessibility service reports Archive and the localized command.
File retains named focus and moves from left to right for Arabic. Restoring English returns the same command.
The Mac guard reports foreground process 13475 throughout both runs. It detects no physical input change.
The panel binary precedes removal of a redundant explicit iterator call. The final source passes the Linux frame tests.

The earlier registration revision passes both modes on hosted Windows and macOS.
A new hosted run must verify the mounted update revision.
[Windows receipts](https://github.com/ewe-studios/ewe_platform/actions/runs/49185156367/job/151312926102) · [macOS receipts](https://github.com/ewe-studios/ewe_platform/actions/runs/49185156367/job/151312926047)

The local logs use `tower-mounted-fixed-{x11,wayland}.log` and `mac-mounted/mac-{local,server}-{focus,acceptance}.log`.

## Live overlap in the owned desktop window

The registered desktop check runs both modes on isolated X11 and Wayland with mounted updates enabled.
Each display passes eight overlap cases. It runs French and Arabic in both reply orders for Local and Server.
Local uses the mounted NativeCore listener. Server uses the same Rust fixture as the native mobile tests.
The window keeps its file selection, private filename, and focused command.
The file row shows Archive after the independent update and after the held reply.
The command moves to the right in Arabic in the same window.

The local failure checks reject an invalid update and a full one-frame queue.
Each error leaves the view intact and detaches the listener.
Closing the successful Local window also removes its listener.

The first Server replay receives a file publication but keeps Notes.
The renderer limited property updates to the stream marker subtree.
A stream now applies property rows to mounted nodes in its owning view.
It still checks the stream's identity before it applies a frame.

The worktree logs use `tower-overlap-reviewed-{x11,wayland}.log`, `tower-overlap-final-malformed.log`, and `tower-overlap-final-overflow.log`.
The recorded SHA-256 hashes match for all 14 desktop, application, and fixture source files used on Dark Tower.
The hosted overlap results below supersede this earlier run.


### Hosted overlap replay

The package-only run checks revision `8504ef56e` of pull request 2265.
Hosted macOS passes all eight language and reply-order cases with the nonactivating AppKit panel.
Hosted Windows passes the sequential checks and the four Local overlap cases.
The four Server overlap cases fail while the live stream is open.
The language-first cases time out reading a response. The files-first cases time out before the held reply receipt.
These logs do not identify a production transport defect. [Issue #2312](https://github.com/ewe-studios/ewe_platform/issues/2312)
The owner Mac remains locked. The separate external guard observes no foreground or input change, and no test panel receipt.

[macOS overlap job](https://github.com/ewe-studios/ewe_platform/actions/runs/49195844511/job/151382368136)
[Windows overlap job](https://github.com/ewe-studios/ewe_platform/actions/runs/49195844511/job/151382368129)

The package runner starts a separate Rust fixture for each Server overlap case.
It waits for the loopback endpoint and bounds the lifetime of both processes.
The fixture exits after the desktop case closes. A missing receipt or nonzero exit fails the test.
To reproduce the original arrangement, run `desktop_acceptance` with `EWE_EXPLORER_DESKTOP_MODE=server`.
Set `EWE_EXPLORER_DESKTOP_SERVER_ORDER` to `language-first` or `files-first`, and set `EWE_EXPLORER_DESKTOP_SERVER_LANGUAGE` to `fr` or `ar`.
Leave `EWE_EXPLORER_DESKTOP_SERVER_ENDPOINT` unset for that run.

### Browser speech on isolated Linux

Chromium and Orca run on a private X11 display in a Linux container.
The test opens the Server case and the generated Local WebAssembly host in separate tabs.
It selects Français and focuses Fichier in each tab.
The Assistive Technology Service Provider Interface (AT-SPI) reports French for the focused button text.
Orca sends Fichier button to Speech Dispatcher. The output goes to a private audio sink.
The system default voice stays active in the first test. The installed Orca code has automatic voice selection disabled.
A second test selects French (`fr-FR`) in the private Orca profile. Speech Dispatcher reports that voice for both utterances.
The worktree keeps `orca.log`, `orca-fr.log`, the two `browser-*-french-voice.wav` recordings and screenshots.
See `.gallery-acceptance.local/explorer-speech/`.

### Windows fixture requests

The [Windows replay](https://github.com/ewe-studios/ewe_platform/actions/runs/49233658867/job/151472220504) checks revision `61c01fc86`.
Both ordinary modes, four Local overlap cases and two Server language-first cases pass.
Both Server files-first cases time out at the `language-held` request.
The fixture reports the held language reply 57 and 69 milliseconds after the respective timeouts.

The supervisor now sends each control request to the Rust fixture.
The desktop process sends its own language action and receives the live file stream.
The supervisor confirms the exact request name only after a successful response.
The original single-process reproduction remains available without the supervisor.

Dark Tower passes all eight overlap cases on X11 and all eight on Wayland with the supervisor.
Each display also passes both ordinary modes. Strict Clippy passes for the desktop acceptance target.
See `.gallery-acceptance.local/explorer-desktop/{x11-ci,wayland-pass,probes-lint}.log` in the accessibility checkout.
Windows still requires a replay with the supervisor. [Issue #2312](https://github.com/ewe-studios/ewe_platform/issues/2312)

### Native desktop speech

The saved Story 01 application runs on an isolated X11 display on Dark Tower.
The first Local test uses the screen reader default voice.
The next test uses a French locale and a private audio device.
In both Local and Server modes, the user selects French and focuses the command.
Orca reports the exact command `Fichier` and role `bouton`.
Speech Dispatcher selects `French (France)` and language `fr-fr`.
Both recordings contain audio. This test checks a configured French voice.
Automatic per-control voice selection remains open. [Issue #2267](https://github.com/ewe-studios/ewe_platform/issues/2267)

The accessibility checkout stores the recordings under `.gallery-acceptance.local/explorer-speech/`.
See `local-private.xf1Hy62c` and `server-private.9TYnFhVQ` for `orca.log`, `speech-receipt`, `french.wav` and `french.png`.

### Linux speech while the command keeps focus

Dark Tower runs the focused-command case on both private displays.
The test gives File focus before the file update and the French language action.
It checks the same focus handle after both updates. Enter then opens the menu once.
Orca announces File, then Fichier. Speech Dispatcher selects French (France) and sends Fichier to the synthesizer.

The speech run uses a temporary copy of the desktop acceptance test.
It waits four seconds before and after the French action so that the screen reader can finish.
The application code and assertions stay the same.
The regular test runs separately without these pauses.
The temporary patch is `.gallery-acceptance.local/explorer-desktop/pace-only.diff` in the accessibility checkout.

| Display | Mode | Fichier in the Orca log | Nonzero samples | Recording folder |
| --- | --- | --- | ---: | --- |
| X11 | Local | 16:10:46.651787 | 40,786 | `local-x11-direct.zBK1MtPw` |
| X11 | Server | 16:11:28.413801 | 40,786 | `server-x11-direct.gNQCZoex` |
| Wayland | Local | 16:08:33.876450 | 40,778 | `local-wayland-direct.S6JugYzk` |
| Wayland | Server | 16:09:40.227203 | 40,778 | `server-wayland-direct.Em45HNmA` |

All times use Hong Kong time on 14 December 2026.
Each folder under `.gallery-acceptance.local/explorer-speech/` contains `orca.log`, `speech-logs/speech-dispatcher.log`, `explorer.log`, and the recording.
The two-second `fichier.wav` segment starts at the first French command announcement in `french.wav`.
The sample count checks for silence. The two speech logs identify the utterance and language.
The private audio service needs forced cleanup after recording. That service runs outside the application.

### Chromium speech while the command keeps focus

Dark Tower runs Chromium 152.0.7977.82, Orca 50.2, Speech Dispatcher 0.12.1 and eSpeak NG 1.52.0.
Both Rust language tests pass on 14 December 2026. Times use Hong Kong time.

| Mode | File in English | Fichier in French | Nonzero samples | Recording folder |
| --- | --- | --- | ---: | --- |
| Local | 16:22:38.112142 | 16:22:54.071421 | 40,806 | `local-browser-direct.kFHh8EoB` |
| Server | 16:23:45.401549 | 16:24:01.384861 | 40,748 | `server-browser-direct.sFGWcpcO` |

Use the following procedure to repeat the checks.

1. Build the [Local web application](../../../../backends/foundation_ui/examples/component_explorer/README.md) with `ewe_ui build --target web`.
2. Start a private X11 display with Xvfb, Openbox and a separate message bus through `dbus-run-session`.
3. Use new home, runtime and configuration directories. Set `TMPDIR` to the short private runtime path for Chromium sockets.
4. Create a private PipeWire sink named `ewe_story01`. Record its monitor with `parec`.
5. Start private Speech Dispatcher with `AudioOutputMethod "pipewire"` and `LogLevel 5`.
6. Set `LANG=fr_FR.UTF-8`, `LC_ALL=fr_FR.UTF-8`, `NO_AT_BRIDGE=0` and `GSETTINGS_BACKEND=keyfile` in that session.
7. Run `gsettings set org.gnome.Orca.Document:/org/gnome/orca/default/document/ say-all-on-load false`. Start Orca with `--debug --debug-file orca.log`.
8. Use a fresh Chromium profile with `translate.enabled=false` and `intl.accept_languages=fr-FR,fr,en,en-US`.
9. Add `--force-renderer-accessibility`, `--disable-features=Translate` and `--password-store=basic` to the test browser arguments. Use no personal profile or credentials.
10. In the temporary test copy, pause for 16 seconds before Tab, before the French action and after the focus assertion.
11. Run the two Rust tests below. Use a fresh private session for each test.
12. Confirm the File button keeps focus through the file update and the change to Fichier. Check that the menu opens once.
13. Match both Orca utterances to their languages. Check that the output module receives Fichier and reports audio between start and end.
14. Check two seconds of recorded audio from the French utterance. Stop the private services and discard the temporary test edits.

```sh
export PRIMAL_TEST_HEADFUL=1
cargo test --locked --profile uat -p component_explorer --test acceptance \
  browser::language_cases_use_the_installed_web_application -- --exact --ignored --test-threads=1
cargo test --locked --profile uat -p component_explorer --test acceptance \
  browser::language_cases_use_the_explorer_document_and_actions -- --exact --ignored --test-threads=1
```

The Rust test uses Tab to focus File. It dispatches the French action without moving keyboard focus.
The recording covers this profile. Continuous page narration can suppress focus events.
The extra pauses apply only to the speech check. The application and ordinary test deadlines stay unchanged.
The accessibility checkout retains `.gallery-acceptance.local/explorer-desktop/browser-pace.diff` and the two recording folders under `.gallery-acceptance.local/explorer-speech/`.
