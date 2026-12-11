# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.7](https://github.com/ewe-studios/ewe_platform/compare/foundation_deployment_digitalocean-v0.1.6...foundation_deployment_digitalocean-v0.1.7) - 2026-12-02

### Other

- Align crate versions for public generated applications
- Inherit the database version in deployment and vector crates
- Build Todo with local libsql storage
- Merge master (Foundation UI v2, foundation_ci) into feature 05
- Merge master into the combined Todo and browser work
- Merge the Todo browser storage checkpoint
- Merge master into the combined task and browser work
- Add browser key-value storage and verify concurrent writes
- Align local package requirements and example lockfiles after the merge
- Merge current master into the Foundation UI branch

## [0.1.6](https://github.com/ewe-studios/ewe_platform/compare/foundation_deployment_digitalocean-v0.1.5...foundation_deployment_digitalocean-v0.1.6) - 2026-11-24

### Added

- *(netio)* stream wasm response bodies and use the exchange client (spec 85 T1, T2)

### Other

- spec 84: context injection ([#679](https://github.com/ewe-studios/ewe_platform/pull/679))
- spec 89: one compile-time MIME table (draft) ([#656](https://github.com/ewe-studios/ewe_platform/pull/656))
- spec 76 completion, spec 80 (transport and migration groups), and the bindgen/syn fix ([#631](https://github.com/ewe-studios/ewe_platform/pull/631))

## [0.1.5](https://github.com/ewe-studios/ewe_platform/compare/foundation_deployment_digitalocean-v0.1.4...foundation_deployment_digitalocean-v0.1.5) - 2026-11-12

### Other

- updated the following local packages: foundation_macros, foundation_core, foundation_netio, foundation_db, foundation_codegentools, foundation_deployment
