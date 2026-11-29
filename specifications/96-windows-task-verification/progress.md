# Specification 96 progress

## Verification transfer

Specification 90 delivers its five feature plans.
This specification tracks the remaining native Windows task and guest runner evidence.
The package and guest checks await exact native results.
The resource staging suite remains in [Specification 91](../91-windows-resource-staging/requirements.md).

## Existing hosted guest runs

The Windows guest job at `9ffbcce04` stops after Secure Shell (SSH) banner timeouts.
It exits with status 1. It supplies no passing guest evidence.
[Earlier Windows job](https://github.com/ewe-studios/ewe_platform/actions/runs/46144693172/job/140979052622)

The Windows image stage passes at `75e90cb4b`. The runner has hardware virtualization through `/dev/kvm`.
The host log reaches Windows Boot Manager. The guest never answers an SSH banner.
The readiness check exits with status 255 after three hours. The run has no guest command or runner evidence.
The just-in-time (JIT) runner jobs do not run in this SSH check.
[Windows guest job](https://github.com/ewe-studios/ewe_platform/actions/runs/46263493070/job/141359951996)
[Guest provisioning issue](https://github.com/ewe-studios/ewe_platform/issues/444)

A scoped native Windows package job at `b9711eceb` selects `foundation_tasks`.
It can verify process execution independently of the guest image.
[Native Windows job](https://github.com/ewe-studios/ewe_platform/actions/runs/46289479646/job/141431971499)
