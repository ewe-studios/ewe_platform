# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.0.8](https://github.com/ewe-studios/ewe_platform/compare/foundation_reactor-v0.0.7...foundation_reactor-v0.0.8) - 2026-12-08

### Other

- updated the following local packages: foundation_context, foundation_core

## [0.0.7](https://github.com/ewe-studios/ewe_platform/compare/foundation_reactor-v0.0.6...foundation_reactor-v0.0.7) - 2026-12-02

### Fixed

- *(reactor)* poll a readiness descriptor when its edge is lost

### Other

- Nest the Reactor error alternatives

## [0.0.5](https://github.com/ewe-studios/ewe_platform/compare/foundation_reactor-v0.0.4...foundation_reactor-v0.0.5) - 2026-11-24

### Other

- spec 84: context injection ([#679](https://github.com/ewe-studios/ewe_platform/pull/679))

## [0.0.4](https://github.com/ewe-studios/ewe_platform/compare/foundation_reactor-v0.0.3...foundation_reactor-v0.0.4) - 2026-11-12

### Other

- Test every crate on Linux, macOS and Windows; queue CI jobs within the free tier ([#516](https://github.com/ewe-studios/ewe_platform/pull/516))
- Fix ten medium issues from the spec 76 work: Ctx in valtron waits and the netio sync client, Windows builds, CI coverage ([#503](https://github.com/ewe-studios/ewe_platform/pull/503))
- Migrate workflows to Blacksmith runners ([#500](https://github.com/ewe-studios/ewe_platform/pull/500))
- Spec 76 waves 7 to 9 (db, netio, core take Ctx); import Ctx from foundation_context; retry a rate-limited publish ([#480](https://github.com/ewe-studios/ewe_platform/pull/480))
