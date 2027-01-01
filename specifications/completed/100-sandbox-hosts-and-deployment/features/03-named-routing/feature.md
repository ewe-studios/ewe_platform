# Route commands to the intended sandbox

**Status:** Verified for named native and approved personal Cloudflare hosts. [Current acceptance record](../../progress.md#specification-100-acceptance-on-20-december-2026).

Named routes use the shared [deployment storage plan](../../deployment-storage.md).
The verified identity scopes records. Existing sandbox identifiers and names stay distinct inside that identity.

## Contract

Enforce unique names within a host. Route an unqualified name only when the caller's registry identifies one sandbox.
Use the recorded host identity and sandbox identifier for execution and shutdown.
An unreachable host produces a connection error. Preserve the association for the next attempt.

A missing sandbox causes execution and stop to fail. Only creation and host-scoped deployment can create a sandbox.

## Acceptance

```gherkin
Scenario: Execute by unique name
  Given build exists only on darktower in the client registry
  When the developer runs ewe_sandbox exec --name build -- uname -m
  Then the request reaches the recorded build sandbox on darktower

Scenario: Resolve two sandboxes named build
  Given both darktower and lab own a known sandbox named build
  When the developer runs exec --name build
  Then the client lists both host names and sends no execution request
  When the developer supplies --host lab --name build
  Then only the recorded lab sandbox receives the request

Scenario: Reject a duplicate on one host
  Given darktower already owns build
  When a caller explicitly creates another build on darktower
  Then creation reports a name conflict and preserves the original sandbox
```

[Specification](../../requirements.md)

## Installed command verification

Use two enrolled control planes with a saved sandbox named `build` on each.
The ambiguous operation must fail before either guest creates its marker.
The qualified operation must return the stored reply from the selected guest.
See [Enroll a Linux host](../../../../../backends/foundation_sandbox/docs/guides/hosts/how-to-enroll-a-linux-host.md).
