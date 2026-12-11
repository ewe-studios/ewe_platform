# Report a changing public address

**Status:** Proposed for review. The configuration below illustrates the contract.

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
