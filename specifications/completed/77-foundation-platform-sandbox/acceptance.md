# Spec 77 acceptance

Review date is 20 December 2026. The specification has 23 active features and two exclusions.
All 23 active features have accepted evidence.
A product image is a container image built for Cloudflare Sandbox that also carries the sandbox guest.

## Original scope

| Feature | Acceptance and evidence |
|---|---|
| [00 Contract](features/00-contract/feature.md) | Accepted. On macOS, all 45 focused contract checks pass against the current checkout with the locked dependencies. Earlier checks cover the WebAssembly and musl build profiles. [Earlier results](progress.md#2026-12-15-spec-77-status-reconciliation) |
| [01 Guest process](features/01-slave-core/feature.md) | Accepted. Linux exercises the service over a Unix domain socket. The guest builds for both supported musl targets. [Guest process](progress.md#feature-01-linux-ci-fixes-2026-11-26) |
| [02 Control-plane core](features/02-control-plane-core/feature.md) | Accepted. Simulated driver and real guest process tests exercise creation, command execution and stop. [Control core](progress.md#feature-02-the-control-plane-core-2026-11-25) |
| [03 Guest artifacts](features/03-guest-artifacts/feature.md) | Accepted. The hosted Linux proof verifies required kernel and filesystem downloads. [Hosted check](https://github.com/ewe-studios/ewe_platform/actions/runs/47894633485) |
| [04 Firecracker client](features/04-firecracker-api-client/feature.md) | Accepted. The hosted Linux job regenerates the client and passes 58 Firecracker tests. [Hosted check](https://github.com/ewe-studios/ewe_platform/actions/runs/47858057395) |
| [05 Firecracker driver](features/05-firecracker-driver/feature.md) | Accepted. On Linux, the driver runs guests and recovers both published services after an operator restart. [Restart on master](progress.md#firecracker-restart-verification-on-master) |
| [06 Programs, service and provider](features/06-programs-rpc-provider/feature.md) | Accepted. The Linux sandbox job passes. The real microVM job exercises command execution through the downloaded operator and guest. [Sandbox job](https://github.com/ewe-studios/ewe_platform/actions/runs/47850298465/job/146737128146) · [MicroVM job](https://github.com/ewe-studios/ewe_platform/actions/runs/47850298465/job/146751526269) |
| [07 Cloudflare control plane](features/07-cloudflare-control-plane/feature.md) | Accepted. The Worker compiles for WebAssembly. The deployed container tests verify command isolation and recovery. The virtual central processing unit limit has separate checks. [Hosted container evidence](https://github.com/ewe-studios/ewe_platform/commit/d4a1d57726a06c4aeb2813180081627c03022887) · [Compute limits](progress.md#cloudflare-virtual-cpu-validation) |
| [08 Worker deployment](features/08-cloudflare-worker/feature.md) | Accepted. Both adapters use one plan. The hosted Worker harness runs a command in a Cloudflare container. [Deployment receipt](progress.md#feature-08-the-worker-and-the-deployment-2026-11-27) · [Hosted check](https://github.com/ewe-studios/ewe_platform/actions/runs/47875209184) |
| [09 libkrun driver](features/09-libkrun-driver/feature.md) | Accepted. Linux AMD64 and Apple Silicon macOS run commands in actual guests. [Linux runtime](progress.md#shared-libkrun-on-dark-tower-on-15-december-2026) · [macOS boot](../../../backends/foundation_sandbox/docs/guides/release/how-to-install-staged-release-artifacts.md#apple-silicon-execution-host) |
| [10 Docker driver](features/10-docker-driver/feature.md) | Accepted. The required Linux job passes seven Docker driver tests. [Hosted check](https://github.com/ewe-studios/ewe_platform/actions/runs/47891910872) |
| [11 Nested sandboxes](features/11-nested-sandboxes/feature.md) | Dropped by the owner on 12 December 2026. Code and tests are removed. |
| [12 Sandbox images](features/12-sandbox-images/feature.md) | Accepted. Image and stored digest checks pass. Firecracker and libkrun boot the composed disk and read its fixture. [Stored image](progress.md#stored-image-verification-on-16-december-2026) · [Guest boot](../../../backends/foundation_sandbox/docs/guides/local/how-to-boot-a-composed-disk.md) |
| [13 Container image source](features/13-container-image-source/feature.md) | Accepted. A Docker source becomes a sandbox image. The imported Python image boots and runs in a real guest. [Import receipt](progress.md#python-image-import-on-16-december-2026) |
| [14 Sandboxfile builder](features/14-sandboxfile-builder/feature.md) | Accepted. The hosted build, export and boot checks pass. [Hosted check](https://github.com/ewe-studios/ewe_platform/actions/runs/47986126485) |
| [15 Registry pull](features/15-registry-pull/feature.md) | Accepted. Public pull and seven authentication checks pass. The registry fixture checks a build without a Docker daemon. [Registry job](https://github.com/ewe-studios/ewe_platform/actions/runs/48102036968) · [Registry fixture](progress.md#registry-base-fixture-verification) |
| [16 Docker Sandboxes product](features/16-docker-sandboxes-driver/feature.md) | Rejected by the owner on 27 November 2026. |
| [17 Cloudflare Sandbox product](features/17-cloudflare-sandbox-product/feature.md) | Accepted. The registered Kiri runner passes seven live product cases and the missing-guest fault. The product Worker keeps two sandboxes from the same image isolated. [Registered check](progress.md#registered-product-suite-in-kiri) · [Operator check](progress.md#operator-product-isolation-on-apple-silicon) |
| [18 Lifetime and stream cost](features/18-sandbox-lifetime-and-stream-cost/feature.md) | Accepted. Local Workerd with Kiri verifies command timeout, later command execution, restart expiry and final list state. [Deadline receipt](progress.md#feature-18-lifetime-and-stream-cost-acceptance-on-15-december-2026) |

## Approved extensions

These features extend the original scope. Their proof does not depend on the next release tag.

| Feature | Acceptance and evidence |
|---|---|
| [19 Unified sandbox command](features/19-unified-sandbox-command/feature.md) | Accepted. Linux, macOS and Windows checks cover the operator command. The signed public 0.0.10 package and local signed 0.0.11 Mac candidate have separate receipts. [Unified command](progress.md#feature-19-release-verification) · [Published package](progress.md#published-version-0010-on-16-december-2026) · [Local candidate](progress.md#local-version-0011-package-verification-on-20-december-2026) |
| [20 Kernelfile builder](features/20-kernelfile-builder/feature.md) | Accepted. The hosted job registers a named kernel and boots two guests with it. [Hosted check](https://github.com/ewe-studios/ewe_platform/actions/runs/47965744366) |
| [21 Select a create target](features/21-create-targets/feature.md) | Accepted. The live Cloudflare check creates, uses and stops the selected container. [Live check](progress.md#feature-21-live-cloudflare-check) |
| [22 Deploy to Cloudflare](features/22-deploy-cloudflare/feature.md) | Accepted. Project deployment and provider cleanup pass. [Deployment proof](progress.md#feature-22-project-deployment-proof) |
| [23 Project deployment registry](features/23-project-deployment-registry/feature.md) | Accepted. The registry and two live deployments pass. [Registry receipt](progress.md#feature-23-project-deployment-registry) · [Hosted check](https://github.com/ewe-studios/ewe_platform/actions/runs/48010367411) |
| [24 Named host processes](features/24-named-host-slaves/feature.md) | Accepted. The hosted Linux job exercises both named process workflows. The guides cover both. The 0.0.10 release includes the examples archive and checksum. [Hosted check](https://github.com/ewe-studios/ewe_platform/actions/runs/48121319231) · [Published examples](https://github.com/ewe-studios/ewe_platform/releases/tag/agent_sandbox-v0.0.10) |

## Follow-up scope

Public port forwarding remains open in [#954](https://github.com/ewe-studios/ewe_platform/issues/954).
Feature 17's function map records this unsupported operation. Private owner access has separate proof.
[Spec 92](../../92-sandbox-and-agent-rpc-closure/requirements.md) owns the combined sandbox and agent delivery gates.
Version 0.0.11 is a signed Mac candidate. The verification covers its signature, installation, driver checks and tamper rejection.
Its Linux and Windows package checks and publication remain separate.
