---
feature: "Two agents with portable kernels and guest disks"
status: "four driver and architecture combinations verified"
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
