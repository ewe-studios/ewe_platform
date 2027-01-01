# Connect to a sandbox host over WireGuard

Use this guide to enroll one client and reconnect to a sandbox on the same local network.

## Start the host

Install the operator command on both machines. Start a Docker control plane on the sandbox host.

```sh
ewe_sandbox serve --wireguard --address 192.168.128.24 --port 51820 --driver docker
```

Replace the address with the host's actual local address. Use the same settings when you restart the host.

The host listens for encrypted WireGuard traffic on User Datagram Protocol (UDP) port 51820.
Transmission Control Protocol (TCP) port 51820 serves only enrollment over Hypertext Transfer Protocol Secure (HTTPS).
Ordinary sandbox requests use the WireGuard tunnel and mutual Transport Layer Security (mTLS).

## Enroll one client

On the host, create a private invitation file.

```sh
umask 077
ewe_sandbox hosts invite > invitation.txt
```

Transfer the file to the client through a private channel. Keep its file permissions private.

```sh
ewe_sandbox hosts add wireguard darktower --addr 192.168.128.24 --port 51820 \
  --invitation-stdin < invitation.txt
```

Delete the copy of the invitation on each machine after the registration succeeds.
The client saves its own private key and its verified host identity. Keep the client settings between runs.
Record the displayed WireGuard device public key for the host operator.

## Reconnect by name

Start a sandbox from the enrolled client.

```sh
ewe_sandbox create --host darktower --name wireguard-demo --driver docker --image alpine:3.22
```

Run the next commands from a fresh client process. The invitation can expire before you start this process.

```sh
ewe_sandbox list --host darktower
ewe_sandbox exec --name wireguard-demo -- /bin/echo 'wireguard connected'
ewe_sandbox stop --name wireguard-demo
ewe_sandbox list --host darktower
```

Commands that use only the sandbox name require one local association.
Check for the exact reply `wireguard connected`. After stop, the name is absent from the list.

Revoke access from the host using the device name from enrollment.

```sh
ewe_sandbox hosts revoke darktower
```

Run `ewe_sandbox list --host darktower` again on the client. The saved device must fail to connect.

When two active devices share the enrollment name, the command lists their public WireGuard keys.
It leaves both devices active. Copy the key of the device that you want to revoke.

```sh
ewe_sandbox hosts revoke --peer-key '<public WireGuard key>'
```

Run the named command from both clients. Only the selected client loses access.

## What the verification covers

A Linux command running in a container on a Mac enrolled with a native Dark Tower service over a local network.
Successive client processes reconnected after the invitation expired. A new enrollment with that invitation failed.
The client created a Docker sandbox, received an exact guest reply, stopped the sandbox, and saw an empty list.
The host refused a revoked device.
The direct TCP listener returned HTTP status 404 for a management request.
The signed Apple Silicon package ran directly on macOS and connected to Dark Tower over a local network.
Dark Tower used a diagnostic build for this successful replay.
Fresh processes used the saved registration after its invitation expired.
A separate expired invitation failed enrollment. The native client used only the sandbox name for command and stop.
The operator tested both the host default and an explicit Docker selection. Both guests stopped.
Direct TCP management on the host returned HTTP status 404. The revoked client could not reconnect.
The [matching stock packages](https://github.com/ewe-studios/ewe_platform/actions/runs/48435304479) completed two more local network runs.
In both runs, a fresh Mac process used the sandbox name to execute the command and stop the guest.
The December 12 stock replay completed four saved-route Create calls and four Unix socket controls.
Both paths showed the final `SlaveReady` event. The operator verified that each guest stopped.
Two fresh Mac processes listed the host after their separate invitations expired.
One earlier Create command timed out after Tower reported the guest ready.
[Issue #1808](https://github.com/ewe-studios/ewe_platform/issues/1808) tracks that missing final response.

Create waits for its progress stream to signal that an event is ready.
The [readiness test](../../../tests/control/service_create.rs) pauses the progress stream twice and releases each event by callback.
It checks that the stream waits without waking itself and keeps both events in order.
This check passed on Apple Silicon macOS and Dark Tower Linux.

The [encrypted transport test](../../../tests/serve/wireguard_terminal.rs) uses two local peers.
It sends the final Create response after the reader would block and before it registers its wake callback.
It also checks that a silent response reaches the original 30-second deadline.
The [saved-host test](../../../tests/serve/wireguard_saved.rs) uses a private client profile.
Fresh operator processes list the same host before and after its original 120-second invitation expires.
Both tests use loopback traffic and private fixture directories.
The checks pass on Apple Silicon macOS and on Dark Tower Linux.

This verification covers the local network. Outside-network access remains a separate check.
An intermittent stock reconnect timeout remains open in [#1794](https://github.com/ewe-studios/ewe_platform/issues/1794).
