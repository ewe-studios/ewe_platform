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
