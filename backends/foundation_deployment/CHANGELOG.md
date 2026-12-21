# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.0.10] - 2026-12-21

### Changed

- Use the common API package 0.0.4 and NetIO 0.0.22 for shared transport types.
- Keep multipart request builders compatible with generated clients.

## [0.0.8](https://github.com/ewe-studios/ewe_platform/compare/foundation_deployment-v0.0.7...foundation_deployment-v0.0.8) - 2026-12-02

### Added

- *(infracore)* share the SigV4 signer and split the cloud providers
- *(auth)* pass the KMS credentials from the typed deployment
- *(deployment)* start the KMS emulators and make their keys
- *(platform)* move the common API types to a lean crate

### Other

- Merge master into fix/highs-kms
- *(deployment)* ask for the KMS test-resource providers
- Align crate versions for public generated applications
- Bound legacy Todo records before WebAssembly reads
- Build Todo with local libsql storage
- Merge spec77/f11-nested-sandboxes
- Merge master (Foundation UI v2, foundation_ci) into feature 05
- Merge master into the combined Todo and browser work
- Merge the Todo browser storage checkpoint
- Merge master into the combined task and browser work
- Add browser key-value storage and verify concurrent writes
- Merge current master into the Foundation UI branch

## [0.0.7](https://github.com/ewe-studios/ewe_platform/compare/foundation_deployment-v0.0.6...foundation_deployment-v0.0.7) - 2026-11-24

### Added

- *(netio)* stream wasm response bodies and use the exchange client (spec 85 T1, T2)

### Other

- spec 84: context injection ([#679](https://github.com/ewe-studios/ewe_platform/pull/679))
- spec 89: one compile-time MIME table (draft) ([#656](https://github.com/ewe-studios/ewe_platform/pull/656))
- spec 76 completion, spec 80 (transport and migration groups), and the bindgen/syn fix ([#631](https://github.com/ewe-studios/ewe_platform/pull/631))

## [0.0.6](https://github.com/ewe-studios/ewe_platform/compare/foundation_deployment-v0.0.5...foundation_deployment-v0.0.6) - 2026-11-12

### Other

- Fix master: clear the clippy lints that rust-version 1.98 turned on ([#502](https://github.com/ewe-studios/ewe_platform/pull/502))
- Spec 76 waves 7 to 9 (db, netio, core take Ctx); import Ctx from foundation_context; retry a rate-limited publish ([#480](https://github.com/ewe-studios/ewe_platform/pull/480))
- Spec 76 waves 2 to 6: eleven crates take Ctx instead of a clock ([#476](https://github.com/ewe-studios/ewe_platform/pull/476))
