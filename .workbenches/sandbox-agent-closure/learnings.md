# Verification findings

Check individual test steps when a workflow permits a credential skip.
The December 6 live key management workflow succeeds while the live test step skips.
[Workflow evidence](https://github.com/ewe-studios/ewe_platform/actions/runs/47647385909)

The Google Cloud key service separates destruction scheduling from permanent deletion.
A scheduled version cannot encrypt or decrypt.
The provider verifies the destruction state of each owned version.
The test ring and key metadata remain in the project.
[Key version states](https://docs.cloud.google.com/kms/docs/key-states)
