# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.3.0] - 2026-12-21

### Changed

- Generate a separate Worker creation request with only the supported input fields.
- Use the corrected Durable Objects namespace list response type.
- Use NetIO 0.0.22 for native and WebAssembly clients.

### Added

- Include the sandbox rollout response and error types.

## [0.1.4](https://github.com/ewe-studios/ewe_platform/compare/foundation_cloudflare_workers-v0.1.3...foundation_cloudflare_workers-v0.1.4) - 2026-12-02

### Other

- group the Cloudflare crates under backends/cloudflare

## [0.1.3](https://github.com/ewe-studios/ewe_platform/compare/foundation_cloudflare_workers-v0.1.2...foundation_cloudflare_workers-v0.1.3) - 2026-11-24

### Added

- *(netio)* stream wasm response bodies and use the exchange client (spec 85 T1, T2)

### Other

- spec 84: context injection ([#679](https://github.com/ewe-studios/ewe_platform/pull/679))
- spec 89: one compile-time MIME table (draft) ([#656](https://github.com/ewe-studios/ewe_platform/pull/656))
- spec 76 completion, spec 80 (transport and migration groups), and the bindgen/syn fix ([#631](https://github.com/ewe-studios/ewe_platform/pull/631))

## [0.1.2](https://github.com/ewe-studios/ewe_platform/compare/foundation_cloudflare_workers-v0.1.1...foundation_cloudflare_workers-v0.1.2) - 2026-11-12

### Other

- updated the following local packages: foundation_macros, foundation_netio, foundation_deployment, foundation_cloudflare_types
