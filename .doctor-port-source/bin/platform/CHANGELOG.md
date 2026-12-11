# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.0.6](https://github.com/ewe-studios/ewe_platform/compare/ewe_platform-v0.0.5...ewe_platform-v0.0.6) - 2026-12-02

### Other

- Use the shared Cargo target for local verification
- Align crate versions for public generated applications
- Generate applications with exact Cargo registry versions
- Apply pinned Rust formatting to workspace sources
- Split registry setup in the template build test
- Fix native and platform crate packaging
- Prepare resources before native packaging
- Stage application resources by target
- Own public starter checks in the native release runner
- Merge master (Foundation UI v2, foundation_ci) into feature 04
- Merge master into the combined Todo and browser work
- List Cloudflare bucket objects with the typed storage client
- Run Cloudflare setup and resource tasks through the Rust command hosts
- Keep resource build dependencies with their application owner
- Move device checks and bridge preparation into the Todo task package
- Generate browser and mobile applications with the installed Ewe command
- Package and release the browser runtime from its crate tag
- Package browser applications and move build operations into Rust tasks
- Merge the Todo browser storage checkpoint
- Merge master into the combined task and browser work

## [0.0.5](https://github.com/ewe-studios/ewe_platform/compare/ewe_platform-v0.0.4...ewe_platform-v0.0.5) - 2026-11-24

### Added

- *(netio)* stream wasm response bodies and use the exchange client (spec 85 T1, T2)

### Fixed

- *(ci)* follow the 405 change and the 0.0.15 bump
- *(ci)* pass the repository guards and the last full run

### Other

- spec 84: context injection ([#679](https://github.com/ewe-studios/ewe_platform/pull/679))
- spec 89: one compile-time MIME table (draft) ([#656](https://github.com/ewe-studios/ewe_platform/pull/656))
- spec 76 completion, spec 80 (transport and migration groups), and the bindgen/syn fix ([#631](https://github.com/ewe-studios/ewe_platform/pull/631))

## [0.0.4](https://github.com/ewe-studios/ewe_platform/compare/ewe_platform-v0.0.3...ewe_platform-v0.0.4) - 2026-11-12

### Other

- Fix ten medium issues from the spec 76 work: Ctx in valtron waits and the netio sync client, Windows builds, CI coverage ([#503](https://github.com/ewe-studios/ewe_platform/pull/503))
- Spec 76 waves 7 to 9 (db, netio, core take Ctx); import Ctx from foundation_context; retry a rate-limited publish ([#480](https://github.com/ewe-studios/ewe_platform/pull/480))
