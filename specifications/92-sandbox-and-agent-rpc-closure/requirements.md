# Spec 92 — Closing specs 77 and 83

_Written in ASD-STE100 Simplified Technical English (STE). Code and identifiers stay as they
are._

**Abbreviations.** continuous integration (CI); Cloudflare Worker (Worker); Durable Object
(DO); Key Management Service (KMS); deterministic simulation testing (DST); AeroSpace and
Defence Industries Association of Europe (ASD), the owner of the STE standard ASD-STE100.

Status on 21 December 2026: **acceptance remains open**.
The [acceptance ledger](acceptance.md) records evidence for features 00 to 17.
Sixteen of the 18 features meet their acceptance conditions.
The full master audit and the remaining Feature 15 issues keep the spec open.
The workstreams of the completed features live in
[`specifications/96-issue-workstreams/`](../96-issue-workstreams/README.md).

## 1. Goal

Turn "implemented" into "proven and clean" for spec 77 (the sandbox) and spec 83 (agent RPC).

Every feature of the two specs is merged on `master`. This spec adds no capability. It does
three things:

1. Run the real services and the real environments in CI, and make those jobs green.
2. Finish the one design gap that changes what the tests prove (the DST harness).
3. Close the recorded correctness and coverage findings, oldest first.

A feature of this spec is done when its issues are closed, not when its code compiles.

## 2. Scope

