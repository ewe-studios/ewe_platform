---
feature: "Live cloud resources with the cloud CLI"
status: "complete"
priority: "high"
model: "sonnet"
phase: "2"
depends_on: ["00-live-proof"]
crates: ["foundation_auth"]
---

# Feature 04: Live cloud resources with the cloud CLI

_Written in ASD-STE100 Simplified Technical English (STE)._

**Abbreviations.** Amazon Web Services (AWS); Google Cloud Platform (GCP);
Key Management Service (KMS); command-line interface (CLI).

## 1. Goal

Verify encryption and cleanup against the real AWS and Google Cloud key services.
The operator can supply credentials through a configured provider CLI.

The [shared key service test lifecycle](../13-live-kms-tests/feature.md) now owns this proof.
The manual command selects tests. Each test uses its typed deployment provider to create and clean up resources.

## 2. Run one provider

Use a scratch account or project with the permissions required by its deployment provider.
Supply an explicit region for AWS or a project for Google Cloud.

```bash
cargo run --locked --profile uat -p foundation_ci -- live-kms --provider aws
cargo run --locked --profile uat -p foundation_ci -- live-kms --provider gcp
```

For AWS, set `AWS_REGION`, `AWS_ACCESS_KEY_ID`, and `AWS_SECRET_ACCESS_KEY`.
For Google Cloud, set `GCP_PROJECT` and `GCP_ACCESS_TOKEN`. The default location is `global`.
To use an already configured provider command-line session, add `--cli-credentials`.

The selector lists the exact tests before it starts either test body.
If credentials are absent or the features do not select the expected test, it reports that condition.
The AWS test checks scheduled deletion. The Google Cloud test checks version destruction scheduling and refusal of key use.
Google Cloud retains the key ring after cleanup.


On local cleanup failure, the test reports the retained provider state path.
The state files grant access to their owner and contain no credential.
The Unix directory also uses mode 0700.
The hosted workflow retains state only while its runner exists.

## 3. Previous proof (2026-11-28)

The task passed live in `us-east-1` and `ewestudiosnigeria/global`: four tests, zero failures,
teardown done. The AWS keys are `PendingDeletion` and the aliases are gone. The Google Cloud
key ring and the two key entries stay listed; their versions are destroyed. A repeat run now
works because of #1113.
