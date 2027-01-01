# How to run Docker and Firecracker from one Mac

Use one Linux control plane and one enrollment to run a Docker container and a Firecracker guest.

## Before you start

- Install matching preview `ewe_sandbox` commands on the Mac and Linux host.
- Use an AMD64 Linux host with Docker Engine and Kernel-based Virtual Machine (KVM) access.
- Use the checked guest and kernel from [Install staged release artifacts](../release/how-to-install-staged-release-artifacts.md).
- Allow the Mac to reach the host port. Use a trusted Secure Shell (SSH) administration account.

The preview check uses a staged catalog. The public v0.0.8 release does not provide these named artifacts.

## Linux host terminal

Install the staged Firecracker artifacts before you start the control plane.
Replace the example Hypertext Transfer Protocol Secure (HTTPS) origin with the address the Mac reaches.

```sh
ewe_sandbox serve --address 0.0.0.0 --port 7070 --endpoint https://192.0.2.24:7070
```

Keep this terminal open. Omit the driver restriction so the same service accepts both drivers.

## Mac terminal

Replace the example SSH destination and endpoint. Use the same Linux account that runs the control plane.

```sh
ssh -T operator@linux-host.example '"$HOME/.local/bin/ewe_sandbox" invite --endpoint https://192.0.2.24:7070' |
  ewe_sandbox hosts add staged
```

The signed invitation enters standard input. The client saves its verified host and client certificate.

```sh
ewe_sandbox create --host staged --name vm-from-mac --driver firecracker \
  --image ewe/alpine:3.22.8 --kernel-name ewe/linux-kernel:6.1.155
ewe_sandbox exec --host staged --name vm-from-mac -- /bin/uname -r
ewe_sandbox exec --host staged --name vm-from-mac -- /bin/echo 'mac verified released guest'
ewe_sandbox stop --host staged --name vm-from-mac --require-clean

ewe_sandbox create --host staged --name docker-from-mac --driver docker --image alpine:3.22
ewe_sandbox exec --host staged --name docker-from-mac -- /bin/echo 'mac verified same-host Docker'
ewe_sandbox stop --host staged --name docker-from-mac --require-clean
```

The checked Firecracker kernel prints `6.1.155`. Both echo commands print their requested text.
Run `ewe_sandbox list --host staged` in a new Mac terminal. Neither stopped sandbox appears.
Press Ctrl-C in the Linux terminal when you finish with the control plane.

## Observed result

A Mac uses one saved registration for both real drivers on the same Linux host.
The staged Firecracker guest reports Linux `6.1.155`. Both sandboxes stop cleanly.
A separate Linux check verifies the versioned names shown above.
It reports Linux `6.1.155` and Alpine `3.22.8` from the installed guest.
See the [acceptance record](../README.md#named-linux-hosts).
