# Keep native signing keys during rotation

The native server verifies new and unexpired old signed secrets after a restart.
The rotation command keeps the public keys for old secrets in the file key store.
[Rotation issue](https://github.com/ewe-studios/ewe_platform/issues/1589)

1. Start this change after the native key migration repair passes.
2. Load the active private signing key from the configured store.
3. Load the stored signing public keys for the native enrollment and access verifiers.
4. Sign new secrets with the active key and its key identifier.
5. Keep the explicit operator key source behavior.
6. Rotate through the command and restart the native service.
7. Verify that the old and new enrollment secrets work and use different public keys.
8. Advance the injected clock and check that an expired old secret fails.
