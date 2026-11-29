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

The Windows image stage passes at `75e90cb4b`. Its SSH guest job is still running at this checkpoint.
The just-in-time (JIT) runner jobs do not run in this SSH check.
[Current Windows job](https://github.com/ewe-studios/ewe_platform/actions/runs/46263493070/job/141359951996)
