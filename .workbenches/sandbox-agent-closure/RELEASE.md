# Sandbox and agent service release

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
