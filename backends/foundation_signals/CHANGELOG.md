# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.0.9](https://github.com/ewe-studios/ewe_platform/compare/foundation_signals-v0.0.8...foundation_signals-v0.0.9) - 2026-12-08

### Other

- updated the following local packages: foundation_context, foundation_core

## [0.0.8](https://github.com/ewe-studios/ewe_platform/compare/foundation_signals-v0.0.7...foundation_signals-v0.0.8) - 2026-12-02

### Other

- updated the following local packages: foundation_core, foundation_ui_traits

- Add an optional native runtime for signals shared between threads.
- Export SingleThreadedRuntime and preserve the existing Runtime alias.

## [0.0.6](https://github.com/ewe-studios/ewe_platform/compare/foundation_signals-v0.0.5...foundation_signals-v0.0.6) - 2026-11-24

### Other

- spec 84: context injection ([#679](https://github.com/ewe-studios/ewe_platform/pull/679))

## [0.0.5](https://github.com/ewe-studios/ewe_platform/compare/foundation_signals-v0.0.4...foundation_signals-v0.0.5) - 2026-11-12

### Other

- Fix master: clear the clippy lints that rust-version 1.98 turned on ([#502](https://github.com/ewe-studios/ewe_platform/pull/502))
- Spec 76 waves 7 to 9 (db, netio, core take Ctx); import Ctx from foundation_context; retry a rate-limited publish ([#480](https://github.com/ewe-studios/ewe_platform/pull/480))
