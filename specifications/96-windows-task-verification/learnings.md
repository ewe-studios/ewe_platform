# Specification 96 learnings

## Evidence sources

A native package test exercises Windows process creation and cancellation.
A cross-compile checks compilation only.
A hosted Windows package result cannot prove that a fresh guest registers and completes its first job.
Record first-stage provenance and native guest execution separately.

## Host and guest checks

A hosted Windows job can exercise the native task runner without the repository guest image.
The public host passes the discovery and process tests.
The separate guest host reports a running virtual machine and then cannot reach its SSH service.
A successful image build or a running container does not establish guest readiness.

## Native version output

In Windows PowerShell 5.1, merging native stderr with `2>&1` can raise a terminating script error.
The error can occur even when the native process succeeds.
Read both process streams concurrently, then use the native exit state.
Use the first stdout line for the version receipt, with stderr as a fallback.
