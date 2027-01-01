# How to enroll a Linux host

Use matching preview operators on the Linux host and your macOS or Windows client.
Install Docker Engine on the Linux host.
Let only your client reach the chosen port.

## Linux host terminal

```sh
ewe_sandbox install --driver docker
ewe_sandbox serve --address 0.0.0.0 --port 7070 --driver docker --endpoint https://192.0.2.24:7070
```

Replace the example Hypertext Transfer Protocol Secure (HTTPS) origin with the host address.
The bind address `0.0.0.0` listens on all local IPv4 interfaces.
The endpoint is the address that your client reaches.
Keep the service terminal open.

## Mac terminal

Use an authenticated Secure Shell (SSH) connection to the Linux execution account.
Replace the example destination and endpoint.

```sh
ssh -T operator@linux-host.example '"$HOME/.local/bin/ewe_sandbox" invite --endpoint https://192.0.2.24:7070' |
  ewe_sandbox hosts add linux-host
```

The signed invitation permits one enrollment and expires after ten minutes by default.
Keep the invitation in this pipe and out of shell history, messages, and logs.
The client creates its private key and stores the certificate in its private registry.
The explicit `hosts add https linux-host` form also accepts the signed invitation.

```sh
ewe_sandbox list --host linux-host
```

The list succeeds. Repeat it from a new Mac terminal with the same account.
The terminal uses the saved registration and needs no new invitation.

For a complete named Docker run, follow [Run Docker and Firecracker from one Mac](how-to-run-two-drivers-from-macos.md).
Stop any sandboxes you start. Press Ctrl-C in the Linux terminal to stop the control plane.

See the [acceptance record](../README.md#named-linux-hosts) for registration and rejection checks.

## Windows client

Use a verified Windows preview package and an authorized Secure Shell (SSH) route to the Linux execution account.
Start the Linux host as described above. Set the endpoint to the address that Windows can reach.
In PowerShell, set the extracted operator path and replace the example endpoint and SSH destination.

```powershell
$Operator = 'C:/sandbox/bin/ewe_sandbox.exe'
ssh -T operator@linux-host.example 'ewe_sandbox invite --endpoint https://192.0.2.24:7070' |
  & $Operator hosts add linux-host
& $Operator list --host linux-host
& $Operator create --host linux-host --name windows-check --driver docker --image alpine:3.22
& $Operator exec --name windows-check -- /bin/echo 'windows client connected'
& $Operator stop --name windows-check
& $Operator list --host linux-host
```

Keep the invitation in the pipe. The registered client stores the verified host identity and its private credential.
The command prints `windows client connected`. The final List omits `windows-check`.
For a remote installation check, use the execution account's approved authenticated transport.
[Native Windows verification](../../../../../specifications/completed/100-sandbox-hosts-and-deployment/progress.md#native-windows-package-and-client-verification)

## Verify two hosts that use the same sandbox name

Use a Linux test host with Docker, Python, and an installed sandbox operator.
Install the guest program with `ewe_sandbox install --driver docker`.
Run this check from the repository.

```sh
bash backends/foundation_sandbox/tests/serve/check-named-host-routing.sh "$(command -v ewe_sandbox)"
```

Two independent listeners run on different loopback ports.
Both guests use the same name. Only qualified commands reach the selected guest.
The check reads one different reply from each guest and stops both sandboxes.
