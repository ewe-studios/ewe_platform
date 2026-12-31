# foundation_auth feature matrix

## Sources

Read [backends/foundation_auth/Cargo.toml](../../../../backends/foundation_auth/Cargo.toml) and [ci/packages.toml](../../../../ci/packages.toml).
This map tracks feature combinations and platform test exclusions under GitHub Issue `#1549`.

## Feature inventory

The table lists every declared feature flag in `backends/foundation_auth/Cargo.toml`.
Every optional dependency uses the `dep:` prefix, so Cargo exposes zero implicit features.

| Feature | Enables | Target compatibility |
| --- | --- | --- |
| `default` | `turso`, `secret`, `jwt`, `mtls`, `netio-ssl` | Native (Linux, macOS, Windows) |
| `turso` | `foundation_db/turso` | Native database backend; Wasm builds omit native Turso gates under Issue `#2071` |
| `secret` | `dep:foundation_secrets`, `dep:foundation_nativeapis`, `dep:ed25519-compact`, `dep:ssh-key`, `dep:p256`, `dep:pkcs8` | Portable (Linux, macOS, Windows, WebAssembly (Wasm)) |
| `secret-rsa` | `secret`, `dep:rsa`, `dep:rand_chacha` | Native only; Wasm refuses Rivest-Shamir-Adleman (RSA) keys |
| `mtls` | `dep:rcgen`, `dep:rustls`, `dep:rustls-pemfile`, `dep:x509-parser` | Native only; links C code via `ring` and Mutual Transport Layer Security (mTLS) |
| `netio-ssl` | `foundation_netio/ssl` | Native Transport Layer Security (TLS) client support |
| `jwt` | None | Portable; enables the JSON Web Token (JWT) authentication provider |
| `server` | `dep:hex`, `dep:foundation_http`, `dep:foundation_email`, `dep:foundation_cedar`, `dep:futures-lite`, `dep:foundation_errstacks`, `dep:uuid`, `webauthn` | Portable Identity Provider (IdP) core (Linux, macOS, Windows, Wasm) |
| `server-native` | `server`, `foundation_http/netio-defaults`, `foundation_http/multi` | Native Hypertext Transfer Protocol (HTTP) server bundle |
| `server-test` | `server`, `foundation_core/multi`, `foundation_netio/multi`, `foundation_http/netio-defaults`, `foundation_http/multi` | Native Transmission Control Protocol (TCP) and thread-pool integration test suite |
| `social-integration-tests` | `server-test` | Native local social provider simulator suite (needs no Docker) |
| `wasm` | `chrono/wasmbind`, `foundation_email?/wasm`, `foundation_secrets?/wasm`, `uuid?/js` | WebAssembly host time and randomness support |
| `wasm-bindgen-oauth` | `wasm`, `dep:wasm-bindgen`, `dep:wasm-bindgen-futures`, `dep:js-sys`, `dep:web-sys` | Wasm Open Authorization (OAuth) browser fetch client |
| `wasm-pbkdf2` | `wasm`, `dep:wasm-bindgen`, `dep:wasm-bindgen-futures`, `dep:js-sys`, `dep:web-sys` | Wasm Password-Based Key Derivation Function 2 (PBKDF2) via `SubtleCrypto` |
| `wasm-bindgen-session` | `wasm`, `foundation_db/wasm-bindgen-storage`, `dep:uuid`, `uuid/js` | Wasm Cloudflare D1 asynchronous session manager |
| `wasm-kek` | `wasm`, `foundation_secrets?/wasm-kek`, `dep:wasm-bindgen`, `dep:wasm-bindgen-futures`, `dep:js-sys`, `dep:web-sys` | Wasm WebCrypto Key Encryption Key (KEK) and Secrets Store sources |
| `webauthn` | `dep:p256`, `dep:ed25519-compact`, `dep:serde_cbor`, `dep:url` | Portable pure-Rust Web Authentication (WebAuthn) and Fast Identity Online 2 (FIDO2) verifier |
| `testing` | `foundation_secrets?/testing` | Test-only fixed KEK source and fake Key Management Service (KMS) backend |
| `kms-aws` | None | Live Amazon Web Services (AWS) KMS tests (requires injected credentials) |
| `kms-gcp` | None | Live Google Cloud Platform (GCP) KMS tests (requires injected credentials) |

