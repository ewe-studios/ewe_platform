# Sandbox and agent service release

## Targeted public package release on 21 December 2026

The owner directs the required package releases from the Mac.
The [consumer check](../../specifications/92-sandbox-and-agent-rpc-closure/progress.md#cloudflare-consumer-check-on-21-december-2026) identifies 40 additional required clients.
The release covers 47 packages. Verify the public version before each upload.
The [first six public archives](../../specifications/92-sandbox-and-agent-rpc-closure/progress.md#first-six-public-archives-on-21-december-2026) match their registry checksums and source revisions.

| Order | Package | Version | Evidence before the next step |
| --- | --- | --- | --- |
| 1 | `foundation_netio` | 0.0.22 | [Public checksum and source](../../specifications/92-sandbox-and-agent-rpc-closure/progress.md#public-netio-0022-on-21-december-2026) match. |
| 2 | `foundation_api_common` | 0.0.4 | Verify the NetIO request type. |
| 3 | `foundation_deployment` | 0.0.10 | Verify the shared client and request builder. |
| 4 | `foundation_cloudflare_access` | 0.3.0 | Verify protected Worker reservations. |
| 5 | `foundation_cloudflare_workers` | 0.3.0 | Verify the corrected creation request. |
| 6 | `foundation_cloudflare_zones` | 0.3.0 | Verify the zone request types. |
| 7–46 | The 40 groups below | 0.3.0 | Verify each group with the shared client. |
| 47 | `foundation_deployment_cloudflare` | 0.5.0 | Check the complete consumer against all updated clients before publication. |

The [final Deployment receipt](../../specifications/92-sandbox-and-agent-rpc-closure/progress.md#public-cloudflare-deployment-050) confirms the 47th public package.

### Generated client batches

[Public receipts through batch 8](../../specifications/92-sandbox-and-agent-rpc-closure/progress.md#public-client-batch-8) confirm 46 of the 47 releases.

Add the prefix `foundation_cloudflare_` to each group name.
The registry lists version 0.2.0 for all 40 groups at the first check.
Process at most five per batch. Honor each registry retry time.

| Batch | Groups in order |
| --- | --- |
| [1](../../specifications/92-sandbox-and-agent-rpc-closure/progress.md#public-client-batch-1) | `accounts`, `ai`, `analytics`, `apps`, `billing` |
| [2](../../specifications/92-sandbox-and-agent-rpc-closure/progress.md#public-client-batch-2) | `cache`, `certificates`, `data`, `devices`, `dns` |
| [3](../../specifications/92-sandbox-and-agent-rpc-closure/progress.md#public-client-batch-3) | `domains`, `email`, `entitlements`, `events`, `ips` |
| [4](../../specifications/92-sandbox-and-agent-rpc-closure/progress.md#public-client-batch-4) | `load_balancers`, `logs`, `magic_wan`, `media`, `migration` |
| [5](../../specifications/92-sandbox-and-agent-rpc-closure/progress.md#public-client-batch-5) | `network`, `profile`, `queues`, `radar`, `reports` |
| [6](../../specifications/92-sandbox-and-agent-rpc-closure/progress.md#public-client-batch-6) | `resources`, `routes`, `rules`, `secrets`, `security` |
| [7](../../specifications/92-sandbox-and-agent-rpc-closure/progress.md#public-client-batch-7) | `security_center`, `shares`, `storage`, `stream`, `targets` |
| [8](../../specifications/92-sandbox-and-agent-rpc-closure/progress.md#public-client-batch-8) | `tasks`, `tenants`, `tokens`, `tracer`, `waiting_rooms` |

Check the generated source against the pinned inputs.
Use stable Cargo to verify each archive with its locked registry dependencies.
Inspect the normalized manifest and compare each dependency checksum with its verified archive.
Confirm the public download, checksum and source revision before the next dependent upload.
Resume at the first missing package after a retry. Do not repeat successful uploads.
Repeat the consumer check with the final public packages and no local overrides.

The default archive check closes [#2586](https://github.com/ewe-studios/ewe_platform/issues/2586) and [#2792](https://github.com/ewe-studios/ewe_platform/issues/2792).
The [public consumer](../../specifications/92-sandbox-and-agent-rpc-closure/progress.md#final-public-consumer-check) compiles all 40 calls and closes [#2810](https://github.com/ewe-studios/ewe_platform/issues/2810).
The verified public release closes [#2301](https://github.com/ewe-studios/ewe_platform/issues/2301).

## Confirmed repairs on master

| Failure | Repair and verification |
| --- | --- |
| [#2668](https://github.com/ewe-studios/ewe_platform/issues/2668) | The guest-services lint rejects an unused receiver. [#2667](https://github.com/ewe-studios/ewe_platform/pull/2667) merges at `644b6e844`. The Linux guest check and all 38 feature selections pass before merge. |
| Unused `Ctx` import in the native file-system shim | [#2673](https://github.com/ewe-studios/ewe_platform/pull/2673) merges at `0297a5a86`. The import now requires the applicable features. [Original failing job](https://github.com/ewe-studios/ewe_platform/actions/runs/50495426874/job/155812215484) |
| [#2683](https://github.com/ewe-studios/ewe_platform/issues/2683) | The disconnect test now waits for tag publication after cleanup. [#2673](https://github.com/ewe-studios/ewe_platform/pull/2673) merges the fix. Twenty consecutive Mac checks pass. |

All three repairs form part of current master `7f0275cff`.
The full master verification remains a separate gate.

GitHub publishes [version 0.0.10](https://github.com/ewe-studios/ewe_platform/releases/tag/agent_sandbox-v0.0.10) on 16 December 2026.
The release uses revision `4ccd0f2fd`. This revision precedes the native storage migration in pull request #2518.

| Work | Remaining check |
|---|---|
| [Secure calls](stories/01-secure-agent-calls/STORY.md) | Issue #2317 is closed. The wider audit remains open under #447. |
| [Named hosts](stories/04-deploy-to-a-named-host/STORY.md) | Verify owner isolation and recovery with current storage keys. |
| [Storage](tasks/07-deployment-storage/task.md) | The native checks pass on all three systems. Pull request #2518 merges the storage changes. |
| Presets | All seven version 6 entries match the release inputs. Linux and macOS return the expected agent capabilities. |

Run the external WireGuard check last.
The owner approves the signed tag at revision `4ccd0f2fd`. The [production run](https://github.com/ewe-studios/ewe_platform/actions/runs/49664915875) passes all production checks.

The [public installation](../../specifications/completed/77-foundation-platform-sandbox/progress.md#published-version-0010-on-16-december-2026) passes on Apple Silicon.
The production signature, Worker archive, all 23 payloads and their checksums pass verification.
Issue #2076 closes. The newer work in pull request #2544 needs separate integration checks.

The [public Linux installation](../../specifications/completed/77-foundation-platform-sandbox/progress.md#public-linux-installation-on-16-december-2026) completes in 434 seconds. The local guest still needs the configured jail root.