| # | Feature | What it closes |
|---|---|---|
| 00 | [Live proof](features/00-live-proof/feature.md) | The Cloudflare live path, the red `sandbox-cloudflare` job, the AWS and GCP KMS tests, the WebCrypto runtime test |
| 01 | [DST fidelity](features/01-dst-fidelity/feature.md) | #908 part (b): the DST `TestWorld` runs the real registry and session |
| 02 | [Sandbox follow-ups](features/02-sandbox-follow-ups/feature.md) | #977, #978, #966, #969, #970, #972, #1013, #1022, #1023, #935, #1008 |
| 03 | [GCP KMS over gRPC](features/03-gcp-kms-grpc/feature.md) | The Cloud KMS protos, a gRPC path in `GcpKmsBackend`, and localgcp as the local emulator (#984, GCP half) |
| 04 | [Live cloud resources with the cloud CLI](features/04-live-cloud-resources/feature.md) | Real AWS and GCP KMS resources, created and destroyed by the cloud CLI, for the gated proof (#984) |
| 05 | [Remove the auth back edge from connectrpc](features/05-connectrpc-auth-layering/feature.md) | `foundation_connectrpc` no longer depends on `foundation_auth` (#1107, #756) |
| 06 | [Cloudflare demo](features/06-cloudflare-demo/feature.md) | The sandbox and the agent RPC in one deployed application |
| 07 | [Google Cloud Run demo](features/07-gcp-cloudrun-demo/feature.md) | Two authenticated agent services stream separate model replies to one local client |
| 08 | [`foundation_ai_agentrpc` and no models in the sandbox](features/08-ai-agentrpc-rename-and-layering/feature.md) | The rename, the end of decision D16, and the model code out of `foundation_sandbox` |
| 09 | [Registrar supervision](features/09-registrar-supervision/feature.md) | Manifest version 2 with `services`, and the registrar that starts, probes, keeps and stops them |
| 10 | [Record writes at the host boundary](features/10-host-boundary-record-writes/feature.md) | The create task defers record writes; the host flushes them (#1283) |
| 11 | [Green the combined landing check set](features/11-green-the-landing/feature.md) | Every required check on the combined landing is green, or an allow-failure names its issue (#1473, #1474, #1475) |
| 12 | [Test and runner hygiene](features/12-test-and-runner-hygiene/feature.md) | #1409, #1463 and #1478: one Worker per container test, a typed nested-build error, and no retained outcomes |
| 13 | [Live AWS and GCP KMS tests](features/13-live-kms-tests/feature.md) | #984: emulator tests on every pull request and live tests nightly |
| 14 | [A TLS HTTP/2 client for the agent RPC](features/14-tls-h2-client/feature.md) | #1223: the client reaches a TLS h2 endpoint, which unblocks feature 07 |
| 15 | [The open high-severity issues](features/15-open-high-issues/feature.md) | The 17 original issues and additional high-severity issues that directly affect sandbox or agent serving |

Out of scope:

- The owner excludes Docker Sandboxes (`sbx`) under Spec 77, Feature 16 and decision D18.
- New drivers, new deploy targets and new sandbox images.
- The authentication issues (#1468, #1469) and the `foundation_auth` changes: another lane owns
  them.
- Spec 69 work, which another person owns.
- Unrelated user interface (UI) defects and other lanes, except the original Feature 15 issues.
  The owner confirms that `foundation_ui` is unrelated to this spec on 21 December 2026.
- The `deno_*` set and issue #139 (replace `deno_core` with the `v8` crate). The study is
  done: Deno is only the embedded test runtime in `foundation_testbed`, the move is 2,300 to
  3,000 new lines, and no `deno_*` alert is open. The recommendation is to bump the whole
  Deno set to `deno_core` 0.413 as one group and keep #139 as the contingency; the assessment
  is recorded on #139. This spec does not carry that bump.

## 3. Rules

1. Every task names the issue it closes.
2. A test against a real service uses that service, not a stub (specifications rule 3). When
   no local form exists, the test is ignored by default and runs in a release workflow.
3. A secret never enters the repository, a log, a plan or a test fixture. Read it from the
   environment; the owner keeps `CLOUDFLARE_ACCOUNT_ID` and
   `CLOUDFLARE_WORKERS_AI_API_TOKEN` in the shell and in `~/.userenv`.
4. **Local first.** A test that needs a real service runs on a developer machine against that
   service. A missing credential makes the test print which value is missing and return; it
   never makes the test fail, and a skip is not a pass. CI runs such a test only when the
   owner adds the secret; the workflow gates on it and says when it did not run.
5. A change that needs a new credential names the exact scope in its task. The operator
   grants the least privilege.
6. Keep the spec's `progress.md` and `learnings.md` current (spec 77 rule 10).
7. Every bug found becomes an issue with a severity (spec 77 rule 9).

## 4. Credentials the features need

| Feature | Credential | Scope |
|---|---|---|
| 00 Cloudflare live | `CLOUDFLARE_API_TOKEN`, `CLOUDFLARE_ACCOUNT_ID` | Workers Scripts Edit, D1 Edit, R2 Edit, Workers AI Read |
| 00 AWS KMS | `AWS_ROLE_ARN` through GitHub OIDC, or `AWS_ACCESS_KEY_ID` and `AWS_SECRET_ACCESS_KEY` for a scratch account | `kms:CreateKey`, `Encrypt`, `Decrypt`, `DescribeKey`, `GenerateDataKey`, `ScheduleKeyDeletion` |
| 00 GCP KMS | `GOOGLE_APPLICATION_CREDENTIALS` through workload identity federation | `roles/cloudkms.admin` on one key ring, for the test to create and delete keys |
| 00 Vault | none: the dev server runs in Docker | — |

The owner already provides the first row. The AWS and GCP rows are new; the feature says what
happens when they are absent (the test prints the reason and returns).

## 5. Done when

- The full `check.yaml` run with `packages=all` is green on `master`, including
  `sandbox-cloudflare` and `sandbox-e2e`.
- The Cloudflare live test runs against the owner's account and records its date and result.
- The AWS and GCP key service tests pass against the real services, and the Vault test passes in the normal run.
  On 21 December 2026, the owner accepts the [four live tests from 28 November](progress.md#feature-04-result-2026-11-28).
  A manual hosted repeat becomes an [optional check](../../.workbenches/sandbox-agent-closure/tasks/06-release-and-safety/task.md#optional-hosted-key-service-check).
- The WebCrypto sealer has a runtime test in the browser job.
- #908 part (b) lands: the DST `TestWorld` uses the real registry, and 32 seeds give the same
  trace twice.
- The ten issues of feature 02 are closed.
- #1107 and #756 are closed: `foundation_connectrpc` no longer depends on `foundation_auth`
  (feature 05).
- The rename lands (feature 08): the crates are `foundation_ai_agentrpc` and
  `foundation_ai_agentrpc_dst`, the binary is `ai_agentrpc`, and `foundation_sandbox` has no
  model code.
- The manifest accepts version 2 with a `services` list, and the registrar starts, probes,
  keeps and stops each declared service (feature 09).
- The create task awaits no storage call, the host flushes the record before it reports
  success, and #1283 is closed (feature 10).
- The combined landing is green on every required check (feature 11).
- #1409, #1463 and #1478 are closed (feature 12).
- The AWS and GCP KMS backends have emulator tests on every relevant pull request.
  The nightly workflow runs live tests when the owner provides credentials (feature 13).
- The client reaches a TLS h2 endpoint, and #1223 is closed (feature 14).
- All 17 original Feature 15 issues are closed, including the workspace dependency issue #447.
- Additional high-severity issues that directly affect sandbox or agent serving are closed.
  This includes defects in the shared dependencies that these services use (feature 15).

Completed specs 78 and 82 stay as historical records and keep their original names. Features
08 and 09 extend them; the addenda at the end of their `requirements.md` point here.

## 6. Order

1. Feature 11 first: the combined landing must be green on every required check.
2. Feature 00: the red job blocks every claim about the Cloudflare path.
3. Feature 03 after it: the GCP gRPC path and localgcp, so the KMS tests run locally.
4. Feature 04: the live resources with the cloud CLI, when the operator provides the credentials.
5. Feature 01: it changes what the DST proves and touches `foundation_ai` and
   `foundation_core`.
6. Feature 08 after feature 00: it renames the crate and the binary and removes the model code
   from `foundation_sandbox`.
7. Feature 09 after feature 08: manifest version 2 and the registrar supervision.
8. Feature 10 after feature 00: the live create needs the host-boundary write.
9. Feature 12 and feature 13 after feature 11, in either order.
10. Feature 14 before feature 07: the client needs TLS h2 to reach Cloud Run.
11. Feature 15 after feature 11: close the original issues and the high-severity issues in scope.
12. Feature 02 last: a list of independent, small corrections, in severity order.

## Approved follow-up features

- [Two agents with portable kernels and guest disks](features/16-two-agent-kernel-demo/feature.md)
- [Install the release and try the sandbox](features/17-release-and-pages/feature.md)
