# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.0.20] - 2026-12-15

### Security

- Use `jwt-simple` 0.15.3 to remove the affected `crypto-bigint` 0.5 dependency.

### Changed

- Update the three JSON Web Token (JWT) signing-key variants to accept `jwt-simple` 0.15 key pairs.
- Existing key encodings and signed tokens retain their formats.

## [0.0.18](https://github.com/ewe-studios/ewe_platform/compare/foundation_auth-v0.0.17...foundation_auth-v0.0.18) - 2026-12-02

### Added

- *(infracore)* share the SigV4 signer and split the cloud providers
- *(auth)* pass the KMS credentials from the typed deployment

### Other

- Format the merged files and fix a stray brace in the sandbox file tests
- *(auth)* consume the KMS test-resource deployment

## [0.0.15](https://github.com/ewe-studios/ewe_platform/compare/foundation_auth-v0.0.10...foundation_auth-v0.0.15) - 2026-11-24

### Added

- *(netio)* stream wasm response bodies and use the exchange client (spec 85 T1, T2)

### Fixed

- *(ci)* follow the 405 change and the 0.0.15 bump
- *(http)* answer 405 with Allow for a known path and a wrong method
- *(ci)* remove the BoringSSL and OpenSSL clash
- *(ci)* pass the repository guards and the last full run

### Other

- spec 82: add the enrollment TLS client config
- spec 82: add the registration registry and the enrollment proof API
- spec 57: finish social login end to end
- spec 81: add RSA-PSS secrets and the client revocation check
- spec 81: implement signed secrets, key loading and client auth providers
- spec 88 feature 02: prove the foundation_http wasm runtimes

## [0.0.8](https://github.com/ewe-studios/ewe_platform/compare/foundation_auth-v0.0.7...foundation_auth-v0.0.8) - 2026-11-12

### Other

- Fix ten medium issues from the spec 76 work: Ctx in valtron waits and the netio sync client, Windows builds, CI coverage ([#503](https://github.com/ewe-studios/ewe_platform/pull/503))
- Fix master: clear the clippy lints that rust-version 1.98 turned on ([#502](https://github.com/ewe-studios/ewe_platform/pull/502))
- Spec 76 waves 7 to 9 (db, netio, core take Ctx); import Ctx from foundation_context; retry a rate-limited publish ([#480](https://github.com/ewe-studios/ewe_platform/pull/480))
- Spec 76 waves 2 to 6: eleven crates take Ctx instead of a clock ([#476](https://github.com/ewe-studios/ewe_platform/pull/476))