## Valid feature combinations by platform

| Platform | Continuous Integration (CI) policy and valid feature combinations | Notes |
| --- | --- | --- |
| Linux | Default CI profile runs `--all-features` (`separate-features = []`). | Exclude `kms-aws` and `kms-gcp` unless live cloud credentials exist. |
| macOS | Inherits native feature matrix (`linux-only-features` has zero `foundation_auth` flags). | Exclude `kms-aws` and `kms-gcp` unless live cloud credentials exist. |
| Windows | `windows-tests = "none"` | Opt-out under Issue `#531`: tests fail and the kept log shows no cause. |
| `wasm32-unknown-unknown` | CI `wasm = "enforce"` checks the three `wasm-runs` entries below. | Browser tests also pair `secret,wasm-kek` on `wasm32-unknown-unknown`. |

Exact `wasm-runs` entries from `ci/packages.toml`:

- `--no-default-features --features wasm`
- `--no-default-features --features wasm-bindgen-session,turso`
- `--no-default-features --features server,wasm,webauthn`

## Isolated and live-service features for Issue 1549

Powerset testing under Issue `#1549` must isolate the flags below from unguarded combinations:

- `kms-aws`: enables `tests/kms/aws_live.rs` and requires live AWS credentials and KMS key aliases.
- `kms-gcp`: enables `tests/kms/gcp_live.rs` and requires live GCP credentials and KMS key resources.
- `social-integration-tests`: enables the end-to-end social simulator suite inside `server-test` (`tests/integration/social_upstream/mod.rs`).
- `turso` versus `wasm` native gates: `turso` targets native SQLite/Turso; on `wasm32-unknown-unknown`, `wasm-bindgen-session,turso` builds only because native Turso items stay gated behind `cfg(not(target_family = "wasm"))` (Issue `#2071`).
- Native-only versus Wasm-only sets: `mtls`, `netio-ssl`, `secret-rsa`, `server-native`, and `server-test` require native targets; `wasm`, `wasm-bindgen-oauth`, `wasm-pbkdf2`, `wasm-bindgen-session`, and `wasm-kek` target `wasm32-unknown-unknown`.
- Static musl guests and C-free consumers must disable `mtls` and `netio-ssl` to avoid linking C cryptography.

## Platform build and test commands

Use configured Cargo storage in the active worktree.

| Target or host | Command | Expected scope |
| --- | --- | --- |
| Linux CI full run | `cargo run --locked --profile uat -p foundation_ci -- run foundation_auth` | Format report, build, Clippy (`-D warnings`), native tests, and Wasm checks |
| macOS CI tests | `cargo run --locked --profile uat -p foundation_ci -- run foundation_auth --step test` | Native unit, integration, and multi-tenancy acceptance suites |
| Windows CI | Opted out in `ci/packages.toml` (`windows-tests = "none"`) | Tracked under GitHub Issue `#531` |
| Wasm CI checks | `cargo run --locked --profile uat -p foundation_ci -- run foundation_auth --step wasm` | All three `wasm-runs` entries on `wasm32-unknown-unknown` |
| Multi-tenancy executable specs | `cargo test -p foundation_auth --profile uat --test multitenancy_specs --features server-test` | Runs Story 00, Story 02, Story 03, and route tests |
| Individual feature test targets | `cargo test -p foundation_auth --profile uat --test <target> --features <features>` | Targets: `foundation_auth_tests`, `mtls_tests`, `secret_tests`, `keys_tests`, `keystore_tests`, `kms_tests`, `client_auth_tests`, `webauthn_tests` |
| Browser Wasm sealer test | `wasm-pack test --headless --chrome backends/foundation_auth -- --features secret,wasm-kek` | Runs `tests/wasm/mod.rs` on `wasm32-unknown-unknown` |
