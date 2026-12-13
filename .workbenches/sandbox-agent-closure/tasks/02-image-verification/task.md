# Verify a stored image before use

The owner approves three modes for [issue 980](https://github.com/ewe-studios/ewe_platform/issues/980) on 13 December 2026.

| Mode | Behaviour |
| --- | --- |
| `on-change` (default) | Verify when identity, size or modification metadata changes. Verify on first use without a trusted record. |
| `always` | Verify the entire disk against the recorded digest before each use. |
| `manual` | Check the disk on explicit request. Keep import and export integrity checks. |

An unchanged metadata record cannot prove that the file contents are intact. Document this limit.
Reject a digest mismatch. Update verification records only after successful verification of the same file.
Keep export verification on the staged copy. Stream the disk with bounded memory.

## Evidence

Test unchanged files, missing records, replacement, same-length edits, size changes and verification failures.
Test the explicit command and each policy. Count full disk reads and verify repeated cache hits.
Document the operator commands, default and failure output in the sandbox image guide.
