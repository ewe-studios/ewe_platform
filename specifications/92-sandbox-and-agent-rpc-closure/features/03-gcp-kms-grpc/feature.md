---
feature: "GCP KMS over gRPC, tested on localgcp"
status: "original acceptance verified; native live gRPC follow-up open"
priority: "high"
model: "sonnet"
phase: "1"
depends_on: ["00-live-proof"]
crates: ["foundation_auth", "foundation_connectrpc"]
---

# Feature 03: GCP KMS over gRPC, tested on localgcp

_Written in ASD-STE100 Simplified Technical English (STE)._

## 1. Goal

`GcpKmsBackend` speaks **gRPC** as well as REST, so the tests run against **localgcp**, a
local Google Cloud emulator, on every machine and in a free CI job. The real project stays
the gated proof.

The transport already exists. `foundation_connectrpc` has the h2c transport
(`native/transport/h2.rs:338`), real HTTP/2 trailers for `grpc-status` (`:1471`), and a
protobuf codec over `buffa` (`shared/codec/proto.rs`). The missing pieces are the Cloud KMS
protobuf messages and a protocol choice in the backend.

## 2. Tasks

| Task | Work |
|---|---|
| T1 | Vendor the Cloud KMS protos under `backends/foundation_auth/proto/google/cloud/kms/v1/`: `service.proto` and `resources.proto`, with the `google.protobuf` imports. Record the commit or release tag they come from in a `README.md` beside them. |
| T2 | Generate the messages with `buffa-build` in `foundation_auth`'s build script, behind the `kms-grpc` feature (native only). Add a drift check that the committed output matches the vendored protos, as `foundation_registrar` does. |
| T3 | The backend selects REST or gRPC. The gRPC adapter uses `Encrypt` and `Decrypt` to wrap and unwrap a data encryption key. It uses `CreateCryptoKey`, `GetCryptoKey`, `GetCryptoKeyVersion`, `DestroyCryptoKeyVersion`, and `DeleteCryptoKey` for key operations. It sends the bearer token in the `authorization` metadata. |
| T4 | The localgcp runner is a `foundation_ci` `TaskSet` task, `services localgcp` (the owner chose the task system over `mise` on 2026-11-27): it downloads the pinned release (v0.6.0) for the host, checks the sha256 from the release `checksums.txt`, starts `localgcp up`, saves the PID file, waits for the KMS port, and stops by that PID. `services localgcp --keep-running` leaves it up. |
| T5 | Tests in `foundation_auth/tests/kms/gcp_grpc.rs`: with `GCP_KMS_ENDPOINT` set (for example `http://127.0.0.1:8091`) they create a key ring and a key, seal and open, refuse a wrong key, and destroy. Without it they print `skip: set GCP_KMS_ENDPOINT` and return. |
| T6 | A separate workflow `.github/workflows/kms-gcp-local.yaml` (its own concurrency group, per rule 16): run `foundation-ci services localgcp --keep-running`, then T5, then stop the task. No secret, free tier. Do not edit `check.yaml`. |

