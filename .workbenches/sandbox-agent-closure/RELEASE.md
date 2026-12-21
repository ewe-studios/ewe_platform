# Sandbox and agent service release

## Targeted public package release on 21 December 2026

The owner directs the required package releases from the Mac.
Start with the seven packages below in dependency order.
Publish additional packages only when the verified public dependency graph requires them.
Confirm the current public registry versions before the version changes.

| Order | Package | Candidate or required change |
| --- | --- | --- |
| 1 | `foundation_netio` | [0.0.22](https://crates.io/crates/foundation_netio/0.0.22) is public, with redirect control. [#2792](https://github.com/ewe-studios/ewe_platform/issues/2792) |
| 2 | `foundation_api_common` | 0.0.4, with the same NetIO request type. [#2810](https://github.com/ewe-studios/ewe_platform/issues/2810) |
| 3 | `foundation_deployment` | 0.0.10, with the compatible API common re-export. |
| 4 | `foundation_cloudflare_access` | Compatible generated request types. Confirm the unused release version. |
| 5 | `foundation_cloudflare_zones` | Compatible generated request types. Confirm the unused release version. |
| 6 | `foundation_cloudflare_workers` | 0.3.0, with the corrected creation request. [#2586](https://github.com/ewe-studios/ewe_platform/issues/2586) |
| 7 | `foundation_deployment_cloudflare` | 0.5.0, with the compatible public dependency graph. [#2301](https://github.com/ewe-studios/ewe_platform/issues/2301) |

The earlier [private archive verification](../../specifications/92-sandbox-and-agent-rpc-closure/progress.md#cloudflare-package-compatibility-on-21-december-2026) passes with the earlier candidate versions.
The new NetIO 0.0.22 archive and 28 redirect tests pass.
The public registry checksum matches the verified temporary registry archive.
[Publication receipt](../../specifications/92-sandbox-and-agent-rpc-closure/progress.md#public-netio-0022-on-21-december-2026)
Workers 0.3.0 fails with 232 type mismatches in the new grouped check.
The public API common 0.0.3 archive still uses the NetIO 0.0.21 request type.
[Issue #2810](https://github.com/ewe-studios/ewe_platform/issues/2810) tracks this boundary failure.

Verify each final archive with stable Cargo and the configured shared storage.
Inspect normalized dependency versions, archive contents and checksum.
Verify body streams, the common re-export, reservation and name-conflict tests, and authenticated redirects.
After publication, confirm each version and checksum in the public registry before publishing its dependent package.
Repeat the locked package verification against the published dependency graph.
Verify #2586, #2792, and #2810 with the local archives. Track public publication separately under #2301.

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

The [public installation](../../specifications/77-foundation-platform-sandbox/progress.md#published-version-0010-on-16-december-2026) passes on Apple Silicon.
The production signature, Worker archive, all 23 payloads and their checksums pass verification.
Issue #2076 closes. The newer work in pull request #2544 needs separate integration checks.

The [public Linux installation](../../specifications/77-foundation-platform-sandbox/progress.md#public-linux-installation-on-16-december-2026) completes in 434 seconds. The local guest still needs the configured jail root.
