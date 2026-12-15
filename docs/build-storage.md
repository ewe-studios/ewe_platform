# Cargo storage on the local machine

The working copy is `~/Dev/ewe_platform` on the internal solid-state disk (SSD).
`/Volumes/MacMaster/Dev/ewe_platform` is a read-only backup; do not edit it or build in it.

The storage root is `/Volumes/MacSSD` on macOS.
Linux uses `~/.worktrees` by default.
Set `EWE_STORAGE_ROOT` to override the root.
The [`.envrc`](../.envrc) file selects the root for the current system.

Mount the MacSSD SSD at `/Volumes/MacSSD` before building on macOS.
Each Git worktree keeps its own target and Cargo home.
The paths below use the storage root. Replace `/Volumes/MacSSD` with the value of `EWE_STORAGE_ROOT`.

| Data | Path |
| --- | --- |
| Shared registry and Git caches | `/Volumes/MacSSD/rust/cache/{registry,git}` |
| Target files | `/Volumes/MacSSD/worktrees/<worktree-name>/target` |
| Cargo home and lock files | `/Volumes/MacSSD/worktrees/<worktree-name>/cache` |
| Captures, logs, screenshots, bundles, and fixtures | Inside the source worktree on MacMaster |

The Cargo home links its `registry` and `git` entries to the shared caches.
Cargo uses separate package and global cache lock files in each home.
Two worktrees must have distinct directory names.

## Set up a worktree

Load the root `.envrc` with direnv. It performs this setup when the environment loads.
In a shell without direnv, run this command from the worktree.

```bash
storage_home=$(scripts/build-storage.sh setup) && export CARGO_HOME="$storage_home"
```

The setup command links the worktree's `target` path to its MacSSD target.
Cargo metadata continues to report the target path inside the worktree.
Leave `CARGO_TARGET_DIR` and `CARGO_BUILD_TARGET_DIR` unset. Do not use `--target-dir`.

Setup reports an error if a real directory or an old link occupies one of the required link paths.
Wait for all users of the old path to exit before moving it or changing its link.
Keep unique contents until you verify the MacSSD copy.
Run setup again after the path is available.

## Share Rust compilation results

Run `mise install sccache` and `mise run sccache:setup-all` once for this repository.
The command configures eligible registered Cargo homes. Later storage setup also configures new worktrees.
Each worktree keeps its own target and Cargo home.
The [local sccache guide](../.workbenches/sccache/guide.md) explains how to preview changes, check reuse and reverse the setup.
This works on macOS and Linux. Set `EWE_STORAGE_ROOT` first on Linux.

## Local Mac containers

Use Dark Tower for Linux and Windows work by default.
Use Kiri for any container that must run on this Mac. Never use OrbStack.
The project `.envrc` selects Kiri on macOS. In a shell without direnv, set these variables in the worker session.

```bash
export PATH="$HOME/.kiri/bin:$PATH"
export DOCKER_CONTEXT=kiri
export DOCKER_HOST="unix://$HOME/.kiri/run/docker.sock"
```

The Docker client uses the selected context. Rust clients can read the socket address directly from `DOCKER_HOST`.
Run these checks in the same shell before starting a local container. Stop if any check fails.

```bash
test "$(command -v docker)" = "$HOME/.kiri/bin/docker" &&
  test "$DOCKER_CONTEXT" = kiri &&
  test "$DOCKER_HOST" = "unix://$HOME/.kiri/run/docker.sock" &&
  test "$(docker context inspect kiri --format '{{.Endpoints.docker.Host}}')" = "$DOCKER_HOST" &&
  docker version --format '{{.Server.Version}}'
```

Use Kiri's socket during the move to MacSSD. Leave the data directory and system Docker settings to the owner.
If Kiri is unavailable, report the failed check. Continue tasks that do not need the local container.

The `foundation-ci linux` command mounts the worktree target in the Linux container.
Select the Linux target triple for those builds.
Hosted jobs and other machines use their own Cargo configuration.

## Inspect and clean storage

| Command | Effect |
| --- | --- |
| `scripts/build-storage.sh status` | Show sizes for targets, Cargo homes, and shared cache files. List storage names absent from Git's worktree list. |
| `scripts/build-storage.sh prune` | Remove targets and Cargo homes for removed worktrees. |
| `scripts/build-storage.sh clean <name>` | Remove the target for one registered worktree in this repository. Keep its Cargo home. |
| `scripts/build-storage.sh clean --all` | Remove all idle targets for registered worktrees in this repository. |

Run `prune` after removing a worktree.
The Cargo home records the source worktree path and the shared Git directory for its repository.
Prune keeps storage if the registered worktree or marker path still exists.
Both commands preserve unmarked storage and storage owned by another repository.

Prune and clean skip directories with file activity in the last ten minutes.
Use `--force` before the command only after all users of the affected storage exit.
These commands leave the shared registry and Git caches in place.

The status check fails above 80 gigabytes (GB).
Use `EWE_CACHE_MAX_GB` to select a different limit.
Use `EWE_STORAGE_ROOT` to select a different storage root.
A storage-helper test uses it to select an existing test directory.
The test directory uses the same `worktrees` and `rust/cache` layout.
