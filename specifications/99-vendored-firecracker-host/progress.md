# Specification 99 progress

## 2026-12-07

Status is under review. Issue 1598 schedules the work for later.
The draft records the current runtime and API pin mismatch.
It now requires one stable release commit for the installer runtime, vendored source, and driver API.
The draft requires joint upgrades, regeneration, and continuous integration (CI) rejection of drift.
[Current pin mismatch](https://github.com/ewe-studios/ewe_platform/issues/1602)
The existing installer and Firecracker demo remain the available delivery paths.
The owner must review the open decisions before implementation starts.
[Scheduled issue](https://github.com/ewe-studios/ewe_platform/issues/1598)

## 2026-12-10

The owner approves implementation.
The integration branch records the upstream submodule at `90f750c9a2cf77a1857f70b997de928da6e315e3`.
This commit identifies the source import.
The worker checks stable release `v1.18.0` before updating the shared revision.
The linked host still needs build and guest tests on Linux AMD64 and Arm64.

### Shared stable revision

The installer, source submodule and generated interface select Firecracker 1.18.0.
The stable tag resolves to `eaf83bb718a559d324613d566eaf776b31a62340`.
The earlier source import stays in Git history.
The tag, source interface and published release digests agree.
The linked host acceptance remains in progress.
