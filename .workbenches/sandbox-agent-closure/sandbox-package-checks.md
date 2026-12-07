# Sandbox package feature checks

The Linux package check must finish and preserve the sandbox feature contracts.

## Evidence

The December 7 Linux job starts Cargo Hack and receives signal 9 after 37 seconds.
The log shows no Clippy command from the combinations step.
[Hosted package job](https://github.com/ewe-studios/ewe_platform/actions/runs/47773457649/job/146476306342)

A Linux experiment uses Cargo Hack 0.6.46, the hosted version.
It keeps the 42 feature names and internal feature references in a small package.
It asks Cargo Hack to print commands without running a compiler.
Under a 192 mebibyte memory limit, the full feature combinations command exits with status 137.
It prints zero commands, and the Linux memory event count records one out-of-memory kill.
The same command with a depth of one prints 43 commands and exits successfully.

The package inherits the full feature combinations check from the workspace.
The tool builds the full list in memory before it applies its filters or starts a check.
[Cargo Hack 0.6.46 source](https://github.com/taiki-e/cargo-hack/blob/v0.6.46/src/features.rs#L214-L305) · [Issue 1561](https://github.com/ewe-studios/ewe_platform/issues/1561)

## Feature coverage

| Contract | Check |
| --- | --- |
| Linux, macOS, Windows, and WebAssembly (Wasm) compatibility | Keep the current named test lists. |
| Guest command program with default features off | Check the Linux slave and command-line interface together. |
| Firecracker and guest networking with default features off | Check the command-line interface, control plane, Firecracker driver, and testing helpers together. |
| Image imports and the command-line interface | Keep the named Linux test runs and apply Clippy to the same image feature combinations. |
| Individual generated application programming interface (API) flags | Check every `firecracker_*` flag independently with default features off. |
| Generated API modules | Keep the full `firecracker` check. The API module requires this flag, and it enables each generated group. |

The generated flags can be selected individually.
The API module also requires the parent `firecracker` flag.
The parent enables every generated group, so it compiles all of their code.

## Proposed change

1. Set `powerset = false` for `foundation_sandbox` only.
2. Keep the existing Linux, macOS, Windows, and Wasm test profiles.
3. Add the missing named Linux Clippy checks in the table.
4. Add a separate no-default-feature Clippy check for each generated API flag.
5. Check the feature names against the sandbox manifest.
6. Run the hosted package workflow with `foundation_sandbox` as its only package input.
7. Record its Linux, macOS, and Windows results.

The workspace keeps full feature combination checks for the packages that inherit that setting.

## Cloudflare test helpers

The existing Docker and testing Clippy profile reports seven unused Cloudflare definitions.
Load each helper with the feature that enables its caller.
Keep the retry predicate and seeded delay tests available with the testing feature.
[Issue 1573](https://github.com/ewe-studios/ewe_platform/issues/1573)

## Strict feature check findings

The hosted Linux run completes the finite checks without a memory kill.
Strict lint checks find existing warnings in the no-default, slave, and image profiles.
Gate the pool helpers and slave stage reports at their callers.
Create image test directories without the system wall clock.
Keep the image paths and all named test profiles.
[Issue 1581](https://github.com/ewe-studios/ewe_platform/issues/1581)
