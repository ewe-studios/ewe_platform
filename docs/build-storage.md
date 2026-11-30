# Cargo storage on this Mac

This Mac uses one Cargo target directory for the main checkout, every worktree, and local test builds.
Set the default in the user Cargo configuration. The active default is in `~/.cargo/config.toml`.

```toml
[build]
target-dir = "/Volumes/Outside/cargo-target"
```

Add the key to an existing build table. Keep its other settings.
Check the effective directory with `cargo metadata --locked --no-deps --format-version 1`.
Read the `target_directory` field. The same default applies outside the checkout when you pass its manifest path.

Wait for Cargo's shared lock. Do not start work in a second target directory.
Run independent work that does not need the target while the lock is held.
Tests can use temporary source directories and separate registry settings while they use the shared build target.

The local environment file sets the same target when it selects the external Cargo home.
It reports an error if either target environment variable points elsewhere.
`foundation-ci run` checks Cargo's selected directory on this Mac and uses it unchanged.
`foundation-ci linux` mounts the shared host directory and selects the Linux target triple.
The Linux launcher rejects a conflicting target or a separate named volume on this Mac.

Cargo can still apply an explicit command-line option or a higher-priority configuration.
A new Cargo home can also omit the default. The repository does not wrap the Cargo executable.
Use the user default in a new shell. Keep hosted jobs and other machines on their own portable settings.

Some product build producers still set targets internally. The browser build script invokes another Cargo build while the outer build holds its lock.
Changing that directory alone can make the build wait for itself.
Move the browser build before the outer build or use the existing prepared artifact handoff.
Native packaging and testbed output layouts also need verification before they change. [Issue 1396](https://github.com/ewe-studios/ewe_platform/issues/1396)
