---
id: task-02
status: pending
depends-on: []
blocks: []
---

# Verify authenticated offsite WireGuard access

## Goal

Prove that a previously enrolled Mac can reconnect to Dark Tower from an independent network.
Confirm inbound traffic and authenticated sandbox management using saved credentials.

## Source

- [Specification 100 Feature 02](../../../../specifications/completed/100-sandbox-hosts-and-deployment/features/02-host-registration/feature.md)
- [Cross-feature requirements](../../../../specifications/completed/100-sandbox-hosts-and-deployment/requirements.md#acceptance-across-features)
- [Offsite acceptance record](../../../../specifications/completed/100-sandbox-hosts-and-deployment/progress.md#offsite-wireguard-acceptance-status)
- [Source workbench](../../../sandbox-agent-closure/WORKBENCH.md)
- [WireGuard operator guide](../../../../backends/foundation_sandbox/docs/guides/hosts/how-to-connect-over-wireguard.md)
- [Intermittent reconnect issue #1794](https://github.com/ewe-studios/ewe_platform/issues/1794)

## Prerequisites

- Dark Tower and an available enrolled Mac.
- An approved inbound User Datagram Protocol (UDP) route to the WireGuard listener.
- An independent client network, such as a phone hotspot.
- A saved, verified device identity and host registration.
- Test-only named build and web sandboxes available on Dark Tower.

## Steps

1. Verify local enrollment and create the named build and web sandboxes on Dark Tower.
2. Verify the Linux build and Python service response before the network change.
3. Confirm the approved gateway route and the host listener.
4. Move the Mac to the independent network and restart the client process.
5. Select the saved host alias. Confirm outbound and matching inbound WireGuard datagrams on Dark Tower.
6. Confirm an authenticated List with the existing sandbox names.
7. Use the saved enrollment to reach both sandboxes and verify their expected replies.
8. Repeat the service request using a built guest disk and explicit kernel.
9. Stop the test sandboxes. Remove temporary credentials, captures, listeners and the approved temporary gateway mapping.

## Acceptance

The client network is independent of the Dark Tower local network.
A captured outbound handshake has a matching inbound packet at Dark Tower.
A fresh client process authenticates with the saved identity and reaches the existing sandboxes.
Record the host, driver, architecture, artifact digest, expected responses and cleanup.
Keep invitation values, private credentials and packet secrets out of the evidence.
Link the safe evidence from progress and update the associated user guide if the steps change.
