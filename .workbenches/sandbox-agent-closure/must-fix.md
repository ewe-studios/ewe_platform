# Sandbox closure checks for pull request 2321

## Scope and evidence

This record covers sandbox release and security checks for [pull request 2321](https://github.com/ewe-studios/ewe_platform/pull/2321). The reviewed commit is `2faf5aa01ec1dbe22b28f237fbd96db081ede745`. The current local tip is `2e71377760dca17c673cbf95788a341b4c28900c`. Public records below cover the reviewed commit. No public run for the local tip appeared during this review.

## Failed checks

| Check and record | Severity | Cause | Issue and owner | Fix and closure proof |
|---|---|---|---|---|
| [Sandbox Plan job](https://github.com/ewe-studios/ewe_platform/actions/runs/49248777455/job/151513279972) | High | The nested Component Explorer lockfile cannot pass `cargo metadata --locked`. This is a direct failure in the shared plan. | [#2318](https://github.com/ewe-studios/ewe_platform/issues/2318) is high severity, open, and externally owned. | The external owner refreshes the named lockfile. Proof requires the nested lockfile check and sandbox Plan job to pass on a new run. |
| [Checks passed aggregate](https://github.com/ewe-studios/ewe_platform/actions/runs/49248777455/job/151532811671) | High | This is downstream of Plan. It reports `PLAN: failure` and exits. | `host_specs` owns integration and aggregate verification. #2318 remains external. | After the lockfile fix, `host_specs` confirms both Plan and Checks passed succeed on the same run. |
| [Sandbox Plan job](https://github.com/ewe-studios/ewe_platform/actions/runs/49299052589/job/151686392354) | High | The nested `cf-agent-rpc` example lockfile needs an update. Cargo refuses to update it because the check uses `--locked`. | [#2330](https://github.com/ewe-studios/ewe_platform/issues/2330) is high severity and assigned to `agent_specs`. It is separate from the Component Explorer lockfile in #2318. | `agent_specs` refreshes only the named example lockfile and checks the consolidated dependency graph. Proof requires the nested lockfile check and a new Plan job to pass. |
| [Checks passed aggregate](https://github.com/ewe-studios/ewe_platform/actions/runs/49299052589/job/151693582485) | High | This is downstream of Plan. It reports `PLAN: failure` and exits. | `host_specs` owns integration and aggregate verification. #2318 and #2330 remain open. | After both lockfile fixes, `host_specs` confirms Plan and Checks passed succeed on the same run. |
| [CodeQL check](https://github.com/ewe-studios/ewe_platform/runs/151515398091) and [alert 192](https://github.com/ewe-studios/ewe_platform/security/code-scanning/192) | High | Rule `py/clear-text-logging-sensitive-data` identifies `ci/issue_cloudflare_registry_push_credential.py:126` as a direct security finding. | `tower_checks` owns the helper fix. Commit [`fb377a7a4`](https://github.com/ewe-studios/ewe_platform/commit/fb377a7a4ae0542676bb118a9aa36429732471e3) changes the issuer success output. | Proof requires a new CodeQL scan on the current tip with no new alert at line 126, and alert 192 marked fixed or closed. The reviewed public scan still fails. |

## Expected manual workflow skips

The `sandbox_only=true` rehearsal was a manual workflow. These skips match its selected scope. They are not failed checks and do not prove release completion.

| Skipped job | Public record | Interpretation |
|---|---|---|
| Assemble private version 6 preset inputs | [job 151560014620](https://github.com/ewe-studios/ewe_platform/actions/runs/49248867751/job/151560014620) | Manual workflow selection skipped producer input assembly. |
| Push the verified Worker image | [job 151560014408](https://github.com/ewe-studios/ewe_platform/actions/runs/49248867751/job/151560014408) | Manual workflow selection skipped tag-only protected publication. No credential was issued and no image was pushed. |
| Attach to the GitHub release | [job 151571400669](https://github.com/ewe-studios/ewe_platform/actions/runs/49248867751/job/151571400669) | The manual workflow did not publish or attach a release. |
| Verify the default Linux release archive | [job 151513587343](https://github.com/ewe-studios/ewe_platform/actions/runs/49248867751/job/151513587343) | The manual workflow did not select this release verification. |
| Publish dry-run and package matrix | [dry-run](https://github.com/ewe-studios/ewe_platform/actions/runs/49248777455/job/151532812824), [matrix job 1](https://github.com/ewe-studios/ewe_platform/actions/runs/49248777455/job/151532813600), [matrix job 2](https://github.com/ewe-studios/ewe_platform/actions/runs/49248777455/job/151532814189) | These publication jobs were outside the manual sandbox check selection. |

## Missing stable evidence

Expected skips do not close the open release issues. The proof below remains required.

| Issue and owner | Evidence still needed | Closure proof |
|---|---|---|
| [#2076](https://github.com/ewe-studios/ewe_platform/issues/2076), `host_specs` produces and `tower_checks` verifies | One source-matched local staging image push succeeded. Registry digest `sha256:f56dc61b86e9fc25c13c65dce3bc7e54bb6c66df95675cf6cc24c526d962f9b0` is recorded. Stable-tag producer input assembly and the version 6 catalog remain unverified. | A source-matched producer run creates the version 6 preset inputs and catalog. `tower_checks` verifies the packages. Keep the staging image and release assets private. Record a later stable upload only after owner approval. |
| [#2102](https://github.com/ewe-studios/ewe_platform/issues/2102), `host_specs` owns release checks and `tower_checks` verifies packages | Signing and install fixtures pass. Current master and draft release verification remain pending. | Record successful signing and installation checks against current source and the release draft. Keep sandbox releases private until signature verification passes. |

The catalog, sandbox package jobs, and downloaded Firecracker demo passed in run `49248867751`. These results do not replace the missing #2076 and #2102 evidence. Issue #2318 remains external and open until its owner fixes the nested lockfile.
