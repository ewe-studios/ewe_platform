# Verify a signed Sandbox release with the complete preset catalog

Status: The owner approves implementation. A public tag requires separate approval.

## Glossary

- Draft release: a GitHub release that the public cannot download.
- Asset: a file that the release distributes.
- Digest: the Secure Hash Algorithm 256 (SHA-256) value of a file.
- Preset: a versioned catalog entry for a supported service and execution target.
- ML-DSA-65: Module-Lattice-Based Digital Signature Algorithm with parameter set 65.

## Goal and scope

[Issue #2102](https://github.com/ewe-studios/ewe_platform/issues/2102) tracks premature publication. A release must stay in draft until the signed envelope verifies. The envelope includes the manifest, its signature, and the files that the manifest lists.

[Issue #2076](https://github.com/ewe-studios/ewe_platform/issues/2076) tracks the version 6 preset release. A stable Sandbox release must include the complete preset catalog and its assets. A clean install must save the verified catalog at the documented cache path.

This plan needs no screenshots. The release has no new user interface. The draft flow below defines the states and checks.

```mermaid
flowchart LR
    A[Verify local inventory] --> B[Stage draft assets]
    B --> C[Sign and verify the manifest]
    C --> D[Upload envelope and verify draft digests]
    D --> E[Publish verified draft]
    B --> F[Keep draft on failure]
    C --> F
    D --> F
    F --> B
```

A failed check keeps the release in draft so the same inventory can resume.

## Draft and signing changes

1. In `.github/workflows/release.yaml`, check all signing prerequisites before any release write.
2. In `backends/foundation_ci/src/execution/attachments.rs`, split draft staging from final promotion.
3. Use the verified stable asset list for draft upload and for signing. Reject unexpected draft assets.
4. Use `scripts/sandbox/sign-release.sh` to sign the same asset list. Verify the signature against the pinned public key.
5. Verify draft asset names and digests against local files. Include the manifest and its signature.
6. Promote only a complete draft with exact matches. Keep the stable tag ancestry check.
7. Use one release concurrency group per tag. An older retry must not publish a different asset set.

When a draft already exists, skip each matching asset. Add missing assets after verification. A changed asset stops the workflow and leaves the draft private.

- Reuse a complete signed envelope after verification.
- If only the manifest exists, compare it with the rebuilt manifest before signing.
- If only the signature exists, verify it against the rebuilt manifest before uploading the manifest.

Verify the complete draft again before promotion. A second promotion of a matching public release succeeds without a write. An incomplete public release reports an error for owner review.

The signing key stays in the configured vault. Logs give the check and asset name. Logs omit the key and credentials. Keep the signing operation in the release job. The approval rehearsal uses a disposable key and makes no release public.

## Preset producer and clean install

1. In `.github/workflows/release.yaml`, require the preset producer run and both pinned image inputs for stable Sandbox tags.
2. Keep the manual package-only check available. Label its artifacts separately from a complete preset rehearsal.
3. Verify the producer artifact has a manifest and four native agent disk entries.
4. Require Firecracker and libkrun disk archives and checksums for AMD64 and Arm64.
5. Use `backends/foundation_ci/src/sandbox_release.rs` to assemble the catalog with the release kernels, image digests, and Worker archive.
6. Use the existing Worker dry-run build. Require `agent-rpc-worker.tar.gz` and its checksum.
7. Verify the complete release inventory before signing. Bind preset archive digests to the same signed envelope.
8. Run the downloaded operator in a clean config. Verify `cache/verified-release/sandbox-release-catalog.json` matches the verified release catalog.
9. Load the agent preset through the installed catalog. Check one valid selector for each target and reject the older schema.

Use the installed operator path that the guide documents. Update `backends/foundation_sandbox/docs/guides/release/how-to-install-staged-release-artifacts.md` and `docs/release-signing.md` with the verified workflow. Keep an owner-approved public tag as a separate step.

## Acceptance checks

| Check | Expected result | Location |
|---|---|---|
| Missing key, bad key, or invalid signature | No promotion call. An existing draft stays private. | `ci/test_sign_release.py` and `backends/foundation_ci/tests/release_tools.rs` |
| Asset upload or signature upload fails | No promotion call. The same draft resumes with the exact inventory. | `backends/foundation_ci/tests/release_tools.rs` |
| Staged asset changes or the remote inventory has an extra file | Report the difference. Leave the release in draft. | `backends/foundation_ci/tests/release_tools.rs` |
| All files match a verified signed envelope | Promote once. A retry verifies the public files without a write. | `backends/foundation_ci/tests/release_tools.rs` |
| Missing producer run, disk, image digest, or Worker archive | Stable release verification fails before any release write. | `backends/foundation_ci/tests/release_tools.rs` |
| Complete rehearsal inventory | The version 6 catalog and all assets verify. The signed clean install saves the verified catalog. | `ci/test_sandbox_package_install.py` and the existing hosted package proof |
| Hosted Linux package matrix | Both Linux jobs build with the configured linker and headers. The installed boot job passes. | `.github/workflows/release.yaml` |

## Evidence and required inputs

- [Release run 48689960928](https://github.com/ewe-studios/ewe_platform/actions/runs/48689960928) passes both Linux package jobs and the installed boot job. It verifies the repaired settings for [#1842](https://github.com/ewe-studios/ewe_platform/issues/1842) and [#1845](https://github.com/ewe-studios/ewe_platform/issues/1845) at release 0.0.9.
- Dark Tower verifies the historical AMD64 and Arm64 Firecracker disk archives and the historical Worker archive. These files belong to a version 4 catalog without libkrun entries.
- Dark Tower also verifies all 11 checksum files for the 0.0.9 Linux AMD64 operator, slave, and catalog bundle. Its prior installed proof passes Firecracker 1.18.0 and libkrun with Alpine 3.22.8. The stored catalog has version 3.
- The current rehearsal needs the version 6 producer artifact and both image digests. The producer must supply verified libkrun archives for both architectures.
- No public tag is authorized by this plan.
