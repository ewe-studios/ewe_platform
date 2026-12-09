# Register and pair a host

**Status:** Approved for implementation. Acceptance is pending.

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
