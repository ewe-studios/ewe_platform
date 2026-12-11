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
| Live | Nightly and manual, behind a feature flag | The same provider against the real account |

This exercises the deployment crate. If a provider is missing a step (a service, a key, an
endpoint), the fix goes into `foundation_deployment`, not into a test script.

## 2. Behaviour the tests must prove

| # | Scenario | Given | When | Then |
|---|---|---|---|---|
| B1 | Envelope round trip on AWS | the moto endpoint | a sealer seals and opens a record | the bytes match |
| B2 | Envelope round trip on GCP | the localgcp endpoint | a sealer seals and opens a record | the bytes match |
| B3 | A bad credential fails typed | the emulator with a wrong key | a seal runs | a typed authentication error, not a panic |
| B4 | The live test is behind a flag | the feature flag is off | the suite runs | the live tests skip with a printed reason |
| B5 | The live test runs when enabled | the flag is on and credentials exist | the suite runs | the live tests run against the real account |
| B6 | The live test cleans up | real credentials | the nightly job runs | no key remains after the run |

## 3. Work

| Task | Work |
|---|---|
| T1 | Add a `foundation_deployment` provider for the KMS test resource: it starts moto or localgcp, or reaches the real account, and returns the endpoint, credentials and key as a typed deployment. |
| T2 | Make the emulator tests consume that deployment; no test starts a service. |
| T3 | Add the real-account test behind a feature flag. It skips with a printed reason until the flag is on; the workflow that turns the flag on installs the AWS and GCP command-line tools and the credentials. |
| T4 | Prove cleanup: the deployment destroys every key and service it made, and the check fails when one remains. |
| T5 | Fix every gap the tests expose in `foundation_deployment`; file an issue with a severity for each gap outside this change. |

## 4. Tests, drivers and oracles

| Test | Kind | Driver | Oracle |
|---|---|---|---|
| B1, B2 | integration | moto, localgcp | expected outcome |
| B3 | fault | a wrong key | typed error |
| B4 | policy | no credentials | a printed skip |
| B5 | conservation | the real account | no key remains |

## 5. Verify

```bash
cargo test -p foundation_deployment --profile uat
cargo test -p foundation_auth --profile uat --features kms-aws
cargo test -p foundation_gcp_kms --profile uat
```

## 6. Done when

- The emulator tests run on every pull request that touches the backends.
- The live tests run nightly with credentials and skip without them.
- #984 closes with the red/green evidence.

## Verification status

The integration branch contains emulator tests, live tests, and a nightly workflow that checks for credentials.
The latest audited nightly run passed its credential check and skipped the live test step.
This run confirms the skip behavior. A real-account result requires a run that executes the live tests and checks cleanup.
[Audited nightly run](https://github.com/ewe-studios/ewe_platform/actions/runs/48083478172)
