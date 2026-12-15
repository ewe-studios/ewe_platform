# Desktop Explorer results

The first application check finds zero named Story cards in Local and Server modes.
The next check opens all 28 named workflow cards in each mode and returns to Stories.
The Local check also keeps the accepted search query after the case visit.

The named Share sample preserves the original access on cancel.
It stores only the accepted sample access and note.
The test does not send a file or invitation.

The new Collections, Dialogs, and Messages action checks pass in the application dispatch suite.

## Named outcomes

| Family | Panel outcomes in each mode | Story outcomes in each mode |
| --- | ---: | ---: |
| Collections | 8 | 3 |
| Dialogs and feedback | 12 | 3 |
| Messages and documents | 8 | 3 |

The Local and signed Server checks open all 28 workflow cards and exercise the nine family cases.
Each family panel has a named effect and a reset where its state changes.

The desktop viewport checks load one later DataTable batch through the wheel.
They keep the selected key through sort, and they return the VirtualList to row 50 after a Top request.
The wide scrollbar keeps the same row position when both bars move to new edges.
Empty and List search use named recovery controls. Tree opens the selected file menu through the keyboard.

The live clipboard check reads only the simulated clipboard.
A retry keeps the edited message draft. A two-chunk reply keeps the earlier reading row at its vertical position.

## Exact candidate verification

Dark Tower Linux passes 50 simulated desktop tests and 44 Integration tests.
The Linux integration command enables the desktop feature. No tests are ignored.
The archive verifies 142 source and fixture files before the build.
Its SHA-256 digest is `2eb3c2c8c59b0994e05315f5bec89f4c71800dbecd7b1a72c243f4dac405a9b9`.

macOS passes all 42 default Integration tests and all 50 simulated desktop tests. No tests are ignored.
The macOS live acceptance target compiles with `--no-run`.
The capture sweep is available for the separate review. No review window was opened for this verification.
The extra Linux live acceptance compile exhausts space in the isolated fixture while building the native static archive.
The Linux simulated desktop and Integration results above are complete.

## Native visual corrections

Reviewed the dark macOS capture at signed application revision `c60c0c8d9eef`.
The sweep recorded all 28 owned component details and nine workflow details.
The Share modal and access menu have separate captures in the same sweep.

