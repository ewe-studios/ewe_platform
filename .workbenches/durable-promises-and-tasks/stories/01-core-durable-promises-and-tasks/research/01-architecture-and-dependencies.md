---
approved: true
approved-by: user
approval-quote: "I approve, represent the research again for my review"
session-id: fb931ef1-57b6-416f-8100-af0336c25f31
content-sha256: 81526b9309a0e1096c8f031cbbb733f465ff2f1223d2e38228eff3d8e62beb94
---

# Research: Architecture, dependencies, and boundaries for Story 1 Feature 01

## Feature confirmation and adversarial review evidence

- Confirmed feature: `../features/01-promise-and-task-lifecycle.md` at commit `a09efde38f28207efb26e04c3f74eccdf6a48ab6` (2026-12-26).
- Owner confirmation quote: `"Once you've updated, consider this story feature approved, i am happy with it now"` (followed by `"Yes confirm"`).
- Fresh adversarial review (`spec-adversary`, zero prior context) reported 5 Critical, 6 High, 4 Medium, and 3 Low findings; all 18 findings are resolved in the confirmed feature.

## Question

How should `foundation_core` structure the durable promise and task lifecycle (`01-promise-and-task-lifecycle.md`) to match existing workspace patterns, keep `std` runtime-neutral, avoid dependency cycles, and verify all 10 laws and 8 invariants across platforms?

## Evidence

1. **Durable Streams layout (`backends/foundation_core/src/durable/shared/`)**:
   - `tests/durable/architecture.rs` enforces that `durable/shared/` has zero imports of `valtron`, `foundation_http`, `hyper`, or `tokio`.
   - `backends/foundation_core/src/lib.rs:57-58` gates `pub mod valtron;` behind `#[cfg(feature = "valtron")]`, while `default` enables `valtron`.
   - Continuous integration (CI) runs `--no-default-features --features std` (`feature-map.md`), so code importing `crate::valtron` must carry `#[cfg(feature = "valtron")]`.
   - `DurableStream` (`durable/shared/mod.rs:921-951`) injects `foundation_context::Ctx` and reads `ctx.clock().wall_now()`, never `SystemTime::now()`.
   - Async tests use `#[valtron_test]`, `SimulatedClock` (`test-clock`), `SimRuntime` (`testing`), and `proptest = "1.12"`.
2. **`foundation_compact` UUID and hashing (`backends/foundation_compact/`)**:
   - `src/uuid.rs` wraps `uuid 1.20.0` (`default-features = false`, no `getrandom`), exposing `uuid::Builder::from_custom_bytes` for deterministic universally unique identifier (UUID) v8 without new `uuid` features.
   - `src/hash.rs` holds non-cryptographic `foldhash` only; `Cargo.toml` already uses optional `crypto-*` features (`crypto-chacha`).
   - `Cargo.lock:1704` already resolves `blake3 1.8.5` and root `Cargo.toml:238` declares `sha2 = "0.11.1"`; single-crate dependencies stay directly in `foundation_compact/Cargo.toml` (moving shared ones after the `foundation_crypto` refactor if only one crate uses them).
   - `ci/packages.toml:458-464` enforces `--all-features` tests on Linux, macOS, and Windows, plus two WebAssembly builds (`std,wasm-bindgen` and `std,host-abi`).
3. **Crypto and auth layering (`backends/foundation_compact/`, `foundation_core/`, `foundation_auth/`)**:
   - Currently, `foundation_auth` holds concrete keys (`SigningKey`, `VerifyingKey`, `ClientPublicKey`) and depends on `foundation_core`, with no shared byte-signing or verifier trait yet.
   - `foundation_compact` sits below `foundation_core`, so placing crypto and hasher traits in `foundation_compact` lets `foundation_core` use them now and lets a future `foundation_crypto` crate (above `foundation_compact` and `foundation_core`) absorb all concrete crypto implementations (including keys and JWT) for `foundation_auth` and other crates.
4. **Testing crates**:
   - Root `Cargo.toml:108` declares `ewe_specs = "0.5.0"`; `foundation_core` already uses `derive_more = "2.0"` and `proptest = "1.12"`.

## Settled decisions

