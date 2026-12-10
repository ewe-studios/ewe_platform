# Report a changing router address

The Linux address reporter can read the current public Internet Protocol version 4 (IPv4) address.
It sends the address request defined by the Network Address Translation Port Mapping Protocol (NAT-PMP).
The Linux default gateway must support that request. The reporter does not create a port mapping.

## Configure the source

Use the following settings in the reporter's Tom's Obvious, Minimal Language (TOML) file.
Replace the destination with an authenticated Hypertext Transfer Protocol Secure (HTTPS) endpoint that you operate.

```toml
[service]
interval_seconds = 300
router_timeout_milliseconds = 2000

[discovery]
source = "router-wan"
family = "ipv4"

[destination]
kind = "https"
url = "https://registry.example.net/hosts/tower/address"
token_env = "REGISTRY_TOKEN"
```

Set the named credential through the service environment. Put only its name in the manifest.
Use Cloudflare Domain Name System (DNS) as the destination if it manages the record.
The [feature record](../../../../specifications/100-sandbox-hosts-and-deployment/features/07-address-reporter/feature.md) shows that destination.

```sh
cargo run --locked -p foundation_sandbox --no-default-features \
  --features address-reporter-service --bin sandbox-address-reporter -- \
  --manifest ./address-reporter.toml
```

The reporter checks immediately, then at the configured interval.
After the destination acknowledges the address, the reporter saves its confirmation beside the manifest.
Stop the process with Ctrl-C or use the service manager that started it.
Use `gateway-https` if the source needs IPv6 or the router cannot answer the read-only request.

## Verify discovery without changing a destination

Run the focused check from the repository on the Linux host.

```sh
EWE_TEST_ROUTER_WAN=1 cargo test --locked -p foundation_sandbox --no-default-features \
  --features address-reporter-service,testing --test mod \
  address_reporter::router_wan::linux_default_gateway_can_supply_a_public_address
```

The check passed on Dark Tower. It queried the actual gateway and validated the address with an in-memory destination.
The test leaves the router, public records, credentials, and persistent reporter state unchanged.
It does not check whether a client on another network can connect to the host.
