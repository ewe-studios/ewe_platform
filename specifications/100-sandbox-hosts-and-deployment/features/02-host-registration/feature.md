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

## Production adapters and physical acceptance

The existing two-peer test supplies its own transport and opens the overlay listener in the test.
The installed command has no production path from the approved flags to these adapters.
Use the existing WireGuard peer runtime, socket connector, and listener acceptor.
Use the existing native control router on the overlay listener.
Keep the overlay route separate from the saved HTTPS authority, certificate trust, and client credential.
The client must verify the original host identity through the routed connection.
A failed overlay connection must fail the command.

The current peer runtime performs bootstrap before loading its saved member table.
A fresh process that uses a revoked or expired bootstrap seed cannot reach this table.
Review the persisted-peer startup path before implementation.
A saved route must use its enrolled peer identity and refresh the transport address on reconnect.
Use owner-only storage for the peer identity and the saved control credential.
Do not store the usable invitation as a replacement for either identity.

Use the approved `serve --wireguard`, `hosts invite`, and `hosts add wireguard` commands.
Test on an isolated Dark Tower listener and a native Mac client with separate settings.
Confirm that both peers establish the tunnel.
Confirm no direct management socket accepts the same request.
Create a named sandbox. Exit the client process.
Start a new client process and run a command by the saved name.
Compare the guest output, stop the sandbox, and remove test state.
Keep the outside-network acceptance case open until that network is available.
