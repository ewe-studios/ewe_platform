# Native desktop lint verification

The hosted Linux job reports unreadable literals, similar names, and a mutable launch binding.
A separate signed change corrects the launch binding.
The first isolated run reaches 96 more diagnostics after the initial desktop repairs.
The task lint repairs land separately. The diagnostics then reach the acceptance targets.

The strict all-feature and all-target command passes on the Linux Tower fixture.
The matching source list includes the signed task fixes and signed window control.
The Rust compiler reports no lint errors.
Cargo reports three unused dependency notices in the manifest.

- The optional `foundation_mobile` declaration produces one notice. [Issue #2201](https://github.com/ewe-studios/ewe_platform/issues/2201)
- The optional and development `foundation_testing` declarations produce two notices. [Issue #2117](https://github.com/ewe-studios/ewe_platform/issues/2117)

The macOS simulated desktop checks pass 192 tests with zero ignored.
Language passes 81 tests. Visual components pass 68. Integration passes 43.

The hosted job reports 6,337 feature combinations.
The recorded check runs the all-feature command that failed in the hosted job.
The hosted configuration stays the same.

See [the check](check.md) and [the issue](https://github.com/ewe-studios/ewe_platform/issues/2192).

## Standalone desktop feature

The first macOS desktop-hello-only check reports seven missing components imports.
The desktop feature now enables the public component module it imports.
The same strict check passes with the existing lock file.
All 192 simulated tests also pass with desktop-hello and desktop-headless-tests enabled.
The Explorer acceptance feature graph contains the same package features before and after the change.

See [the standalone desktop dependency issue](https://github.com/ewe-studios/ewe_platform/issues/2423).