[Cloud Key Management Service (KMS) gRPC methods](https://docs.cloud.google.com/kms/docs/reference/rpc).

## 3. Configuration

| Field | Meaning | Default |
|---|---|---|
| `endpoint` | The KMS endpoint | the regional REST URL, unchanged |
| `protocol` | `Rest` or `Grpc` | `Rest`, so no existing caller changes |
| `timeout` | One call's deadline | 30 s, as the REST path uses |
| `project`, `location`, `key_ring` | The resource names the gRPC calls need | none; a missing value is a typed `Config` error |

`GCP_KMS_ENDPOINT` and `GCP_KMS_PROTOCOL=grpc` set the values for a test. A secret never
appears in a log.

## 4. Tests

| Test | Oracle |
|---|---|
| `gcp_grpc_seal_and_open` (against localgcp) | the sealer contract |
| `gcp_grpc_refuses_a_wrong_key` | expected outcome |
| `gcp_grpc_create_and_destroy` | conservation: the key exists, then it is gone |
| the REST tests of feature 08 remain unchanged | no regression |
| proto drift check | identity |

## 5. Verify

The emulator test starts and stops the pinned local fixture.

```bash
cargo test --locked --profile uat -p foundation_gcp_kms --test gcp_grpc
cargo test -p foundation_auth --features testing --profile uat kms
cargo fmt -p foundation_auth -- --check
cargo clippy -p foundation_gcp_kms --all-targets --profile uat --no-deps -- -D warnings
```

## 6. Done when

- `GcpKmsBackend` makes gRPC calls against localgcp and the tests above pass.
- The REST path is unchanged and its tests pass.
- The workflow `kms-gcp-local` is green.
- Feature 04 records the gated real-project proof.

## 7. Secure endpoint follow-up (#1122)

Use Transport Layer Security (TLS) for the remote Google Cloud Key Management Service
(KMS). The host gives the client a resolved socket address and certificate authority
(CA) roots through `H2TlsEndpoint`. The endpoint fixes the request authority and the server name. Google documents
`cloudkms.googleapis.com` as the global service name. Use a host-selected trust store. The client checks the certificate and negotiates HTTP/2 before it
sends a request. A failure ends the call. Cleartext HTTP/2 remains available for a
loopback emulator.

```mermaid
flowchart LR
    Host[Host context] --> Endpoint[HTTPS authority, socket address, and CA roots]
    Endpoint --> TLS[Verify certificate and negotiate HTTP/2]
    TLS -->|Success| Call[Send typed KMS request]
    TLS -->|Failure| Error[Return call error]
    Emulator[Loopback address] --> Local[Send emulator request]
```

The transport selects the connection before the client sends a request.

| Scenario | Expected result |
|---|---|
| The local TLS fixture presents a trusted certificate for the configured name | The typed encryption request succeeds. |
| The certificate is untrusted, the name differs, or HTTP/2 negotiation fails | The call fails before the fixture handles a request. |
| The caller supplies a non-loopback cleartext address | The backend rejects the configuration. |
| The caller supplies no resolved token | The backend rejects the configuration without a request. |

Use a dummy token in the fixture. Record local results separately from the gated live
provider proof. The existing live REST proof remains applicable to the REST path.
IPv6 loopback request formatting is tracked in [issue 1577](https://github.com/ewe-studios/ewe_platform/issues/1577).

[Google Cloud KMS service endpoints](https://docs.cloud.google.com/kms/docs/reference/service-apis-overview#service_endpoints)

Run only the secure local fixtures with these commands.

```bash
cargo test --locked --offline --profile uat -p foundation_gcp_kms --test gcp_grpc_tls
cargo test --locked --offline --profile uat -p foundation_connectrpc --test h2_streaming_tests tls::
```

## Native live provider check

The [native test](../../../../backends/foundation_gcp_kms/tests/gcp_grpc_live.rs) runs on Unix.
The default test checks provider selection with fake inputs. It makes no network request.

Use only an approved billed test project. Set the project, location and key ring in the test environment.
Use `GCP_PROJECT`, `GCP_LOCATION` and `GCP_KEY_RING`. Set `GCP_KMS_CA_BUNDLE` to the trusted certificate bundle.
Supply a short-lived `GCP_ACCESS_TOKEN` through the test environment. Keep it out of logs and records.

```sh
EWE_KMS_RUN_LIVE=gcp-grpc cargo test --locked --profile uat \
  -p foundation_gcp_kms --test gcp_grpc_live -- --ignored --exact \
  gcp_grpc_live_seals_opens_refuses_a_wrong_key_and_cleans_up --nocapture
```

The test seals a record, opens it and checks rejection with another key.
The provider schedules destruction of both owned key versions. The native client checks both version states.
Keep [issue 2362](https://github.com/ewe-studios/ewe_platform/issues/2362) open until a live run verifies these results.
