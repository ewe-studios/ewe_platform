---
feature: "Key Protection at Rest"
description: "Deferred from feature 07 for the proof of concept: a KeyStore over foundation_db backends, keys that hosts make and store, private keys always encrypted at rest (KEK sources per platform, WebCrypto, envelope encryption with a remote KMS), passphrase-protected key files, and rotation by kid."
status: "completed"
priority: "low"
depends_on: ["04-native-host-and-dst", "completed/81-foundation-auth/features/00-foundation-auth"]
estimated_effort: "large"
created: 2026-10-27
last_updated: 2026-12-20
author: "Main Agent"
---

# Key Protection at Rest

_Status: **verified**. The checks in section 7 cover the five acceptance items._

**Abbreviations in this file.** key encryption key (KEK); key management service (KMS);
Certificate Authority (CA); proof of concept (POC); identifier (ID); AeroSpace and Defence
Industries Association of Europe (ASD), the owner of the STE standard ASD-STE100. The
[glossary](../../agent-rpc-architecture.md#2-glossary) explains each term.

## 1. Why this is a separate feature

The owner said on PR #126: "we are making the secret setup super complex. We need to deliver an
initial poc that is simple and works. Like user adds a style generated private key and we use
that. The other things can be broken into deferred features for later."

So spec 81 feature 00 now loads keys in the simplest way: the operator makes each private key with `ssh-keygen` or
`openssl`, and the host loads it from a file, an environment variable or a Worker secret
([auth.md](../../../completed/81-foundation-auth/features/00-foundation-auth/auth.md) section 4, decision 11 in
[agent-rpc-architecture.md](../../agent-rpc-architecture.md)). Everything else about keys moved here.
This design follows the POC. The owner moved it from spec 80 feature 00 when feature 07 split.

## 2. Where to read

| File | What it covers |
|---|---|
| This file | Why the work is deferred, the task list, the order |
| [`keystore.md`](./keystore.md) | `KeyStore` trait and records, `DbKeyStore` / `FsKeyStore` / `EnvKeyStore` / `MemoryKeyStore`, `KeyMaterial::load_or_create` and the race between two processes, sealing with a KEK, legacy files, rotation by `kid` |
| [`key-protection.md`](./key-protection.md) | Private keys always encrypted at rest: where the KEK comes from on each platform (systemd credentials, secret files, Secrets Store, WebCrypto), envelope encryption with a remote KMS, KEK rotation |

## 3. Tasks

| Task | What | Was | Done when |
|---|---|---|---|
| K1 | `foundation_db`: `insert_if_absent_async` with a default body; `StorageError::Unsupported` if missing | feature 07 T6 | tests pass on memory, Turso, libsql |
| K2 | `foundation_auth::keystore`: `KeyStore`, `KeyRecord`, `KeyMaterial`, the four stores, sealing (`KekSealer`, `PassphraseSealer`); `seal_with` / `open_with` in `foundation_compact` | feature 07 T7 (store and sealing parts), T1 (`seal_with`) | `KeyStore` contract, sealing and race tests pass |
| K3 | `KekSource`, async `KeySealer`, native and Worker KEK sources, `WebCryptoSealer`, always-encrypt rule, migration of the POC plain-text key files, KEK rotation, `ai_agentrpc keys migrate` | feature 07 T23 | [key-protection.md](./key-protection.md) section 8 tests pass (except Vault) |
| K4 | Envelope encryption with a remote KMS: `EnvelopeSealer`, `KmsBackend`; Vault Transit, then AWS KMS and GCP Cloud KMS | feature 07 T24 | sealer contract passes with `FakeKms`; the Vault test passes |
| K5 | Passphrase-protected key files (OpenSSH `bcrypt-pbkdf`, encrypted PKCS#8) with the passphrase from a KEK source | new | an encrypted `ssh-keygen` key loads with its passphrase and fails without it |
| K6 | Rotation by `kid` with no gap: several verifying keys from the key store, an `ai_agentrpc keys rotate` command | spec 81 feature 00 auth.md section 3.6 | old secrets verify until they expire; new secrets use the new key |

```mermaid
flowchart LR
    K1 --> K2 --> K3 --> K4
    K3 --> K5
    K2 --> K6
```

_The diagram shows which task must finish before another task starts._

## 4. What the POC keeps that this feature builds on

- `KeySource` and `PrivateKey` ([auth.md](../../../completed/81-foundation-auth/features/00-foundation-auth/auth.md) section 4.4). A
  `KeyStore` becomes one more place that a `PrivateKey` comes from.
- The default file names in the state directory (`bootstrap-signing-key.pem`, `ca-key.pem`,
  `server-key.pem`). Task K3 seals them and removes the plain-text files.
- The history archive to R2 (feature 05 task T26) stores objects without encryption in the POC.
  Task K4 adds envelope encryption of each object.

## 5. Verify

```bash
cargo fmt --all --check
cargo clippy -p foundation_auth -p foundation_ai_agentrpc --all-targets --profile uat --no-deps -- -D warnings
cargo test -p foundation_auth --features testing --profile uat keystore
cargo test -p foundation_ai_agentrpc --features testing --profile uat kek_
cargo test -p foundation_auth --features testing --profile uat kms
```

The `kms` tests need a Vault dev server in a container. They print the reason and return when
Docker is absent.

## 6. Done when

- The sealer contract passes for `KekSealer`, `PassphraseSealer`, `WebCryptoSealer` and
  `EnvelopeSealer` with `FakeKms`.
- No store writes an unsealed private key. A legacy plain-text key file is sealed and then
  removed.
- `ai_agentrpc keys migrate` and `ai_agentrpc keys rotate` work against a legacy state directory.
- The Vault Transit test passes when Docker is present.
- The `Debug` output and the error text of every key type hold no key bytes.


## 7. Verification evidence

| Acceptance item | Evidence |
|---|---|
| Sealer contract | The native contract suite passed for the key encryption key, passphrase, and envelope sealers. The envelope tests use a fake service. The browser test verifies sealing, opening, and refusal to export the key. [Browser test result](../../../92-sandbox-and-agent-rpc-closure/progress.md#feature-00-tasks-t5-and-t6-vault-transit-and-webcrypto-2026-11-28) |
| Sealed records | The Linux store contract passed and refuses clear-text records. The native migration test verifies that a legacy client still connects with the migrated key. [Linux migration run](https://github.com/ewe-studios/ewe_platform/actions/runs/47844456122/job/146720745440) |
| Migration and rotation commands | The process test rotates a key after migration and restarts the host. It checks the active and previous credentials and expiry. [Linux rotation run](https://github.com/ewe-studios/ewe_platform/actions/runs/47856684006) |
| Vault Transit in Docker | The sandbox job starts Vault in Docker and checks the named test result. The test passed with no skip. [Vault Transit job](https://github.com/ewe-studios/ewe_platform/actions/runs/48046258650/job/147408105545#step:8:1) |
| Key debug and error output | The Linux tests verify key, signer, and sealer output. Two regressions fail before the fix and pass after it. [Redaction and contract job](https://github.com/ewe-studios/ewe_platform/actions/runs/48108496341/job/147626698718) [Issue 1681](https://github.com/ewe-studios/ewe_platform/issues/1681) [Issue 1680](https://github.com/ewe-studios/ewe_platform/issues/1680) |
