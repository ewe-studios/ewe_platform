# Agent lifecycle and cancellation

The owner approves these seven outcomes. The owner distinguishes a lost response from an explicit cancellation.

| Issue | Required outcome |
| --- | --- |
| #191 | Stop the entire shell command tree when its execution budget expires. Use the existing cross-platform task runner. |
| #1004 | Require explicit owner selection for ambiguous names. Verify isolation with two owners and the same name. |
| #1564 | Cancel a pending remote procedure call when the caller explicitly cancels. Preserve distinct deadline errors. |
| #802 | Keep existing certificate clients compatible. Direct new deployments to the current authentication service. |
| #682 | Record authenticated client activity. Make the minimum interval between writes configurable. |
| #1005 | Version the migration. Preserve owners, agent registrations and access to existing stored objects. Test migration twice. |
| #1002 | Persist registrations and credential revocations across Worker instances. Check both after a restart. |

## Provisioning example

An accepted Cloudflare creation belongs to the service. A waiting client can disconnect without cancelling that operation.
Record the operation under its owner before provisioning. Retain the same sandbox identity across reconnects.
Keep service execution limits independent of the client wait time.

```gherkin
Scenario: The client stops waiting after the service accepts the request
  Given the service accepts a sandbox creation
  When the client times out before the sandbox becomes ready
  Then ewe_sandbox list shows the same sandbox as creating or ready
  And a later check shows readiness or a specific failure
  And the service creates no duplicate sandbox

Scenario: The owner explicitly cancels creation
  Given the service accepts a sandbox creation
  When the owner explicitly cancels the pending operation
  Then the service stops that operation and cleans up its incomplete resources
  And other operations continue
```

Keep operations that explicitly depend on a live caller separate. Do not remove cancellation guards globally.
Test a lost acknowledgement, a duplicate retry, a failed provision, and a cancellation that races completion.
Never report that a timed-out request created a sandbox without evidence of acceptance.
