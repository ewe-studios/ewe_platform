# Cargo storage on this Mac

Each local worktree builds into its own target directory: `<worktree>/target`.
The worktree owns that directory, so removing the worktree removes its build output.
There is no central target directory and no shared target lock.

Each worktree also uses its own Cargo home: `/Volumes/MacMaster/cargoHomes/<worktree-name>`.
Create `registry` and `git` symlinks in that home:

```bash
mkdir -p /Volumes/MacMaster/cargoHomes/<worktree-name>
ln -s /Volumes/MacMaster/cargo-home/registry /Volumes/MacMaster/cargoHomes/<worktree-name>/registry
ln -s /Volumes/MacMaster/cargo-home/git /Volumes/MacMaster/cargoHomes/<worktree-name>/git
```

The symlinks share one physical cache.
The separate home gives the worktree its own package and global cache locks.
Do not use one shared Cargo home for parallel builds.
The local environment file creates the home and symlinks for the current worktree.
Do not use `/Volumes/Outside`; that volume is not available.
Do not set `CARGO_TARGET_DIR`, `CARGO_BUILD_TARGET_DIR`, or `--target-dir`.

Check the effective directory with `cargo metadata --locked --no-deps --format-version 1`.
Read the `target_directory` field. It is the worktree `target` directory.

`foundation-ci run` uses Cargo's selected directory unchanged.
`foundation-ci linux` mounts the worktree target into the Linux container and selects the Linux target triple.

Cargo holds a lock for each worktree target and each cache home.
A second build in the same worktree waits for the target lock.
A build in another worktree uses its own cache home and does not wait.
Keep hosted jobs and other machines on their own portable settings.

Some product build producers still set targets internally. The browser build script invokes another Cargo build while the outer build holds its lock.
Changing that directory alone can make the build wait for itself.
Move the browser build before the outer build or use the existing prepared artifact handoff.
Native packaging and testbed output layouts also need verification before they change. [Issue 1396](https://github.com/ewe-studios/ewe_platform/issues/1396)
