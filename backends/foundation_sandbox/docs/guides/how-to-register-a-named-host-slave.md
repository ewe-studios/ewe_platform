# How to register an existing named host slave

Use this path when a Linux host already runs one or more slave processes.
The control plane authenticates each connection and reads the slave name from the slave.
A name selects one exact slave. The control plane never redirects a command to another slave.

## Prerequisites

- A Linux host with the `ewe_sandbox` command.
- The release or preview build that includes the `slave --name` and `serve --slave` options.
- A private directory for the token files. The service account owns the directory.
- No virtual machine and no root access are necessary.

The release attachment waits for the owner's release tag. Use the release that includes both
named host slave workflows.

## Linux host terminal 1: prepare the credentials and start the first slave

Create one private token file for each slave. The first line of each file is the credential.

```sh
install -d -m 700 "$HOME/config/ewe_sandbox/named"
printf '%s\n' "$(head -c 32 /dev/urandom | od -An -tx1 | tr -d ' \n')" > "$HOME/config/ewe_sandbox/named/builder.token"
printf '%s\n' "$(head -c 32 /dev/urandom | od -An -tx1 | tr -d ' \n')" > "$HOME/config/ewe_sandbox/named/runner.token"
chmod 600 "$HOME/config/ewe_sandbox/named/"*.token
ewe_sandbox slave --name builder \
  --listen "unix:$HOME/config/ewe_sandbox/named/builder.sock" \
  --token-file "$HOME/config/ewe_sandbox/named/builder.token"
```

## Linux host terminal 2: start the second slave

Start the second slave with the name `runner` and the socket `runner.sock`.

```sh
ewe_sandbox slave --name runner \
  --listen "unix:$HOME/config/ewe_sandbox/named/runner.sock" \
  --token-file "$HOME/config/ewe_sandbox/named/runner.token"
```

Keep both slave terminals open.

## Linux host terminal 3: start the control plane

Use the configured default local socket. Supply each address and token file to the control plane.

```sh
ewe_sandbox serve \
  --slave "address=unix:$HOME/config/ewe_sandbox/named/builder.sock,token-file=$HOME/config/ewe_sandbox/named/builder.token" \
  --slave "address=unix:$HOME/config/ewe_sandbox/named/runner.sock,token-file=$HOME/config/ewe_sandbox/named/runner.token"
```

The control plane refuses a registration when the credential does not match the slave.
Keep this terminal open.

## Client terminal: use a name

Use the default local control plane.

```sh
ewe_sandbox list
ewe_sandbox exec --name builder -- /bin/hostname
ewe_sandbox exec --name runner -- /bin/hostname
```

Expected results:

- `list` shows one row for each registered slave. Each row ends with `name=builder` or
  `name=runner`.
- Each `exec` prints the host name of the slave that owns the requested name.
- An unknown name fails. The control plane does not send the command to another slave.
- A duplicate name fails. The first slave keeps its name.

## Cleanup

Press Ctrl-C in the control plane terminal.
Press Ctrl-C in both slave terminals.
Remove the private directory.

```sh
rm -rf "$HOME/config/ewe_sandbox/named"
```

## Verified result

The option definitions in `src/cli/slave.rs` and `src/cli/sandbox.rs` accept these commands.
The test `tests/named_slaves/mod.rs` runs the same private Unix socket workflow on Linux.
It checks exact routes, a credential mismatch, duplicate names, a control-plane restart,
streamed input, exit status, and process cleanup.
The hosted Linux run
[48121319231](https://github.com/ewe-studios/ewe_platform/actions/runs/48121319231) passes
this test.
The guide is the operator form of that check.
