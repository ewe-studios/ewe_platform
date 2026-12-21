# External verification acceptance gates

| Gate | Required proof | Status |
| --- | --- | --- |
| [Physical Windows](tasks/01-physical-windows/task.md) | Current public package and physical client management on Dark Tower. | Pending |
| [Offsite WireGuard](tasks/02-offsite-wireguard/task.md) | Approved inbound route, independent client network, packet receipt, and saved authenticated operations. | Pending |
| [Hosted packages](tasks/03-hosted-package-checks/task.md) | Linked Firecracker rejects a missing jail root. Windows reports the current remote setup command and guide. | Pending |

The tasks are independent.
Record the package version, host, platform, command results, and cleanup for each proof.
The [Specification 100 requirements](../../specifications/completed/100-sandbox-hosts-and-deployment/requirements.md#acceptance-across-features) define acceptance for tasks 01 and 02. Task 03 uses its own package checks.
