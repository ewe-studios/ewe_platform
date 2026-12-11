# Google Cloud live key ownership

The live key management service (KMS) test can claim an existing key.
[Issue 1566](https://github.com/ewe-studios/ewe_platform/issues/1566) tracks this fault.

Use a new identifier from the deployment context for each run.
Record only the initial versions of keys the service confirms it creates.
An existing key or ring can belong to another run.
The test can reuse the shared ring but cannot claim an existing key.

```mermaid
sequenceDiagram
    participant Test
    participant Provider
    participant KMS as Google Cloud KMS
    Test->>Provider: Start with a fresh run identifier
    Provider->>KMS: Make two test keys in the shared ring
    KMS-->>Provider: Confirm each key it creates
    Provider->>Provider: Keep only confirmed versions
    Test->>Provider: Request cleanup
    Provider->>KMS: Schedule destruction of each recorded version
    KMS-->>Provider: Confirm the destruction states
```

The provider checks each version it records before it removes the local deployment record.

1. Reject key name collisions without operating on the existing keys.
2. Schedule destruction for the confirmed version after a partial create failure.
3. Attempt both cleanups and report all failed operations.
4. Keep the local deployment record when a cleanup must retry.
5. Check these cases with a simulated service and distinct test resources.
6. Run the live Google Cloud test in the established test project after local verification.

The service keeps the key and ring metadata during the scheduled destruction period.
Deletion of that metadata is outside this test.
[Version states](https://docs.cloud.google.com/kms/docs/key-states)
