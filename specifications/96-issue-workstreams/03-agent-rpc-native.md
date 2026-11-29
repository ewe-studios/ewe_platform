# Set 3: Agent RPC and native

Owner branch: `fix/ws-agentrpc`. Related specs: 83, 77, 86.

| Issue | Severity | Problem | State |
|---|---|---|---|
| #829 | high | The traced-child `dup2` test fails intermittently on Linux CI | open |
| #1051 | high | Agent RPC history archives are not sealed with the KMS envelope | open |
| #1277 | high | Native preparation bypasses the configured Cargo target | open |

## #829: the traced-child test

The test fails now and then on Linux CI.

Steps:
1. Reproduce with 100 runs of the single test binary on Linux.
2. Find the race: the file descriptor, the child start, or the read of the trace stream.
3. Fix the race, not the test. Keep the test unignored.
4. Prove: 100 of 100 runs pass.

## #1051: the archive must be sealed

The agent RPC history archive writes plain records. The platform has a KMS envelope seam
(spec 86).

Steps:
1. Read the archive code and the KMS seam. The archive must use the injected sealer from `Ctx`,
   never a global key.
2. Seal each record on write and unseal on read. A missing sealer is a typed error, not a plain
   write.
3. Test with a fake sealer: the stored bytes are not the plain text; a read returns the record;
   a missing sealer answers the typed error.

## #1277: the Cargo target

Native preparation ignores `CARGO_TARGET_DIR` and uses another directory.

Steps:
1. Reproduce with a custom target directory; show the build writing to the wrong path.
2. Read the target from the configuration or the environment in one place and pass it down.
3. Prove with a test: a build with a custom target writes there and nowhere else.

## Finish

Commit and push each fix. Update the table with the commit and the evidence. Merge the branch
through its own pull request.
