# Key management emulator workflow filters

A key management service (KMS) protects encryption keys.
An emulator runs the service interface locally for the tests.

[Issue 1562](https://github.com/ewe-studios/ewe_platform/issues/1562) records missed emulator runs after provider changes.

1. Trace the emulator test commands to their provider crates.
2. Add each provider to the filter of its emulator workflow.
3. Add the shared signer and runtime dependencies to the filtered events that use them.
4. Check workflow selection with one changed file at a time.
5. Keep the existing branch and concurrency settings.

The Amazon Web Services (AWS) test uses the AWS deployment provider and moto.
The Google Cloud Platform (GCP) test uses the GCP deployment provider and localgcp.
Both test builds use the shared signer through the authentication crate.
The GCP workflow filters pull requests and runs every push to either of its configured branches.

The scheduling check reads the event filters from each workflow.
Nine of 17 cases pass before the change. All 17 cases pass after it.

| Changed file | Amazon emulator | Google emulator |
| --- | --- | --- |
| AWS provider implementation | Runs on pull requests and master pushes | Excluded on pull requests |
| GCP provider implementation | Excluded on pull requests | Runs on pull requests to master and platform/release |
| Shared signer | Runs on pull requests and master pushes | Runs on pull requests to master and platform/release |
| Shared network client | Runs on pull requests | Runs on pull requests to master and platform/release |
| Cloudflare example README | Excluded on pull requests | Excluded on pull requests |
