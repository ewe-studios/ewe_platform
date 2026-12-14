# Verify rapid thumbnail selection

The [selection plan](../../stories/03-browse-image-gallery/plans/01-show-and-browse-the-gallery.md#rapid-thumbnail-selection) covers [issue 2212](https://github.com/ewe-studios/ewe_platform/issues/2212).
The [design](../../stories/03-browse-image-gallery/design/rapid-selection.md) shows the expected pictures.
Run the checks in a headless Chromium session with the worktree browser assets.

## Keep only the last value

The framework test holds a Rust action until the browser sends all clicks.
The test uses a loopback server and the production browser runtime.
It checks the exact sequence of values received by the server.

| During the hold | After release |
| --- | --- |
| Click a normal Save button twice. | Only the first save runs. The second reports Busy. |
| Select two more values. | Only the last value follows the first action. Its current control can have a different name. |
| Remove the last value. | The browser drops the selection. |
| Replace the view with another named view. | The new view receives no replay. |
| Fail the first action. | The browser reports the failure and runs the last selection. |

## Check the Gallery

Start with Coast. Click Forest and Dunes without waiting for an intermediate update.
Return to the old selection during another change.
Finally send three selections. Each sequence includes a click on a source badge.
Check the decoded image, its title, the marker and its source before and after reload.
Repeat the same steps in Local and Remote modes.

## Measure visible changes

The performance test uses the Chrome DevTools Protocol (CDP).
One phase measures ordinary clicks. Another measures consecutive clicks.
Both use the same browser profile and the same private pictures.
The rapid phase times the complete sequence and the interval from the final click.
Both intervals end when the requested picture has decoded and is visible.
The test measures processor time across the browser processes and samples their resident memory.
Shared memory can count more than once. A sample can miss a short peak.

## Check a partial thumbnail list

A virtual group displays part of a longer list.
The first reply can move the pending selection outside this list.
The browser can still send that value through the same named group.
A disabled target or a change to the group name cancels delivery.
The Gallery checks the complete list. A deleted picture cannot replace the valid selection.

## Repeat the checks

Set `PRIMAL_TEST_HEADFUL=0` and set `PRIMAL_TEST_CHROMIUM_BIN` to the Chrome executable.
Use the configured workspace target and pinned browser binding tool.

```sh
cargo test --locked --offline --profile uat -p foundation_ui_native --features test-infrastructure --test integration latest_input -- --ignored --nocapture --test-threads=1
cargo test --locked --offline --profile uat -p ui_gallery --test units
target/uat/ewe_ui browser-prepare --manifest-path backends/foundation_ui_native/examples/ui_gallery/Cargo.toml --offline
cargo test --locked --offline --profile uat -p ui_gallery --features browser-tests --test gallery_spec -- --test-threads=1
```

## macOS results on 14 December 2026

The first Local run failed to decode the final picture before the change.
The first Remote run passed. The held Rust check then reproduced Busy while the first action was active.
The updated build passes all eight held action cases.
Both focused Gallery checks pass, including all six reloads.

| Check | Result |
| --- | --- |
| Gallery unit tests | 12 passed. The saved selection survives a window change. A deleted item cannot replace the current selection. |
| Embedded runtime tests | 4 passed. |
| Shared media route tests | 2 passed. |
| Clippy with warnings as errors | The Gallery tests and the shared integration target pass. |

The worktree keeps the logs and captures in `.gallery-acceptance.local/rapid-2212/`.
The files `held-labelled-red.log` and `rapid-red.log` record the earlier behavior.
The files `held-virtual.log`, `rapid-focused.log` and `units-window.log` record the changes.
The `captures/rapid-*.png` images show the three sequences in each mode.

## Check a press during a view update

The first performance run lost the last Remote selection. The second lost a Local selection.
On the second run, the requested title was Coast. The title, marker and main image stayed on Dunes.
The browser reported no application error.

The Rust check sends a mouse press through CDP and holds the mouse down.
It releases the first server reply. The page replaces the button at the same coordinates.
Releasing the mouse then sent no click to the replacement.

The shared browser host now checks for a release over the same live choice.
Only a primary mouse press on an opted-in control can use this path.
The original button must be disconnected. The current view, group, action and value must match.
The host checks the actual release point. Touch and keyboard input keep the browser behavior.

The check now covers eight additional cases.
A release on the same choice produces one action.
Releasing outside, dragging to another choice, changing the value or disabling or removing the choice produces no action.
Replacing the named view or group also cancels the press.
The following Done request confirms that no duplicate selection remains.
The sixteen held cases pass. See `split-red.log` and `split-complete.log`.

## First combined run

The initial combined run passed 128 of 131 cases in 695.65 seconds.
A separate run of the same three cases passed in 27.20 seconds with the same binary and time limits.

| Case | First result |
| --- | --- |
| Local startup failure and retry | The first File click after retry did not open the menu. |
| Remote two-tab use | The Green image control stayed hidden. |
| Remote message expiry | The message remained visible for 3.045 seconds. |

Both rapid selection cases and all four arrow checks passed in that run.
The later performance check identified the separate press and release problem.
See `combined-suite.log`, `follow-up.log`, `performance-loaded.log` and `perf-2.log`.

## Final performance run

Run a private Gallery server from the same build. Set `GALLERY_PERF_PORTS` to its loopback port.
Set `GALLERY_PERF_OUTPUT` to a private directory in the worktree.
Use this command on macOS.

```sh
GALLERY_PERF_MODES=local,remote GALLERY_PERF_SAMPLES=20 GALLERY_PERF_RELOADS=1 \
cargo test --locked --offline --profile uat -p ui_gallery --features browser-tests --test gallery_performance -- --ignored --nocapture --test-threads=1
```

Chrome 158.0.8127.108 ran headless at 1440 by 960 pixels.
The test used a fresh profile for each mode.
The table shows the median and the 95th percentile in milliseconds.
The time includes dispatch and ends at the decoded visible picture.

| Input | Samples per mode | Local median | Local 95th | Remote median | Remote 95th |
| --- | ---: | ---: | ---: | ---: | ---: |
| Image center | 20 | 61.89 | 77.18 | 61.76 | 69.86 |
| Previous | 20 | 63.41 | 65.06 | 63.93 | 65.82 |
| Alternating thumbnail points | 40 | 70.74 | 73.88 | 70.11 | 73.23 |
| Final click in a burst | 40 | 60.36 | 73.42 | 60.09 | 73.34 |
| All three clicks in a burst | 40 | 73.40 | 87.31 | 73.18 | 87.00 |

Each burst selects Forest, the starting picture and then the other picture.
The starting picture alternates between Coast and Dunes.
All 80 bursts reached the last picture without an application error.
The two burst rows use the same actions.

| Workload | Local processor share | Local peak bytes | Remote processor share | Remote peak bytes |
| --- | ---: | ---: | ---: | ---: |
| Ordinary input | 2.57% | 1,230,274,560 | 3.23% | 1,239,171,072 |
| Bursts | 4.76% | 1,312,030,720 | 4.80% | 1,316,241,408 |

Processor share uses the capacity of all ten logical cores.
Peak bytes are the largest sampled sum of resident memory across the browser processes.
The burst phase follows the ordinary phase in the same session. The difference does not isolate the cost of the input policy.

Each reload entry is one observation in milliseconds. Repeat these checks before setting a performance limit.

| Startup | Local | Remote |
| --- | ---: | ---: |
| Fresh empty profile to ready | 171.81 | 324.64 |
| Empty reload to ready | 86.09 | 132.89 |
| Populated reload to ready | 130.38 | 203.34 |
| Populated reload to first decoded image | 151.58 | 249.48 |
| Browser restart with cleared request cache to first decoded image | 302.74 | 253.36 |

The files `perf-split.log` and `perf-split-load.log` record these samples and the machine load.
The run took 37.08 seconds. Earlier runs used more heavily loaded hosts and a different build.
The measurements do not establish an improvement against those runs.

## Confirm the browser keeps its pictures

A private browser profile imported Red on a copy of the former manual server.
The test closed the browser and replaced that host on the same private loopback port.
The same profile displayed Red after separate Local and Remote browser restarts.
The new build uses the four prepared assets without any reset code.
The check used no existing user profile. See `upgrade.log` and `manual/hashes`.

## Serial verification

[Issue 2282](https://github.com/ewe-studios/ewe_platform/issues/2282) tracks the failures in the initial run under heavy load.
The next run starts when three consecutive processor samples each show at least 60 percent idle capacity.
The command keeps the same time limits and uses one test thread.
The files `spec-hash`, `final-load.log`, `final-suite.log` and `final-captures/` record the executable, load, results and screenshots.

The final run passed all 131 checks with none skipped in 558.24 seconds.
All three earlier failures passed again. Both rapid cases and four arrow cases passed.
The executable digest stayed the same during the run.
The machine load varied after launch. This result does not establish a timing limit.

The manual host on port 54682 now serves the verified binary and four assets on the same origin.
Both modes returned status 200 with opener policy `same-origin` and embedder policy `require-corp`.
The four served files match the prepared hashes. The served runtime matches the checked bundle byte for byte.
The former release remains available for rollback. The separate host on port 64085 stayed running.
