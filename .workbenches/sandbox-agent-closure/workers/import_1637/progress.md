# import_1637 progress

12 December 2026 · 27 issues · [Shared backlog](../../../../.workbenches/resumables/sandbox-ai-rpc.progress.md)

Use `fix-stop-dropped-future` on branch `fix/1637-libkrun-image-import`. Integrate through pull request 2121.
The tables use original issue titles from GitHub.

## Current work

The guest reports 30,114 readable bytes during the stall. Check the notification registration window.

The Mac reproduces #1637 with 150,026,240 bytes. A fresh two-mebibyte control succeeds. The failure offset varies.

Trace transfer and unpack operations. Repeat the original import and both controls with fresh stores before starting the next issue.

## Evidence log

Record the issue, machine, revision, check, result and next action after each batch.
Link the user guide for each sandbox workflow. Report any shared file before you change it.
Keep blocked issues open. Confirm the remote change and GitHub state before you mark an issue complete.


### Apple Silicon image import diagnosis

- Machine: Apple M5, macOS 27.2.1. The assigned branch starts at `20cac7479`. The investigation has no code commit.
- The 150,026,240-byte archive matches Secure Hash Algorithm 256 (SHA-256) digest `7548bbdd3d2760890416eb4e0d8d3b0e339656424628ae2a9d975c56158e996d`.
- The previous packaged operator returns exit code 125 after 8,388,608 bytes of read progress. A fresh store repeats the deadline near three mebibytes.
- The signed operator at `978046a77` starts libkrun through its own executable. Two fresh original imports fail during transfer at different read offsets.
- Fresh two-mebibyte controls reach commit. Fresh sixteen-mebibyte controls also reproduce the transfer deadline. An eight-mebibyte prefix reproduces with the previous operator.
- The five-second remote procedure call (RPC) limit, 64-kibibyte request size, and 256-mebibyte work disk stay at their defaults.
- The first diagnostic guest build rejects the existing `slave` argument. The probe uses the argument handling already present in `978046a77`.
- The diagnostic guest completes the eight-mebibyte prefix with the combined operator. The host and guest trace for the original archive is in progress.
- Raw operator and console records are in `.tmp/issue-1637/evidence` in the assigned worktree. The local guide gives the libkrun prerequisites. [Local sandbox guide](../../../../backends/foundation_sandbox/docs/guides/how-to-run-local-sandboxes.md#libkrun-on-linux-and-apple-silicon-macos)
- Next check: correlate host send, guest receipt, child write, guest reply, and host acknowledgment. Submit a repair plan after the first missing event is known.

### Image import and storage

| Issue | Severity | State | Source title |
| --- | --- | --- | --- |
| [#1637](https://github.com/ewe-studios/ewe_platform/issues/1637) | high | Reproduced | Native libkrun image tar import times out during transfer |
| [#1685](https://github.com/ewe-studios/ewe_platform/issues/1685) | medium | Queued | Profile the slow Sandboxfile import of a local Docker image |
| [#1799](https://github.com/ewe-studios/ewe_platform/issues/1799) | medium | Queued | Measure slow macOS image commit fallback on external HFS Plus |
| [#980](https://github.com/ewe-studios/ewe_platform/issues/980) | low | Queued | foundation_sandbox: ImageStore::resolve does not re-check the root image digest |
| [#999](https://github.com/ewe-studios/ewe_platform/issues/999) | low | Queued | foundation_sandbox: a real image import needs mkfs.ext4, which a macOS host lacks |
| [#998](https://github.com/ewe-studios/ewe_platform/issues/998) | low | Queued | foundation_sandbox: ImageSource::Alpine accepts only two pinned versions |
| [#995](https://github.com/ewe-studios/ewe_platform/issues/995) | medium | Queued | foundation_sandbox: the image key derivation differs between feature 12 and the code |
| [#979](https://github.com/ewe-studios/ewe_platform/issues/979) | low | Queued | foundation_sandbox: create_blank borrows the artifact idle timeout for mkfs |
| [#855](https://github.com/ewe-studios/ewe_platform/issues/855) | low | Queued | spec 77 feature 03: the download example points at a curl caller |
| [#854](https://github.com/ewe-studios/ewe_platform/issues/854) | low | Queued | sandbox: HostFs has no set_mode or remove_file for the artifact unpack |

### Image builds and nested guests

| Issue | Severity | State | Source title |
| --- | --- | --- | --- |
| [#1631](https://github.com/ewe-studios/ewe_platform/issues/1631) | medium | Queued | Metadata-only Sandboxfile builds require a runnable VM driver |
| [#1016](https://github.com/ewe-studios/ewe_platform/issues/1016) | low | Queued | foundation_sandbox: the build cache eviction uses wall time |
| [#1015](https://github.com/ewe-studios/ewe_platform/issues/1015) | low | Queued | foundation_sandbox: dropping a BuildStream cancels only between steps |
| [#1014](https://github.com/ewe-studios/ewe_platform/issues/1014) | low | Queued | foundation_sandbox: the build errors carry the line only as an attachment |
| [#1616](https://github.com/ewe-studios/ewe_platform/issues/1616) | medium | Queued | Nested host image selects x86-64 artifacts on ARM64 |
| [#1667](https://github.com/ewe-studios/ewe_platform/issues/1667) | medium | Queued | Nested sandbox acceptance times out starting the parent container |

### Guest control and execution

| Issue | Severity | State | Source title |
| --- | --- | --- | --- |
| [#1498](https://github.com/ewe-studios/ewe_platform/issues/1498) | medium | Queued | foundation_sandbox: the serve and slave tests fail intermittently under the parallel CI test step |
| [#1137](https://github.com/ewe-studios/ewe_platform/issues/1137) | low | Queued | sandbox slave tests fail under emulation on a fixed 5 s call deadline |
| [#945](https://github.com/ewe-studios/ewe_platform/issues/945) | low | Queued | foundation_sandbox: DockerHandle::container() reports stale creation time and state |
| [#944](https://github.com/ewe-studios/ewe_platform/issues/944) | low | Queued | foundation_sandbox: DockerContainerOps::exec reports pid 0 and refuses signal |
| [#923](https://github.com/ewe-studios/ewe_platform/issues/923) | low | Queued | foundation_sandbox: the terminate grace is a fixed 1 second in two drivers |
| [#902](https://github.com/ewe-studios/ewe_platform/issues/902) | low | Queued | foundation_sandbox: SendStream uses unsafe pin projection with a safety comment about boxing |
| [#900](https://github.com/ewe-studios/ewe_platform/issues/900) | low | Queued | foundation_sandbox: the slave ignores the timeout_ms of an exec request |
| [#891](https://github.com/ewe-studios/ewe_platform/issues/891) | low | Queued | foundation_sandbox: ContainerControlService::exec rebuilds the Command and discards exec_id |
| [#884](https://github.com/ewe-studios/ewe_platform/issues/884) | low | Queued | foundation_sandbox: the Unix socket bind deletes the socket file on any connect error |
| [#872](https://github.com/ewe-studios/ewe_platform/issues/872) | medium | Queued | foundation_sandbox: SandboxSpec::validate does not enforce Capabilities::max_vcpus |
| [#867](https://github.com/ewe-studios/ewe_platform/issues/867) | medium | Queued | The Linux test run with --test-threads=1 hangs at the first slave test |
