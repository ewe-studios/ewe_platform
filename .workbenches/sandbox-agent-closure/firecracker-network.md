# Firecracker guest networking

The Firecracker example needs internet access from both guests.
The host must also reach one service inside each guest through a loopback port.

A Transmission Control Protocol (TCP) relay uses one connection on each side of the host process.
The Domain Name System (DNS) relay sends name queries to a configured resolver.
Hypertext Transfer Protocol Secure (HTTPS) uses the TCP relay.

```mermaid
flowchart LR
    Client -->|Host loopback port| Relay
    Relay -->|Guest service port| Guest
    Guest -->|Public IPv4 TCP| Relay
    Relay --> Internet
    Guest -->|DNS| Resolver
```

The Firecracker network helper keeps each guest link separate.

1. Keep the existing private network namespace and Ethernet data plane.
2. Add bounded outbound TCP relays for public Internet Protocol version 4 (IPv4) addresses.
3. Send DNS queries through the configured resolver. Allow both datagram and TCP queries.
4. Accept repeatable `--publish 127.0.0.1:HOST_PORT:GUEST_PORT` on `create` and `run`.
5. Require the host network mode for publishing. Use a loopback listen address with an explicit port.
6. Bind each port when the guest starts. Close it when the guest stops or its start fails.
7. Check duplicate ports, a busy host port and a request to publish with no network.
8. Use the Linux Kernel-based Virtual Machine (KVM) job to run the example with two guests.

The link opens on an explicit request for `--network host`.
Its outbound setting excludes private and link-local networks.
Existing configured relays can reach a particular host service.
The no-network mode starts no link, resolver, or published listener.
Set `--dns IP` on `create` or `run` to select a resolver that the host can reach.
Use an IPv4 address for Firecracker. The flag replaces the default resolver list.
Initial preparation and preparation after attachment select the resolver in the same way.

Test the guest path with DNS, TCP, and HTTPS calls.
Check two simultaneous DNS queries from different sockets. Send the replies in reverse order.
Start two guest services on the same guest port and publish different host ports.
Check that each host port reaches the correct guest.
Stop both guests and check that the host can bind both ports again.

The hosted two-guest run resolves Domain Name System (DNS) names and validates
public Hypertext Transfer Protocol Secure (HTTPS) certificates in both guests.
The host can send its request before the network stack completes the guest
connection. Check that the relay waits for the handshake and sends those bytes.

## Verification

The Linux job recorded two successful internet checks.
Each guest resolves the site address and validates its public certificate.
The host receives the correct response from each Python service.
Both published ports and run directories disappear after shutdown.
[Two-guest Kernel-based Virtual Machine check](https://github.com/ewe-studios/ewe_platform/actions/runs/47819503002/job/146633983907)

The earlier run showed that the host could send data during the guest handshake.
The TCP socket now reports that it must wait while the handshake is in progress.
[Published port regression](https://github.com/ewe-studios/ewe_platform/issues/1579)

The current driver releases a saved guest record when the daemon restarts.
It does not reattach the old guest or its network link.
[Firecracker reattachment follow-up](https://github.com/ewe-studios/ewe_platform/issues/1580)
