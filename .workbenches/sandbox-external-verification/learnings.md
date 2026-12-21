# Learnings

## Earlier verification

The [native Windows package proof](../../specifications/completed/100-sandbox-hosts-and-deployment/progress.md#native-windows-package-and-client-verification) uses a Windows Server virtual machine on Dark Tower.
It verifies packaged remote Docker management and temporary file operations.
The current public package and physical Windows client checks remain open.

The [offsite attempt](../../specifications/completed/100-sandbox-hosts-and-deployment/progress.md#offsite-wireguard-acceptance-status) observes outbound handshake datagrams on the Mac.
Dark Tower observes no matching ingress packet. The authenticated List reaches its deadline.
The previous temporary gateway mapping is released.

Local enrollment, saved credential reuse, and service restart have separate successful evidence.
Offsite acceptance requires an inbound route and successful authenticated access.

## Hosted package checks

The [sandbox demo](https://github.com/ewe-studios/ewe_platform/actions/runs/50825440053) starts Firecracker. It does not check the missing jail root.
A Windows package check needs no physical client.
The [manual workflow](tasks/03-hosted-package-checks/task.md#hosted-workflow-effects) skips public release publication but can upload two private staging images.