1. **Runtime and module layout**: Use **Valtron** (`#[valtron_test]`). Place runtime-neutral core types and traits in `backends/foundation_core/src/durable/promises/shared/` (under `std`, guarded by an architecture test), and build the Valtron layer outside `shared` under `#[cfg(feature = "valtron")]`.
2. **Deterministic identifiers and hashing**: Add optional `crypto-blake3` (`blake3 = "1.8.5"`, `default-features = false`, declared directly in `foundation_compact/Cargo.toml`), `crypto-sha2` (`sha2`, `default-features = false`), and deterministic BLAKE3-seeded `UuidV8` to `foundation_compact` as a prerequisite task. `foundation_core` uses BLAKE3 for `data_hash` and BLAKE3-seeded `UuidV8` for promise and task identifiers (IDs).
3. **Crypto and signer 4-layer stack**:
   - `foundation_compact` holds the lightweight crypto and hasher traits (`ActorSigner`, `SignatureVerifier`, hasher trait, seeded `UuidV8`) plus optional `crypto-blake3` and `crypto-sha2` for `foundation_core`.
   - `foundation_core` consumes those `foundation_compact` traits and defines only what is specific to `foundation_core`.
   - A future `foundation_crypto` crate sits above `foundation_compact` and `foundation_core` to consolidate all concrete crypto implementations (SHA, BLAKE3, key pairs, and JSON Web Tokens (JWT) moved out of `foundation_auth`).
   - `foundation_auth` sits on top of `foundation_crypto`, `foundation_core`, and `foundation_compact` so every crate shares one crypto layer.
4. **Storage boundary**: Define an async `PromiseStore` trait plus `MemoryPromiseStore` in Feature 01 (omitting a database plan for Feature 01). Implement the Structured Query Language (SQL) backend and migrations in `foundation_db` after Feature 01 verification passes.
5. **Side effects and configuration**: Inject server time through `foundation_context::Ctx` (`ctx.clock().wall_now()`). Place defaults (`default_deadline = 24h`) and size caps on `PromiseConfig` with builder methods (no hard-coded constants).
6. **Errors, tests, and Lean/Bend assessment**: Use `derive_more` for `PromiseStoreError` (carrying `Box<PromiseRecord>` in `AlreadySettled`). Add `ewe_specs` as a `dev-dependency` of `foundation_core` and organize Feature 01 tests under `tests/acceptance/`, `tests/units/`, `tests/integration/`, and `tests/infra/`. Defer Lean/Bend proofs and verify all 10 laws and 8 invariants via executable specs, a Rust model-checking `proptest` oracle, deterministic simulation testing (DST), and a `shared/` architecture guard.

## Questions and answers (Q&A)

- **Question:** Which Rust asynchronous runtime and module split should Story 1 use?
- **Answer:** Use Valtron (`#[valtron_test]`), keeping a runtime-neutral `shared` module under `std` and building the Valtron core outside `shared` under `#[cfg(feature = "valtron")]` so `std`-only CI builds pass.
- **Decision:** Settled by owner confirmation.

- **Question:** Should `foundation_core` use `sha2` directly or add `blake3`, `sha2`, and seeded `UuidV8` to `foundation_compact`?
- **Answer:** Add `blake3`, `sha2`, and seeded `UuidV8` to `foundation_compact` so the whole workspace benefits.
- **Decision:** Settled by owner confirmation.

- **Question:** Where should the crypto, hasher, signer, and verifier traits and concrete implementations live?
- **Answer:** Place lightweight crypto and hasher traits (`ActorSigner`, `SignatureVerifier`, hasher trait, seeded `UuidV8`) plus optional `crypto-blake3`/`crypto-sha2` in `foundation_compact`. `foundation_core` defines only core-specific items. A future `foundation_crypto` crate above both consolidates concrete crypto implementations (including keys and JWT moved out of `foundation_auth`), and `foundation_auth` sits on top.
- **Decision:** Settled by owner confirmation.

- **Question:** Should Feature 01 build `PromiseStore` + `MemoryPromiseStore` first and add SQL after verification?
- **Answer:** Yes; verify the in-memory store first, then implement the SQL backend and migrations in `foundation_db` once it is solid.
- **Decision:** Settled by owner confirmation.

- **Question:** Should clocks, signers, and limits follow `foundation_context::Ctx` and `PromiseConfig`?
- **Answer:** Yes; inject all side effects through `foundation_context`, and keep signing behind a trait.
- **Decision:** Settled by owner confirmation.

- **Question:** Confirm `PromiseStoreError` (`derive_more`), `ewe_specs` test layout, Rust model oracle + `proptest` + DST, and deferring Lean/Bend?
- **Answer:** Approved by owner.
- **Decision:** Settled by owner confirmation.
