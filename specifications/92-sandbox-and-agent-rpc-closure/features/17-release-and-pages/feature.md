---
feature: "Install the release and try the sandbox"
status: "public 0.0.10 guide, installer, and Firecracker sample verified"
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

## Version 0.0.10 candidate on 16 December 2026

[Website pull request 1](https://github.com/ewe-studios/ewe-sandbox/pull/1) contains the release installer, checksum and public key.
The [source revision](https://github.com/ewe-studios/ewe-sandbox/commit/b9ec5ddfa09ba469bed15787e84ca1395b2d42f5) matches the installer and key in the signed release.
A clean installation on Apple silicon reports `agent_sandbox 0.0.10`. The signature and libkrun checks pass.
The candidate check resolves 43 local links and anchors and 15 external links.
The sample command test uses a simulated operator. It checks the build, run and removal commands.

[Issue 1840](https://github.com/ewe-studios/ewe_platform/issues/1840) stays open.
After publication, compare the public files with the candidate.
Run the hosted Firecracker workflow and verify the guest response `Hello from the sandbox.`

## Public site on 16 December 2026

[Deployment 49701536924](https://github.com/ewe-studios/ewe-sandbox/actions/runs/49701536924) publishes revision `a0a5ef036`.
The site root and 17 public files match the merged source.
The live check resolves 43 local links and anchors, 16 external destinations and five external headings.
A clean Apple silicon installation verifies the operator signature, version, catalog and libkrun readiness.
The [Linux check](https://github.com/ewe-studios/ewe-sandbox/actions/runs/49702399560/job/153102675164) verifies the user installation and Docker reply.
The privileged installer rejects the private home as a package directory.
[Website change 2](https://github.com/ewe-studios/ewe-sandbox/pull/2) separates the package directories from that home.

## Public Linux sample on 16 December 2026

[Run 49704645862](https://github.com/ewe-studios/ewe-sandbox/actions/runs/49704645862) verifies the released guest and kernel.
Firecracker returns `Hello from the sandbox.`
Issue #1840 closes. The workflow repair remains in [website change 2](https://github.com/ewe-studios/ewe-sandbox/pull/2).
