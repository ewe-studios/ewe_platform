# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.0.8](https://github.com/ewe-studios/ewe_platform/compare/foundation_vectors-v0.0.7...foundation_vectors-v0.0.8) - 2026-12-02

### Other

- Align crate versions for public generated applications
- Inherit the database version in deployment and vector crates
- Bound legacy Todo records before WebAssembly reads
- Build Todo with local libsql storage
- Merge master (Foundation UI v2, foundation_ci) into feature 05
- Merge master into the combined Todo and browser work
- Merge the Todo browser storage checkpoint
- Merge master into the combined task and browser work
- Add browser key-value storage and verify concurrent writes
- Merge current master into the Foundation UI branch

## [0.0.7](https://github.com/ewe-studios/ewe_platform/compare/foundation_vectors-v0.0.6...foundation_vectors-v0.0.7) - 2026-11-24

### Added

- *(netio)* stream wasm response bodies and use the exchange client (spec 85 T1, T2)

### Other

- spec 84: context injection ([#679](https://github.com/ewe-studios/ewe_platform/pull/679))
- spec 89: one compile-time MIME table (draft) ([#656](https://github.com/ewe-studios/ewe_platform/pull/656))
- spec 76 completion, spec 80 (transport and migration groups), and the bindgen/syn fix ([#631](https://github.com/ewe-studios/ewe_platform/pull/631))

## [0.0.6](https://github.com/ewe-studios/ewe_platform/compare/foundation_vectors-v0.0.5...foundation_vectors-v0.0.6) - 2026-11-12

### Other

- Fix ten medium issues from the spec 76 work: Ctx in valtron waits and the netio sync client, Windows builds, CI coverage ([#503](https://github.com/ewe-studios/ewe_platform/pull/503))
- Fix master: clear the clippy lints that rust-version 1.98 turned on ([#502](https://github.com/ewe-studios/ewe_platform/pull/502))
