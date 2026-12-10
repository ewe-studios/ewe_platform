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

## Published guide link verification

The link crawl checks site revision `3e85bdeedf5c877dffdd3aa050d7bb60f7b8cb13`.
It follows four linked guide pages and resolves all 37 local pages or anchors.
All 15 external links and linked assets return HTTP status 200.
This evidence covers link resolution. Guest execution remains a separate test.
The latest public sandbox release is `agent_sandbox-v0.0.8`.
[Guide revision](https://github.com/ewe-studios/agent-sandbox/commit/3e85bdeedf5c877dffdd3aa050d7bb60f7b8cb13) · [Public sandbox release](https://github.com/ewe-studios/ewe_platform/releases/tag/agent_sandbox-v0.0.8)
