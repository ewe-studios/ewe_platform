# How to create a named host slave on the control-plane host

Use this path when the control plane starts the slave process itself.
The host driver runs each program with the service account's permissions.
The control plane owns the process and removes it on stop.

## Prerequisites

- A Linux host with the `ewe_sandbox` command.
- The release or preview build that includes the `create --driver host` option.
- The default configuration directory of the service account.

The release attachment waits for the owner's release tag. Use the release that includes both
named host slave workflows.

## Linux host terminal: start the control plane

Use the configured default local socket.

```sh
ewe_sandbox serve
```

Keep this terminal open.

## Client terminal: create and use the named slave

```sh
ewe_sandbox create --driver host --name local-builder
ewe_sandbox exec --name local-builder -- /bin/hostname
ewe_sandbox stop --name local-builder --require-clean
```

Expected results:

- `create` prints the sandbox identifier and starts one local slave process.
- `exec` prints the Linux machine name.
- `stop --require-clean` removes the owned process and its socket.
- A second `create` with the same name fails. The first sandbox keeps its name.
- A failed create leaves no process and no stale name reservation. A later create with the
  same name succeeds.

## Cleanup

`stop --require-clean` removes the sandbox. Press Ctrl-C in the control plane terminal.

## Verified result

The option definitions in `src/cli/sandbox.rs` accept these commands.
The test `tests/named_slaves/mod.rs` runs the create, execute, and stop commands on Linux.
It checks the owned process, exit status, duplicate rejection, a failed launch with no stale
reservation, and cleanup.
The hosted Linux run
[48121319231](https://github.com/ewe-studios/ewe_platform/actions/runs/48121319231) passes
this test.
The guide is the operator form of that check.
