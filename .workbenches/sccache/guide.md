# Use the local Rust compiler cache

Cargo normally builds each worktree in its own target directory.
The sccache service can return a matching compiler result even when the requesting target has no copy.
This can save compiler work. Each target still needs its own files.

The repository pins sccache 0.18.0 in [Mise](../../mise.toml).
Automatic setup applies to this Git repository on the local machine. Other repositories keep their own settings.
The storage root is `/Volumes/MacSSD` on macOS and `~/.worktrees` on Linux.
Set `EWE_STORAGE_ROOT` to override it.

## Setup

Use a checkout that contains the cache commands. Mount MacSSD before starting on macOS.
Run the [Cargo storage setup](../../docs/build-storage.md#set-up-a-worktree) or load the repository's `.envrc` with direnv.

```sh
df -h /Volumes/MacSSD
mise install sccache
mise run sccache:setup-all -- --dry-run
mise run sccache:setup-all
mise run sccache:stats
```

On Linux, replace `/Volumes/MacSSD` with the value of `EWE_STORAGE_ROOT`.
Skip installation if the pinned version already exists.
The dry run lists the Cargo homes that setup can change.
Wait for active builds in deferred homes to finish. Then run the same command again.
The installation checks the worktree path and repository ownership records for each registered home.
It preserves existing user configuration and local opt-outs. Review any skipped homes before assuming that all builds use the cache.

**Existing worktrees.** Each eligible Cargo home receives a managed `config.toml`.
The file selects a shared compiler wrapper on the storage root and disables incremental compilation for user acceptance testing (`uat`).
Even a branch without the new Mise tasks can use this configuration through its assigned Cargo home.

**New worktrees.** Use a revision with the updated [storage helper](../../scripts/build-storage.sh).
The normal storage setup detects the repository installation and applies the same rules.
An older helper cannot provision this configuration. Run the installation again from an updated checkout to include those homes.

**Single worktree.** Use `mise run sccache:setup` to enable one worktree or reverse its local opt-out.
This command also installs a local Mise marker at `target/.ewe-sccache`.
A marker belongs to one worktree. The automatic installation uses the Cargo home instead.

## Daily builds

Check the assigned Cargo home in the shell that starts the build.
In a shell without direnv, run these commands from the worktree root.

```sh
storage_home=$(scripts/build-storage.sh setup) && export CARGO_HOME="$storage_home"
printf '%s\n' "$CARGO_HOME"
cat "$CARGO_HOME/config.toml"
```

Expect a wrapper path under `<storage root>/rust/cache/ewe-platform-sccache` and `incremental = false` under `[profile.uat]`.
Cargo reads this file directly. An empty `RUSTC_WRAPPER` display alone cannot tell you whether the configuration exists.

Keep your usual package, features and test filters. Choose plain Cargo or Mise.

```sh
cargo test --locked --profile uat -p component_explorer --test integration
mise exec -- cargo test --locked --profile uat -p component_explorer --test integration
mise run sccache:stats
```

Use this table to select a profile.

| Profile | Compiler and incremental compilation |
| --- | --- |
| `dev` | Mise selects Cranelift. The existing incremental setting remains enabled for development. |
| `uat` | Mise selects LLVM. The managed configuration disables incremental compilation for this profile. |
| `release` | The repository release settings apply. This setup changes only the `uat` incremental setting. |

Mise selects the LLVM compiler backend for acceptance tests.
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

### Check managed homes

```sh
bash .workbenches/sccache/checks/automatic-setup/check.sh
```

The [two-home check](checks/automatic-setup/check.md) uses plain Cargo with separate test homes and one service.
The first build in each home missed, even with one dependency path. The repeats hit within each home.
Both builds missed after a source change and returned the updated value.
The [Rust cache key](https://github.com/mozilla/sccache/blob/v0.18.0/src/compiler/rust.rs#L1503-L1525) includes Cargo environment values and the working directory.
Keep each assigned Cargo home. Expect some duplicate compilations across homes.
[Issue 2457](https://github.com/ewe-studios/ewe_platform/issues/2457) tracks this limit.

## Storage and concurrency

The paths below use the storage root. Replace `/Volumes/MacSSD` with the value of `EWE_STORAGE_ROOT`.

| Data | Location |
| --- | --- |
| Shared compiler result cache | `/Volumes/MacSSD/rust/cache/sccache` |
| Shared local service endpoint | `/Volumes/MacSSD/rust/cache/sccache/ewe-platform.sock` |
| Compiler wrapper and installation records | `/Volumes/MacSSD/rust/cache/ewe-platform-sccache` |
| Worktree outputs and optional Mise marker | `/Volumes/MacSSD/worktrees/<name>/target` |
| Worktree Cargo home and package locks | `/Volumes/MacSSD/worktrees/<name>/cache` |
| Shared registry and Git data | `/Volumes/MacSSD/rust/cache/{registry,git}` |

The service uses a Unix domain socket, a local communication endpoint.
Enabled worktrees use one service for the shared directory.
Wait for normal Cargo lock contention within a worktree.
Use the assigned target link. Leave `CARGO_TARGET_DIR` and `CARGO_BUILD_TARGET_DIR` unset.
The integration runs on the local machine. Mount MacSSD first on macOS.
It uses the local disk backend. Hosted continuous integration (CI) retains its own environment.
A caller-supplied `RUSTC_WRAPPER` or `RUSTC_WORKSPACE_WRAPPER` takes precedence.

```mermaid
flowchart LR
    A[Worktree A Cargo] --> S[Local sccache service]
    B[Worktree B Cargo] --> S
    S --> C[Shared compiler results]
    A --> TA[Worktree A target]
    B --> TB[Worktree B target]
```

Worktrees share compiler results and keep build outputs in separate targets.

The default cache limit is `20G`. It applies to cached compiler results.
Setup warns when available storage space falls below 20 gibibytes (GiB).
Set `EWE_SCCACHE_WARN_FREE_GIB` before setup to choose a different warning threshold.
The limit reserves no space and applies only to cache entries.
To select a different limit, set `EWE_SCCACHE_CACHE_SIZE` before the service starts.
An existing service keeps the limit from its startup.

```sh
df -h /Volumes/MacSSD
du -sh /Volumes/MacSSD/rust/cache/sccache target/
mise run sccache:stats
```

On Linux, replace `/Volumes/MacSSD` with the value of `EWE_STORAGE_ROOT`.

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
To bypass an automatic wrapper for one plain Cargo build, set the wrapper to an empty value.
Restore the repository's normal acceptance setting for the same invocation.

```sh
RUSTC_WRAPPER= CARGO_PROFILE_UAT_INCREMENTAL=true cargo test --locked --profile uat -p component_explorer --test integration
```

Disable the project integration for later commands in this worktree.

```sh
mise run sccache:disable
```

Use a new Mise command or reload the activated shell before checking the result.
Disabling removes the managed Cargo configuration and the local Mise marker.
The Cargo home keeps a `.ewe-sccache-disabled` file. Automatic setup respects that choice until you run `mise run sccache:setup`.
A separate wrapper supplied in the caller’s environment still applies.

To remove automatic settings for the repository, preview the changes. Then apply the removal.

```sh
mise run sccache:disable-all -- --dry-run
mise run sccache:disable-all
```

Removal stops automatic enrollment and deletes only matching managed Cargo configuration files.
It preserves the shared cache, wrapper, user files and worktree targets.
Separate local Mise markers can keep individual worktrees enabled. Use `mise run sccache:disable` there if needed.

Wait for builds in all enabled worktrees to finish before you restart the service or change its limit.
Remove the automatic settings first if you change the stored size. Then restart the service with the new limit.

```sh
SCCACHE_SERVER_UDS=/Volumes/MacSSD/rust/cache/sccache/ewe-platform.sock \
  mise exec -- sccache --stop-server
EWE_SCCACHE_CACHE_SIZE=10G mise run sccache:setup-all
mise run sccache:stats
```

On Linux, replace `/Volumes/MacSSD` with the value of `EWE_STORAGE_ROOT`.

| Symptom | Check |
| --- | --- |
| Another worktree is starting the service | Wait for its setup command to finish. Then run setup again. |
| Setup cannot use the storage path | Mount MacSSD or set `EWE_STORAGE_ROOT`. Then check the worktree target link. Run the normal storage setup if the link is missing. |
| Cache counters stay the same | Check the Cargo home and confirm that Cargo called the compiler. Run the fixture check for a direct result. |
| Misses increase after changing source or flags | Check the compiler and profile. Different inputs can require a new result. |
| Integration skips a command with forced incremental compilation | Remove the explicit `CARGO_INCREMENTAL=1` or `CARGO_BUILD_INCREMENTAL=1` override. |
| Free space falls while cache size remains low | Measure the worktree target and other storage usage separately. Deleting compiler cache entries does not reclaim target space. |

## Glossary

- **Compiler wrapper** · A program that Cargo calls before it calls the compiler.
- **Incremental compilation** · A compiler mode that stores state to speed up a later build.
- **Cache hit** · A request that the compiler cache can answer with stored output.
- **Cache miss** · A request for which the compiler cache must produce new output.
