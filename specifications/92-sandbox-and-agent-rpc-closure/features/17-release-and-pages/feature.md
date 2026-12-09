---
feature: "Install the release and try the sandbox"
status: "pre-approved for implementation"
---

# Install the release and try the sandbox

## Operator outcome

A new operator installs a published binary and runs a documented sample.

## Delivery

Use the existing Bash installer and verified release archives.
Publish the standalone guide in the agreed GitHub Pages repository.
Show supported platforms, architecture, released commands, installation, a runnable Firecracker example, and Cloudflare usage.
Label development-only commands with their release status.
Use the verified public release sample as the website example.

## Acceptance

```gherkin
Scenario: Install the release and try the sandbox
Given a machine that meets the supported platform requirements
When the operator follows the published installation and sample instructions
Then the installed command comes from the selected GitHub release
And the example returns its documented guest response
And every published example link resolves
```
