# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.0.10](https://github.com/ewe-studios/ewe_platform/compare/foundation_testbed-v0.0.9...foundation_testbed-v0.0.10) - 2026-12-02

### Added

- *(wasm)* split the netio wasm suite by runner
- *(sandbox)* add the programs, the RPC server and the Provider facade

### Fixed

- *(testbed)* sort the Windows test import for the pinned rustfmt
- gate the QEMU control path in foundation_testbed so Windows compiles
- *(core)* stop absorbing Data::Retry in the byte wrapper

### Other

- Format the merged files and fix a stray brace in the sandbox file tests
- Merge master into the specification closeout branch
- Align crate versions for public generated applications
- Connect platform tests to their selected hosts
- Merge master into resume/combined
- Restore the standalone browser UI runtime
- Merge spec77/f05-firecracker-driver into master
- Merge master (Foundation UI v2, foundation_ci) into feature 05
- Merge master into the combined Todo and browser work
- Package browser applications and move build operations into Rust tasks
- Merge the Todo browser storage checkpoint
- Merge master into the combined task and browser work

## [0.0.9](https://github.com/ewe-studios/ewe_platform/compare/foundation_testbed-v0.0.6...foundation_testbed-v0.0.9) - 2026-11-24

### Added

- *(wasm)* stream the response builder, inbound body, sink and DO client (spec 85 T3 to T6)
- *(netio)* stream wasm response bodies and use the exchange client (spec 85 T1, T2)

### Fixed

- *(http)* answer 405 with Allow for a known path and a wrong method
- close the spec 85 follow-up issues

### Other

- spec 81: implement signed secrets, key loading and client auth providers
- spec 88 feature 03: finish the transport cases
- spec 88 feature 03: cover the connectrpc runtime on the wasm hosts
- spec 88 feature 02: prove the foundation_http wasm runtimes
- spec 85: verify the wasm suites and fix the defects they found
- spec 84: context injection ([#679](https://github.com/ewe-studios/ewe_platform/pull/679))
- spec 88: wasm runtime coverage (draft) ([#655](https://github.com/ewe-studios/ewe_platform/pull/655))
- spec 89: one compile-time MIME table (draft) ([#656](https://github.com/ewe-studios/ewe_platform/pull/656))
- spec 76 completion, spec 80 (transport and migration groups), and the bindgen/syn fix ([#631](https://github.com/ewe-studios/ewe_platform/pull/631))
- *(deps)* bump deno_net from 0.243.0 to 0.252.0 ([#600](https://github.com/ewe-studios/ewe_platform/pull/600))
- split spec 65 into focused specifications; Cloudflare control moves to spec 77 ([#553](https://github.com/ewe-studios/ewe_platform/pull/553))

## [0.0.6](https://github.com/ewe-studios/ewe_platform/compare/foundation_testbed-v0.0.5...foundation_testbed-v0.0.6) - 2026-11-12

### Other

- Fix ten medium issues from the spec 76 work: Ctx in valtron waits and the netio sync client, Windows builds, CI coverage ([#503](https://github.com/ewe-studios/ewe_platform/pull/503))
- Fix master: clear the clippy lints that rust-version 1.98 turned on ([#502](https://github.com/ewe-studios/ewe_platform/pull/502))
- Spec 76 waves 7 to 9 (db, netio, core take Ctx); import Ctx from foundation_context; retry a rate-limited publish ([#480](https://github.com/ewe-studios/ewe_platform/pull/480))
- Spec 76 waves 2 to 6: eleven crates take Ctx instead of a clock ([#476](https://github.com/ewe-studios/ewe_platform/pull/476))
