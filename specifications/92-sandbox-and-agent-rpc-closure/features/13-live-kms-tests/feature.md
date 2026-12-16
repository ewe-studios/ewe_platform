---
feature: "Live AWS and GCP KMS tests"
status: "emulator and live test paths implemented; latest nightly skipped live execution"
priority: "medium"
model: "sonnet"
phase: "2"
depends_on: ["03-gcp-kms-grpc", "04-live-cloud-resources"]
crates: ["foundation_auth", "foundation_gcp_kms"]
---

# Feature 13: The AWS and GCP KMS backends have a repeatable proof

_Written in ASD-STE100 Simplified Technical English (STE)._

**Abbreviations.** Amazon Web Services (AWS); Google Cloud Platform (GCP); Key Management
Service (KMS).

## 1. Goal

The AWS and GCP KMS backends have no automated test against the service or an emulator
(#984). The operator proof ran by hand, so a regression is silent today.

The feature adds two layers. Both use `foundation_deployment` to stand the resource up; the test
consumes the typed deployment and never starts a service by hand.

| Layer | Runs | Provisioned by |
|---|---|---|
| Emulator | Every pull request | A `foundation_deployment` provider that starts moto or localgcp and returns the endpoint and credentials |
| Live | Nightly and manual, with explicit provider selection | The same provider against the real account |

This exercises the deployment crate. If a provider is missing a step (a service, a key, an
endpoint), the fix goes into `foundation_deployment`, not into a test script.

## 2. Behaviour the tests must prove

| # | Scenario | Given | When | Then |
|---|---|---|---|---|
| B1 | Envelope round trip on AWS | the moto endpoint | a sealer seals and opens a record | the bytes match |
| B2 | Envelope round trip on GCP | the localgcp endpoint | a sealer seals and opens a record | the bytes match |
| B3 | A bad credential fails typed | the emulator with a wrong key | a seal runs | a typed authentication error, not a panic |
| B4 | The live test requires explicit selection | the feature or the provider opt-in is absent | the suite runs | the test body makes no provider call |
| B5 | The live test runs when selected | the test feature, provider opt-in, and credentials are ready | the selector starts the exact test | the test verifies the deployment |
| B6 | The live test cleans up | real credentials | the nightly job runs | the service refuses use of keys scheduled for destruction |

## 3. Work

| Task | Work |
|---|---|
| T1 | Add a `foundation_deployment` provider for the KMS test resource: it starts moto or localgcp, or reaches the real account, and returns the endpoint, credentials and key as a typed deployment. |
| T2 | Make the emulator tests consume that deployment; no test starts a service. |
| T3 | Require the provider feature and explicit selection in the manual or hosted command. Each command lists the exact test before it can provision keys. |
| T4 | Prove cleanup: the deployment schedules destruction of live test keys and removes local test services. |
| T5 | Fix every gap the tests expose in `foundation_deployment`; file an issue with a severity for each gap outside this change. |

## 4. Tests, drivers and oracles

| Test | Kind | Driver | Oracle |
|---|---|---|---|
| B1, B2 | integration | moto, localgcp | expected outcome |
| B3 | fault | a wrong key | typed error |
| B4 | policy | missing feature or opt-in | no provider call |
| B5 | integration | exact test selection | verified completion line |
| B6 | conservation | the real account | scheduled destruction and refusal to use the key |

## 5. Verify

```bash
cargo test --locked -p foundation_auth --profile uat --features testing --test kms_tests lifecycle::
cargo run --locked --profile uat -p foundation_ci -- live-kms --provider aws
cargo run --locked --profile uat -p foundation_ci -- live-kms --provider gcp
```

The first command uses a fake resource to check cleanup after success and failure.
The other commands use the selected provider account. See the [credential setup](../04-live-cloud-resources/feature.md).
Use the standard authentication test target to check the local emulator.

```mermaid
flowchart LR
  A[Manual or hosted selection] --> B[Verify credentials and list exact tests]
  B --> C[Run each selected test]
  C --> D[Deploy through its typed provider]
  D --> E[Verify seal and open]
  E --> F[Clean up the deployment once]
  F --> G[Verify the cleanup result]
```

The selector runs no deployment code. The selected test owns its deployment and cleanup.

## 6. Done when

- The emulator tests run on every pull request that touches the backends.
- The live tests run nightly with credentials and skip without them.
- #984 closes with the red/green evidence.

## Native key service credentials

The native Agent Remote Procedure Call (RPC) host resolves the selected secret reference.
Its key configuration chooses environment credentials, supplied references, or instance metadata.
The backend receives this choice in the Key Management Service (KMS) configuration.
It reports a missing or invalid credential before its first provider request.
Instance metadata is an explicit configuration choice.

```mermaid
flowchart LR
  A[Native host configuration] --> B[Resolve the selected secret reference]
  A --> C[Select instance metadata]
  B --> D[Key service backend]
  C --> D
  D --> E[Send requests with the selected credentials]
```

Supply the credential source when you construct the native `KmsConfig`.
Use one of these choices.

| Backend | Source | Host input |
|---|---|---|
| AWS | `AwsKmsCredentialSource::Environment` | `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY`, and optional `AWS_SESSION_TOKEN` |
| AWS | `AwsKmsCredentialSource::Supplied` | The selected access key, secret key, and optional session token references |
| AWS | `AwsKmsCredentialSource::InstanceMetadata` | The instance role on an AWS host |
| Google Cloud | `GcpKmsCredentialSource::Environment` | `GCP_ACCESS_TOKEN` |
| Google Cloud | `GcpKmsCredentialSource::AccessToken` | The selected token reference |
| Google Cloud | `GcpKmsCredentialSource::WorkloadIdentity` | The workload identity on a Google Cloud host |

An explicit AWS endpoint takes precedence.
With no endpoint in the configuration, the native host reads `AWS_ENDPOINT_URL_KMS`.
The default is the regional AWS endpoint.
A direct backend caller supplies the resolved credential with its builder.
A direct caller can select metadata with `with_instance_metadata` or `with_workload_identity`.
External model configuration is unchanged.
Verify the credential checks and request headers with a fake transport.

## Verification status

The integration branch contains emulator tests, live tests, and a nightly workflow that checks for credentials.
The latest audited nightly run passed its credential check and skipped the live test step.
This run confirms the skip behavior. A real-account result requires a run that executes the live tests and checks cleanup.
[Audited nightly run](https://github.com/ewe-studios/ewe_platform/actions/runs/48083478172)

## Retry cleanup after the test exits

Use the original private state directory on the Unix test machine.
Select one provider and the original account and region. Use the original Google Cloud project and location for Google Cloud.
The native Google Cloud test also requires the original key ring and an approved short-lived access token.
Do not copy credentials into the state directory.

Run only the command for the selected provider. Replace the example path with the path from the failed test.

```sh
foundation-ci live-kms --provider aws --recover /absolute/original/path
foundation-ci live-kms --provider gcp --recover /absolute/original/path
```

The runner selects the cleanup test without enabling resource creation.
The provider checks the original record and retries the unfinished cleanup.
A failed attempt keeps the record. A successful attempt removes the empty private directory.
See the [selector tests](../../../../backends/foundation_ci/tests/live_kms.rs) and [lifecycle tests](../../../../backends/foundation_auth/tests/kms/lifecycle.rs).

## Google Cloud cleanup after an interrupted create

The provider reserves the private record before it contacts Google Cloud.
It records each confirmed key version before it sends another create request.
An optional `pending_create` field identifies the first or second request when its outcome is uncertain.
Earlier records without this field retain their confirmed versions.

If recovery reports an unconfirmed request, keep the original directory.
Recovery checks only confirmed versions. It cannot infer ownership from a candidate name.
The provider refuses another deployment with the same record.
A crash can leave a pending request even when the provider never receives it.
