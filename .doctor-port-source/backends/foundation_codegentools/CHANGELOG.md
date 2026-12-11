# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.9](https://github.com/ewe-studios/ewe_platform/compare/foundation_codegentools-v0.1.8...foundation_codegentools-v0.1.9) - 2026-12-02

### Other

- group the Cloudflare crates under backends/cloudflare
- Register generated Google Cloud services for consumer builds
- Normalize Google Discovery before provider generation

## [0.1.7](https://github.com/ewe-studios/ewe_platform/compare/foundation_codegentools-v0.1.6...foundation_codegentools-v0.1.7) - 2026-11-24

### Fixed

- *(codegen)* type array responses for every provider
- *(ci)* make the array-response codegen opt-in and settle the Windows tests

### Other

- spec 84: context injection ([#679](https://github.com/ewe-studios/ewe_platform/pull/679))

## [0.1.6](https://github.com/ewe-studios/ewe_platform/compare/foundation_codegentools-v0.1.5...foundation_codegentools-v0.1.6) - 2026-11-12

### Other

- Spec 76 waves 7 to 9 (db, netio, core take Ctx); import Ctx from foundation_context; retry a rate-limited publish ([#480](https://github.com/ewe-studios/ewe_platform/pull/480))
