# Register and pair a host

**Status:** Current scope closes on 21 December 2026. Native local enrollment, restart, and selective revocation pass. The owner transfers outside-network reconnect verification to the [external verification workbench](../../../../../.workbenches/sandbox-external-verification/WORKBENCH.md). [Current acceptance record](../../progress.md#current-scope-closure-on-21-december-2026).

Host registration uses the shared [deployment storage plan](../../deployment-storage.md).
Discovery saves a local alias and verified identity. It does not save secrets.
For Cloudflare, authenticate to the endpoint and read the full current account, owner and plane binding.
An alias alone cannot discover a plane or authorize adoption of an old record.

The [direct LAN plan](direct-lan.md) covers native HTTPS registration on the local network.

## Contract

Proposed commands are `ewe_sandbox hosts invite` and `ewe_sandbox hosts add wireguard darktower --addr tower.example.net --port 51820 --invitation-stdin < invitation.txt`.
Enroll once, verify the intended host, and retain a revocable client identity.
The library resolves the saved endpoint when reconnecting. Host authorization governs later operations.
An optional source-address restriction governs enrollment. Binding an invitation to one device requires proof of its key.
Keep invitation values out of logs. Reuse `foundation_wireguard` for enrollment and encrypted transport where its contract fits.

Run `ewe_sandbox serve --wireguard` on Dark Tower. Run `ewe_sandbox hosts invite` there to issue the enrollment credential.
Run the registration command on the Mac. Store the verified host identity separately from its current network address.
On reconnect, resolve the saved hostname again. Exercise both local and outside-network connections.

Read the invitation from standard input for automation. An interactive client can use a prompt with hidden input.
A TOML service manifest can start an address updater on Dark Tower. TOML is a configuration file format.
Give the updater the DNS record name and an environment variable reference for the Cloudflare credential.
The updater checks the public address periodically. It updates the configured address record only when the address changes.
Domain Name System (DNS) registration provides name lookup. The outside-network test must separately prove inbound connectivity.
An upstream shared address may require a reachable IPv6 endpoint or an outbound connection to a relay.

## Acceptance

```gherkin
Scenario: Resume from another network
  Given the Mac enrolled at home and Dark Tower has a reachable WireGuard endpoint
  When the client restarts on a phone hotspot and selects darktower
  Then the client authenticates with its saved identity and lists its existing sandboxes

Scenario: Reject an invalid enrollment
  Given an expired invitation or an invitation bound to another device key
  When the Mac attempts enrollment
  Then the host rejects enrollment and the client records no usable registration
```

[Specification](../../requirements.md)

## Production enrollment and local network verification

The host binds management to the WireGuard overlay.
The raw TCP listener serves enrollment and certificate-authenticated peer binding.
A signed invitation issues a device certificate. The device binds its WireGuard public key to that certificate.
The registry retains the host key and network address. Private storage holds the device key and credentials.
The client resolves the saved address and checks the original host identity after restart.
A device revocation prevents its next management request.

A Linux command in a container on a Mac enrolled with the native Dark Tower service.
Fresh processes listed before and after invitation expiry against the same running service.
A new expired enrollment failed. Direct TCP management returned status 404.
The client created a Docker sandbox, matched the guest reply, stopped it, and saw an empty list.
A revoked device failed to connect. Both test machines removed their temporary credentials.

[Operator guide](../../../../../backends/foundation_sandbox/docs/guides/hosts/how-to-connect-over-wireguard.md)

The signed Apple Silicon package passed enrollment and named operations on the local network.
It used a Tower build with bounded stage diagnostics for the successful post-expiry replay.
A separate stock replay returned a deadline after expiry. See [#1794](https://github.com/ewe-studios/ewe_platform/issues/1794).
The outside-network scenario remains open. It requires a reachable router UDP path and a separate client network.
Optional invitation source restrictions and binding an invitation to a preselected device key remain open.

### Scenario: Revoke one device with a shared name

```gherkin
Given two devices enroll with the same host alias
When the operator asks the host to revoke that name
Then the host lists both public device keys and preserves both enrollments
When the operator revokes one public key
Then only that device loses access
And the other device can use its saved sandbox name in a new process
```

The Tower command-line test verified the ambiguous result and access from both clients.
It revoked one key, denied that client, and ran a command from the other client's saved name.
The command returned `selective-revocation-retained-device`. The sandbox stopped and the final list was empty.
Tracked in [#1790](https://github.com/ewe-studios/ewe_platform/issues/1790).
