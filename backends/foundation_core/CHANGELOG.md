# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.0.28](https://github.com/ewe-studios/ewe_platform/compare/foundation_core-v0.0.27...foundation_core-v0.0.28) - 2026-12-08

### Other

- Combine sandbox changes with the integrated agent runtime
- Select sandbox host and guest roles through one command
- *(valtron)* let #[task] transitions borrow ctx
- specs

## [0.0.27](https://github.com/ewe-studios/ewe_platform/compare/foundation_core-v0.0.24...foundation_core-v0.0.27) - 2026-12-02

### Fixed

- *(foundation_core)* drop an outcome when its append caller is gone
- *(core)* stop absorbing Data::Retry in the byte wrapper
- *(netio)* pull a request task's child without blocking a worker

### Other

- Merge origin/fix/highs-core into the consolidated branch
- *(foundation_core)* use the standard no-op waker in the append test
- *(foundation_core)* reproduce a cancelled append keeping its outcome
- *(macos)* run foundation_core on macOS and correct the redrive bound
- *(foundation_core)* return the driven pull match directly
- Merge master into the Spec 69 follow-up

## [0.0.23](https://github.com/ewe-studios/ewe_platform/compare/foundation_core-v0.0.22...foundation_core-v0.0.23) - 2026-11-24

### Fixed

- close the spec 85 follow-up issues

### Other

- spec 88 feature 03: finish the transport cases
- spec 88 feature 01: prove the valtron runtime on every wasm host
- widen the concurrent-tasks bound for a loaded host
- start the deadline probe timer before the park
- fix the clippy patterns and the poll bounds
- make the timing tests tolerate a loaded or emulated host

## [0.0.21](https://github.com/ewe-studios/ewe_platform/compare/foundation_core-v0.0.20...foundation_core-v0.0.21) - 2026-11-12

### Other

- Fix ten medium issues from the spec 76 work: Ctx in valtron waits and the netio sync client, Windows builds, CI coverage ([#503](https://github.com/ewe-studios/ewe_platform/pull/503))
- Migrate workflows to Blacksmith runners ([#500](https://github.com/ewe-studios/ewe_platform/pull/500))
- Fix master: clear the clippy lints that rust-version 1.98 turned on ([#502](https://github.com/ewe-studios/ewe_platform/pull/502))
- Spec 76 waves 7 to 9 (db, netio, core take Ctx); import Ctx from foundation_context; retry a rate-limited publish ([#480](https://github.com/ewe-studios/ewe_platform/pull/480))
