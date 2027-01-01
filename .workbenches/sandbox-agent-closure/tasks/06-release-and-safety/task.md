# Cloud services, release and safety decisions

The owner approves decisions 22 through 31 on 13 December 2026.

| Decision | Acceptance requirement |
| --- | --- |
| 22. Cloud keys (#2133, #1483) | Use one resource lifecycle for manual and automated tests. Check selection before provisioning. Verify one cleanup per resource. |
| 23. Emulator (#1117) | Track the upstream defect and retain the regression test. Avoid a permanent fork. |
| 24. Catalog (#2076) | Generate the two guest disks, image digests and Worker archive through the version 6 release workflow. |
| 25. Publication | Verify completeness, signatures and installation before publication. Keep failures private and allow retry. |
| 26. Dependencies (#447) | Repair applicable vulnerabilities. Verify the workspace and embedded Firecracker dependency trees separately. |
| 27. Guest files | Enforce the guest root under native and emulated execution. Refuse operations when the runtime cannot guarantee containment. |
| 28. Capabilities | Return an explicit unsupported capability error. Never select a weaker isolation mode silently. |
| 29. Disk builder | Keep the prototype separate until correctness, containment, memory and performance checks pass. |
| 30. Issue closure | Verify the fix on master and link the evidence. Keep fixes on unmerged branches open. |
| 31. Obsolete issues | Cite the decision and the change that removes the functionality before closure. |

## Automated preset production for issue 2076

The owner approves implementation of the automated release workflow on 13 December 2026.
The host worker (`host_specs`) owns production. The Tower worker (`tower_checks`) verifies the packages.
The owner retains merge and publication control.

A preset contains the files and settings for a supported deployment target.
A digest identifies the exact contents of an image.
The release workflow obtains its inputs from its own production jobs.
Routine releases require no manual producer run identifier or image digest.

```mermaid
flowchart TD
  A[Select one source revision] --> B[Build guest disks for both architectures]
  A --> C[Build Docker and Worker images]
  A --> D[Package the Worker archive]
  C --> E[Record immutable image digests]
  B --> F[Assemble the preset archive]
  E --> F
  D --> F
  F --> G[Generate the version 6 catalog]
  G --> H[Verify inventory and signatures in a separate job]
  H --> I[Test installation, guest startup and agent operation]
  I --> J[Require owner authorization for publication]
```

The verification job consumes the exact artifacts from the production jobs.

- Build the Firecracker and libkrun presets for both supported processor architectures.
- Generate `sandbox-preset-inputs` with its manifest, disk archives and checksums.
- Keep intermediate release artifacts private. Reject missing or unverified inputs.
- Update the staged installation guide and link it from the workflow.

```gherkin
Scenario: Verify a complete release from one revision
  Given the workflow receives no manual producer identifier or image digests
  When the producer jobs succeed
  Then the verification job checks the complete version 6 catalog and signatures
  And a clean installation uses the verified catalog
  And the guest starts and the agent answers a request

Scenario: Refuse an incomplete release
  Given a required artifact is missing or a digest differs
  When the verification job checks the release
  Then the workflow identifies the failed check and prevents publication
```

## Cloudflare image publication for issue 2076

On 14 December 2026, the owner approves this plan and directs the workers to start immediately.
This decision supersedes earlier proposals for a Cloudflare account token in GitHub.

Continuous integration and continuous delivery (CI/CD) can push the Worker container image to the Cloudflare managed registry.
The owner alone controls local administration and deployment.
The Worker archive contains the code that runs outside the container.
The workflow packages that archive separately.

The diagram shows the only Cloudflare credential that reaches the release job.

```mermaid
flowchart LR
    A[Owner on local machine] -->|Request push only with expiry| B[Cloudflare managed registry]
    B -->|Temporary registry login| C[Owner runs local helper]
    C -->|Registry login only| D[Protected GitHub environment]
    E[Build and test image without credentials] --> F[Isolated upload job]
    D -->|Approved release only| F
    F -->|Push agent-rpc-worker| B
    F -->|Record image digest| G[Release catalog]
    A -->|Local deployment credential| H[Owner deploys separately]
```

### Registry credential validation for issue 2076

Use the documented Cloudflare response fields. Treat the registry password as a secret with no required internal format.
Bind the response to the local push-only request. Limit the lifetime to 129600 minutes (90 days).
Accept only a successful response to the helper's own push-only request.
Check the login at the fixed registry root before storage. Reject redirects.
The registry uses Basic authentication. This check confirms login only.
Use the requested duration to set a local deadline. Reject any explicit conflicting rights or expiry.
Only the protected release upload tests actual push access.
Do not upload, download, or list images during validation.
Use simulated replies to test each failure and the protected secret transfer.
Report the failed step without credentials. Keep live issuance separate from these tests.
The [Cloudflare credential response](https://developers.cloudflare.com/api/containers/registries/credentials/methods/generate/) does not document returned permissions or expiry.
The [Docker registry authentication guide](https://docs.docker.com/reference/api/registry/auth/) describes opaque bearer tokens and operation-specific scopes.
These checks support login validation only, not independent proof of registry rights or expiry.

### Worker assignments

- `host_specs` owns the release workflow, the isolated upload job, the guide and integration into pull request 2291.
- `tower_checks` owns the local helper and tests with simulated credentials.
- The coordinator reviews both changes and the evidence before delivery.
- The owner issues and renews credentials locally. Workers must never read or use the owner's administrator or deployment credentials.

### Release requirements

1. Request only `push` from the [Cloudflare managed registry](https://developers.cloudflare.com/api/containers/registries/credentials/methods/generate/).
2. Request 129600 minutes. Reject another registry or a response that conflicts with the request.
3. Keep the issuing credential outside GitHub. Never use automatic login discovery or store secrets in files or logs.
4. Store only the temporary registry login in a protected GitHub environment.
5. Restrict the upload job to authorized releases and the configured account's `agent-rpc-worker` image.
6. Give build jobs, pull requests and untrusted branches no access to the registry login.
7. Push the image and record its content digest from the upload result. Do not pull or list images.
8. Give the workflow no Cloudflare account token, deployment rights, deletion rights or credential renewal function.
9. Stop publication if the local deadline elapsed, login fails or the upload returns no valid digest.
10. Keep package checks available without credentials. Never count these checks as a successful registry upload.
11. Keep Docker Hub credentials separate. Do not use them to bypass Cloudflare permission checks.

The registry issues the permission for a registry domain.
The workflow must check the destination separately. Do not assume the registry restricts the login to one image.

Use repository variable `SANDBOX_RELEASE_CLOUDFLARE_IMAGE_REPOSITORY` for the Cloudflare image destination.
Do not reuse `SANDBOX_PRESET_CLOUDFLARE_STAGING_REPOSITORY`.
Master still uses that older variable in an unprotected release job with a Cloudflare account token.
Keep the new variable name exclusive to the protected `sandbox-image-push` workflow in this follow-up.
Before setting the variable, verify that master does not reference its name.
Set it only to the approved `registry.cloudflare.com/88ed2dbb1a668225d78a1fac7fc34d40/agent-rpc-worker` destination.
The variable contains no credential. Keep the protected environment secret separate from this variable.

### One staging upload on 14 December 2026

The local Kiri build used source `570a25b7c9dec17cfca52b58b7384f33ff431dbd`.
The verified image tag is `staging-2321-570a25b7c9de-20261214`.
The owner-approved local push returned registry digest `sha256:f56dc61b86e9fc25c13c65dce3bc7e54bb6c66df95675cf6cc24c526d962f9b0`.
The protected environment now holds a temporary login with a local deadline of 14 March 2027.
No secret value is recorded. No stable release tag, hosted release, or Worker deployment ran.
The stable-tag producer and version 6 catalog remain open.

### Acceptance checks

```gherkin
Scenario: Push one release image
  Given the owner supplies a temporary Cloudflare registry login with only push permission
  When the approved release job uploads the verified image
  Then the catalog records the digest from the upload
  And the workflow performs no deployment or account operation

Scenario: Reject unsafe or unusable credentials
  Given a missing login, a failed login, a response mismatch or an elapsed local deadline
  When the release job requests publication
  Then publication stops without a broader credential
  And the logs contain no credential values

Scenario: Check a package without secrets
  Given a pull request or a local test with simulated credentials
  When the worker tests the package and the upload safeguards
  Then the tests require no personal login and make no live registry changes
```

Record the test platform and outcomes in the release guide and workbench.
Keep the stable release gate open until the producer creates the version 6 catalog and all source-matched checks pass.

## Containment acceptance

Keep all three original link tests active during and after the repair.
Use isolated test files. Confirm the original failure under emulation.
Verify valid links resolve inside the guest and invalid links cannot reach files outside the guest.
Exercise a platform that cannot enforce containment. Require a clear error and no outside access.
Repeat the original tests under emulation and on native Linux. Record exact counts and revisions.
Do not skip the tests, relax their assertions or treat an unexpected error as success.

## AWS key cleanup for issue 2279

Use the official Amazon Web Services (AWS) Key Management Service (KMS) model.
Check the model's Secure Hash Algorithm 256-bit (SHA-256) digest before generation.
Generate only the fields that the existing key test provider uses.
Keep the existing transport and signer. Keep normal builds offline.

```mermaid
flowchart LR
  A[Pinned AWS model] --> B[Verify model digest]
  B --> C[Generate KMS message types]
  C --> D[Existing signed request client]
  D --> E[Save unfinished key cleanup]
```

The generated types let the current client verify cleanup of each owned key.

- Preserve both original key identifiers in each saved record.
- Attempt both keys. Save a completion flag after a verified result.
- Inspect a key when AWS reports an invalid state for that same key.
- Reject invalid local records before any provider request.
- Use fake provider replies to verify partial cleanup, replay, and malformed errors.
- Record source revision, license, and generation checks with the change.

## AWS partial deployment rollback for issue 2281

Reserve the instance record before a provider operation.
Save each confirmed key or emulator identity before the next operation.
Keep an explicit unconfirmed state if a provider result cannot establish ownership.
Rollback uses the existing cleanup code for known resources.
It preserves the first error and reports each rollback error.
Use fake provider and file writer responses to verify rollback and retained state.

## Delivery

Use the assigned worktrees and the consolidated pull request. The owner retains merge and publication control.

## Public release verification on 16 December 2026

The [signed release](https://github.com/ewe-studios/ewe_platform/releases/tag/agent_sandbox-v0.0.10) completes the stable production check for #2076 at `4ccd0f2fd`.
The [production run](https://github.com/ewe-studios/ewe_platform/actions/runs/49664915875) passes. The version 6 catalog contains seven verified entries.
The Docker Hub images use `ewestudios/agent-rpc-preset`. The existing build image stays unchanged.
The [installation guide](../../../../backends/foundation_sandbox/docs/guides/release/how-to-install-staged-release-artifacts.md) separates staged tests from public installations.

## Google Cloud ownership verification for issue 2363

The [offline tests](../../../../backends/foundation_deployment_gcp/tests/kms/live.rs) cover failed reservation, failed confirmation and recovery after cleanup fails.
They also cover an uncertain second creation and previous records without pending requests.
See [recovery behaviour](../../../../specifications/92-sandbox-and-agent-rpc-closure/features/13-live-kms-tests/feature.md#google-cloud-cleanup-after-an-interrupted-create).

## Approved operator dependency automation for issue 2577

The owner approves implementation on 20 December 2026. This plan extends decision 26 for the linked Linux operator only.
The [feature plan](../../../../specifications/92-sandbox-and-agent-rpc-closure/features/15-open-high-issues/feature.md) keeps the separate workspace check.

A scheduled or manual GitHub Actions job prepares the release source before Cargo checks the lock.

```mermaid
flowchart LR
    A[Clean checkout] --> B[Verify pinned Firecracker and apply release patches]
    B --> C[Check both Linux targets with the committed lock]
    C --> D[Prepare a bounded operator dependency update]
    D --> E[Check both targets again]
    E --> F[Save the lock patch for review]
```

Use a free hosted Linux runner and the repository queue rules.
Use read-only repository access. Stop on missing source, changed pins, patch errors or failed resolution.
Accept only the operator lock file in the update. Record a successful empty update when Cargo finds no changes.
Check both processor families before publishing any patch. Never commit, merge or publish a release from this job.
Keep the existing build checks and workspace Dependabot configuration.
Require a successful clean hosted run for [#2577](https://github.com/ewe-studios/ewe_platform/issues/2577).
[Issue #447](https://github.com/ewe-studios/ewe_platform/issues/447) still requires a successful workspace Dependabot run.
This job has no user interface or screenshot changes.

## Hosted operator dependency result on 21 December 2026

The [Hosted operator check](https://github.com/ewe-studios/ewe_platform/actions/runs/50722186837) passes on master at `e13b25c6fcf0d00a2e4a280b6f542cf83d746a07`.
The clean checkout prepares the pinned Firecracker source.
Both locked Linux graphs (x86-64 and Arm64) resolve before and after the registry update.
The check keeps the Git source revisions and limits the update to the operator lock.
The [Operator lock patch](https://github.com/ewe-studios/ewe_platform/actions/runs/50722186837/artifacts/17405344151) contains the review patch.
[Issue #2577](https://github.com/ewe-studios/ewe_platform/issues/2577) meets the approved hosted check condition.
[Issue #447](https://github.com/ewe-studios/ewe_platform/issues/447) still requires a successful workspace Dependabot run.


## Optional hosted key service check

The owner accepts the four real local key service tests on 28 November 2026 for specification 92 Feature 00.
The [execution record](../../../../specifications/92-sandbox-and-agent-rpc-closure/progress.md#feature-04-result-2026-11-28) confirms the tests and resource cleanup.
The manual hosted check remains optional. It does not block acceptance of Feature 00.
No secret changes or workflow dispatch form part of this closure.

## Repair local readiness and Windows guidance

The owner requests corrections for [#2825](https://github.com/ewe-studios/ewe_platform/issues/2825) and [#2826](https://github.com/ewe-studios/ewe_platform/issues/2826).
Keep the two setup commands. Check the installed release assets for the default driver.
Report optional network and disk capabilities separately. Check the Firecracker jail policy.
Preserve explicit driver checks and valid offline workloads.
Direct Windows users to the remote host guide.
Test the exit decisions and the operator messages.

The owner defers [hosted package verification](../../../sandbox-external-verification/tasks/03-hosted-package-checks/task.md) after [pull request 2831](https://github.com/ewe-studios/ewe_platform/pull/2831).
The deferred checks cover Linux jail rejection and Windows installation guidance. No decision remains open.

## Preserve pending master audits

[Issue 2891](https://github.com/ewe-studios/ewe_platform/issues/2891) records two manual audits that lose their place before any job starts.
Use the [GitHub queue setting](https://docs.github.com/en/actions/how-tos/write-workflows/choose-when-workflows-run/control-workflow-concurrency) for master pushes, scheduled checks and manual audits on master.
Keep one active run per group. Preserve the runner limits, the release branch policy and pull request cancellation.
Check the workflow schema and evaluate all event paths before delivery.
Confirm that a later push preserves a pending full audit on GitHub.
