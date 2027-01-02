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
The [feature record](../../../../../specifications/completed/100-sandbox-hosts-and-deployment/features/07-address-reporter/feature.md) shows that destination.

```sh
ewe_sandbox address-reporter --manifest ./address-reporter.toml
```

The reporter checks immediately, then at the configured interval.
After the destination acknowledges the address, the reporter saves its confirmation beside the manifest.
Use `--state /path/to/address.state.toml` to select a different state file.
Stop the process with Ctrl-C or use the service manager that started it.
Use `gateway-https` if the source needs IPv6 or the router cannot answer the read-only request.

## Package verification

The archived Linux operator ran this command on Dark Tower.
An isolated HTTPS endpoint accepted one update across repeated checks and returned the confirmed address.
The local state matched the acknowledgement. The test changed no production records.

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


## Verify a saved host after its address changes

Use a Linux test host with Docker, Python, curl, and user mount namespaces.
Install the guest program with `ewe_sandbox install --driver docker` before this check.
Run the following check from the repository.

```sh
bash backends/foundation_sandbox/tests/serve/check-wireguard-dns.sh "$(command -v ewe_sandbox)"
```

The script changes a private resolver file and restarts a test host with its saved identity.
New client processes find the changed address and run a Docker sandbox by name.
An unrelated host at a third address fails the saved connection. The original host then reconnects.
The check uses only loopback addresses and does not change the system resolver.
