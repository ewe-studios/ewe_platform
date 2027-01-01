---
feature: "Two agents with portable kernels and guest disks"
status: "original acceptance verified on four host combinations; hosted repeat open"
---

# Two agents with portable kernels and guest disks

## Operator outcome

An operator boots two isolated agent services from a Kernelfile kernel and a Sandboxfile disk.

## Delivery

Use the public sandbox library for named or explicit kernel selection.
Cover AMD64 and Arm64 with Firecracker and libkrun.
Use native libkrun on Apple Silicon and the project Linux test container where its host exposes the required devices.
Keep the Linux container example independent of Cloudflare.
Export one guest disk as `builds/guest.ext4`. Keep architecture-specific user programs and kernels compatible.
Supply one manifest and writable state per guest. Identify fixture replies separately from external provider replies.
The example must identify the built kernel and filesystem from inside each guest.

## Acceptance

```gherkin
Scenario: Two agents with portable kernels and guest disks
Given two guests with distinct service manifests and a checked kernel
When the operator creates one agent instance in each guest
Then each service streams its own reply
When the operator stops the first guest
Then the second guest streams another reply
And cleanup removes both guest instances
```


## Verification

On Linux AMD64, Firecracker and libkrun each booted two agents from the same exported disk.
Each pair returned distinct fixture replies. The second agent answered again after the first stopped.
The test checked both guest directories after shutdown and verified the original disk digest.
[Linux runtime results](https://github.com/ewe-studios/ewe_platform/actions/runs/48001183766/job/147256418815)

The Apple Silicon check exercised the same sequence with libkrun and an Arm64 guest kernel.
[Native results](https://github.com/ewe-studios/ewe_platform/commit/74c179f1a)

A temporary Debian 13 Arm64 host on an Apple M5 Mac ran the Firecracker test.
Both guests booted the exported Linux 6.1.155 kernel and read the image marker.
The guests kept distinct data at the same path. Each agent streamed its reply.
The second agent streamed again after the first stopped. Both run directories
were removed. The exported disk digest stayed the same.
[Nested host guide](../../../../ci/sandbox-agent-demo/nested-arm64.md) · [Run record](https://github.com/ewe-studios/ewe_platform/issues/1636)

## Two-agent Firecracker check on 16 December 2026

Dark Tower builds the linked operator and separate guest program from the preview source.
The jailed build adds all five files and exports a 384 mebibyte disk.
The check reuses a verified Linux 6.1.155 kernel.
Both Firecracker agents stream two text events each. The second agent answers again after the first stops.
Both run directories disappear. The disk checksum stays the same.
The hosted two-agent check for #1686 remains open.

[Agent guest guide](../../../../backends/foundation_sandbox/docs/guides/local/how-to-run-guests-with-a-selected-kernel.md#start-an-agent-guest) · [Issue 2585](https://github.com/ewe-studios/ewe_platform/issues/2585)

The Linux check uses a separate Docker image tag and verified Firecracker source inputs.
The compiler cache reports 1,213 hits and zero errors on the clean Docker repeat.
The disk checksum before and after the test is `6db621735bdcaf83eb1d4f31e47ed9d9e4d91c8dc3a9c9718b2f1845670451e0`.

## Linux libkrun and stable Cargo on 16 December 2026

Dark Tower verifies the same guest disk on Fedora 44 with libkrun 1.19.8 and Linux 6.12.62.
Both agents stream their own replies. The second responds after the first stops.
Both run directories disappear. The original disk checksum stays unchanged.
The hosted job now installs the pinned protocol compiler without the nightly Cargo environment.
The hosted kernel builds still need verification.

[Agent guest guide](../../../../backends/foundation_sandbox/docs/guides/local/how-to-run-guests-with-a-selected-kernel.md#start-an-agent-guest) · [Issue 2587](https://github.com/ewe-studios/ewe_platform/issues/2587)

## Linked operator prerequisites on 16 December 2026

The [hosted build](https://github.com/ewe-studios/ewe_platform/actions/runs/49707957120) reaches Firecracker and fails to link the system call filter library.
The two-agent job now installs the release prerequisites and checks both library forms for [issue 2591](https://github.com/ewe-studios/ewe_platform/issues/2591).
Workflow and shell checks pass. The [operator guide](../../../../backends/foundation_sandbox/docs/guides/local/how-to-run-guests-with-a-selected-kernel.md#start-an-agent-guest) lists the Ubuntu package. Hosted verification remains open.
