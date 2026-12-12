# Cargo storage on this Mac

The working copy is `~/Dev/ewe_platform` on the internal solid-state disk (SSD).
`/Volumes/MacMaster/Dev/ewe_platform` is a read-only backup; do not edit it or build in it.

## Layout

| Data | Location | Disk |
| --- | --- | --- |
| Shared Cargo registry and git cache | `~/Library/Caches/ewe-platform/cargo/` | Internal solid-state disk (SSD) |
| Per-worktree target | `~/Library/Caches/ewe-platform/targets/<worktree-name>` | Internal SSD |
| Per-worktree Cargo home (locks only) | `/Volumes/MacMaster/cargoHomes/<worktree-name>` | Shared MacMaster volume |
| Every other artefact | Inside the worktree, for example `.artefacts/` | Shared MacMaster volume |

The internal SSD is much faster than the external MacMaster volume.
The external volume is a USB hard-disk enclosure with about 17 megabytes per second (MB/s) of read throughput under load.
Random small-file writes, which Cargo makes in quantity, saturate it.

Only the two cache rows belong on the internal SSD.
Captures, logs, screenshots, reports, app bundles and fixtures stay on MacMaster.
They are large files with sequential writes, and the shared volume has space for them.

## Target directory

Each worktree keeps a `target` directory at its own path.
The directory is a symlink to the internal SSD:

```bash
ln -s ~/Library/Caches/ewe-platform/targets/<worktree-name> <worktree>/target
```

Cargo follows the symlink.
`cargo metadata --locked --no-deps --format-version 1` reports the worktree path in `target_directory`.
The worktree still owns its target, and no two worktrees share one target.
Do not set `CARGO_TARGET_DIR`, `CARGO_BUILD_TARGET_DIR`, or `--target-dir`.

If a worktree already has a real `target` directory, the local environment file leaves it alone.
Remove that directory when the worktree is idle, and the next environment load creates the symlink.

`foundation-ci linux` mounts the worktree target into the Linux container and selects the Linux target triple.
The mount follows the symlink.

## Cargo home

Each worktree uses its own Cargo home:

```bash
mkdir -p /Volumes/MacMaster/cargoHomes/<worktree-name>
ln -s ~/Library/Caches/ewe-platform/cargo/registry /Volumes/MacMaster/cargoHomes/<worktree-name>/registry
ln -s ~/Library/Caches/ewe-platform/cargo/git /Volumes/MacMaster/cargoHomes/<worktree-name>/git
```

The symlinks share one physical cache on the SSD.
The separate home gives the worktree its own package and global cache locks.
Do not use one shared Cargo home for parallel builds.
The local environment file (`<worktree>/.envrc`) creates the home and the symlinks.

## Cleanup

The internal SSD holds about 106 gigabytes (GB) free.
Build targets are large, so they must not stay after their worktree is gone.

| Command | Effect |
| --- | --- |
| `scripts/build-storage.sh status` | Shows the sizes and the stale targets. Fails above the limit. |
| `scripts/build-storage.sh prune` | Removes targets and Cargo homes that no current worktree uses. |
| `scripts/build-storage.sh clean <name>` | Removes one worktree target. |
| `scripts/build-storage.sh clean --all` | Removes every target. |
| `scripts/build-storage.sh migrate-cache` | Copies an old MacMaster cache to the SSD and repoints it. |

`prune` and `clean` skip a directory with file activity in the last 10 minutes.
This protects an active build. Pass `--force` to override.

The environment file writes `<home>/.ewe-worktree` with the worktree path.
`prune` removes a Cargo home only when that path no longer exists.
A home without the marker is kept unless you pass `--force`, because a custom home name cannot be matched to a worktree safely.

The size limit is `EWE_CACHE_MAX_GB`, default 80.
Raise it only when the internal disk has space for more.
Remove stale targets before you raise it.

When you remove a worktree with `git worktree remove`, the `target` symlink goes with it.
The SSD target directory remains, so run `prune` in the same step.

## Migration from the old layout

The old shared cache is `/Volumes/MacMaster/cargo-home`.
`scripts/build-storage.sh migrate-cache` copies `registry` and `git` to the SSD.
It renames the old directories to `*.old-<timestamp>` and replaces them with symlinks to the SSD.
After all builds stop, remove the old copies:

```bash
rm -rf /Volumes/MacMaster/cargo-home/*.old-*
```

Do not use `/Volumes/Outside`; that volume is not available.

## Known product build constraint

Some product build producers still set targets internally.
The browser build script invokes another Cargo build while the outer build holds its lock.
Changing that directory alone can make the build wait for itself.
Move the browser build before the outer build or use the existing prepared artifact handoff.
Native packaging and testbed output layouts also need verification before they change.
See [issue 1396](https://github.com/ewe-studios/ewe_platform/issues/1396).
