# How to forward a private control socket

Use Secure Shell (SSH) on the Mac or Linux client.
Use a private directory on each machine and an administration account that can open the remote socket.

## Linux execution host

```sh
mkdir -m 700 "$HOME/.ewe-sandbox-control"
agent_sandbox serve --listen "unix:$HOME/.ewe-sandbox-control/control.sock"
```

Keep the listener in this terminal. Use an existing private directory if you configured one already.

## Client tunnel terminal

Substitute the server account's absolute socket path and SSH destination.

```sh
mkdir -m 700 "$HOME/.ewe-sandbox-client"
ssh -N -o ExitOnForwardFailure=yes -o StreamLocalBindMask=0177 \
  -L "$HOME/.ewe-sandbox-client/control.sock:/home/operator/.ewe-sandbox-control/control.sock" \
  operator@linux-host.example
```

The SSH session authenticates the account. Access to either socket gives access to the control plane.
Keep both directories private and keep this terminal open.

## Client command terminal

With Docker Engine active on the host:

```sh
address="unix:$HOME/.ewe-sandbox-client/control.sock"
id=$(agent_sandbox create --connect "$address" --driver docker --image alpine:3.22)
agent_sandbox exec --connect "$address" "$id" -- /bin/echo 'private socket guest'
agent_sandbox stop --connect "$address" --require-clean "$id"
agent_sandbox list --connect "$address"
```

The guest prints `private socket guest`. The stopped sandbox is absent from the list.
Press Ctrl-C in the tunnel and listener terminals. Remove the sockets and any disposable directories you created.

See the [local acceptance record](../README.md#local-operations) for the Mac-to-Linux socket check.
