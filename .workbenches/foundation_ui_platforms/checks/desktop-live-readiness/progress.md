# Desktop live acceptance readiness

## Hosted baseline

Windows Server 2025 runs the default Local and Server cases but rejects their first busy action.
The two files-first Server scenarios time out before the language reply reaches the hold.
The French and Arabic language-first cases and the Local Stories wheel case pass.
The Integration and desktop headless suites pass 42 and 50 checks, respectively.
See [the hosted job](https://github.com/ewe-studios/ewe_platform/actions/runs/49386326494/job/152017268637).

- [Issue #2422](https://github.com/ewe-studios/ewe_platform/issues/2422) tracks the busy desktop action.
- [Issue #2312](https://github.com/ewe-studios/ewe_platform/issues/2312) tracks the Windows Server overlap failure.

## Verification

The original macOS fixture also blocks a control request made before the action arrives.
A fixture-only replay reaches the three-second client timeout without opening a window.
The regression receives Hypertext Transfer Protocol (HTTP) Accepted (202) before the action reaches the hold.
The macOS regression passes in fixture-only mode. Both Explorer acceptance targets compile on that host.

Set `EWE_EXPLORER_REVIEW_POLL_MS` to change the 20 millisecond readiness interval.
The existing `EWE_EXPLORER_DESKTOP_TIMEOUT_SECONDS` sets the upper bound for busy actions.

Hosted Windows verification remains open for the combined desktop repair revision.

## Windows follow-up

The hosted replay passes the ordinary Local and Server cases and the Local Stories wheel case.
The French and Arabic language-first cases also pass.
The files-first probe returns success after the Server records the hold.
The action connection reaches its three-second header deadline before the file probe can run.
See [the repeat job](https://github.com/ewe-studios/ewe_platform/actions/runs/49400208031/job/152050721222).

The verified ordinary cases close [issue #2422](https://github.com/ewe-studios/ewe_platform/issues/2422).
[Issue #2312](https://github.com/ewe-studios/ewe_platform/issues/2312) remains open for both files-first cases.
[Issue #2424](https://github.com/ewe-studios/ewe_platform/issues/2424) tracks worker exposure in the Windows HTTP transport.

A macOS regression starts two blocking reads before it sends the real fixture status request.
With only two task workers, that status request fails at the same three-second interval.
The updated desktop overlap driver reserves capacity for the status and publication requests.
Both macOS fixture checks pass with the updated driver configuration and the same deadlines.
The strict macOS desktop acceptance check passes after the two repairs in [issue #2425](https://github.com/ewe-studios/ewe_platform/issues/2425).
The live French and Arabic cases still need a Windows run of this revision.

## Verified Windows result

The Explorer-only run at `93fcd94b618d610c93ad61b358ba3c1f9415692b` passes on Windows.
The ordinary Local and Server cases pass. The Stories wheel reaches the last case and returns to the gallery.
French and Arabic pass both reply orders in Local and Server modes.
In each files-first case, the service holds the language reply, publishes the file update, and then releases the language reply.
The Windows integration suite passes 42 cases. The desktop headless suite passes 60 cases. Both suites report zero ignored.
[Windows job 152095480427](https://github.com/ewe-studios/ewe_platform/actions/runs/49407054760/job/152095480427)

The exact Windows result closes [issue #2312](https://github.com/ewe-studios/ewe_platform/issues/2312).
[Issue #2424](https://github.com/ewe-studios/ewe_platform/issues/2424) remains open for the general Windows transport.

The same signed revision passes the Linux desktop job on X11 and Wayland.
Each display passes both delivery modes, both reply orders, the Stories wheel case, and 60 desktop headless checks.
[Linux desktop job 152095480481](https://github.com/ewe-studios/ewe_platform/actions/runs/49407054760/job/152095480481)
