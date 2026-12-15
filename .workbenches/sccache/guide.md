# Use the local Rust compiler cache on MacSSD

Enable sccache in each worktree that needs it.
The service stores eligible Rust compiler results on MacSSD for reuse across enabled worktrees.
The repository pins sccache 0.18.0 in [Mise](../../mise.toml).

## Setup

Run these commands on the local Mac from the assigned worktree.
Mount MacSSD and complete the [Cargo storage setup](../../docs/build-storage.md#set-up-a-worktree) first.

```sh
df -h /Volumes/MacSSD
mise install sccache
mise run sccache:setup
mise run sccache:stats
```

If the pinned tool is already available, skip the install command.
Setup enables only the current worktree. Run setup separately in each worktree that needs reuse.
The marker at `target/.ewe-sccache` stays with the worktree target on MacSSD.
Running setup again keeps the existing configuration.
Verify the environment from the same worktree.

```sh
mise exec -- sh -c 'printf "%s\n" "$RUSTC_WRAPPER" "$SCCACHE_DIR" "$CARGO_PROFILE_UAT_INCREMENTAL"'
```

Expect `sccache`, `/Volumes/MacSSD/rust/cache/sccache`, and `false`, in that order.

## Daily builds

Use Mise so it loads the worktree settings before Cargo starts.
Keep your usual package, features and test filters.

```sh
mise exec -- cargo test --locked --profile uat -p component_explorer --test integration
mise run sccache:stats
```

Use this table to select a profile.

| Profile | Compiler and incremental compilation |
| --- | --- |
| `dev` | Mise selects Cranelift. The existing incremental setting remains enabled for development. |
| `uat` | Mise selects LLVM. The opted-in environment disables Cargo incremental compilation for this profile. |
| `release` | The repository release settings apply. This setup changes only the `uat` incremental setting. |

LLVM is the compiler backend for the user acceptance testing (`uat`) profile.
The existing [toolchain pin](../../rust-toolchain.toml) selects the Rust compiler.
Release builders continue to use their [release toolchain](../../docs/releasing.md).

A compiler result depends on its inputs, including the compiler, flags and source dependencies.
Changing those inputs can cause a cache miss.
Different absolute source paths can also cause misses. The setup uses the compiler cache’s normal path rules.
Incremental crates and compiler invocations that link a final executable can remain uncached.
Cargo still runs build scripts, links programs and runs tests where required.
See [sccache 0.18.0 Rust support](https://github.com/mozilla/sccache/blob/v0.18.0/docs/Rust.md) and [Cargo’s compiler wrapper setting](https://doc.rust-lang.org/cargo/reference/config.html#buildrustc-wrapper).

## Verify reuse

```sh
mise run sccache:check
mise run sccache:stats
```

A hit means the compiler wrapper returns a stored result.
A miss means the wrapper must compile new inputs.
Statistics cover all enabled worktrees that use this service.
A fresh Cargo build can skip compiler calls entirely, so a repeat in the same target can leave both counts unchanged.
The [reuse check](checks/cache-reuse/check.md) moves the fixture target aside between Cargo builds.
A source change must produce new output.
Run it while other cache-backed builds are idle, because the check measures changes to shared counters.
On macOS, the initial Cargo build recorded one miss and returned 41.
A repeat recorded one hit and returned 41. A source change recorded one miss and returned 42.
The direct compiler repeat also hit while writing to a different output directory.
See the [check record](checks/cache-reuse/check.md) for results. Full-workspace hit rates and build times can differ.

## Storage and concurrency

| Data | Location |
| --- | --- |
| Shared compiler result cache | `/Volumes/MacSSD/rust/cache/sccache` |
| Shared local service endpoint | `/Volumes/MacSSD/rust/cache/sccache/ewe-platform.sock` |
| Worktree outputs and enable marker | `/Volumes/MacSSD/worktrees/<name>/target` |
| Worktree Cargo home and package locks | `/Volumes/MacSSD/worktrees/<name>/cache` |
| Shared registry and Git data | `/Volumes/MacSSD/rust/cache/{registry,git}` |

The service uses a Unix domain socket, a local communication endpoint on the Mac.
Enabled worktrees use one service for the shared directory.
Wait for normal Cargo lock contention within a worktree.
Use the assigned target link. Leave `CARGO_TARGET_DIR` and `CARGO_BUILD_TARGET_DIR` unset.
The integration runs only on macOS with MacSSD mounted.
It uses the local disk backend. Hosted continuous integration (CI) retains its own environment.
A caller-supplied `RUSTC_WRAPPER` or `RUSTC_WORKSPACE_WRAPPER` takes precedence.

```mermaid
flowchart LR
    A[Worktree A Cargo] --> S[Local sccache service]
    B[Worktree B Cargo] --> S
    S --> C[Shared compiler results on MacSSD]
    A --> TA[Worktree A target]
    B --> TB[Worktree B target]
```

Worktrees share compiler results and keep build outputs in separate targets.

The default cache limit is `20G`. It applies to cached compiler results.
Setup warns when available MacSSD space falls below 20 gibibytes (GiB).
Set `EWE_SCCACHE_WARN_FREE_GIB` before setup to choose a different warning threshold.
The limit reserves no space and applies only to cache entries.
To select a different limit, set `EWE_SCCACHE_CACHE_SIZE` before the service starts.
An existing service keeps the limit from its startup.

```sh
df -h /Volumes/MacSSD
du -sh /Volumes/MacSSD/rust/cache/sccache target/
mise run sccache:stats
```

Run `du` when the disk is idle if a measurement can delay builds.
See [sccache 0.18.0 local storage](https://github.com/mozilla/sccache/blob/v0.18.0/docs/Local.md) and [configuration](https://github.com/mozilla/sccache/blob/v0.18.0/docs/Configuration.md).

## Disable and recover

Run a Cargo command with the project integration bypassed.

```sh
mise run sccache:bypass -- test --locked --profile uat -p component_explorer --test integration
```

Pass the Cargo subcommand and arguments after `--`.
Use the task when a shell already has an activated Mise environment.
It restores the prior acceptance profile setting for that invocation.
For a fresh Mise invocation, `EWE_SCCACHE_BYPASS=1 mise exec -- cargo …` also works.

Disable the project integration for later commands in this worktree.

```sh
mise run sccache:disable
```

Use a new Mise command or reload the activated shell before checking the result.
Disabling removes the worktree marker and keeps shared cache data and existing build outputs.
A separate wrapper supplied in the caller’s environment still applies.

If a shared service needs a restart or a new size limit, wait for builds in all enabled worktrees to finish.
From an enabled worktree, stop the service on its project socket and start it with the desired limit.

```sh
SCCACHE_SERVER_UDS=/Volumes/MacSSD/rust/cache/sccache/ewe-platform.sock \
  mise exec -- sccache --stop-server
EWE_SCCACHE_CACHE_SIZE=10G mise run sccache:setup
mise run sccache:stats
```

| Symptom | Check |
| --- | --- |
| Another worktree is starting the service | Wait for its setup command to finish. Then run setup again. |
| Setup cannot use the storage path | Mount MacSSD and check the worktree target link. Run the normal storage setup if the link is missing. |
| Cache counters stay the same | Check that the build uses Mise and that Cargo called the compiler. Run the fixture check for a direct result. |
| Misses increase after changing source or flags | Check the compiler and profile. Different inputs can require a new result. |
| Integration skips a command with forced incremental compilation | Remove the explicit `CARGO_INCREMENTAL=1` or `CARGO_BUILD_INCREMENTAL=1` override. |
| Free space falls while cache size remains low | Measure the worktree target and other MacSSD usage separately. Deleting compiler cache entries does not reclaim target space. |

## Glossary

- **Compiler wrapper** · A program that Cargo calls before it calls the compiler.
- **Incremental compilation** · A compiler mode that stores state to speed up a later build.
- **Cache hit** · A request that the compiler cache can answer with stored output.
- **Cache miss** · A request for which the compiler cache must produce new output.
