# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.2](https://github.com/ewe-studios/ewe_platform/compare/foundation_ci-v0.1.1...foundation_ci-v0.1.2) - 2026-12-02

### Added

- *(wasm)* split the netio wasm suite by runner

### Fixed

- *(foundation_ci)* expand Cargo's response file before the rustdoc wrapper
- *(foundation_ci)* stop a doc-test nested Cargo build at once
- *(ci)* drop the dev codegen override instead of setting llvm
- *(ci)* run the wasm group checks on macOS with LLVM ([#1464](https://github.com/ewe-studios/ewe_platform/pull/1464))
- *(ci)* detect the doc-test wrapper from its arguments
- *(ci)* hold Cargo's build locks during a doc-test

### Other

- Format the merged files and fix a stray brace in the sandbox file tests
- *(foundation_ci)* use the path conversion in the entropy guard
- *(foundation_ci)* reproduce the rustdoc wrapper on a response file
- *(foundation_ci)* guard the owned crates against global entropy
- *(foundation_ci)* reproduce a doc-test nested Cargo build deadlock
- Match browser preparation to the CI build profile
- Prepare Todo browser assets for hosted Cargo checks
- Preserve child errors when private input closes
- Merge master into the specification closeout branch
- satisfy clippy on the SSE guard and the wasm recipe
- *(wasm)* run the bindgen SSE cases on the macOS shard
