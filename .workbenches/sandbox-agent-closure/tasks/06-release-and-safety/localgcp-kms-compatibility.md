# Draft report for localgcp maintainers

Cloud Key Management Service (KMS) uses additional authenticated data (AAD) to check record context.
We use localgcp to test applications that call the Cloud KMS interface.

## Expected behavior

Cloud KMS requires the same AAD for encryption and decryption.
It rejects decryption with another key.
A matching key and matching AAD return the original plaintext.
[Cloud KMS documentation](https://docs.cloud.google.com/kms/docs/additional-authenticated-data)

## Observed behavior

In localgcp 0.6.0, symmetric decryption accepts a different AAD value and returns the plaintext.
With a different key, decryption returns different bytes and a success status.
The application envelope still rejects those bytes.
This limits the emulator test to application-level authentication.

The 0.6.0 release is still current on 14 December 2026.
The symmetric handlers on the upstream main branch omit AAD at commit `851a7e08bb0981b207139131c8207f1bd10cd5b2`.
[Release](https://github.com/slokam-ai/localgcp/releases/tag/v0.6.0) · [Symmetric handlers](https://github.com/slokam-ai/localgcp/blob/851a7e08bb0981b207139131c8207f1bd10cd5b2/internal/kms/service.go#L157-L190)

## Requested change

Use authenticated encryption in the symmetric emulator.
Make a wrong key or different AAD return a decryption error.
Add a regression for both errors and a successful round trip.

## Local tracking

The existing envelope regression checks that a wrong key cannot open the record.
Keep the regression while the upstream emulator remains unchanged.
This report is a local draft. Publication requires owner authorization.
[Issue 1117](https://github.com/ewe-studios/ewe_platform/issues/1117)

On 14 December 2026, the locked Apple Silicon envelope regression passes with localgcp 0.6.0.
The envelope returns an authentication error for the wrong key.
The test confirms that the emulator listener closes after cleanup.

On 15 December 2026, the latest release and upstream main remain unchanged.
The existing Apple Silicon binary passes the wrong-key envelope regression again.
The run completes one test. The envelope rejects the wrong key and the emulator listener closes.
The test source matches master at `b22af4aa4`. The binary uses the earlier locked build.
[Master regression](https://github.com/ewe-studios/ewe_platform/blob/b22af4aa4e412f4ad192b508faf9920f9029457f/backends/foundation_gcp_kms/tests/gcp_grpc.rs#L64)

The hosted Linux run at master `be398a401` executes the retained wrong-key check.
The emulator regression passes and verifies service shutdown. This result preserves the existing upstream limitation.

[Exact master key service run](https://github.com/ewe-studios/ewe_platform/actions/runs/49480711196)
