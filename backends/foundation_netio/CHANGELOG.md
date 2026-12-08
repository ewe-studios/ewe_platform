# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.0.21](https://github.com/ewe-studios/ewe_platform/compare/foundation_netio-v0.0.20...foundation_netio-v0.0.21) - 2026-12-08

### Other

- specs

## [0.0.20](https://github.com/ewe-studios/ewe_platform/compare/foundation_netio-v0.0.19...foundation_netio-v0.0.20) - 2026-12-02

### Added

- *(wasm)* split the netio wasm suite by runner

### Fixed

- relax the macOS flaky ticker thresholds in foundation_netio
- satisfy new clippy lints and repair the Windows wrangler TOML test
- *(netio)* scope the URL trace test subscriber ([#1414](https://github.com/ewe-studios/ewe_platform/pull/1414))
- *(netio)* count the SSE body cap in the iterator ([#1413](https://github.com/ewe-studios/ewe_platform/pull/1413))
- *(core)* stop absorbing Data::Retry in the byte wrapper
- *(netio)* close the socket when an SSE consumer drops
- *(netio)* pull a request task's child without blocking a worker
- *(netio)* keep query values out of the request URL trace
- *(valtron)* do not block on an empty queue on wasm
- *(netio)* poll the wasm body reader inline too
- *(netio)* park the wasm SSE fetch on its promise

### Other

- satisfy clippy on the SSE guard and the wasm recipe
- Merge remote-tracking branch 'origin/test/sse-coverage' into integration/spec92-final
- Merge remote-tracking branch 'origin/master' into test/sse-coverage
- Merge origin/master into test/sse-coverage
- *(netio)* prove the wasm SSE promise wakes a parked valtron task

## [0.0.17](https://github.com/ewe-studios/ewe_platform/compare/foundation_netio-v0.0.16...foundation_netio-v0.0.17) - 2026-11-24

### Other

- updated the following local packages: foundation_core, foundation_reactor

## [0.0.14](https://github.com/ewe-studios/ewe_platform/compare/foundation_netio-v0.0.13...foundation_netio-v0.0.14) - 2026-11-12

### Other

- Fix ten medium issues from the spec 76 work: Ctx in valtron waits and the netio sync client, Windows builds, CI coverage ([#503](https://github.com/ewe-studios/ewe_platform/pull/503))
- Migrate workflows to Blacksmith runners ([#500](https://github.com/ewe-studios/ewe_platform/pull/500))
- Fix master: clear the clippy lints that rust-version 1.98 turned on ([#502](https://github.com/ewe-studios/ewe_platform/pull/502))
- Spec 76 waves 7 to 9 (db, netio, core take Ctx); import Ctx from foundation_context; retry a rate-limited publish ([#480](https://github.com/ewe-studios/ewe_platform/pull/480))
