# DataTable export service test migration

[Issue 2510](https://github.com/ewe-studios/ewe_platform/issues/2510) tracks the test correction.
The [DataTable story](../../stories/68-data-table/STORY.md) covers the visible export example.
The [public export service](../../../../backends/foundation_ui/examples/component_explorer/src/table_export.rs) validates requests before it calls a destination.
The destination opens the output stream for the export.

## Assertion map

The [original test](https://github.com/ewe-studios/ewe_platform/blob/085a7ab3af6f2c5a375a0727c354dbd92112c4d6/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/datatable_review.rs#L382-L393) checks two error results and empty output.
Each [replacement test](../../../../backends/foundation_ui/examples/component_explorer/tests/integration/table_export.rs) starts with a fresh destination.

| Request | Integration case | Expected observations |
| --- | --- | --- |
| `unknown` | `unknown_export_cannot_create_a_file` | The service returns an error, makes zero create calls and writes zero bytes. |
| A stock export with 1,000,001 rows | `export_above_row_limit_cannot_create_a_file` | The service returns an error, makes zero create calls and writes zero bytes. |
| A stock export with 100 rows | `valid_export_creates_a_file_and_writes_rows` | The service succeeds, makes one create call and writes the expected header and records. |

The recorder counts each call at the destination boundary and tracks output bytes separately.
The positive control confirms that the recorder sees the service open and write the export.
The checks call the public service directly. They open no window and have no delivery mode.
The [desktop test target](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/mod.rs) supplies the required desktop feature.
The [configured job](../../../../ci/packages.toml) runs that target with the desktop feature. The regular integration job uses default features.
The [DataTable example checks](datatable.md) exercise configured export, missing destination and overwrite rejection.

## Mac verification

Run on the Mac with an Apple Silicon processor.

```sh
export CARGO_HOME=/Volumes/MacSSD/worktrees/foundation_ui/cache
cargo test --locked -p component_explorer --test desktop_headless --features desktop-headless-acceptance table_export::
```

The focused run passed both rejection cases and the positive control.
For the controlled check, one extra create call opened an empty writer after each invalid request.
Both rejection cases failed on one create call where they expected zero. The positive control and three host cases passed.
The controlled check returned exit status 101. The clean source is restored.

After restoration, the same Cargo command with the `export` filter passed all six cases.
The three host tests exercise Local and in-process Server delivery.
The clean test executable listed 998 tests and zero benchmarks.
Discovery included the three new service cases and the three retained export host cases.
The former invalid-export case is removed.

After the [DataTable example migration](datatable.md#verification), all three export service checks pass again.
Discovery retains the same three service registrations after the 13 desktop examples retire.
