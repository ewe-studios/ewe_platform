---
feature: "Two agents with portable kernels and guest disks"
status: "pre-approved for implementation"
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
