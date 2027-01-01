# Report a changing public address

**Status:** Verified for change reporting, retry, destination replacement, and Linux router address discovery. [Current acceptance record](../../progress.md#specification-100-acceptance-on-20-december-2026).

Run the reporter as a supervised host service. Select its discovery method, reporting destination, interval, and credential reference through TOML.
Keep the resolver, clock, secret source, state store, and reporting destination behind injected interfaces.
The host reads the credential at runtime. Keep credential values out of the manifest, program arguments, and logs.

```toml
[service]
interval_seconds = 300

[discovery]
source = "router-wan"
family = "ipv4"

[destination]
kind = "cloudflare-dns"
record = "tower.example.net"
zone_id_env = "CF_ZONE_ID"
token_env = "CF_DNS_TOKEN"
```

An alternative configuration replaces the destination table. It sends the address to an authenticated web endpoint.

```toml
[destination]
kind = "https"
url = "https://registry.example.net/hosts/darktower/address"
token_env = "REGISTRY_TOKEN"
```

## Installed operator command

Run `ewe_sandbox address-reporter --manifest PATH` from the native operator package.
The command calls the same service library as the standalone reporter.
It reads the last confirmed address beside the manifest unless the operator supplies `--state`.
Verify command help and a controlled destination with the binary from the staged package.

## Implementation sequence

1. Validate the manifest and destination settings before starting the service.
2. Discover the address on the configured interface or gateway. Reject a private address for a public record.
3. Read the published state. Update Cloudflare's DNS-only address record or report to the configured endpoint.
4. Record success after acknowledgement. Retry failed reports with bounded backoff. Reconcile state after restart.
5. Verify that the paired client resolves the hostname again after an address change.
6. Test a handshake and sandbox request from an independent external network.

## Acceptance

```gherkin
Scenario: Report only changes
  Given the destination already reports address A
  When discovery returns A twice and then B
  Then the reporter sends one update for B

Scenario: Retry after failure
  Given publication of B failed
  When the endpoint recovers
  Then the reporter retries B and records its successful acknowledgement

Scenario: Replace the destination
  Given the operator selects the authenticated web endpoint
  When the public address changes
  Then that endpoint receives the new address and Cloudflare receives no update
```

Domain Name System (DNS) publication does not establish inbound reachability.
Carrier-grade network address translation can prevent direct connections even with correct DNS.
Dark Tower's router reported a public IPv4 address matching two independent observations from Dark Tower.
The Mac used a different tunnel address. An external WireGuard handshake remains unverified.

## Linux router address protocol

For `router-wan` with `family = "ipv4"`, use the Network Address Translation Port Mapping Protocol (NAT-PMP).
Use only the public address request defined by [RFC 6886](https://www.rfc-editor.org/rfc/rfc6886.html#section-3.2).
Dark Tower's configured default gateway answered this query with a globally routable address.
The earlier address observation did not record its protocol.
The adapter sends no mapping requests and changes no router settings.

Use the Linux default gateway for each discovery. Use an injected gateway source, datagram transport, and timer.
Check the reply source, version, operation, result, and length before reading the address.
Use a bounded, configurable discovery timeout. Reject nonpublic addresses before publication.
On a gateway without NAT-PMP support, report the unavailable source and identify the `gateway-https` option.
Reject an IPv6 request for `router-wan` with an actionable configuration error.
Keep the current HTTPS source and both reporting destinations.

Verify successful and malformed replies, a mismatched sender, a private address, and a timeout without real network access.
Check the real Tower gateway with a read-only discovery or an isolated test destination.
The outside-network WireGuard acceptance still needs a reachable router path and a separate client network.

### Verified router source

The Linux adapter read Dark Tower's IPv4 default route and sent only the NAT-PMP public address request.
The gateway returned a public IPv4 address. A controlled in-memory destination verified the address passed validation.
The reporter tests cover packet sender and shape, timeout, IPv6 configuration, and no publication of a private address.
Use `router_timeout_milliseconds` in `[service]` to change the two-second default.
See [Report a changing router address](../../../../../backends/foundation_sandbox/docs/guides/hosts/how-to-report-a-router-address.md).
Production DNS and outside-network access were not exercised.