| Review area | Evidence and correction |
| --- | --- |
| Share | Dark text on a dark modal made the form hard to read. Add a contrasting foreground and the approved file, recipient, access, note and action rows. Open the same named sample form from the gallery and detail. [#2413](https://github.com/ewe-studios/ewe_platform/issues/2413) |
| Stories | Nine workflow details used a white surface in dark mode. Apply the native theme. Give each case a short title and description. Preserve the selected category and existing route on Back. [#2414](https://github.com/ewe-studios/ewe_platform/issues/2414) |
| Component details | Collection cells touched and short control widths hid sample structure. Give the collection rail and message edit areas usable widths. Preserve the named scroll and row actions. |

The visual source is [the Share design](../../design/share/desktop.png) and
[the Stories design](../../design/stories/gallery.png). The coordinated capture
sweep must verify the new light and dark layouts after the behavior tests pass.

The second dark macOS sweep captured all 84 component details and all 28
workflow details at 1320 by 1000 and 640 by 760 pixels. The Share form and
access menu fit in both windows. The file, recipient, note, Cancel and Share
stay visible. The capture also showed a joined sentence and a tight access
chevron. Use one localized notice sentence and add space around the chevron.

The first corrected Linux snapshot passes all 59 simulated desktop checks.
Integration finds an assertion that scans the entire wire tree for the words
Product updates. The words now name a separate Story card. Scope the check to
the named Switch detail. Its targeted macOS rerun passes.
### Verified desktop results

The corrected source snapshot passes 44 integration and 60 simulated desktop
tests on macOS and Dark Tower Linux. No test is ignored. Both hosts use
`desktop-headless-acceptance` for the two Explorer targets. All 39 changed
runtime, test and asset paths have matching SHA-256 file hashes.

The Mac review recaptures 84 components and 28 Stories in each of two dark
desktop windows. The window sizes are 1320 by 1000 and 640 by 760 pixels.
Share and its access menu stay readable in both sizes. Both capture runs verify
all 47 scoped source and record hashes before releasing the window.

A separate Mac review opens a 1320 by 1000 light window from signed revision
`a689211b4e1575e0248d0e48c419a4b7525cf7e5`. It verifies all 84 components,
all 28 Stories and both Share layouts in 146 images. The launch selects
the light appearance for that process. Linux and Windows keep their
separate test evidence.

### Earlier Windows snapshot

The Windows jobs use signed revision `c60c0c8d9eef7a240522f2cdef835cbc481da6cf`.
The [native job](https://github.com/ewe-studios/ewe_platform/actions/runs/49386326494/job/152017268756)
passes 81 Language, 67 Visual and 43 integration tests. It also passes the
two Hello, four Greeting and three inspection tests. All four regular package
feature sets pass. Three hardware cases remain ignored in the Android feature set.

The [Explorer job](https://github.com/ewe-studios/ewe_platform/actions/runs/49386326494/job/152017268637)
passes 42 regular integration and 50 simulated desktop tests. Its isolated
live acceptance target fails in four child runs. The Local and Server
language cases report an unavailable action. French and Arabic files-first
runs time out before the held reply reaches the probe. Both language-first
cases and the Stories scroll case pass.

At the same earlier revision, the [hosted Linux desktop job](https://github.com/ewe-studios/ewe_platform/actions/runs/49386326494/job/152017268608)
passes both X11 and Wayland sessions. Each session passes all four locale and
overlap-order cases, the Local and Server language cases, the Stories scroll
case and 50 simulated Explorer tests.

## Explorer lint repair

The [hosted package check](https://github.com/ewe-studios/ewe_platform/actions/runs/49386326494/job/152018334506)
reports 49 unique lint sites at the earlier Phase 2 revision.
See [issue 2420](https://github.com/ewe-studios/ewe_platform/issues/2420).

The strict macOS Clippy command passes all targets and all features.
The source fixture includes the signed Windows harness repair `a689211b4e15`.
The application and test changes preserve each named action and case.

After the lint repair, macOS passes 44 integration and 60 simulated desktop
tests with zero ignored. The behavior run uses the assigned worktree and the
initial native lint changes. The later native lint work has its own checks.

### Hosted Explorer lint verification

The [Linux package job](https://github.com/ewe-studios/ewe_platform/actions/runs/49400208031/job/152051783870)
passes formatting and strict Clippy at signed revision
`a3a79821d68cf020eaadf42cfacbccf8c8bd46a9`.

The [desktop job](https://github.com/ewe-studios/ewe_platform/actions/runs/49400208031/job/152050721282)
passes in X11 and Wayland at the same revision. Each session passes 60 simulated
tests with zero ignored cases. Each live run passes Local and Server language
cases, the Stories wheel case, and both French and Arabic overlap orders.

### Hosted Linux package time limit

The regular Linux package test passes all 42 integration cases.
The runner reaches the 60-minute job limit as Cargo Hack starts variant 17 of 23.
The finished invocations report 1,019 passes and zero test failures.
This count includes repeated tests across feature variants.

[Issue 2426](https://github.com/ewe-studios/ewe_platform/issues/2426) records the job budget.
Four remaining variants enable the simulated desktop tests. The first
all-feature run takes 474 seconds with cold build work. Three other variants
have an observed upper duration of 103 seconds. Adding this allowance to the
elapsed 60 minutes gives approximately 97 minutes. Set the Explorer job limit
to 105 minutes and keep the full powerset, strict lint and both desktop suites.

A local Plan run checks the new value in all three operating system matrices.
The native package stays at 60 minutes. All other Plan outputs stay identical.

### Verify the 105-minute package limit, 15 December 2026

The hosted Plan assigns 105 minutes to Component Explorer at signed revision
`d938b403263f265bec2495dfbbfd879078b3707a`.
The Linux package job passes in 89 minutes and 45 seconds.
Its test step passes all 23 feature combinations in 76 minutes and 11 seconds.
The build, strict Clippy, test, and WebAssembly steps pass.
[Hosted Linux package job](https://github.com/ewe-studios/ewe_platform/actions/runs/49418407839/job/152133956332)

The full workflow passes. [Issue #2426](https://github.com/ewe-studios/ewe_platform/issues/2426) is closed.
