# Control a sandbox host through WireGuard from different clients

**Status** — Planned for later. Start implementation and verification only after the owner’s current sandbox work closes.
This feature does not block the current release or specification closure.

## Goal

I pair my client with a host once. I use the same identity to control its sandboxes when I change networks.
On my phone, I want only the sandbox application’s connections to use its tunnel.

## Terms

A host runs a control plane. A client sends commands to that control plane.
A slave runs commands in one sandbox. A relay forwards encrypted packets between peers.
A virtual private network (VPN) carries traffic between authenticated peers.
Mutual Transport Layer Security (mTLS) verifies both ends of the control connection.

## Connection

```mermaid
flowchart LR
    C[Client application] -->|Direct WireGuard or encrypted packets through a relay| H[Host WireGuard peer]
    H -->|Private route| P[Control plane]
    P --> A[Web sandbox slave]
    P --> B[Build sandbox slave]
```

The client authenticates the control plane through the tunnel. The control plane authorizes each command and selects its slave.
Adding a slave uses the existing host pairing. Each client has a separate revocable identity.
Preserve the verified host identity across changes to its network address. Fail closed when the selected private route fails.

## Platform plan

| Role | Required behavior |
|---|---|
| Native host and client | Reuse Feature 02 on a Mac and Linux, including Dark Tower and a virtual private server. Test direct and offsite access. |
| Android and iOS clients | First test an app-owned connection through the Rust peer. Keep keys in platform-protected storage. Verify routing on physical devices. |
| Browser client | Connect the existing browser peer to enrollment and a WebSocket relay. The browser authenticates the host through the tunnel. |
| Cloudflare host | Preserve the Worker control plane and its container slaves. Test a Worker peer or a private gateway bound to that deployment. |

For mobile, prefer a tunnel inside the application. Evaluate an operating-system route restricted to the application if needed.
Record any required permission and routing limits. Seek an owner decision if either platform requires device-wide routing.
A browser or phone acts as a client. It needs no local slave.
For Cloudflare, document which component holds peer keys and terminates mTLS.
A gateway that terminates either security layer requires an explicit trust decision.
Existing secure web access remains available as a separate host configuration.

## Acceptance

```gherkin
Scenario: Control two sandboxes with one host pairing
  Given an enrolled client and a host with a private control route
  When the client creates web and build on the host
  Then a command sent to web returns the web reply
  And a command sent to build returns the build reply
  When the client reconnects with its saved identity
  Then it lists both sandboxes without a new invitation
  When the host revokes the client
  Then the host denies its next command
  And another enrolled client still has access

Scenario: Keep unrelated phone traffic on its normal route
  Given a physical phone with a sandbox app and a separate test app
  When the sandbox app uses the private control route
  Then the host receives its authenticated command through WireGuard
  And the separate app reaches a test endpoint through its normal route
  When the phone switches from wireless networking to cellular service
  Then the sandbox app reconnects with its saved identity

Scenario: Control a host through the browser relay
  Given a browser peer and a reachable relay
  When the browser sends a command to a named sandbox
  Then the host receives the authenticated command and the browser receives its reply
  And loss of the relay produces a connection error without a public fallback

Scenario: Control a Cloudflare sandbox through its private route
  Given two separately registered Cloudflare deployments
  When an enrolled client targets one deployment through WireGuard
  Then its control plane returns the selected slave's reply
  And the other deployment denies that identity unless it has its own grant
```

Run the common lifecycle on native, Android, iOS, and browser clients.
Cover both native and Cloudflare hosts. Record the actual client, host, route, and result for each pairing.
Publish short operator guides with the verified steps. Keep platform limits and outstanding checks visible.

[Host enrollment](../02-host-registration/feature.md) · [Cloud hosts](../05-cloud-hosts/feature.md) · [Owner story](../../../../../.workbenches/sandbox-agent-closure/stories/04-deploy-to-a-named-host/STORY.md)
