# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.0.15](https://github.com/ewe-studios/ewe_platform/compare/foundation_db-v0.0.14...foundation_db-v0.0.15) - 2026-12-08

### Fixed

- *(foundation_db)* silence unused_async when no backend waits

## [0.0.14](https://github.com/ewe-studios/ewe_platform/compare/foundation_db-v0.0.13...foundation_db-v0.0.14) - 2026-12-02

### Other

- group the Cloudflare crates under backends/cloudflare
- Format the Cloudflare WebAssembly test

## [0.0.10](https://github.com/ewe-studios/ewe_platform/compare/foundation_db-v0.0.9...foundation_db-v0.0.10) - 2026-11-24

### Added

- *(netio)* stream wasm response bodies and use the exchange client (spec 85 T1, T2)

### Fixed

- *(ci)* refresh every stale nested lockfile

## [0.0.8](https://github.com/ewe-studios/ewe_platform/compare/foundation_db-v0.0.7...foundation_db-v0.0.8) - 2026-11-12

### Other

- Fix ten medium issues from the spec 76 work: Ctx in valtron waits and the netio sync client, Windows builds, CI coverage ([#503](https://github.com/ewe-studios/ewe_platform/pull/503))
- Fix master: clear the clippy lints that rust-version 1.98 turned on ([#502](https://github.com/ewe-studios/ewe_platform/pull/502))
- Fix master: stale nested lock files; CI checks every nested lock file ([#499](https://github.com/ewe-studios/ewe_platform/pull/499))
- Spec 76 waves 7 to 9 (db, netio, core take Ctx); import Ctx from foundation_context; retry a rate-limited publish ([#480](https://github.com/ewe-studios/ewe_platform/pull/480))
