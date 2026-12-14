# Allocation-only build results

The previous hosted Windows job passes the 146 simulated desktop tests.
The default, application, tasks, and Android device host test runs report TimeField compiler error E0599.
See the [separate Windows record](../desktop-components/check.md#windows-input-and-navigation-follow-up).

A macOS allocation-only check reproduces the missing trait at the same TimeField action.
The check passes after the action uses `String::from`.
The Windows rerun tracks the package result after delivery.
[Issue #2392](https://github.com/ewe-studios/ewe_platform/issues/2392)

macOS passes the four affected native package gates on 15 December 2026.
The default run passes 11 tests. The application run passes 13.
The tasks run passes 55 integration tests and one task binary test.
The Android device host and tasks run passes 55 integration tests, one task binary test, and one device host test.
Four device-dependent tests retain their existing ignored status.
