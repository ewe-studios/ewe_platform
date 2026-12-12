# Progress

13 December 2026

## Active unit

Review the prototype and compare it with guest extraction.

## Done

- Opened [the overlay copy repair](https://github.com/ewe-studios/ewe_platform/pull/2142).
- Ran the overlay and prototype test suites on macOS, Linux, and Windows.
- Booted the generated images under Firecracker and libkrun.
- Verified all 143 files and matched the exact-capacity disk digest across hosts.
- Ran three paired exact-capacity comparisons on the Mac.

## Next

Record the Linux guest-extraction diagnostic and complete separate review.

## Blockers

The configured Linux guest importer stops before extraction in
[issue 2135](https://github.com/ewe-studios/ewe_platform/issues/2135).
The performance decision remains open until the required comparisons and review finish.

## Last check report

See [native prototype results](verification.md).
