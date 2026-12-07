# Verification findings

Check individual test steps when a workflow permits a credential skip.
The December 6 live key management workflow succeeds while the live test step skips.
[Workflow evidence](https://github.com/ewe-studios/ewe_platform/actions/runs/47647385909)

The Amazon emulator filters both pull requests and master pushes.
The Google emulator filters pull requests to master and platform/release.
It runs every push to those branches.
Both test builds use the shared signer through the authentication crate.
