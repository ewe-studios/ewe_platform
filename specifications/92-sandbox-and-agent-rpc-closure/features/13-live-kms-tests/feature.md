---
feature: "Live AWS and GCP KMS tests"
status: "pending"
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

The feature adds two layers:

| Layer | Runs | Uses |
|---|---|---|
| Emulator | Every pull request | moto for AWS KMS; localgcp for GCP KMS |
| Live | Nightly and manual, with credentials | The real accounts |

## 2. Behaviour the tests must prove

| # | Scenario | Given | When | Then |
|---|---|---|---|---|
| B1 | Envelope round trip on AWS | the moto endpoint | a sealer seals and opens a record | the bytes match |
| B2 | Envelope round trip on GCP | the localgcp endpoint | a sealer seals and opens a record | the bytes match |
| B3 | A bad credential fails typed | the emulator with a wrong key | a seal runs | a typed authentication error, not a panic |
| B4 | The live test is opt-in | no credentials | the suite runs | the live tests skip with a printed reason |
| B5 | The live test cleans up | real credentials | the nightly job runs | no key remains after the run |

## 3. Work

| Task | Work |
|---|---|
| T1 | Add the moto and localgcp services to `ci/local-services` and the KMS workflow. |
| T2 | Add the emulator tests, keyed on an endpoint from the environment. |
| T3 | Add the real-account test, ignored by default and enabled by the nightly workflow secret. |
| T4 | Prove cleanup: the test destroys every key it made, and the GCP check fails when one remains. |

## 4. Tests, drivers and oracles

| Test | Kind | Driver | Oracle |
|---|---|---|---|
| B1, B2 | integration | moto, localgcp | expected outcome |
| B3 | fault | a wrong key | typed error |
| B4 | policy | no credentials | a printed skip |
| B5 | conservation | the real account | no key remains |

## 5. Verify

```bash
cargo test -p foundation_auth --profile uat --features kms-aws
cargo test -p foundation_gcp_kms --profile uat
```

## 6. Done when

- The emulator tests run on every pull request that touches the backends.
- The live tests run nightly with credentials and skip without them.
- #984 closes with the red/green evidence.
