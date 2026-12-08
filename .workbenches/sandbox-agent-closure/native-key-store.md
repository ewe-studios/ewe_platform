# Restart the native agent after key migration

The migration seals the native server's private keys and deletes the legacy files.
The native server must load the sealed records with the configured key encryption key (KEK).
[Restart failure](https://github.com/ewe-studios/ewe_platform/issues/1585)

1. Read the configured operator override when it exists.
2. Read the sealed record from the file key store for a key with no override.
3. Use the same native KEK source selector as the migration command.
4. Fail startup if the operator supplies a KEK that cannot open a sealed record.
5. Keep the certificate authority (CA), server public key, and trust store across the restart.
6. Run the migration and restart the Transport Layer Security (TLS) listener with the same state.
7. Use the original enrolled client to call the restarted service.

The change keeps the legacy startup route for an unmigrated state directory.
It keeps key migration and restart verification independent of the service supervisor.

## Shared service manifest

A key encryption key (KEK) seals and opens the private key records.
The service manifest supplies the state directory and can supply the KEK file.

```mermaid
flowchart LR
    A["Serve command"] --> C["Service manifest"]
    B["Keys migrate command"] --> C
    C --> D["Native key store resolver"]
    D --> E["State directory and KEK source"]
    E --> F["Sealed keys"]
    F --> G["Transport identity and enrollment signer"]
```

Both commands open the same native key store from the service manifest.

1. Read the same manifest format for `serve --manifest` and `keys migrate --manifest`.
2. Resolve the manifest key and state paths from the manifest directory.
3. Resolve relative command-line paths from the current directory.
4. Use an explicit command-line value before the corresponding manifest value.
5. Use the existing default KEK source order when the manifest and flags omit it.
6. Open the key store through the shared native resolver.
7. Keep the legacy key reader available before migration.
8. Stop startup when the selected KEK cannot open a sealed key.
9. Use the selected absolute key file to open records with old relative identifiers.
10. Keep the stored identifier and encrypted record unchanged.

### Checks

- Start with the legacy keys and an enrolled client.
- Issue an unused enrollment token. Keep the spent token.
- Migrate from a different current directory with the serve manifest.
- Reject startup with the wrong KEK file contents.
- Restart the service with the original manifest and the restored KEK.
- Check the server public key, certificate authority, and retained client trust.
- Enroll with the old unused token. Refuse the spent token.
- Verify explicit flags still work and override each manifest value.
