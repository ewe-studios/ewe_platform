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
